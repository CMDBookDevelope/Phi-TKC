use crate::android_render::mobile_hdr::{is_10_bit_420_sps, Transfer};
use anyhow::{bail, Context, Result};
use std::{
    ffi::CString,
    fs::File,
    os::{fd::AsRawFd, raw::c_void},
    ptr,
    sync::OnceLock,
    time::{Duration, Instant},
};

#[path = "android_media_io.rs"]
mod io;
use io::{decode_dequeue, input_chunk_len, pcm_time_us, Dequeue};

const COLOR_FORMAT_SEMI_PLANAR: i32 = 21;

const BUFFER_FLAG_KEY_FRAME: u32 = 1;
const BUFFER_FLAG_CODEC_CONFIG: u32 = 2;
const BUFFER_FLAG_END_OF_STREAM: u32 = 4;

const CODEC_POLL_US: i64 = 8_000;
const CODEC_TIMEOUT: Duration = Duration::from_secs(10);

const CONFIGURE_FLAG_ENCODE: u32 = 1;

const MUXER_OUTPUT_MPEG_4: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BufferInfo {
    pub offset: i32,
    pub size: i32,
    pub presentation_time_us: i64,
    pub flags: u32,
}

#[repr(C)]
pub struct AMediaFormat {
    _private: [u8; 0],
}

#[repr(C)]
pub struct AMediaCodec {
    _private: [u8; 0],
}

#[repr(C)]
pub struct AMediaMuxer {
    _private: [u8; 0],
}

#[link(name = "mediandk")]
extern "C" {
    fn AMediaFormat_new() -> *mut AMediaFormat;
    fn AMediaFormat_delete(format: *mut AMediaFormat) -> i32;
    fn AMediaFormat_setInt32(format: *mut AMediaFormat, name: *const std::os::raw::c_char, value: i32);
    fn AMediaFormat_setInt64(format: *mut AMediaFormat, name: *const std::os::raw::c_char, value: i64);
    fn AMediaFormat_setFloat(format: *mut AMediaFormat, name: *const std::os::raw::c_char, value: f32);
    fn AMediaFormat_setString(
        format: *mut AMediaFormat,
        name: *const std::os::raw::c_char,
        value: *const std::os::raw::c_char,
    );
    fn AMediaFormat_getInt32(
        format: *mut AMediaFormat,
        name: *const std::os::raw::c_char,
        out: *mut i32,
    ) -> bool;
    fn AMediaFormat_getBuffer(
        format: *mut AMediaFormat,
        name: *const std::os::raw::c_char,
        data: *mut *mut c_void,
        size: *mut usize,
    ) -> bool;
    fn AMediaFormat_toString(format: *mut AMediaFormat) -> *mut std::os::raw::c_char;
    fn AMediaFormat_setBuffer(
        format: *mut AMediaFormat,
        name: *const std::os::raw::c_char,
        data: *const c_void,
        size: usize,
    );

    fn AMediaCodec_createEncoderByType(mime: *const std::os::raw::c_char) -> *mut AMediaCodec;
    fn AMediaCodec_createCodecByName(name: *const std::os::raw::c_char) -> *mut AMediaCodec;
    fn AMediaCodec_configure(
        codec: *mut AMediaCodec,
        format: *const AMediaFormat,
        surface: *mut c_void,
        crypto: *mut c_void,
        flags: u32,
    ) -> i32;
    fn AMediaCodec_start(codec: *mut AMediaCodec) -> i32;
    fn AMediaCodec_stop(codec: *mut AMediaCodec) -> i32;
    fn AMediaCodec_delete(codec: *mut AMediaCodec) -> i32;
    fn AMediaCodec_getInputBuffer(codec: *mut AMediaCodec, idx: usize, out_size: *mut usize) -> *mut u8;
    fn AMediaCodec_getOutputBuffer(codec: *mut AMediaCodec, idx: usize, out_size: *mut usize) -> *mut u8;
    fn AMediaCodec_dequeueInputBuffer(codec: *mut AMediaCodec, timeout_us: i64) -> isize;
    fn AMediaCodec_queueInputBuffer(
        codec: *mut AMediaCodec,
        idx: usize,
        offset: isize,
        size: usize,
        time: u64,
        flags: u32,
    ) -> i32;
    fn AMediaCodec_dequeueOutputBuffer(
        codec: *mut AMediaCodec,
        info: *mut BufferInfo,
        timeout_us: i64,
    ) -> isize;
    fn AMediaCodec_getOutputFormat(codec: *mut AMediaCodec) -> *mut AMediaFormat;
    fn AMediaCodec_releaseOutputBuffer(codec: *mut AMediaCodec, idx: usize, render: bool) -> i32;

    fn AMediaMuxer_new(fd: i32, format: i32) -> *mut AMediaMuxer;
    fn AMediaMuxer_delete(muxer: *mut AMediaMuxer) -> i32;
    fn AMediaMuxer_addTrack(muxer: *mut AMediaMuxer, format: *const AMediaFormat) -> isize;
    fn AMediaMuxer_start(muxer: *mut AMediaMuxer) -> i32;
    fn AMediaMuxer_stop(muxer: *mut AMediaMuxer) -> i32;
    fn AMediaMuxer_writeSampleData(
        muxer: *mut AMediaMuxer,
        track: usize,
        data: *const u8,
        info: *const BufferInfo,
    ) -> i32;
}

type GetNameFn = unsafe extern "C" fn(*mut AMediaCodec, *mut *mut std::os::raw::c_char) -> i32;
type ReleaseNameFn = unsafe extern "C" fn(*mut AMediaCodec, *mut std::os::raw::c_char);

struct CodecNameApi {
    get_name: Option<GetNameFn>,
    release_name: Option<ReleaseNameFn>,
}

fn codec_name_api() -> &'static CodecNameApi {
    static API: OnceLock<CodecNameApi> = OnceLock::new();
    API.get_or_init(|| unsafe {
        extern "C" {
            fn dlsym(handle: *mut c_void, symbol: *const std::os::raw::c_char) -> *mut c_void;
            fn dlopen(filename: *const std::os::raw::c_char, flag: i32) -> *mut c_void;
        }
        const RTLD_NOW: i32 = 2;
        const RTLD_LOCAL: i32 = 0;
        let handle = dlopen(
            b"libmediandk.so\0".as_ptr() as *const std::os::raw::c_char,
            RTLD_NOW | RTLD_LOCAL,
        );
        if handle.is_null() {
            return CodecNameApi {
                get_name: None,
                release_name: None,
            };
        }
        let get_sym = dlsym(
            handle,
            b"AMediaCodec_getName\0".as_ptr() as *const std::os::raw::c_char,
        );
        let release_sym = dlsym(
            handle,
            b"AMediaCodec_releaseName\0".as_ptr() as *const std::os::raw::c_char,
        );
        CodecNameApi {
            get_name: (!get_sym.is_null()).then(|| std::mem::transmute(get_sym)),
            release_name: (!release_sym.is_null()).then(|| std::mem::transmute(release_sym)),
        }
    })
}

fn codec_name(codec: *mut AMediaCodec) -> Option<String> {
    unsafe {
        let api = codec_name_api();
        let get_name = api.get_name?;
        let mut out: *mut std::os::raw::c_char = ptr::null_mut();
        if get_name(codec, &mut out) != 0 || out.is_null() {
            return None;
        }
        let name = std::ffi::CStr::from_ptr(out).to_string_lossy().into_owned();
        if let Some(release_name) = api.release_name {
            release_name(codec, out);
        } else {
            libc_free(out as *mut c_void);
        }
        Some(name)
    }
}

unsafe fn libc_free(pointer: *mut c_void) {
    extern "C" {
        fn free(pointer: *mut c_void);
    }
    free(pointer);
}

fn encoder_vendor(name: &str) -> &'static str {
    let name = name.to_ascii_lowercase();
    if name.starts_with("c2.qti.") || name.starts_with("omx.qcom.") {
        "qualcomm"
    } else if name.starts_with("c2.mtk.") || name.starts_with("omx.mtk.") {
        "mediatek"
    } else if name.starts_with("c2.android.") || name.starts_with("omx.google.") {
        "cpu"
    } else {
        "mediacodec"
    }
}

fn is_hardware(name: &str) -> bool {
    encoder_vendor(name) != "cpu"
}

fn video_codec_for(codec: &str) -> (&'static str, &'static [&'static str], &'static str) {
    if codec.eq_ignore_ascii_case("hevc") || codec.eq_ignore_ascii_case("h265") {
        (
            "video/hevc",
            &["c2.qti.hevc.encoder", "OMX.qcom.video.encoder.hevc", "c2.mtk.hevc.encoder", "OMX.MTK.VIDEO.ENCODER.HEVC"],
            "HEVC",
        )
    } else {
        (
            "video/avc",
            &["c2.qti.avc.encoder", "OMX.qcom.video.encoder.avc", "c2.mtk.avc.encoder", "OMX.MTK.VIDEO.ENCODER.AVC"],
            "H.264",
        )
    }
}

fn create_hardware_video_encoder(
    mime: &CString,
    candidates: &[&str],
) -> Option<*mut AMediaCodec> {
    let codec = unsafe { AMediaCodec_createEncoderByType(mime.as_ptr()) };
    if !codec.is_null() {
        if let Some(name) = codec_name(codec) {
            if is_hardware(&name) {
                crate::android_uri::debug_log(&format!("Selected encoder: {name}"));
                return Some(codec);
            }
            crate::android_uri::debug_log(&format!(
                "encoder: default codec {name} is not hardware, looking for a Qualcomm one"
            ));
        } else {
            return Some(codec);
        }
        unsafe {
            AMediaCodec_delete(codec);
        }
    }

    for candidate in candidates {
        let Ok(name) = CString::new(*candidate) else {
            continue;
        };
        let codec = unsafe { AMediaCodec_createCodecByName(name.as_ptr()) };
        if codec.is_null() {
            continue;
        }
        match codec_name(codec) {
            Some(actual) if is_hardware(&actual) => {
                crate::android_uri::debug_log(&format!("Selected encoder: {actual}"));
                return Some(codec);
            }
            _ => unsafe {
                AMediaCodec_delete(codec);
            },
        }
    }

    let fallback = unsafe { AMediaCodec_createEncoderByType(mime.as_ptr()) };
    if !fallback.is_null() {
        if let Some(name) = codec_name(fallback) {
            crate::android_uri::debug_log(&format!(
                "encoder: falling back to {name} (no hardware encoder found)"
            ));
        }
        return Some(fallback);
    }
    None
}

fn hdr_color_transfer(transfer: Transfer) -> i32 {
    match transfer {
        Transfer::Pq => 6,
        Transfer::Hlg => 7,
    }
}

fn cstr(value: &str) -> CString {
    CString::new(value).unwrap()
}

pub struct TrackFormat {
    pub(crate) format: *mut AMediaFormat,
    csd: Vec<Vec<u8>>,
}

impl TrackFormat {
    fn from_codec(codec: *mut AMediaCodec) -> Result<Self> {
        let format = unsafe { AMediaCodec_getOutputFormat(codec) };
        if format.is_null() {
            bail!("codec did not report an output format");
        }
        let mut csd = Vec::new();
        for name in ["csd-0", "csd-1", "csd-2"] {
            let key = cstr(name);
            let mut data: *mut c_void = ptr::null_mut();
            let mut size: usize = 0;
            let ok = unsafe { AMediaFormat_getBuffer(format, key.as_ptr(), &mut data, &mut size) };
            if ok && !data.is_null() && size > 0 {
                let bytes = unsafe { std::slice::from_raw_parts(data as *const u8, size) };
                csd.push(bytes.to_vec());
            }
        }
        Ok(Self { format, csd })
    }

    pub fn width(&self) -> Option<i32> {
        let key = cstr("width");
        let mut value = 0;
        let ok = unsafe { AMediaFormat_getInt32(self.format, key.as_ptr(), &mut value) };
        ok.then_some(value)
    }
}

impl Drop for TrackFormat {
    fn drop(&mut self) {
        if !self.format.is_null() {
            unsafe {
                AMediaFormat_delete(self.format);
            }
        }
    }
}

pub struct Encoder {
    codec: *mut AMediaCodec,
    width: u32,
    height: u32,
    pcm_sample_rate: Option<u32>,
    ready: Vec<EncodedPacket>,
    last_input_end_us: u64,
    eos_sent: bool,
    eos_seen: bool,
    format: Option<TrackFormat>,
    first_config: Option<Vec<u8>>,
    first_buffer_size: Option<usize>,
    hdr: Option<Transfer>,
}

pub struct EncodedPacket {
    pub data: Vec<u8>,
    pub time_us: i64,
    pub keyframe: bool,
    pub config: bool,
}

impl Encoder {
    pub(crate) fn identity(&self) -> &'static str {
        codec_name(self.codec).map_or("mediacodec", |name| encoder_vendor(&name))
    }

    pub fn video(
        width: u32,
        height: u32,
        bitrate: u32,
        fps: u32,
        keyframe_interval_seconds: u32,
        codec_kind: &str,
        hdr: Option<Transfer>,
    ) -> Result<Self> {
        let (mime_name, candidates, label) = video_codec_for(codec_kind);
        let mime = cstr(mime_name);
        let build_format = |with_hints: bool| -> Result<*mut AMediaFormat> {
            let format = unsafe { AMediaFormat_new() };
            if format.is_null() {
                bail!("failed to allocate the encoder media format")
            }
            let key_mime = cstr("mime");
            let key_width = cstr("width");
            let key_height = cstr("height");
            let key_bitrate = cstr("bitrate");
            let key_fps = cstr("frame-rate");
            let key_i_frame = cstr("i-frame-interval");
            let key_color = cstr("color-format");
            let key_profile = cstr("profile");
            let key_level = cstr("level");
            let key_bitrate_mode = cstr("bitrate-mode");
            unsafe {
                AMediaFormat_setString(format, key_mime.as_ptr(), mime.as_ptr());
                AMediaFormat_setInt32(format, key_width.as_ptr(), width as i32);
                AMediaFormat_setInt32(format, key_height.as_ptr(), height as i32);
                AMediaFormat_setInt32(format, key_bitrate.as_ptr(), bitrate as i32);
                AMediaFormat_setInt32(format, key_fps.as_ptr(), fps.max(1) as i32);
                AMediaFormat_setInt32(
                    format,
                    key_i_frame.as_ptr(),
                    keyframe_interval_seconds.max(1) as i32,
                );
                if let Some(transfer) = hdr {
                    // Android MediaCodec constants: YCbCrP010, HEVC Main10, BT.2020 and limited range.
                    AMediaFormat_setInt32(format, key_color.as_ptr(), 54);
                    AMediaFormat_setInt32(format, key_profile.as_ptr(), 2);
                    for (key, value) in [
                        ("color-standard", 6),
                        ("color-range", 2),
                        ("color-transfer", hdr_color_transfer(transfer)),
                    ] {
                        AMediaFormat_setInt32(format, cstr(key).as_ptr(), value);
                    }
                    AMediaFormat_setInt32(format, key_bitrate_mode.as_ptr(), 2);
                } else {
                    AMediaFormat_setInt32(format, key_color.as_ptr(), COLOR_FORMAT_SEMI_PLANAR);
                    if with_hints {
                        AMediaFormat_setInt32(format, key_profile.as_ptr(), 1);
                        AMediaFormat_setInt32(format, key_level.as_ptr(), 0x2000);
                        AMediaFormat_setInt32(format, key_bitrate_mode.as_ptr(), 2);
                    }
                }
            }
            Ok(format)
        };
        let format = build_format(true)?;
        let mut failures = Vec::new();
        let mut codec = ptr::null_mut();
        let attempts = if hdr.is_some() { candidates.len() + 1 } else { 1 };
        for index in 0..attempts {
            let candidate = if hdr.is_none() {
                create_hardware_video_encoder(&mime, candidates).unwrap_or(ptr::null_mut())
            } else if let Some(name) = candidates.get(index) {
                unsafe { AMediaCodec_createCodecByName(cstr(name).as_ptr()) }
            } else {
                unsafe { AMediaCodec_createEncoderByType(mime.as_ptr()) }
            };
            if candidate.is_null() {
                continue;
            }
            let name = codec_name(candidate).unwrap_or_else(|| label.to_owned());
            let mut configure = unsafe {
                AMediaCodec_configure(
                    candidate, format, ptr::null_mut(), ptr::null_mut(), CONFIGURE_FLAG_ENCODE,
                )
            };
            if configure != 0 && hdr.is_none() {
                if let Ok(fallback_format) = build_format(false) {
                    configure = unsafe {
                        let result = AMediaCodec_configure(
                            candidate,
                            fallback_format,
                            ptr::null_mut(),
                            ptr::null_mut(),
                            CONFIGURE_FLAG_ENCODE,
                        );
                        AMediaFormat_delete(fallback_format);
                        result
                    };
                }
            }
            let status = if configure == 0 {
                unsafe { AMediaCodec_start(candidate) }
            } else {
                configure
            };
            if status == 0 {
                codec = candidate;
                crate::android_uri::debug_log(&format!("Selected encoder: {name}"));
                break;
            }
            failures.push(format!("{name} ({status})"));
            unsafe { AMediaCodec_delete(candidate) };
        }
        unsafe { AMediaFormat_delete(format) };
        if codec.is_null() {
            if hdr.is_some() {
                bail!("Android HDR export requires an HEVC Main10 encoder with P010 input at {width}×{height} {fps} fps. Try a lower resolution or frame rate, or choose SDR. Encoder failures: {}", failures.join(", "));
            }
            bail!("failed to open the {label} encoder: {}", failures.join(", "));
        }
        crate::android_uri::debug_log(&format!(
            "video encoder: {label} {}x{} {}bps @ {fps}fps keyframe={}",
            width, height, bitrate, keyframe_interval_seconds
        ));
        Ok(Self {
            codec,
            width,
            height,
            pcm_sample_rate: None,
            ready: Vec::new(),
            last_input_end_us: 0,
            eos_sent: false,
            eos_seen: false,
            format: None,
            first_config: None,
            first_buffer_size: None,
            hdr,
        })
    }

    pub fn audio(sample_rate: u32, channels: u32, bitrate: u32) -> Result<Self> {
        anyhow::ensure!(sample_rate > 0 && channels > 0, "invalid AAC sample rate or channel count");
        let mime = cstr("audio/mp4a-latm");
        let codec = unsafe { AMediaCodec_createEncoderByType(mime.as_ptr()) };
        if codec.is_null() {
            bail!("no AAC encoder is available on this device")
        }
        let format = unsafe { AMediaFormat_new() };
        if format.is_null() {
            unsafe {
                AMediaCodec_delete(codec);
            }
            bail!("failed to allocate the encoder media format")
        }
        let key_mime = cstr("mime");
        let key_rate = cstr("sample-rate");
        let key_channels = cstr("channel-count");
        let key_bitrate = cstr("bitrate");
        let key_profile = cstr("aac-profile");
        let key_format = cstr("pcm-encoding");
        unsafe {
            AMediaFormat_setString(format, key_mime.as_ptr(), mime.as_ptr());
            AMediaFormat_setInt32(format, key_rate.as_ptr(), sample_rate as i32);
            AMediaFormat_setInt32(format, key_channels.as_ptr(), channels as i32);
            AMediaFormat_setInt32(format, key_bitrate.as_ptr(), bitrate as i32);
            AMediaFormat_setInt32(format, key_profile.as_ptr(), 2);
            // Android AudioFormat.ENCODING_PCM_16BIT.
            AMediaFormat_setInt32(format, key_format.as_ptr(), 2);
        }
        let status = unsafe {
            AMediaCodec_configure(codec, format, ptr::null_mut(), ptr::null_mut(), CONFIGURE_FLAG_ENCODE)
        };
        unsafe {
            AMediaFormat_delete(format);
        }
        if status != 0 {
            unsafe {
                AMediaCodec_delete(codec);
            }
            bail!("failed to configure the AAC encoder (status {status})")
        }
        let status = unsafe { AMediaCodec_start(codec) };
        if status != 0 {
            unsafe {
                AMediaCodec_delete(codec);
            }
            bail!("failed to start the AAC encoder (status {status})")
        }
        Ok(Self {
            codec,
            width: channels,
            height: 16,
            pcm_sample_rate: Some(sample_rate),
            ready: Vec::new(),
            last_input_end_us: 0,
            eos_sent: false,
            eos_seen: false,
            format: None,
            first_config: None,
            first_buffer_size: None,
            hdr: None,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn take_format(&mut self) -> Option<TrackFormat> {
        self.format.take()
    }

    pub fn first_config(&self) -> Option<Vec<u8>> {
        self.first_config.clone()
    }

    pub fn describe_format(format: &TrackFormat) -> String {
        let mut width = 0;
        let mut height = 0;
        let mut color = 0;
        let key_width = cstr("width");
        let key_height = cstr("height");
        let key_color = cstr("color-format");
        unsafe {
            AMediaFormat_getInt32(format.format, key_width.as_ptr(), &mut width);
            AMediaFormat_getInt32(format.format, key_height.as_ptr(), &mut height);
            AMediaFormat_getInt32(format.format, key_color.as_ptr(), &mut color);
        }
        let text = unsafe { AMediaFormat_toString(format.format) };
        let detail = if text.is_null() {
            String::from("<null>")
        } else {
            unsafe { std::ffi::CStr::from_ptr(text) }
                .to_string_lossy()
                .into_owned()
        };
        format!("{width}x{height} color-format={color} keys={detail}")
    }

    pub fn submit(&mut self, data: &[u8], time_us: i64, _keyframe: bool) -> Result<()> {
        anyhow::ensure!(
            !self.codec.is_null() && !self.eos_sent && !self.eos_seen,
            "cannot submit to a stopped encoder or after end of stream"
        );
        let time_us = u64::try_from(time_us).context("encoder input timestamp is negative")?;
        let pcm_frame_bytes = self.pcm_sample_rate.map(|_| self.width as usize * 2);
        if let Some(frame_bytes) = pcm_frame_bytes {
            anyhow::ensure!(
                data.len() % frame_bytes == 0,
                "AAC input is not aligned to a PCM frame"
            );
        } else {
            let bytes_per_pair = if self.hdr.is_some() { 6 } else { 3 };
            let expected = (self.width as usize)
                .checked_mul(self.height as usize)
                .and_then(|pixels| (pixels / 2).checked_mul(bytes_per_pair))
                .context("video frame size overflows")?;
            anyhow::ensure!(
                data.len() == expected,
                "frame payload is {} bytes, expected {expected} for {}x{}",
                data.len(),
                self.width,
                self.height
            );
        }

        let mut written = 0;
        while written < data.len() {
            let idx = self.wait_for_input("accepting input")?;
            let mut capacity = 0;
            let buffer = unsafe { AMediaCodec_getInputBuffer(self.codec, idx, &mut capacity) };
            anyhow::ensure!(
                !buffer.is_null(),
                "encoder returned a null input buffer (index {idx})"
            );
            if self.first_buffer_size.is_none() {
                self.first_buffer_size = Some(capacity);
                crate::android_uri::debug_log(&format!(
                    "encoder: input buffer size {capacity}, frame size {}",
                    data.len()
                ));
            }
            let count = input_chunk_len(data.len() - written, capacity, pcm_frame_bytes)
                .with_context(|| match pcm_frame_bytes {
                    Some(frame_bytes) => format!(
                        "AAC encoder returned a {capacity}-byte input buffer for {frame_bytes}-byte PCM frames"
                    ),
                    None => format!(
                        "Android {} encoder returned a {capacity}-byte input buffer for a {}-byte frame. Try a different resolution or codec.",
                        if self.hdr.is_some() { "P010" } else { "NV12" }, data.len()
                    ),
                })?;
            let (stamp, end_stamp) = match (self.pcm_sample_rate, pcm_frame_bytes) {
                (Some(rate), Some(frame_bytes)) => (
                    pcm_time_us(time_us, written, frame_bytes, rate)
                        .context("AAC timestamp overflows")?,
                    pcm_time_us(time_us, written + count, frame_bytes, rate)
                        .context("AAC timestamp overflows")?,
                ),
                _ => (time_us, time_us),
            };
            let status = unsafe {
                ptr::copy_nonoverlapping(data.as_ptr().add(written), buffer, count);
                // The codec controls keyframes through its configured I-frame interval.
                AMediaCodec_queueInputBuffer(self.codec, idx, 0, count, stamp, 0)
            };
            anyhow::ensure!(
                status == 0,
                "failed to queue an encoder input buffer (status {status})"
            );
            written += count;
            self.last_input_end_us = end_stamp;
        }
        Ok(())
    }

    fn wait_for_input(&mut self, stage: &str) -> Result<usize> {
        let deadline = Instant::now() + CODEC_TIMEOUT;
        while Instant::now() < deadline {
            let result = unsafe { AMediaCodec_dequeueInputBuffer(self.codec, 0) };
            match decode_dequeue(result, false) {
                Ok(Dequeue::Buffer(idx)) => return Ok(idx),
                Ok(Dequeue::TryAgain) => {
                    // The codec can hold back input slots until it gets output buffers back.
                    self.poll_output(CODEC_POLL_US)?;
                    anyhow::ensure!(!self.eos_seen, "encoder produced EOS while {stage}");
                }
                _ => bail!(
                    "failed to dequeue an encoder input buffer while {stage} (status {result})"
                ),
            }
        }
        bail!("encoder stalled while {stage}")
    }

    fn update_output_format(&mut self) -> Result<()> {
        let format = TrackFormat::from_codec(self.codec)?;
        if let Some(transfer) = self.hdr {
            let mut config = ptr::null_mut();
            let mut size = 0;
            let has_config = unsafe {
                AMediaFormat_getBuffer(format.format, cstr("csd-0").as_ptr(), &mut config, &mut size)
            };
            let main10 = if has_config && !config.is_null() {
                let data = unsafe { std::slice::from_raw_parts(config.cast::<u8>(), size) };
                if data.len() >= 23 && data[0] == 1 {
                    // HEVCDecoderConfigurationRecord stores both bit depths.
                    data[16] & 3 == 1 && data[17] & 7 == 2 && data[18] & 7 == 2
                } else {
                    let mut units = data;
                    let mut main10 = false;
                    while let Some(start) = units.windows(3).position(|bytes| bytes == [0, 0, 1]) {
                        units = &units[start + 3..];
                        let end = units.windows(3).position(|bytes| bytes == [0, 0, 1]).unwrap_or(units.len());
                        if let Some(valid) = is_10_bit_420_sps(&units[..end]) {
                            main10 = valid;
                            break;
                        }
                    }
                    main10
                }
            } else {
                false
            };
            if !main10 {
                bail!("Android HEVC encoder did not produce a valid 10-bit 4:2:0 stream. Try a different device or choose SDR.");
            }
            for (key, expected) in [
                ("color-standard", 6),
                ("color-range", 2),
                ("color-transfer", hdr_color_transfer(transfer)),
            ] {
                let mut actual = 0;
                let found = unsafe {
                    AMediaFormat_getInt32(format.format, cstr(key).as_ptr(), &mut actual)
                };
                if !found || actual != expected {
                    bail!("Android HEVC encoder did not preserve HDR metadata ({key}={actual}, expected {expected}). Try a different device or choose SDR.");
                }
            }
        }
        self.format = Some(format);
        Ok(())
    }

    // Returns false when the codec currently has no more output or has reached EOS.
    fn poll_output(&mut self, timeout_us: i64) -> Result<bool> {
        if self.eos_seen {
            return Ok(false);
        }
        let mut info = BufferInfo::default();
        let result = unsafe { AMediaCodec_dequeueOutputBuffer(self.codec, &mut info, timeout_us) };
        match decode_dequeue(result, true) {
            Ok(Dequeue::TryAgain) => return Ok(false),
            Ok(Dequeue::BuffersChanged) => return Ok(true),
            Ok(Dequeue::FormatChanged) => {
                self.update_output_format()?;
                return Ok(true);
            }
            Err(status) => bail!("failed to dequeue an encoder output buffer (status {status})"),
            Ok(Dequeue::Buffer(idx)) => {
                let copied = self.copy_output(idx, &info);
                let release_status =
                    unsafe { AMediaCodec_releaseOutputBuffer(self.codec, idx, false) };
                let data = copied?;
                anyhow::ensure!(
                    release_status == 0,
                    "failed to release an encoder output buffer (status {release_status})"
                );
                if let Some(data) = data {
                    if info.flags & BUFFER_FLAG_CODEC_CONFIG != 0 {
                        if self.first_config.is_none() {
                            self.first_config = Some(data);
                        }
                    } else {
                        self.ready.push(EncodedPacket {
                            data,
                            time_us: info.presentation_time_us,
                            keyframe: info.flags & BUFFER_FLAG_KEY_FRAME != 0,
                            config: false,
                        });
                    }
                }
            }
        }
        self.eos_seen = info.flags & BUFFER_FLAG_END_OF_STREAM != 0;
        Ok(!self.eos_seen)
    }

    fn copy_output(&self, idx: usize, info: &BufferInfo) -> Result<Option<Vec<u8>>> {
        let len = usize::try_from(info.size).context("encoder output size is negative")?;
        if len == 0 {
            return Ok(None);
        }
        // The NDK pointer already addresses the payload. BufferInfo.offset and the
        // out_size of getOutputBuffer are invalid through API 35. Use BufferInfo.size.
        let buffer = unsafe { AMediaCodec_getOutputBuffer(self.codec, idx, ptr::null_mut()) };
        anyhow::ensure!(
            !buffer.is_null(),
            "encoder returned a null pointer for {len} output bytes"
        );
        let mut data = Vec::new();
        data.try_reserve_exact(len)
            .context("failed to allocate encoder output buffer")?;
        data.extend_from_slice(unsafe { std::slice::from_raw_parts(buffer, len) });
        Ok(Some(data))
    }

    pub fn drain(&mut self) -> Result<Vec<EncodedPacket>> {
        anyhow::ensure!(!self.codec.is_null(), "cannot drain a stopped encoder");
        let deadline = Instant::now() + CODEC_TIMEOUT;
        while self.poll_output(0)? {
            anyhow::ensure!(
                Instant::now() < deadline,
                "encoder did not finish draining available output"
            );
        }
        Ok(std::mem::take(&mut self.ready))
    }

    pub fn flush(&mut self) -> Result<Vec<EncodedPacket>> {
        anyhow::ensure!(!self.codec.is_null(), "cannot flush a stopped encoder");
        if !self.eos_sent {
            anyhow::ensure!(
                !self.eos_seen,
                "encoder produced EOS before it was signaled"
            );
            let idx = self.wait_for_input("waiting to signal end of stream")?;
            let status = unsafe {
                AMediaCodec_queueInputBuffer(
                    self.codec,
                    idx,
                    0,
                    0,
                    self.last_input_end_us,
                    BUFFER_FLAG_END_OF_STREAM,
                )
            };
            anyhow::ensure!(
                status == 0,
                "failed to signal end of stream to the encoder (status {status})"
            );
            self.eos_sent = true;
        }
        let deadline = Instant::now() + CODEC_TIMEOUT;
        while !self.eos_seen && Instant::now() < deadline {
            self.poll_output(CODEC_POLL_US)?;
        }
        anyhow::ensure!(
            self.eos_seen,
            "encoder stalled waiting for end of output stream"
        );
        Ok(std::mem::take(&mut self.ready))
    }

    pub fn release(&mut self) {
        if self.codec.is_null() {
            return;
        }
        unsafe {
            AMediaCodec_stop(self.codec);
            AMediaCodec_delete(self.codec);
        }
        self.codec = ptr::null_mut();
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        self.release();
    }
}

pub struct Muxer {
    file: File,
    muxer: *mut AMediaMuxer,
    video_track: Option<usize>,
    audio_track: Option<usize>,
    video_format: Option<TrackFormat>,
    audio_format: Option<TrackFormat>,
    started: bool,
    stopped: bool,
    video_samples: u64,
    audio_samples: u64,
}

impl Muxer {
    pub fn new(path: &std::path::Path) -> Result<Self> {
        let file = File::create(path)
            .with_context(|| format!("failed to create {}", path.display()))?;
        let muxer = unsafe { AMediaMuxer_new(file.as_raw_fd(), MUXER_OUTPUT_MPEG_4) };
        if muxer.is_null() {
            bail!("failed to create the MP4 muxer for {}", path.display())
        }
        Ok(Self {
            file,
            muxer,
            video_track: None,
            audio_track: None,
            video_format: None,
            audio_format: None,
            started: false,
            stopped: false,
            video_samples: 0,
            audio_samples: 0,
        })
    }

    pub fn set_video_track(&mut self, format: TrackFormat) -> Result<usize> {
        let index = unsafe { AMediaMuxer_addTrack(self.muxer, format.format) };
        if index < 0 {
            bail!("failed to add the video track to the muxer (status {index})")
        }
        let index = index as usize;
        self.video_track = Some(index);
        self.video_format = Some(format);
        Ok(index)
    }

    pub fn set_audio_track(&mut self, format: TrackFormat) -> Result<usize> {
        let index = unsafe { AMediaMuxer_addTrack(self.muxer, format.format) };
        if index < 0 {
            bail!("failed to add the audio track to the muxer (status {index})")
        }
        let index = index as usize;
        self.audio_track = Some(index);
        self.audio_format = Some(format);
        Ok(index)
    }

    pub fn start(&mut self) -> Result<()> {
        if self.started {
            return Ok(());
        }
        if self.video_track.is_none() && self.audio_track.is_none() {
            bail!("cannot start the muxer without any track")
        }
        let status = unsafe { AMediaMuxer_start(self.muxer) };
        if status != 0 {
            bail!("failed to start the MP4 muxer (status {status})")
        }
        self.started = true;
        Ok(())
    }

    pub fn video_track(&self) -> Option<usize> {
        self.video_track
    }

    pub fn audio_track(&self) -> Option<usize> {
        self.audio_track
    }

    pub fn write(&mut self, track: usize, data: &[u8], time_us: i64) -> Result<()> {
        self.write_with_flags(track, data, time_us, false)
    }

    pub fn write_with_flags(
        &mut self,
        track: usize,
        data: &[u8],
        time_us: i64,
        keyframe: bool,
    ) -> Result<()> {
        anyhow::ensure!(
            self.started && !self.stopped,
            "cannot write to an inactive MP4 muxer"
        );
        anyhow::ensure!(
            Some(track) == self.video_track || Some(track) == self.audio_track,
            "cannot write to unknown MP4 track {track}"
        );
        let info = BufferInfo {
            offset: 0,
            size: i32::try_from(data.len()).context("MP4 sample is too large")?,
            presentation_time_us: time_us,
            flags: if keyframe { BUFFER_FLAG_KEY_FRAME } else { 0 },
        };
        let status =
            unsafe { AMediaMuxer_writeSampleData(self.muxer, track, data.as_ptr(), &info) };
        anyhow::ensure!(
            status == 0,
            "failed to write a sample into the MP4 muxer (status {status})"
        );
        if Some(track) == self.video_track {
            self.video_samples += 1;
        } else {
            self.audio_samples += 1;
        }
        Ok(())
    }

    pub fn finish(&mut self) -> Result<()> {
        if self.stopped {
            return Ok(());
        }
        crate::android_uri::debug_log(&format!(
            "muxer: finish video={} audio={} tracks video={:?} audio={:?} started={}",
            self.video_samples,
            self.audio_samples,
            self.video_track,
            self.audio_track,
            self.started
        ));
        self.stopped = true;
        let (mut stop_status, mut delete_status) = (0, 0);
        if !self.muxer.is_null() {
            if self.started {
                stop_status = unsafe { AMediaMuxer_stop(self.muxer) };
            }
            delete_status = unsafe { AMediaMuxer_delete(self.muxer) };
            self.muxer = ptr::null_mut();
        }
        anyhow::ensure!(
            stop_status == 0,
            "failed to stop the MP4 muxer (status {stop_status})"
        );
        anyhow::ensure!(
            delete_status == 0,
            "failed to delete the MP4 muxer (status {delete_status})"
        );
        if self.started {
            self.file
                .sync_all()
                .context("failed to sync the MP4 file")?;
        }
        Ok(())
    }
}

impl Drop for Muxer {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}
