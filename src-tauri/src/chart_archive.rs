use anyhow::{bail, Context, Result};
use std::{fs::File, io::Seek, path::Path};
use zip::{write::FileOptions, CompressionMethod, ZipWriter};

pub(crate) const MAX_CHART_BYTES: u64 = 128 * 1024 * 1024;
const MAX_ENTRIES: usize = 1024;
const MAX_DEPTH: usize = 32;

/// Upload the same relative paths the renderer reads. Directory imports become
/// a bounded temporary ZIP; an existing archive is read directly from disk.
pub(crate) fn open_upload(path: &Path) -> Result<(String, File)> {
    if !path.is_dir() {
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("chart.pez");
        let file = File::open(path)?;
        let meta = file.metadata()?;
        if !meta.is_file() || meta.len() > MAX_CHART_BYTES {
            bail!("The chart must be a regular file up to 128 MiB");
        }
        return Ok((name.to_owned(), file));
    }

    struct Budget {
        entries: usize,
        bytes: u64,
    }
    fn append(
        writer: &mut ZipWriter<File>,
        root: &Path,
        dir: &Path,
        depth: usize,
        budget: &mut Budget,
    ) -> Result<()> {
        if depth > MAX_DEPTH {
            bail!("The chart has too many nested directories");
        }
        let options = FileOptions::default().compression_method(CompressionMethod::Stored);
        for entry in std::fs::read_dir(dir)? {
            budget.entries += 1;
            if budget.entries > MAX_ENTRIES {
                bail!("The chart contains too many files");
            }
            let entry = entry?;
            let path = entry.path();
            let name = path
                .strip_prefix(root)?
                .to_str()
                .context("The chart contains a non-Unicode filename")?
                .replace(std::path::MAIN_SEPARATOR, "/");
            if name.len() > 1024 {
                bail!("The chart contains a filename that is too long");
            }
            let kind = entry.file_type()?;
            if kind.is_dir() {
                writer.add_directory(format!("{name}/"), options)?;
                append(writer, root, &path, depth + 1, budget)?;
            } else if kind.is_file() {
                use std::io::Read;
                let file = File::open(&path)?;
                if !file.metadata()?.is_file() || file.metadata()?.len() > budget.bytes {
                    bail!("The chart exceeds the upload size limit");
                }
                writer.start_file(name, options)?;
                let copied = std::io::copy(&mut file.take(budget.bytes + 1), writer)?;
                budget.bytes = budget
                    .bytes
                    .checked_sub(copied)
                    .context("The chart exceeds the upload size limit")?;
            } else {
                bail!("Cannot upload a special chart file: {}", path.display());
            }
        }
        Ok(())
    }
    // Reserve enough for ZIP headers and the central directory (including names).
    let mut budget = Budget {
        entries: 0,
        bytes: MAX_CHART_BYTES - 10 * 1024 * 1024,
    };
    let mut writer = ZipWriter::new(tempfile::tempfile()?);
    append(&mut writer, path, path, 0, &mut budget)?;
    let mut file = writer.finish()?;
    if file.metadata()?.len() > MAX_CHART_BYTES {
        bail!("The chart exceeds the upload size limit");
    }
    file.rewind()?;
    Ok(("chart.zip".to_owned(), file))
}
