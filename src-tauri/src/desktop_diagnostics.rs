//! Desktop-only logging and out-of-process reporting of fatal GUI exits.
#![cfg_attr(target_os = "macos", allow(unexpected_cfgs))] // objc 0.2 cargo-clippy macro cfg

use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, OnceLock,
    },
};

const LOG_NAME: &str = "Phi-TKC.log";
const TITLE: &str = "Phi-TKC — Desktop Error";
const DETAIL_LIMIT: usize = 1500;
static GUI: AtomicBool = AtomicBool::new(false);
static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static FILE_LOG: Mutex<Option<File>> = Mutex::new(None);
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
    let error = match crate::desktop_storage::file_logging_enabled() {
        Ok(true) => set_file_logging(true)
            .err()
            .map(|err| format!("Cannot enable desktop file logging: {err}")),
        Ok(false) => None,
        Err(err) => Some(format!("Cannot load desktop logging preference: {err:#}")),
    };
    if let Some(error) = error {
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

fn open_log(path: &Path) -> io::Result<File> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        let directory = path.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "No directory for the desktop log")
        })?;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(directory)?;
    }
    let mut options = OpenOptions::new();
    options.create(true).append(true);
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
        (true, false) => *file = Some(open_log(path)?),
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

pub(crate) fn record(level: log::Level, target: &str, args: std::fmt::Arguments<'_>) {
    if !file_logging_enabled() {
        return;
    }
    // Format before taking the sink lock: user Display implementations may log.
    let message = args.to_string();
    let mut sink = file_log();
    if let Some(file) = sink.as_mut() {
        if let Err(err) = write_log_record(file, level, target, &message) {
            *sink = None;
            let error = format!("File logging stopped: {err}");
            let _ = writeln!(io::stderr(), "Phi-TKC: {error}");
            remember_logging_error(Some(error));
        }
    }
}

/// Report an error detail to the process that will display the fatal dialog, if
/// the GUI actually exits abnormally. A recovered panic alone is not fatal.
pub fn report_fatal(message: &str) {
    let message = plain_text(message, DETAIL_LIMIT);
    #[cfg(target_os = "macos")]
    mac_watch::send_fatal(&message);
    let _ = writeln!(io::stderr(), "Phi-TKC: {message}");
}

fn show_fatal(detail: &str) {
    let detail = plain_text(detail.trim(), DETAIL_LIMIT);
    // The GUI cannot write its own final record after a native fault/abort.
    // The supervisor has no runtime sink, so honor the persisted choice only.
    if matches!(crate::desktop_storage::file_logging_enabled(), Ok(true)) {
        let result = log_path().and_then(|path| {
            write_log_record(
                open_log(&path)?,
                log::Level::Error,
                "desktop::supervisor",
                &detail,
            )
        });
        if let Err(err) = result {
            let _ = writeln!(
                io::stderr(),
                "Phi-TKC: could not append fatal exit to {LOG_NAME}: {err}"
            );
        }
    }
    let log_location = log_path()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| LOG_NAME.to_owned());
    let message = format!(
        "The Phi-TKC desktop interface closed unexpectedly.\n\n{detail}\n\nYou can try restarting Phi-TKC. If desktop file logging was enabled, check:\n{log_location}",
    );
    if !native_dialog(&message) {
        let _ = writeln!(io::stderr(), "{TITLE}\n{message}");
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub const GUI_WORKER_ARG: &str = "--phi-tkc-internal-desktop-worker";

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub fn supervise_gui(args: &[String]) -> ! {
    match run_gui_child(args) {
        Ok(code) => std::process::exit(code),
        Err(err) => {
            show_fatal(&format!(
                "Could not start or monitor the desktop process: {err}"
            ));
            std::process::exit(1);
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn run_gui_child(args: &[String]) -> io::Result<i32> {
    use std::{
        collections::VecDeque,
        sync::{mpsc, Arc},
        time::Duration,
    };

    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg(GUI_WORKER_ARG).args(args).stderr(Stdio::piped());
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
    let mut stderr = child.stderr.take().expect("piped stderr");
    let tail = Arc::new(Mutex::new(VecDeque::<u8>::new()));
    let shared_tail = tail.clone();
    let (finished, drained) = mpsc::channel();
    std::thread::spawn(move || {
        const TAIL_SIZE: usize = 4096;
        let mut chunk = [0; 2048];
        while let Ok(n) = stderr.read(&mut chunk) {
            if n == 0 {
                break;
            }
            {
                let mut tail = shared_tail.lock().unwrap_or_else(|err| err.into_inner());
                let excess = (tail.len() + n).saturating_sub(TAIL_SIZE);
                tail.drain(..excess);
                tail.extend(&chunk[..n]);
            }
            let _ = io::stderr().write_all(&chunk[..n]);
        }
        let _ = finished.send(());
    });

    let status = child.wait()?;
    let (code, fatal) = classify_exit(status);
    if fatal {
        // Preview can inherit the GUI's stderr. Do not wait for its EOF to
        // display a dialog for a GUI that already died.
        let _ = drained.recv_timeout(Duration::from_millis(150));
        let details = {
            let mut tail = tail.lock().unwrap_or_else(|err| err.into_inner());
            let tail = String::from_utf8_lossy(tail.make_contiguous());
            let excerpt = tail.trim();
            if excerpt.is_empty() {
                status.to_string()
            } else {
                format!("{status}\n\n{excerpt}")
            }
        };
        show_fatal(&details);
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
    use std::{io::BufRead, process::ChildStdin};

    // Keep the Finder/LaunchServices process as the actual GUI. The helper
    // holds only a read end: on a crash the OS closes the GUI's private writer.
    pub const WATCHDOG_ARG: &str = "--phi-tkc-internal-desktop-watchdog";
    const HELLO: &[u8] = b"phi-tkc-desktop-watch-v1\n";
    const CLEAN: &[u8] = b"C\n";
    static CHILD_STDIN: Mutex<Option<ChildStdin>> = Mutex::new(None);

    pub fn start() -> io::Result<()> {
        let mut child = Command::new(std::env::current_exe()?)
            .arg(WATCHDOG_ARG)
            .stdin(Stdio::piped())
            .spawn()?;
        let mut stdin = child.stdin.take().expect("piped stdin");
        stdin.write_all(HELLO)?;
        *CHILD_STDIN.lock().unwrap_or_else(|err| err.into_inner()) = Some(stdin);
        // Reap the helper if it dies while the UI is still alive.
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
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

    pub(super) fn send_fatal(message: &str) {
        if let Ok(mut stdin) = CHILD_STDIN.try_lock() {
            if let Some(stdin) = stdin.as_mut() {
                let _ = writeln!(stdin, "F{}", message.replace('\n', " "));
            }
        }
    }

    pub fn run() {
        let mut stdin = io::stdin().lock();
        let mut hello = [0_u8; HELLO.len()];
        if stdin.read_exact(&mut hello).is_err() || hello != HELLO {
            return;
        }
        let mut expected = false;
        let mut detail = String::new();
        let max_line = (DETAIL_LIMIT * 4 + 8) as u64;
        let mut line = Vec::new();
        // A clean exit is authoritative even after a recovered panic.
        while let Ok(n) = stdin.by_ref().take(max_line).read_until(b'\n', &mut line) {
            if n == 0 {
                break;
            }
            if line == CLEAN {
                expected = true;
            } else if let Some(message) = line.strip_prefix(b"F") {
                detail = String::from_utf8_lossy(message).trim().to_owned();
            }
            line.clear();
        }
        if !expected {
            if detail.is_empty() {
                detail =
                    "The desktop process stopped without completing a normal shutdown.".to_owned();
            }
            show_fatal(&detail);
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
        write_log_record(sink.as_mut().unwrap(), log::Level::Info, "test", "first").unwrap();
        set_log_file(&mut sink, &path, false).unwrap();
        assert!(sink.is_none());
        assert!(fs::read_to_string(&path)
            .unwrap()
            .contains("INFO  test: first"));
        set_log_file(&mut sink, &path, true).unwrap();
        write_log_record(sink.as_mut().unwrap(), log::Level::Warn, "test", "second").unwrap();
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
