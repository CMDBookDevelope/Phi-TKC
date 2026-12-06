//! Desktop-only logging and out-of-process reporting of fatal GUI exits.
#![cfg_attr(target_os = "macos", allow(unexpected_cfgs))] // objc 0.2 cargo-clippy macro cfg

use crate::log_limit;
use std::{
    collections::VecDeque,
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc, Arc, Mutex, OnceLock,
    },
    time::{Duration, Instant},
};

const LOG_NAME: &str = "Phi-TKC.log";
const TITLE: &str = "Phi-TKC — Desktop Error";
const DETAIL_LIMIT: usize = 1500;
const DIAGNOSTIC_MARKER: &str = "Phi-TKC recent diagnostic: ";
static GUI: AtomicBool = AtomicBool::new(false);
static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static FILE_LOG: Mutex<Option<File>> = Mutex::new(None);
static LIMIT_KB: AtomicU32 = AtomicU32::new(log_limit::DEFAULT_KB);
static FILE_LOG_ERROR: Mutex<Option<String>> = Mutex::new(None);

fn remember_logging_error(error: Option<String>) {
    *FILE_LOG_ERROR.lock().unwrap_or_else(|err| err.into_inner()) = error;
}

/// Why persisted logging could not start (or later stopped after a write error).
/// A successful runtime toggle clears the previous error.
pub fn startup_logging_error() -> Option<String> {
    FILE_LOG_ERROR
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .clone()
}

/// Select GUI logging before initializing the graphics or webview stack. CLI,
/// server, render and preview processes keep the existing terminal-only logger.
pub fn init_gui() {
    GUI.store(true, Ordering::Release);
    crate::logger::init();
    let limit_error = match crate::desktop_storage::log_limit_kb() {
        Ok(kb) => {
            LIMIT_KB.store(kb, Ordering::Relaxed);
            None
        }
        Err(error) => Some(format!("Could not load the log size limit: {error:#}")),
    };
    let error = match crate::desktop_storage::file_logging_enabled() {
        Ok(true) => set_file_logging(true)
            .err()
            .map(|err| format!("Cannot enable desktop file logging: {err}")),
        Ok(false) => None,
        Err(err) => Some(format!("Cannot load desktop logging preference: {err:#}")),
    };
    if let Some(error) = error.or(limit_error) {
        log::warn!("{error}");
        remember_logging_error(Some(error));
    }
}

pub(crate) fn is_gui() -> bool {
    GUI.load(Ordering::Acquire)
}

/// The fixed log location, whether or not recording is currently enabled.
pub fn log_path() -> io::Result<PathBuf> {
    if let Some(path) = LOG_PATH.get() {
        return Ok(path.clone());
    }
    let path = crate::desktop_storage::log_dir()?.join(LOG_NAME);
    Ok(LOG_PATH.get_or_init(|| path).clone())
}

fn create_log_dir(directory: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        return std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(directory);
    }
    #[cfg(not(unix))]
    std::fs::create_dir_all(directory)
}

fn open_log(path: &Path) -> io::Result<File> {
    create_log_dir(path.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "No directory for the desktop log")
    })?)?;
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Reject symlinks and do not block opening a FIFO in a writable app directory.
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "log is not a regular file",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "log is hard-linked",
            ));
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "log is a reparse point",
            ));
        }
    }
    Ok(file)
}

fn file_log() -> std::sync::MutexGuard<'static, Option<File>> {
    FILE_LOG.lock().unwrap_or_else(|err| err.into_inner())
}

fn set_log_file(file: &mut Option<File>, path: &Path, enabled: bool) -> io::Result<()> {
    match (enabled, file.is_some()) {
        (true, false) => {
            let mut opened = open_log(path)?;
            log_limit::trim_tail(&mut opened, log_limit::bytes(max_kb()))?;
            *file = Some(opened);
        }
        (false, true) => *file = None,
        _ => {}
    }
    Ok(())
}

/// Change the current desktop session's file sink. Persistence is managed by
/// the settings backend. Turning it off closes the handle and retains the log.
pub fn set_file_logging(enabled: bool) -> io::Result<()> {
    if !is_gui() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "file logging requires the desktop GUI",
        ));
    }
    let mut file = file_log();
    if !enabled {
        *file = None;
    } else {
        let path = log_path()?;
        set_log_file(&mut file, &path, true)
            .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", path.display())))?;
    }
    remember_logging_error(None);
    Ok(())
}

pub(crate) fn max_kb() -> u32 {
    LIMIT_KB.load(Ordering::Relaxed)
}

pub(crate) fn set_max_kb(kb: u32) -> anyhow::Result<u32> {
    let kb = log_limit::validate_kb(kb)?;
    let mut sink = file_log();
    if let Some(file) = sink.as_mut() {
        log_limit::trim_tail(file, log_limit::bytes(kb))?;
    }
    crate::desktop_storage::set_log_limit_kb(kb)?;
    LIMIT_KB.store(kb, Ordering::Relaxed);
    Ok(kb)
}

pub fn file_logging_enabled() -> bool {
    file_log().is_some()
}

/// Frontend runtime failures can be recorded without showing a native popup for
/// every rejected promise. The frontend decides which failures actually need it.
pub fn report_frontend_error(message: &str) {
    if is_gui() {
        let message = plain_text(message, DETAIL_LIMIT);
        log::error!(target: "frontend", "{message}");
    }
}

fn plain_text(message: &str, max_chars: usize) -> String {
    let mut text = String::new();
    let mut chars = message.chars().peekable();
    let mut count = 0;
    while let Some(ch) = chars.next() {
        if count == max_chars {
            text.push('…');
            break;
        }
        if ch == '\x1b' && chars.peek() == Some(&'[') {
            // CSI sequences, including terminal SGR color/style codes.
            chars.next();
            while chars
                .next_if(|c| (0x20..=0x3f).contains(&(*c as u32)))
                .is_some()
            {}
            chars.next_if(|c| (0x40..=0x7e).contains(&(*c as u32)));
        } else if !ch.is_control() || matches!(ch, '\n' | '\t') {
            text.push(ch);
            count += 1;
        }
    }
    text
}

fn write_log_record(
    mut file: impl Write,
    level: log::Level,
    target: &str,
    message: &str,
) -> io::Result<()> {
    let timestamp = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let target = plain_text(target, 160).replace(['\n', '\t'], " ");
    let message = plain_text(message, 128 * 1024);
    let mut entry = String::new();
    use std::fmt::Write as _;
    for line in message.split('\n') {
        let _ = writeln!(entry, "{timestamp} {level:<5} {target}: {line}");
    }
    file.write_all(entry.as_bytes())
}

fn append_log_record(
    file: &mut File,
    level: log::Level,
    target: &str,
    message: &str,
) -> io::Result<()> {
    let mut entry = Vec::new();
    write_log_record(&mut entry, level, target, message)?;
    log_limit::append_tail(file, &entry, log_limit::bytes(max_kb()))
}

pub(crate) fn record(
    level: log::Level,
    target: &str,
    args: std::fmt::Arguments<'_>,
    missing_from_terminal: bool,
) {
    if !missing_from_terminal && !file_logging_enabled() {
        return;
    }
    // Format before taking the sink lock: user Display implementations may log.
    let message = args.to_string();
    if missing_from_terminal {
        // Keep the normal diagnostic levels in the launch capture even if an
        // explicit terminal filter hides them and the fixed file sink is off.
        let _ = write_log_record(io::stderr().lock(), level, target, &message);
    }
    let mut sink = file_log();
    if let Some(file) = sink.as_mut() {
        let written = append_log_record(file, level, target, &message);
        if let Err(err) = written {
            *sink = None;
            let error = format!("File logging stopped: {err}");
            let _ = writeln!(io::stderr(), "Phi-TKC: {error}");
            remember_logging_error(Some(error));
        }
    }
}

/// Send a diagnostic detail through the captured stderr. A recovered panic
/// alone is not fatal; only the supervisor decides whether to report a crash.
pub(crate) fn report_fatal(message: &str, reason: &str) {
    let message = plain_text(message, 128 * 1024);
    let reason = plain_text(reason.lines().next().unwrap_or_default(), 360);
    let mut stderr = io::stderr().lock();
    let _ = writeln!(stderr, "Phi-TKC: {message}\n{DIAGNOSTIC_MARKER}{reason}");
}

pub(crate) fn frontend_fatal(detail: &str) -> ! {
    exit_fatal(&format!("Fatal frontend error: {detail}"));
}

pub fn exit_fatal(detail: &str) -> ! {
    report_fatal(detail, detail);
    let _ = io::stdout().flush();
    #[cfg(target_os = "macos")]
    if !mac_watch::is_monitoring() {
        show_fatal(
            detail,
            &mut LaunchOutput {
                incomplete: true,
                ..LaunchOutput::default()
            },
        );
    }
    std::process::exit(1);
}

fn show_fatal(detail: &str, output: &mut LaunchOutput) {
    let max =
        log_limit::bytes(crate::desktop_storage::log_limit_kb().unwrap_or(log_limit::DEFAULT_KB));
    let saved = save_crash(
        detail,
        output,
        crate::desktop_storage::log_dir(),
        &std::env::temp_dir(),
        max,
    );
    let mut log_status = match saved {
        Ok(path) => format!("Crash log saved to:\n{}", path.display()),
        Err(error) => format!("Could not save the crash log:\n{error}"),
    };
    if output.incomplete {
        log_status.push_str("\nSome desktop output could not be captured.");
    }
    let detail = plain_text(detail.trim(), DETAIL_LIMIT);
    let message = format!(
        "The Phi-TKC desktop interface closed unexpectedly.\n\n{log_status}\n\n{detail}\n\nYou can try restarting Phi-TKC.",
    );
    if !native_dialog(&message) {
        let _ = writeln!(io::stderr(), "{TITLE}\n{message}");
    }
}

const STDERR_TAIL: usize = 4096;
const MEMORY_LIMIT: usize = 256 * 1024;

/// Spool raw output to a private anonymous file. Use bounded memory if the
/// temporary filesystem is unavailable or fills up during this launch.
#[derive(Default)]
struct LaunchOutput {
    spool: Option<File>,
    tail: VecDeque<u8>,
    stderr: VecDeque<u8>,
    spool_error: Option<String>,
    incomplete: bool,
}

fn append_tail(tail: &mut VecDeque<u8>, bytes: &[u8], limit: usize) -> bool {
    let excess = (tail.len() + bytes.len()).saturating_sub(limit);
    tail.drain(..excess.min(tail.len()));
    tail.extend(&bytes[bytes.len().saturating_sub(limit)..]);
    excess != 0
}

impl LaunchOutput {
    fn new() -> Self {
        match tempfile::tempfile() {
            Ok(spool) => Self {
                spool: Some(spool),
                ..Self::default()
            },
            Err(error) => Self {
                spool_error: Some(error.to_string()),
                ..Self::default()
            },
        }
    }

    fn capture(&mut self, bytes: &[u8], stderr: bool) {
        if stderr {
            append_tail(&mut self.stderr, bytes, STDERR_TAIL);
        }
        if self.spool_error.is_none() {
            if let Some(spool) = self.spool.as_mut() {
                match log_limit::append_tail(spool, bytes, log_limit::MAX_BYTES) {
                    Ok(()) => return,
                    Err(error) => self.spool_error = Some(error.to_string()),
                }
            }
        }
        self.incomplete |= append_tail(&mut self.tail, bytes, MEMORY_LIMIT);
    }

    fn detail(&mut self, summary: &str) -> String {
        let excerpt = String::from_utf8_lossy(self.stderr.make_contiguous());
        let excerpt = excerpt.trim();
        if let Some(reason) = excerpt
            .lines()
            .rev()
            .find_map(|line| line.strip_prefix(DIAGNOSTIC_MARKER))
        {
            return format!("{summary}\n\nRecent diagnostic: {reason}");
        }
        if excerpt.is_empty() {
            summary.to_owned()
        } else {
            format!("{summary}\n\n{excerpt}")
        }
    }

    fn write_crash(&mut self, mut file: impl Write, detail: &str, max: u64) -> io::Result<()> {
        let tail = self.tail.make_contiguous();
        let mut header = Vec::new();
        writeln!(
            header,
            "Phi-TKC {} desktop crash log",
            env!("CARGO_PKG_VERSION")
        )?;
        let summary = plain_text(detail, DETAIL_LIMIT);
        write_log_record(
            &mut header,
            log::Level::Error,
            "desktop::supervisor",
            &summary,
        )?;
        if let Some(error) = &self.spool_error {
            writeln!(header, "Temporary log spool unavailable: {error}")?;
        }
        if self.incomplete {
            writeln!(header, "Some desktop output could not be captured.")?;
        }
        let spool_len = self
            .spool
            .as_ref()
            .map(File::metadata)
            .transpose()?
            .map(|meta| meta.len())
            .unwrap_or(0);
        if spool_len + tail.len() as u64 > max.saturating_sub(header.len() as u64)
            || spool_len >= log_limit::MAX_BYTES * 3 / 4
        {
            writeln!(
                header,
                "Older output may have been omitted to stay within the log size limit."
            )?;
        }
        writeln!(
            header,
            "\n--- Desktop output from this launch (stdout + stderr) ---"
        )?;
        header.truncate((max / 2) as usize);
        file.write_all(&header)?;
        let available = max - header.len() as u64;
        let tail_slice = &tail[tail.len() - (available.min(tail.len() as u64) as usize)..];
        if let Some(spool) = self.spool.as_mut() {
            log_limit::copy_tail(spool, &mut file, available - tail_slice.len() as u64)?;
        }
        file.write_all(tail_slice)
    }
}

fn save_crash(
    detail: &str,
    output: &mut LaunchOutput,
    primary: io::Result<PathBuf>,
    temporary: &Path,
    max: u64,
) -> Result<PathBuf, String> {
    let mut save_to = |directory: &Path| -> io::Result<PathBuf> {
        let directory = if directory.is_absolute() {
            directory.to_owned()
        } else {
            std::env::current_dir()?.join(directory)
        };
        if !directory.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not an absolute directory",
            ));
        }
        let mut save = || -> io::Result<PathBuf> {
            create_log_dir(&directory)?;
            let mut file = tempfile::Builder::new()
                .prefix(&format!(
                    "Phi-TKC-crash-{}-",
                    chrono::Utc::now().format("%Y%m%dT%H%M%SZ")
                ))
                .suffix(".log")
                .tempfile_in(&directory)?;
            output.write_crash(file.as_file_mut(), detail, max)?;
            file.as_file().sync_all()?;
            let (_, path) = file.keep().map_err(|error| error.error)?;
            Ok(path)
        };
        save().map_err(|error| {
            io::Error::new(error.kind(), format!("{}: {error}", directory.display()))
        })
    };
    let primary_error = match primary.and_then(|path| save_to(&path)) {
        Ok(path) => return Ok(path),
        Err(error) => error,
    };
    save_to(temporary).map_err(|error| format!("{primary_error}\nTemporary fallback: {error}"))
}

type SharedOutput = Arc<Mutex<Option<LaunchOutput>>>;

fn start_capture<R: Read + Send + 'static>(
    mut pipe: R,
    stderr: bool,
    output: SharedOutput,
) -> mpsc::Receiver<()> {
    // If a terminal or outer process stops reading, only the live mirror can
    // lag behind or drop output. It must not impede the crash log capture.
    let (mirror, live) = mpsc::sync_channel::<Vec<u8>>(32);
    std::thread::spawn(move || {
        for chunk in live {
            let result = if stderr {
                io::stderr().write_all(&chunk)
            } else {
                io::stdout()
                    .write_all(&chunk)
                    .and_then(|()| io::stdout().flush())
            };
            if result.is_err() {
                break;
            }
        }
    });
    let (done, finished) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = [0; 8192];
        loop {
            let read = pipe.read(&mut buf);
            let mut guard = output.lock().unwrap_or_else(|err| err.into_inner());
            let Some(output) = guard.as_mut() else { break };
            match read {
                Ok(0) => break,
                Ok(n) => {
                    output.capture(&buf[..n], stderr);
                    drop(guard);
                    let _ = mirror.try_send(buf[..n].to_vec());
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    output.incomplete = true;
                    break;
                }
            }
        }
        let _ = done.send(());
    });
    finished
}

fn finish_capture(output: SharedOutput, captures: &[mpsc::Receiver<()>]) -> LaunchOutput {
    // Descendants such as preview or webview processes may still hold their
    // inherited writers. Give readers time to drain, not to wait for EOF.
    let deadline = Instant::now() + Duration::from_millis(150);
    for capture in captures {
        let _ = capture.recv_timeout(deadline.saturating_duration_since(Instant::now()));
    }
    output
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .take()
        .unwrap_or_default()
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub const GUI_WORKER_ARG: &str = "--phi-tkc-internal-desktop-worker";

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub fn supervise_gui(args: &[String]) -> ! {
    let output = Arc::new(Mutex::new(Some(LaunchOutput::new())));
    match run_gui_child(args, &output) {
        Ok(code) => std::process::exit(code),
        Err(err) => {
            let mut output = finish_capture(output, &[]);
            show_fatal(
                &format!("Could not start or monitor the desktop process: {err}"),
                &mut output,
            );
            std::process::exit(1);
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn run_gui_child(args: &[String], output: &SharedOutput) -> io::Result<i32> {
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg(GUI_WORKER_ARG)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        let supervisor = std::process::id() as libc::pid_t;
        // Prevent an orphaned GUI when a launcher/tauri dev terminates only the
        // supervisor process. These calls are safe in the post-fork child.
        unsafe {
            cmd.pre_exec(move || {
                let _ = libc::prctl(
                    libc::PR_SET_PDEATHSIG,
                    libc::SIGTERM as libc::c_ulong,
                    0 as libc::c_ulong,
                    0 as libc::c_ulong,
                    0 as libc::c_ulong,
                );
                if libc::getppid() != supervisor {
                    libc::_exit(1);
                }
                Ok(())
            });
        }
    }
    let mut child = cmd.spawn()?;
    let captures = [
        start_capture(
            child.stdout.take().expect("piped stdout"),
            false,
            output.clone(),
        ),
        start_capture(
            child.stderr.take().expect("piped stderr"),
            true,
            output.clone(),
        ),
    ];
    let status = child.wait()?;
    let (code, fatal) = classify_exit(status);
    let mut output = finish_capture(output.clone(), &captures);
    if fatal {
        let detail = output.detail(&status.to_string());
        show_fatal(&detail, &mut output);
    }
    Ok(code)
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn classify_exit(status: std::process::ExitStatus) -> (i32, bool) {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            // Ctrl+C, terminal hangup and requested service termination are not crashes.
            return (
                128 + signal,
                !matches!(signal, libc::SIGINT | libc::SIGHUP | libc::SIGTERM),
            );
        }
    }
    let code = status.code().unwrap_or(1);
    // Windows terminates console-attached processes with STATUS_CONTROL_C_EXIT.
    (
        code,
        code != 0 && !(cfg!(windows) && code as u32 == 0xc000_013a),
    )
}

#[cfg(target_os = "windows")]
pub fn suppress_system_crash_box() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetErrorMode() -> u32;
        fn SetErrorMode(mode: u32) -> u32;
    }
    const SEM_NOGPFAULTERRORBOX: u32 = 2;
    unsafe { SetErrorMode(GetErrorMode() | SEM_NOGPFAULTERRORBOX) };
}

#[cfg(target_os = "macos")]
pub use mac_watch::{
    mark_expected_exit, run as run_watchdog, start as start_watchdog, WATCHDOG_ARG,
};

#[cfg(target_os = "macos")]
mod mac_watch {
    use super::*;
    use std::{
        os::{
            fd::{AsRawFd, FromRawFd, OwnedFd, RawFd},
            unix::{net::UnixStream, process::CommandExt},
        },
        process::ChildStdin,
    };

    // Keep the Finder/LaunchServices process as the actual GUI. The helper's
    // control pipe has a private writer that is not inherited by GUI descendants.
    pub const WATCHDOG_ARG: &str = "--phi-tkc-internal-desktop-watchdog";
    const HELLO: &[u8] = b"phi-tkc-desktop-watch-v2\n";
    const CLEAN: &[u8] = b"C\n";
    static CHILD_STDIN: Mutex<Option<ChildStdin>> = Mutex::new(None);

    pub fn start() -> io::Result<()> {
        let (stdout, gui_stdout) = UnixStream::pair()?;
        let (stderr, gui_stderr) = UnixStream::pair()?;
        let readers = [stdout.as_raw_fd(), stderr.as_raw_fd()];
        // Keep the original stdout open until stderr is successfully redirected.
        let original = unsafe { libc::fcntl(libc::STDOUT_FILENO, libc::F_DUPFD_CLOEXEC, 3) };
        if original < 0 {
            return Err(io::Error::last_os_error());
        }
        let original = unsafe { OwnedFd::from_raw_fd(original) };
        let mut cmd = Command::new(std::env::current_exe()?);
        cmd.arg(WATCHDOG_ARG)
            .args(readers.map(|fd| fd.to_string()))
            .stdin(Stdio::piped());
        unsafe {
            cmd.pre_exec(move || {
                // Expose just the reader sockets to the helper. Its stdout and
                // stderr still point at the original output streams for mirroring.
                for fd in readers {
                    if libc::fcntl(fd, libc::F_SETFD, 0) < 0 {
                        return Err(io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
        let mut child = cmd.spawn()?;
        let mut stdin = child.stdin.take().expect("piped stdin");
        std::thread::spawn(move || {
            let _ = child.wait();
            CHILD_STDIN
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .take();
        });
        let mut monitor = CHILD_STDIN.lock().unwrap_or_else(|err| err.into_inner());
        stdin.write_all(HELLO)?;
        if unsafe { libc::dup2(gui_stdout.as_raw_fd(), libc::STDOUT_FILENO) } < 0 {
            let error = io::Error::last_os_error();
            let _ = stdin.write_all(CLEAN);
            return Err(error);
        }
        if unsafe { libc::dup2(gui_stderr.as_raw_fd(), libc::STDERR_FILENO) } < 0 {
            let error = io::Error::last_os_error();
            unsafe { libc::dup2(original.as_raw_fd(), libc::STDOUT_FILENO) };
            let _ = stdin.write_all(CLEAN);
            return Err(error);
        }
        *monitor = Some(stdin);
        Ok(())
    }

    pub(super) fn is_monitoring() -> bool {
        CHILD_STDIN
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .is_some()
    }

    pub fn mark_expected_exit() {
        if let Some(stdin) = CHILD_STDIN
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .as_mut()
        {
            let _ = stdin.write_all(CLEAN);
        }
    }

    pub fn run(args: &[String]) {
        let [stdout, stderr] = args else { return };
        let (Ok(stdout), Ok(stderr)) = (stdout.parse::<RawFd>(), stderr.parse::<RawFd>()) else {
            return;
        };
        if stdout == stderr
            || [stdout, stderr].iter().any(|&fd| {
                fd < 3 || unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) } < 0
            })
        {
            return;
        }
        // Both descriptors were checked to be open above, and neither is stdio.
        let stdout = unsafe { File::from_raw_fd(stdout) };
        let stderr = unsafe { File::from_raw_fd(stderr) };
        let mut stdin = io::stdin().lock();
        let mut hello = [0_u8; HELLO.len()];
        if stdin.read_exact(&mut hello).is_err() || hello != HELLO {
            return;
        }
        let output = Arc::new(Mutex::new(Some(LaunchOutput::new())));
        let captures = [
            start_capture(stdout, false, output.clone()),
            start_capture(stderr, true, output.clone()),
        ];
        // EOF on this private control pipe detects native crashes without waiting
        // for any inherited stdout/stderr handles to close.
        let mut command = [0; CLEAN.len()];
        let mut expected = false;
        while stdin.read_exact(&mut command).is_ok() {
            expected |= command == CLEAN;
        }
        let mut output = finish_capture(output, &captures);
        if !expected {
            let detail =
                output.detail("The desktop process stopped without completing a normal shutdown.");
            show_fatal(&detail, &mut output);
        }
    }
}

#[cfg(target_os = "windows")]
fn native_dialog(message: &str) -> bool {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(owner: *mut c_void, text: *const u16, caption: *const u16, ty: u32) -> i32;
    }
    let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = TITLE.encode_utf16().chain(Some(0)).collect();
    const FLAGS: u32 = 0x10 | 0x2000 | 0x10000 | 0x40000; // icon error, task modal, foreground, topmost
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), FLAGS) != 0 }
}

#[cfg(target_os = "linux")]
fn native_dialog(message: &str) -> bool {
    use std::ffi::{c_char, c_int, c_void, CString};
    // GTK 3 is already required by the Linux desktop application. An independent
    // process can bring up this native dialog without initializing Tauri/WebKit.
    #[link(name = "gtk-3")]
    extern "C" {
        fn gtk_init_check(argc: *mut c_int, argv: *mut *mut *mut c_char) -> c_int;
        fn gtk_message_dialog_new(
            parent: *mut c_void,
            flags: c_int,
            ty: c_int,
            buttons: c_int,
            format: *const c_char,
            ...
        ) -> *mut c_void;
        fn gtk_window_set_title(window: *mut c_void, title: *const c_char);
        fn gtk_window_present(window: *mut c_void);
        fn gtk_dialog_run(dialog: *mut c_void) -> c_int;
        fn gtk_widget_destroy(widget: *mut c_void);
    }
    let title = CString::new(TITLE).expect("static title");
    let Ok(message) = CString::new(message) else {
        return false;
    };
    unsafe {
        if gtk_init_check(std::ptr::null_mut(), std::ptr::null_mut()) == 0 {
            return false;
        }
        // GTK_DIALOG_MODAL, GTK_MESSAGE_ERROR, GTK_BUTTONS_CLOSE. Pass the error
        // as a %s argument instead of treating external text as a format string.
        let dialog = gtk_message_dialog_new(
            std::ptr::null_mut(),
            1,
            3,
            2,
            b"%s\0".as_ptr().cast(),
            message.as_ptr(),
        );
        if dialog.is_null() {
            return false;
        }
        gtk_window_set_title(dialog, title.as_ptr());
        gtk_window_present(dialog);
        gtk_dialog_run(dialog);
        gtk_widget_destroy(dialog);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn file_logging_is_opt_in_and_appends_across_toggles() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(LOG_NAME);
        let mut sink = None;
        set_log_file(&mut sink, &path, false).unwrap();
        assert!(!path.exists());
        set_log_file(&mut sink, &path, true).unwrap();
        append_log_record(sink.as_mut().unwrap(), log::Level::Info, "test", "first").unwrap();
        set_log_file(&mut sink, &path, false).unwrap();
        assert!(sink.is_none());
        assert!(fs::read_to_string(&path)
            .unwrap()
            .contains("INFO  test: first"));
        set_log_file(&mut sink, &path, true).unwrap();
        append_log_record(sink.as_mut().unwrap(), log::Level::Warn, "test", "second").unwrap();
        set_log_file(&mut sink, &path, false).unwrap();
        let contents = fs::read_to_string(&path).unwrap();
        assert!(contents.contains("INFO  test: first"));
        assert!(contents.contains("WARN  test: second"));
        assert_eq!(contents.lines().count(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn creates_the_private_log_directory_only_on_enable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("state/com.cnmdbook.phi.tkc");
        let path = folder.join(LOG_NAME);
        let mut sink = None;
        set_log_file(&mut sink, &path, false).unwrap();
        assert!(!folder.exists());
        set_log_file(&mut sink, &path, true).unwrap();
        assert!(path.is_file());
        assert_eq!(
            fs::metadata(&folder).unwrap().permissions().mode() & 0o077,
            0
        );
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
    }

    #[test]
    fn failed_enable_does_not_open_or_redirect_the_sink() {
        let dir = tempfile::tempdir().unwrap();
        let not_dir = dir.path().join("not-a-directory");
        fs::write(&not_dir, "untouched").unwrap();
        let path = not_dir.join(LOG_NAME);
        let mut sink = None;
        assert!(set_log_file(&mut sink, &path, true).is_err());
        assert!(sink.is_none());
        assert!(!path.exists());
    }

    #[test]
    fn log_lines_are_plain_and_timestamped() {
        let mut output = Vec::new();
        write_log_record(
            &mut output,
            log::Level::Error,
            "frontend\nexample",
            "\x1b[31m故障\x1b[0m\npath: 100%\r\0",
        )
        .unwrap();
        let file = String::from_utf8(output).unwrap();
        let lines: Vec<_> = file.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].ends_with(" ERROR frontend example: 故障"));
        assert!(lines[1].ends_with(" ERROR frontend example: path: 100%"));
        assert!(!file.contains(['\x1b', '\r', '\0']));
        chrono::DateTime::parse_from_rfc3339(lines[0].split_once(' ').unwrap().0).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn fixed_log_does_not_follow_symbolic_or_hard_links() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let existing = dir.path().join("existing");
        let log = dir.path().join(LOG_NAME);
        fs::write(&existing, "keep me").unwrap();
        symlink(&existing, &log).unwrap();
        assert!(open_log(&log).is_err());
        fs::remove_file(&log).unwrap();
        fs::hard_link(&existing, &log).unwrap();
        assert!(open_log(&log).is_err());
        assert_eq!(fs::read_to_string(existing).unwrap(), "keep me");
    }

    #[test]
    fn crash_logs_keep_full_output_and_never_overwrite_another_launch() {
        let dir = tempfile::tempdir().unwrap();
        let log_dir = dir.path().join("app-logs");
        let mut output = LaunchOutput::new();
        assert!(output.spool.is_some());
        output.capture(b"launch-start\n", false);
        output.capture(&vec![b'x'; MEMORY_LIMIT * 2], false);
        output.capture(b"\nraw-native-stderr\n", true);
        let first = save_crash(
            "first crash",
            &mut output,
            Ok(log_dir.clone()),
            dir.path(),
            log_limit::bytes(log_limit::DEFAULT_KB),
        )
        .unwrap();
        let second = save_crash(
            "second crash",
            &mut output,
            Ok(log_dir.clone()),
            dir.path(),
            log_limit::bytes(log_limit::DEFAULT_KB),
        )
        .unwrap();
        assert_ne!(first, second);
        assert!(first.is_absolute() && second.is_absolute());
        assert_eq!(first.parent(), Some(log_dir.as_path()));
        let text = fs::read_to_string(&first).unwrap();
        assert!(text.contains("first crash") && !text.contains("second crash"));
        assert!(text.contains(&format!(
            "launch-start\n{}\nraw-native-stderr",
            "x".repeat(MEMORY_LIMIT * 2)
        )));
        assert!(!log_dir.join(LOG_NAME).exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&first).unwrap().permissions().mode() & 0o077,
                0
            );
        }
    }

    #[test]
    fn desktop_crash_report_keeps_the_newest_bytes_within_the_limit() {
        let mut output = LaunchOutput::new();
        output.capture(b"old startup marker", false);
        output.capture(&vec![b'x'; 128 * 1024], false);
        output.capture(b"recent native error", true);
        let mut file = Vec::new();
        output
            .write_crash(&mut file, "exit status: failure", 64 * 1024)
            .unwrap();
        assert!(file.len() <= 64 * 1024);
        let report = String::from_utf8(file).unwrap();
        assert!(report.contains("exit status: failure"));
        assert!(report.contains("size limit"));
        assert!(!report.contains("old startup marker"));
        assert!(report.ends_with("recent native error"));
    }

    #[test]
    fn crash_details_prioritize_the_latest_reason_and_preserve_exit_status() {
        let mut output = LaunchOutput::new();
        output.capture(
            format!("{DIAGNOSTIC_MARKER}recovered earlier panic\n").as_bytes(),
            true,
        );
        let long_report = format!(
            "{}\n{DIAGNOSTIC_MARKER}fatal frontend summary\n",
            "long stack\n".repeat(900)
        );
        for chunk in long_report.as_bytes().chunks(137) {
            output.capture(chunk, true);
        }
        output.capture(b"late unrelated stderr\n", true);
        let summary = output.detail("exit status: 1");
        assert_eq!(
            summary,
            "exit status: 1\n\nRecent diagnostic: fatal frontend summary"
        );
        let mut file = Vec::new();
        output
            .write_crash(&mut file, &summary, log_limit::bytes(log_limit::DEFAULT_KB))
            .unwrap();
        let file = String::from_utf8(file).unwrap();
        assert!(file.contains(&long_report));
    }

    #[test]
    fn crash_log_falls_back_and_does_not_claim_a_failed_save() {
        let dir = tempfile::tempdir().unwrap();
        let blocked = dir.path().join("blocked");
        fs::write(&blocked, "not a directory").unwrap();
        let mut output = LaunchOutput::default();
        output.capture(b"sample output", true);
        let fallback = save_crash(
            "forced failure",
            &mut output,
            Ok(blocked.clone()),
            dir.path(),
            log_limit::bytes(log_limit::DEFAULT_KB),
        )
        .unwrap();
        assert_eq!(fallback.parent(), Some(dir.path()));
        assert!(fs::read_to_string(&fallback)
            .unwrap()
            .ends_with("sample output"));
        let error = save_crash(
            "forced failure",
            &mut output,
            Ok(blocked.clone()),
            &blocked,
            log_limit::bytes(log_limit::DEFAULT_KB),
        )
        .unwrap_err();
        assert!(error.contains("Temporary fallback"));
        assert_eq!(fs::read_to_string(blocked).unwrap(), "not a directory");
    }

    #[cfg(unix)]
    #[test]
    fn waiting_for_a_still_inherited_writer_does_not_block_the_monitor() {
        use std::os::unix::net::UnixStream;
        let (reader, mut writer) = UnixStream::pair().unwrap();
        let output = Arc::new(Mutex::new(Some(LaunchOutput::new())));
        let capture = start_capture(reader, true, output.clone());
        writer.write_all(b"inherited output\n").unwrap();
        let start = Instant::now();
        let mut output = finish_capture(output, &[capture]);
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(output.detail("exited").contains("inherited output"));
        drop(writer);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn only_abnormal_gui_exit_prompts_a_dialog() {
        use std::os::unix::process::ExitStatusExt;
        let raw = std::process::ExitStatus::from_raw;
        assert_eq!(classify_exit(raw(0)), (0, false));
        assert_eq!(classify_exit(raw(1 << 8)), (1, true));
        assert_eq!(classify_exit(raw(libc::SIGSEGV)), (139, true));
        assert_eq!(classify_exit(raw(libc::SIGABRT)), (134, true));
        assert_eq!(classify_exit(raw(libc::SIGINT)), (130, false));
        assert_eq!(classify_exit(raw(libc::SIGTERM)), (143, false));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_faults_are_distinct_from_expected_console_exits() {
        use std::os::windows::process::ExitStatusExt;
        let raw = std::process::ExitStatus::from_raw;
        assert!(!classify_exit(raw(0)).1);
        assert!(!classify_exit(raw(0xc000_013a)).1);
        assert!(classify_exit(raw(1)).1);
        assert!(classify_exit(raw(0xc000_0005)).1);
    }
}

#[cfg(target_os = "macos")]
fn native_dialog(message: &str) -> bool {
    use objc::{
        class, msg_send,
        runtime::{Object, YES},
        sel, sel_impl,
    };
    use std::ffi::CString;
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}
    let title = CString::new(TITLE).expect("static title");
    let Ok(message) = CString::new(message) else {
        return false;
    };
    // Only the watchdog's main thread calls this, after the UI process has died.
    unsafe {
        let pool: *mut Object = msg_send![class!(NSAutoreleasePool), new];
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let _: objc::runtime::BOOL = msg_send![app, setActivationPolicy: 1_isize]; // accessory
        let _: () = msg_send![app, activateIgnoringOtherApps: YES];
        let title: *mut Object = msg_send![class!(NSString), stringWithUTF8String: title.as_ptr()];
        let message: *mut Object =
            msg_send![class!(NSString), stringWithUTF8String: message.as_ptr()];
        let alert: *mut Object = msg_send![class!(NSAlert), new];
        let _: () = msg_send![alert, setAlertStyle: 2_isize]; // critical
        let _: () = msg_send![alert, setMessageText: title];
        let _: () = msg_send![alert, setInformativeText: message];
        let _: isize = msg_send![alert, runModal];
        let _: () = msg_send![alert, release];
        let _: () = msg_send![pool, drain];
    }
    true
}
