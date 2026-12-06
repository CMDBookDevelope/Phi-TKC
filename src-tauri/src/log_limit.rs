//! Size limit for desktop and mobile diagnostics. KB is in units of 1024 bytes.
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
};

pub(crate) const DEFAULT_KB: u32 = 2048;
const MIN_KB: u32 = 64;
const MAX_KB: u32 = 8192;

pub(crate) fn validate_kb(kb: u32) -> io::Result<u32> {
    if (MIN_KB..=MAX_KB).contains(&kb) {
        Ok(kb)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Log size must be between {MIN_KB} and {MAX_KB} KB"),
        ))
    }
}

pub(crate) fn bytes(kb: u32) -> u64 {
    u64::from(kb) * 1024
}

/// Copy the most recent bytes without loading the whole log into memory.
pub(crate) fn copy_tail(
    reader: &mut (impl Read + Seek),
    writer: &mut impl Write,
    max: u64,
) -> io::Result<()> {
    let end = reader.seek(SeekFrom::End(0))?;
    reader.seek(SeekFrom::Start(end.saturating_sub(max)))?;
    io::copy(&mut reader.take(max), writer)?;
    Ok(())
}

/// Keep `keep` recent bytes, compacting the file in fixed-size chunks (no second file).
/// All writers to this file must serialize this operation with appends.
pub(crate) fn trim_tail(file: &mut File, keep: u64) -> io::Result<()> {
    let len = file.metadata()?.len();
    if len <= keep {
        return Ok(());
    }
    let mut offset = 0;
    let mut chunk = [0u8; 8192];
    while offset < keep {
        let n = (keep - offset).min(chunk.len() as u64) as usize;
        file.seek(SeekFrom::Start(len - keep + offset))?;
        file.read_exact(&mut chunk[..n])?;
        file.seek(SeekFrom::Start(offset))?;
        file.write_all(&chunk[..n])?;
        offset += n as u64;
    }
    file.set_len(keep)
}

/// Append without ever exceeding `max`. Leave a little room at each compaction
/// so a long-running process doesn't copy the entire file on every log record.
/// The file must be opened for read/write, without append mode.
pub(crate) fn append_tail(file: &mut File, data: &[u8], max: u64) -> io::Result<()> {
    let keep = max.min(data.len() as u64) as usize;
    let data = &data[data.len() - keep..];
    let len = file.metadata()?.len();
    if len > max - keep as u64 {
        trim_tail(file, (max - keep as u64).min(max - max / 4))?;
    }
    file.seek(SeekFrom::End(0))?;
    file.write_all(data)
}

/// Keep the temporary desktop capture below even the largest selectable limit.
#[cfg(desktop)]
pub(crate) const MAX_BYTES: u64 = MAX_KB as u64 * 1024;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_the_default_and_bounds() {
        assert_eq!(bytes(validate_kb(DEFAULT_KB).unwrap()), 2 * 1024 * 1024);
        assert!(validate_kb(MIN_KB - 1).is_err());
        assert!(validate_kb(MAX_KB + 1).is_err());
        assert!(validate_kb(u32::MAX).is_err());
    }

    #[test]
    fn trims_and_appends_in_order() {
        let mut file = tempfile::tempfile().unwrap();
        let original: Vec<u8> = (0..32768).map(|n| (n % 251) as u8).collect();
        file.write_all(&original).unwrap();
        trim_tail(&mut file, 24612).unwrap(); // overlapping source/destination chunks
        let mut current = Vec::new();
        copy_tail(&mut file, &mut current, u64::MAX).unwrap();
        assert_eq!(current, original[original.len() - 24612..]);
        for n in 0..300 {
            append_tail(&mut file, format!("{n:04}\n").as_bytes(), 64).unwrap();
            assert!(file.metadata().unwrap().len() <= 64);
        }
        let mut current = Vec::new();
        copy_tail(&mut file, &mut current, 10).unwrap();
        assert_eq!(current, b"0298\n0299\n");
        append_tail(&mut file, b"abcdefghi", 3).unwrap();
        let mut current = Vec::new();
        copy_tail(&mut file, &mut current, u64::MAX).unwrap();
        assert_eq!(current, b"ghi");
    }
}
