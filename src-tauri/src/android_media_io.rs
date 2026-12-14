//! Buffer sizing and status handling shared by MediaCodec input and output.

const INFO_TRY_AGAIN_LATER: isize = -1;
const INFO_OUTPUT_FORMAT_CHANGED: isize = -2;
const INFO_OUTPUT_BUFFERS_CHANGED: isize = -3;
const ERROR_INSUFFICIENT_RESOURCE: isize = 1100;
const ERROR_RECLAIMED: isize = 1101;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Dequeue {
    Buffer(usize),
    TryAgain,
    FormatChanged,
    BuffersChanged,
}

pub(super) fn decode_dequeue(status: isize, output: bool) -> Result<Dequeue, isize> {
    match status {
        INFO_TRY_AGAIN_LATER => Ok(Dequeue::TryAgain),
        INFO_OUTPUT_FORMAT_CHANGED if output => Ok(Dequeue::FormatChanged),
        INFO_OUTPUT_BUFFERS_CHANGED if output => Ok(Dequeue::BuffersChanged),
        // NDK returns these codec errors as positive values, just like buffer indices.
        ERROR_INSUFFICIENT_RESOURCE | ERROR_RECLAIMED => Err(status),
        index if index >= 0 => Ok(Dequeue::Buffer(index as usize)),
        _ => Err(status),
    }
}

pub(super) fn input_chunk_len(
    remaining: usize,
    capacity: usize,
    pcm_frame_bytes: Option<usize>,
) -> Option<usize> {
    if let Some(frame_bytes) = pcm_frame_bytes {
        let max = remaining.min(capacity);
        let count = max / frame_bytes * frame_bytes;
        (count != 0).then_some(count)
    } else {
        (remaining <= capacity && remaining != 0).then_some(remaining)
    }
}

pub(super) fn pcm_time_us(
    start: u64,
    byte_offset: usize,
    frame_bytes: usize,
    sample_rate: u32,
) -> Option<u64> {
    let frames = (byte_offset / frame_bytes) as u128;
    let elapsed_us = frames * 1_000_000 / u128::from(sample_rate);
    start.checked_add(u64::try_from(elapsed_us).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_codec_errors_are_never_buffer_indices() {
        for output in [false, true] {
            assert_eq!(decode_dequeue(1100, output), Err(1100));
            assert_eq!(decode_dequeue(1101, output), Err(1101));
            assert_eq!(decode_dequeue(-10000, output), Err(-10000));
            assert_eq!(decode_dequeue(0, output), Ok(Dequeue::Buffer(0)));
            assert_eq!(decode_dequeue(-1, output), Ok(Dequeue::TryAgain));
        }
        assert_eq!(decode_dequeue(-2, false), Err(-2));
        assert_eq!(decode_dequeue(-2, true), Ok(Dequeue::FormatChanged));
        assert_eq!(decode_dequeue(-3, true), Ok(Dequeue::BuffersChanged));
    }

    #[test]
    fn pcm_chunks_fit_complete_sample_frames_and_advance_timestamps() {
        assert_eq!(input_chunk_len(7_680, 4_099, Some(4)), Some(4_096));
        assert_eq!(input_chunk_len(3_584, 4_099, Some(4)), Some(3_584));
        assert_eq!(input_chunk_len(3_584, 3, Some(4)), None);
        assert_eq!(pcm_time_us(40_000, 4_096, 4, 48_000), Some(61_333));
        assert_eq!(pcm_time_us(40_000, 7_680, 4, 48_000), Some(80_000));
    }

    #[test]
    fn raw_video_frames_require_a_single_sufficient_buffer() {
        assert_eq!(input_chunk_len(7_680, 7_679, None), None);
        assert_eq!(input_chunk_len(7_680, 7_680, None), Some(7_680));
        assert_eq!(input_chunk_len(7_680, 8_192, None), Some(7_680));
    }
}
