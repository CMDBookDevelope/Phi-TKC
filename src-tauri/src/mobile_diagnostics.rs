//! Private mobile diagnostics. Routine logging is opt-in; a sparse, separate
//! journal records confirmed fatal failures even while collection is disabled.
use crate::log_limit;
use std::{
    cell::Cell,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    panic::{self, UnwindSafe},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed},
        Mutex, MutexGuard, Once, OnceLock, TryLockError,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const PREFS: &str = "preferences";
const SESSION: &str = "session";
const RETIRED_SESSION: &str = "retired-session";
const IDENTITY: &str = "identity";
const SESSION_INFO: &str = "session-info";
const ROUTINE: &str = "routine.log";
const RUST_PANIC: &str = "rust-panic.log";
const EXPLICIT_FATAL: &str = "fatal.log";
const NATIVE_FATAL: &str = "native-fatal";
const EXPECTED_EXIT: &str = "expected-exit";
const RENDER_STAGE: &str = "render-stage.log";
const PREVIOUS: &str = "previous-crash.log";
const EXPORT_DIR: &str = "diagnostic-share";
const EXPORT_LIFETIME: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_EXPORTS: usize = 8;
const FATAL_BYTES: u64 = 4 * 1024;
const RECORD_BYTES: usize = 16 * 1024;

static STORE: Mutex<Option<Store>> = Mutex::new(None);
static COLLECTION: AtomicBool = AtomicBool::new(false);
static MAX_KB: AtomicU32 = AtomicU32::new(log_limit::DEFAULT_KB);
static HOOK: Once = Once::new();
static STARTED_MS: OnceLock<i64> = OnceLock::new();
static SESSION_DIR: OnceLock<PathBuf> = OnceLock::new();
static EARLY_PANIC: Mutex<Option<String>> = Mutex::new(None);
static PANIC_WRITER: Mutex<()> = Mutex::new(());
static FATAL_WRITER: Mutex<()> = Mutex::new(());
static EXPORT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static RECOVERABLE: Cell<bool> = const { Cell::new(false) };
}

/// A platform exit reason matched to the *previous* session's PID and start
/// time. An absent reason is not evidence that the session crashed.
#[derive(Debug)]
pub(crate) enum PreviousExit {
    Crash(ExitDetails),
    Interrupted(ExitDetails),
    NotCrash,
}

#[derive(Debug, Default)]
pub(crate) struct ExitDetails {
    pub(crate) cause: Option<String>,
    pub(crate) reason: Option<i32>,
    pub(crate) status: Option<i32>,
    pub(crate) timestamp_ms: Option<i64>,
    pub(crate) description: Option<String>,
    pub(crate) trace: Option<String>,
}

#[derive(Clone, Copy)]
struct Identity {
    pid: i32,
    started_ms: i64,
}

impl Identity {
    fn current() -> Self {
        Self {
            pid: std::process::id() as i32,
            started_ms: *STARTED_MS.get_or_init(now_ms),
        }
    }

    fn read(session: &Path) -> io::Result<Self> {
        check_dir(session)?;
        let text = read_small(&session.join(IDENTITY), 80)?;
        let (pid, started_ms) = text.trim().split_once(' ').ok_or_else(invalid_identity)?;
        let pid = pid.parse().map_err(|_| invalid_identity())?;
        let started_ms = started_ms.parse().map_err(|_| invalid_identity())?;
        if pid <= 0 || started_ms < 0 {
            return Err(invalid_identity());
        }
        Ok(Self { pid, started_ms })
    }

    fn write(self, session: &Path) -> io::Result<()> {
        atomic_write(&session.join(IDENTITY), |file| {
            writeln!(file, "{} {}", self.pid, self.started_ms)
        })
    }
}

#[derive(Clone, Copy)]
struct Preferences {
    collect: bool,
    max_kb: u32,
}

impl Preferences {
    fn read(dir: &Path) -> io::Result<Self> {
        // Missing/malformed preferences fail closed rather than collecting logs.
        let text = match optional(read_small(&dir.join(PREFS), 80)) {
            Err(err) if err.kind() == io::ErrorKind::InvalidData => None,
            result => result?,
        };
        let fields = text.as_deref().unwrap_or_default().trim().split_once(' ');
        let valid = fields.and_then(|(flag, kb)| {
            let collect = match flag {
                "0" => false,
                "1" => true,
                _ => return None,
            };
            let max_kb = log_limit::validate_kb(kb.parse().ok()?).ok()?;
            Some(Self { collect, max_kb })
        });
        Ok(valid.unwrap_or(Self {
            collect: false,
            max_kb: log_limit::DEFAULT_KB,
        }))
    }

    fn write(self, dir: &Path) -> io::Result<()> {
        atomic_write(&dir.join(PREFS), |file| {
            writeln!(file, "{} {}", u8::from(self.collect), self.max_kb)
        })
    }

    fn bytes(self) -> u64 {
        log_limit::bytes(self.max_kb)
    }
}

struct Store {
    dir: PathBuf,
    export_dir: PathBuf,
    session: PathBuf,
    identity: Identity,
    prefs: Preferences,
    routine: Option<File>,
}

impl Store {
    fn open(
        dir: PathBuf,
        cache_dir: PathBuf,
        identity: Identity,
        native_exit: Option<PreviousExit>,
    ) -> io::Result<Self> {
        ensure_dir(&dir)?;
        let prefs = Preferences::read(&dir)?;
        let session = dir.join(SESSION);
        let retired = dir.join(RETIRED_SESSION);
        let export_dir = cache_dir.join(EXPORT_DIR);
        optional(fs::remove_dir_all(&retired))?;
        trim_if_present(&dir.join(PREVIOUS), prefs.bytes())?;
        if optional(check_dir(&session))?.is_some() {
            if let Some(cause) = crash_cause(&session, native_exit.as_ref())? {
                let exit_details = match native_exit.as_ref() {
                    Some(PreviousExit::Crash(details) | PreviousExit::Interrupted(details)) => {
                        Some(details)
                    }
                    _ => None,
                };
                let path = dir.join(PREVIOUS);
                // A newer confirmed crash supersedes an older, unacknowledged
                // crash. A clean/unknown exit leaves the pending report intact.
                let identity = Identity::read(&session).ok();
                atomic_write(&path, |file| {
                    write_snapshot(
                        file,
                        &session,
                        identity,
                        Some(cause),
                        exit_details,
                        prefs.bytes(),
                    )
                })?;
            }
            // Never leave a partially deleted old session eligible for diagnosis.
            fs::rename(&session, &retired)?;
        }
        ensure_dir(&session)?;
        identity.write(&session)?;
        atomic_write(&session.join(SESSION_INFO), |file| {
            writeln!(
                file,
                "Phi-TKC {} ({})",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS
            )
        })?;
        Ok(Self {
            dir,
            export_dir,
            session,
            identity,
            prefs,
            routine: None,
        })
    }

    fn clean_after_open(&self) {
        let _ = fs::remove_dir_all(self.dir.join(RETIRED_SESSION));
        prune_exports(&self.export_dir, MAX_EXPORTS);
    }

    fn append(&mut self, line: &str) -> io::Result<()> {
        if !self.prefs.collect {
            return Ok(());
        }
        let line = bounded_line(line, RECORD_BYTES, true);
        if self.routine.is_none() {
            self.routine = Some(open_regular(
                &self.session.join(ROUTINE),
                true,
                true,
                false,
            )?);
        }
        let result = log_limit::append_tail(
            self.routine.as_mut().unwrap(),
            line.as_bytes(),
            self.prefs.bytes(),
        );
        if result.is_err() {
            self.routine = None;
        }
        result
    }

    fn set_collection(&mut self, enabled: bool) -> io::Result<()> {
        if enabled == self.prefs.collect {
            return Ok(());
        }
        if !enabled {
            self.routine = None;
            optional(fs::remove_file(self.session.join(ROUTINE)))?;
        }
        let prefs = Preferences {
            collect: enabled,
            ..self.prefs
        };
        prefs.write(&self.dir)?;
        self.prefs = prefs;
        Ok(())
    }

    fn set_max_kb(&mut self, kb: u32) -> io::Result<u32> {
        let kb = log_limit::validate_kb(kb)?;
        let prefs = Preferences {
            max_kb: kb,
            ..self.prefs
        };
        let cap = prefs.bytes();
        if let Some(file) = &mut self.routine {
            log_limit::trim_tail(file, cap)?;
        } else {
            trim_if_present(&self.session.join(ROUTINE), cap)?;
        }
        trim_if_present(&self.dir.join(PREVIOUS), cap)?;
        prefs.write(&self.dir)?;
        self.prefs = prefs;
        Ok(kb)
    }

    fn has_previous(&self) -> io::Result<bool> {
        nonempty_file(&self.dir.join(PREVIOUS))
    }

    fn acknowledge(&self) -> io::Result<()> {
        optional(fs::remove_file(self.dir.join(PREVIOUS))).map(|_| ())
    }

    fn export(&self, previous: bool) -> io::Result<PathBuf> {
        let current = !previous
            && self.prefs.collect
            && (nonempty_file(&self.session.join(ROUTINE))?
                || nonempty_file(&self.session.join(RUST_PANIC))?
                || nonempty_file(&self.session.join(EXPLICIT_FATAL))?);
        if !current && !self.has_previous()? {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                if previous || self.prefs.collect {
                    "No diagnostic log is available"
                } else {
                    "Enable log collection to export a session log"
                },
            ));
        }
        ensure_dir(&self.export_dir)?;
        prune_exports(&self.export_dir, MAX_EXPORTS - 1);
        let kind = if current { "session" } else { "crash" };
        loop {
            let sequence = EXPORT_SEQUENCE.fetch_add(1, Relaxed);
            let path = self.export_dir.join(format!(
                "{kind}-{}-{}-{sequence:020}.log",
                now_ms(),
                self.identity.pid,
            ));
            let mut file = match open_regular(&path, true, false, true) {
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                other => other?,
            };
            let cap = self.prefs.bytes();
            let result = if current {
                write_snapshot(
                    &mut file,
                    &self.session,
                    Some(self.identity),
                    None,
                    None,
                    cap,
                )
            } else {
                open_regular(&self.dir.join(PREVIOUS), false, false, false)
                    .and_then(|mut source| copy_text_tail(&mut source, &mut file, cap))
            }
            .and_then(|()| file.sync_data());
            drop(file);
            if let Err(err) = result {
                let _ = fs::remove_file(&path);
                return Err(err);
            }
            return Ok(path);
        }
    }
}

fn crash_cause(
    session: &Path,
    native_exit: Option<&PreviousExit>,
) -> io::Result<Option<&'static str>> {
    if nonempty_file(&session.join(NATIVE_FATAL))? {
        return Ok(Some("fatal native signal"));
    }
    if nonempty_file(&session.join(EXPLICIT_FATAL))? {
        return Ok(Some("fatal application error"));
    }
    if matches!(native_exit, Some(PreviousExit::Crash(_))) {
        return Ok(Some(
            "operating system reported a crash or an unresponsive process",
        ));
    }
    if matches!(native_exit, Some(PreviousExit::Interrupted(_)))
        && nonempty_file(&session.join(RENDER_STAGE))?
    {
        return Ok(Some("operating system terminated an active render"));
    }
    if matches!(native_exit, Some(PreviousExit::NotCrash))
        || optional(check_file(&session.join(EXPECTED_EXIT)))?.is_some()
    {
        return Ok(None);
    }
    if nonempty_file(&session.join(RUST_PANIC))? {
        return Ok(Some("Rust panic"));
    }
    // Backgrounding, evictions, swipes from recents and an incomplete journal
    // are not crash evidence. iOS native signals are handled separately.
    Ok(None)
}

fn write_snapshot(
    out: &mut File,
    session: &Path,
    identity: Option<Identity>,
    cause: Option<&str>,
    exit_details: Option<&ExitDetails>,
    cap: u64,
) -> io::Result<()> {
    let version = optional(read_small(&session.join(SESSION_INFO), 200))?
        .unwrap_or_else(|| "Phi-TKC\n".to_owned());
    let title = cause.unwrap_or("session log");
    let mut details = format!("{} — {title}\n", version.trim());
    if let Some(Identity { pid, started_ms }) = identity {
        details.push_str(&format!("PID {pid}, launch Unix ms {started_ms}\n"));
    }
    if let Some(exit) = exit_details {
        details.push_str("Android process exit details\n");
        if let Some(cause) = &exit.cause {
            details.push_str("Reason: ");
            details.push_str(&bounded_line(cause, 128, false));
        }
        if let Some(reason) = exit.reason {
            details.push_str(&format!("Reason code: {reason}\n"));
        }
        if let Some(status) = exit.status {
            details.push_str(&format!("Status: {status}\n"));
        }
        if let Some(timestamp) = exit.timestamp_ms {
            details.push_str(&format!("Exit Unix ms: {timestamp}\n"));
        }
        if let Some(description) = exit
            .description
            .as_deref()
            .filter(|text| !text.trim().is_empty())
        {
            details.push_str("Description: ");
            details.push_str(&bounded_line(description, 4 * 1024, false));
        }
        if let Some(trace) = exit.trace.as_deref().filter(|text| !text.trim().is_empty()) {
            details.push_str("Android ANR trace (up to 8 KiB):\n");
            details.push_str(&bounded_line(trace, 8 * 1024, false));
        }
    }
    if let Some(stage) = optional(read_small(&session.join(RENDER_STAGE), RECORD_BYTES as u64))? {
        details.push_str("Last native render stage:\n");
        details.push_str(&bounded_line(&stage, RECORD_BYTES, false));
    }
    for source in [EXPLICIT_FATAL, RUST_PANIC] {
        if let Some(mut file) = optional(open_regular(&session.join(source), false, false, false))?
        {
            let mut bytes = Vec::new();
            log_limit::copy_tail(&mut file, &mut bytes, FATAL_BYTES)?;
            details.push_str(&String::from_utf8_lossy(&bytes));
        }
    }
    if cause.is_some() {
        // Tail compaction after a settings change must keep the crash reason.
        // Write it last, reserving room before copying an optional routine log.
        let footer = format!("\n--- Crash diagnostics ---\n{details}");
        let routine_budget = cap.saturating_sub(footer.len() as u64);
        write_routine(out, session, routine_budget)?;
        let start = utf8_tail_index(&footer, cap.min(footer.len() as u64) as usize);
        out.write_all(&footer.as_bytes()[start..])
    } else {
        out.write_all(details.as_bytes())?;
        write_routine(out, session, cap.saturating_sub(details.len() as u64))
    }
}

fn write_routine(out: &mut File, session: &Path, cap: u64) -> io::Result<()> {
    if let Some(mut routine) = optional(open_regular(&session.join(ROUTINE), false, false, false))?
    {
        copy_text_tail(&mut routine, out, cap)?;
    }
    Ok(())
}

/// The shared byte cap can cut through a UTF-8 character; skip any leading
/// continuation bytes when copying a valid text journal's tail to a snapshot.
fn copy_text_tail(source: &mut File, out: &mut File, cap: u64) -> io::Result<()> {
    struct Start<'a> {
        first: bool,
        out: &'a mut File,
    }
    impl Write for Start<'_> {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let skip = if self.first {
                buf.iter()
                    .take_while(|&&byte| (byte & 0xc0) == 0x80)
                    .count()
            } else {
                0
            };
            self.first &= skip == buf.len();
            self.out.write_all(&buf[skip..])?;
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.out.flush()
        }
    }
    log_limit::copy_tail(source, &mut Start { first: true, out }, cap)
}

fn invalid_identity() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid mobile session identity",
    )
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            elapsed.as_millis().min(i64::MAX as u128) as i64
        })
}

fn utf8_tail_index(s: &str, max: usize) -> usize {
    let mut index = s.len().saturating_sub(max);
    while !s.is_char_boundary(index) {
        index += 1;
    }
    index
}

fn bounded_line(s: &str, max: usize, tail: bool) -> String {
    let budget = max - 1;
    let slice = if tail {
        &s[utf8_tail_index(s, budget)..]
    } else {
        let mut end = s.len().min(budget);
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        &s[..end]
    };
    let mut line = slice.to_owned();
    if !line.ends_with('\n') {
        line.push('\n');
    }
    line
}

fn check_dir(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid diagnostics directory",
        ))
    }
}

fn ensure_dir(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)?;
    check_dir(path)
}

fn open_regular(path: &Path, write: bool, create: bool, exclusive: bool) -> io::Result<File> {
    // The paths are private, fixed or internally generated; still reject
    // symlinks/non-files rather than following anything planted in the cache.
    let mut options = OpenOptions::new();
    options
        .read(true)
        .write(write)
        .create(create)
        .create_new(exclusive);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(not(unix))]
    optional(check_file(path))?;
    let file = options.open(path)?;
    if file.metadata()?.is_file() {
        Ok(file)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid diagnostics file",
        ))
    }
}

fn check_file(path: &Path) -> io::Result<u64> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.is_file() {
        Ok(metadata.len())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid diagnostics file",
        ))
    }
}

fn nonempty_file(path: &Path) -> io::Result<bool> {
    Ok(optional(check_file(path))?.is_some_and(|size| size > 0))
}

fn read_small(path: &Path, max: u64) -> io::Result<String> {
    let mut text = String::new();
    open_regular(path, false, false, false)?
        .take(max)
        .read_to_string(&mut text)?;
    Ok(text)
}

fn trim_if_present(path: &Path, cap: u64) -> io::Result<()> {
    if let Some(mut file) = optional(open_regular(path, true, false, false))? {
        log_limit::trim_tail(&mut file, cap)?;
    }
    Ok(())
}

fn optional<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

fn atomic_write(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let scratch = path.with_extension("tmp");
    optional(fs::remove_file(&scratch))?;
    let mut file = open_regular(&scratch, true, false, true)?;
    let result = write(&mut file).and_then(|()| file.sync_data());
    drop(file);
    let result = result.and_then(|()| fs::rename(&scratch, path));
    if result.is_err() {
        let _ = fs::remove_file(scratch);
    }
    result
}

fn generated_export_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".log") else {
        return false;
    };
    let mut parts = stem.split('-');
    matches!(parts.next(), Some("session" | "crash"))
        && (&mut parts)
            .take(3)
            .filter(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
            .count()
            == 3
        && parts.next().is_none()
}

fn prune_exports(dir: &Path, keep: usize) {
    if check_dir(dir).is_err() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let now = SystemTime::now();
    let mut recent = Vec::new();
    for entry in entries.flatten() {
        if !entry
            .file_name()
            .to_str()
            .is_some_and(generated_export_name)
            || !entry.file_type().is_ok_and(|kind| kind.is_file())
        {
            continue;
        }
        let modified = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .unwrap_or(now);
        if now
            .duration_since(modified)
            .is_ok_and(|age| age >= EXPORT_LIFETIME)
        {
            let _ = fs::remove_file(entry.path());
        } else {
            recent.push((modified, entry.path()));
        }
    }
    recent.sort_unstable();
    let remove = recent.len().saturating_sub(keep);
    for (_, path) in recent.into_iter().take(remove) {
        let _ = fs::remove_file(path);
    }
}

fn lock_store() -> MutexGuard<'static, Option<Store>> {
    STORE.lock().unwrap_or_else(|err| err.into_inner())
}

fn try_lock<T>(lock: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    match lock.try_lock() {
        Ok(guard) => Some(guard),
        Err(TryLockError::Poisoned(err)) => Some(err.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
}

fn with_store<T>(f: impl FnOnce(&mut Store) -> io::Result<T>) -> Result<T, String> {
    let mut guard = lock_store();
    let store = guard
        .as_mut()
        .ok_or("Mobile diagnostics are not initialized")?;
    f(store).map_err(|err| err.to_string())
}

pub(crate) fn previous_session_identity(private_dir: &Path) -> Option<(i32, i64)> {
    let identity = Identity::read(&private_dir.join(SESSION)).ok()?;
    Some((identity.pid, identity.started_ms))
}

/// Call with app-private data/cache directories, before exposing a webview to
/// diagnostics commands. Failure must not prevent the main application UI.
pub(crate) fn initialize(
    private_dir: PathBuf,
    cache_dir: PathBuf,
    previous_native_exit: Option<PreviousExit>,
) -> Result<(), String> {
    let mut current = lock_store();
    if current.is_some() {
        return Ok(());
    }
    let store = Store::open(
        private_dir,
        cache_dir,
        Identity::current(),
        previous_native_exit,
    )
    .map_err(|err| err.to_string())?;
    // Publish only after the old marker has been rotated. The hook must not
    // take STORE: a panic may occur in the same thread that owns that lock.
    let _ = SESSION_DIR.set(store.session.clone());
    if let Some(_writer) = try_lock(&PANIC_WRITER) {
        if let Some(mut early) = try_lock(&EARLY_PANIC) {
            if let Some(line) = early.take() {
                let _ = persist_fatal(&store.session, RUST_PANIC, &line);
            }
        }
    }
    COLLECTION.store(store.prefs.collect, Relaxed);
    MAX_KB.store(store.prefs.max_kb, Relaxed);
    *current = Some(store);
    if let Some(store) = current.as_ref() {
        store.clean_after_open();
    }
    Ok(())
}

/// A separate file for a pre-opened native signal-safe writer. Never create a
/// nonempty file here just because the app entered foreground/background.
pub(crate) fn native_fatal_marker_path() -> Option<PathBuf> {
    SESSION_DIR.get().map(|path| path.join(NATIVE_FATAL))
}

pub(crate) fn mark_expected_exit() {
    if let Some(dir) = SESSION_DIR.get() {
        if let Ok(file) = open_regular(&dir.join(EXPECTED_EXIT), true, true, false) {
            let _ = file.sync_data();
        }
    }
}

fn persist_fatal(dir: &Path, name: &str, line: &str) -> io::Result<()> {
    let mut file = open_regular(&dir.join(name), true, true, false)?;
    log_limit::append_tail(&mut file, line.as_bytes(), FATAL_BYTES)?;
    file.sync_data()
}

/// A sparse stage marker survives abrupt process termination even when routine
/// logs are disabled. Normal completion, cancellation and handled errors clear it.
pub(crate) struct RenderDiagnosticGuard;
impl RenderDiagnosticGuard {
    pub(crate) fn begin() -> Self {
        record_render_stage("waiting for native graphics");
        Self
    }
}
impl Drop for RenderDiagnosticGuard {
    fn drop(&mut self) {
        if let Some(dir) = SESSION_DIR.get() {
            let _ = fs::remove_file(dir.join(RENDER_STAGE));
        }
    }
}

pub(crate) fn record_render_stage(stage: &str) {
    if let Some(dir) = SESSION_DIR.get() {
        let stage = bounded_line(stage, RECORD_BYTES - 64, false);
        let _ = atomic_write(&dir.join(RENDER_STAGE), |file| {
            write!(file, "Unix ms {}: {stage}", now_ms())
        });
    }
}

/// Report an explicitly fatal application error, not recoverable worker errors.
pub(crate) fn record_fatal(detail: &str) {
    if let (Some(dir), Some(_writer)) = (SESSION_DIR.get(), try_lock(&FATAL_WRITER)) {
        let line = bounded_line(detail, FATAL_BYTES as usize, false);
        let _ = persist_fatal(dir, EXPLICIT_FATAL, &line);
    }
}

/// Install before setup, and chain the platform hook for panics too early to
/// reach a known private directory (e.g. Android logcat).
pub(crate) fn install_panic_hook() {
    HOOK.call_once(|| {
        STARTED_MS.get_or_init(now_ms);
        let fallback = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let detail = info
                .payload()
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| info.payload().downcast_ref::<&str>().copied())
                .unwrap_or("non-string Rust panic");
            let detail = bounded_line(detail, FATAL_BYTES as usize - 256, false);
            let line = if let Some(location) = info.location() {
                let source = bounded_line(location.file(), 192, true);
                format!(
                    "Rust panic at {}:{}:{}: {detail}",
                    source.trim_end(),
                    location.line(),
                    location.column()
                )
            } else {
                format!("Rust panic: {detail}")
            };
            journal_panic(&line);
            fallback(info);
        }));
    });
}

fn journal_panic(line: &str) {
    if RECOVERABLE.try_with(Cell::get).unwrap_or(false) {
        if collection_enabled() {
            if let Some(mut current) = try_lock(&STORE) {
                if let Some(store) = current.as_mut() {
                    let _ = store.append(line);
                }
            }
        }
    } else if let Some(_guard) = try_lock(&PANIC_WRITER) {
        if let Some(dir) = SESSION_DIR.get() {
            let _ = persist_fatal(dir, RUST_PANIC, line);
        } else if let Some(mut early) = try_lock(&EARLY_PANIC) {
            // A fatal panic before the sandbox path is available still goes to
            // the platform fallback. If the process continues into setup,
            // preserve a tentative record for the next launch.
            if let Some(dir) = SESSION_DIR.get() {
                let _ = persist_fatal(dir, RUST_PANIC, line);
            } else {
                *early = Some(line.to_owned());
            }
        }
    }
}

/// Use only when the caller actually handles the panic and keeps running, not
/// where a panic is or may be rethrown as fatal.
pub(crate) fn catch_recoverable<F: FnOnce() -> R + UnwindSafe, R>(f: F) -> std::thread::Result<R> {
    RECOVERABLE.with(|flag| {
        struct Restore<'a>(&'a Cell<bool>, bool);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.0.set(self.1);
            }
        }
        let _restore = Restore(flag, flag.replace(true));
        panic::catch_unwind(f)
    })
}

pub(crate) fn append(line: &str) {
    if collection_enabled() {
        if let Some(store) = lock_store().as_mut() {
            let _ = store.append(line);
        }
    }
}

pub(crate) fn collection_enabled() -> bool {
    COLLECTION.load(Relaxed)
}

pub(crate) fn set_collection_enabled(enabled: bool) -> Result<(), String> {
    with_store(|store| {
        store.set_collection(enabled)?;
        COLLECTION.store(enabled, Relaxed);
        Ok(())
    })
}

pub(crate) fn max_kb() -> u32 {
    MAX_KB.load(Relaxed)
}

pub(crate) fn set_max_kb(kb: u32) -> Result<u32, String> {
    with_store(|store| {
        let kb = store.set_max_kb(kb)?;
        MAX_KB.store(kb, Relaxed);
        Ok(kb)
    })
}

pub(crate) fn has_previous_crash() -> bool {
    with_store(|store| store.has_previous()).unwrap_or(false)
}

pub(crate) fn acknowledge_previous_crash() -> Result<(), String> {
    with_store(|store| store.acknowledge())
}

/// Settings export: the current opt-in log if present, otherwise a retained
/// previous crash. Exports never consume the retained incident.
pub(crate) fn export_current() -> Result<PathBuf, String> {
    with_store(|store| store.export(false))
}

pub(crate) fn export_previous() -> Result<PathBuf, String> {
    with_store(|store| store.export(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn launch(root: &Path, pid: i32, reason: Option<PreviousExit>) -> Store {
        let store = Store::open(
            root.join("private"),
            root.join("cache"),
            Identity {
                pid,
                started_ms: i64::from(pid) * 10,
            },
            reason,
        )
        .unwrap();
        store.clean_after_open();
        store
    }

    #[test]
    fn collection_defaults_off_and_disable_purges_live_log() {
        let temp = tempfile::tempdir().unwrap();
        let mut first = launch(temp.path(), 1, None);
        assert!(!first.prefs.collect);
        assert_eq!(first.prefs.max_kb, log_limit::DEFAULT_KB);
        first.append("must not be recorded").unwrap();
        assert!(!first.session.join(ROUTINE).exists());
        assert!(first.export(false).is_err());
        first.set_collection(true).unwrap();
        first.append("first session").unwrap();
        assert!(first.session.join(ROUTINE).is_file());
        assert_eq!(previous_session_identity(&first.dir), Some((1, 10)));
        drop(first);

        let mut second = launch(temp.path(), 2, None);
        assert!(second.prefs.collect);
        assert!(!second.session.join(ROUTINE).exists());
        assert!(!second.has_previous().unwrap());
        second.append("second session").unwrap();
        second.set_collection(false).unwrap();
        assert!(!second.session.join(ROUTINE).exists());
        drop(second);
        assert!(!launch(temp.path(), 3, None).prefs.collect);
    }

    #[test]
    fn sparse_crash_is_retained_until_acknowledged_and_share_does_not_consume_it() {
        let temp = tempfile::tempdir().unwrap();
        let mut first = launch(temp.path(), 1, None);
        first.append("private routine line").unwrap();
        persist_fatal(&first.session, EXPLICIT_FATAL, "first fatal detail\n").unwrap();
        drop(first);

        let second = launch(temp.path(), 2, Some(PreviousExit::NotCrash));
        assert!(!second.prefs.collect);
        assert!(second.has_previous().unwrap());
        let crash = second.export(true).unwrap();
        assert_eq!(
            crash.parent(),
            Some(temp.path().join("cache/diagnostic-share").as_path())
        );
        let text = fs::read_to_string(&crash).unwrap();
        assert!(text.contains("first fatal detail"));
        assert!(text.contains("PID 1"));
        assert!(!text.contains("private routine line"));
        let settings = second.export(false).unwrap();
        assert_ne!(crash, settings);
        assert_eq!(fs::read_to_string(settings).unwrap(), text);
        assert!(second.has_previous().unwrap());
        persist_fatal(&second.session, EXPLICIT_FATAL, "later crash\n").unwrap();
        drop(second);

        let third = launch(temp.path(), 3, None);
        let latest = fs::read_to_string(third.export(true).unwrap()).unwrap();
        assert!(latest.contains("later crash"));
        assert!(latest.contains("PID 2"));
        assert!(!latest.contains("first fatal detail"));
        drop(third);

        let fourth = launch(temp.path(), 4, Some(PreviousExit::NotCrash));
        assert_eq!(
            fs::read_to_string(fourth.export(true).unwrap()).unwrap(),
            latest
        );
        fourth.acknowledge().unwrap();
        fourth.acknowledge().unwrap();
        assert!(!fourth.has_previous().unwrap());
        assert!(fourth.export(true).is_err());
        // Subsequent crashes/acknowledgements never modify a staged share.
        assert_eq!(fs::read_to_string(crash).unwrap(), text);
    }

    #[test]
    fn only_positive_crash_evidence_triggers_the_previous_launch_prompt() {
        for (native_exit, panic, expected, signal, crash) in [
            (None, false, false, false, false), // ordinary eviction, unknown exit
            (None, false, true, false, false),
            (None, true, false, false, true),
            (None, true, true, false, false),
            (Some(PreviousExit::NotCrash), true, false, false, false),
            (
                Some(PreviousExit::Crash(ExitDetails::default())),
                false,
                false,
                false,
                true,
            ),
            (None, false, true, true, true), // fatal signal during clean shutdown
        ] {
            let temp = tempfile::tempdir().unwrap();
            let first = launch(temp.path(), 1, None);
            if panic {
                persist_fatal(&first.session, RUST_PANIC, "Rust panic\n").unwrap();
            }
            // Native handler installation itself only creates an empty file.
            fs::write(
                first.session.join(NATIVE_FATAL),
                if signal { &b"!"[..] } else { b"" },
            )
            .unwrap();
            if expected {
                fs::write(first.session.join(EXPECTED_EXIT), b"").unwrap();
            }
            drop(first);
            assert_eq!(
                launch(temp.path(), 2, native_exit).has_previous().unwrap(),
                crash
            );
        }
    }

    #[test]
    fn android_exit_details_export_even_without_routine_logging() {
        let temp = tempfile::tempdir().unwrap();
        let first = launch(temp.path(), 1, None);
        assert!(!first.prefs.collect);
        drop(first);

        let second = launch(
            temp.path(),
            2,
            Some(PreviousExit::Crash(ExitDetails {
                cause: Some("ANR (application not responding)".into()),
                reason: Some(6),
                status: Some(0),
                timestamp_ms: Some(19),
                description: Some("Input dispatching timed out".into()),
                trace: Some(format!("main (tid=1)\n{}", "线程".repeat(9_000))),
            })),
        );
        let exported = fs::read_to_string(second.export(true).unwrap()).unwrap();
        assert!(exported.contains("PID 1, launch Unix ms 10"));
        assert!(exported.contains("Reason: ANR (application not responding)"));
        assert!(exported.contains("Reason code: 6\nStatus: 0\nExit Unix ms: 19"));
        assert!(exported.contains("Description: Input dispatching timed out"));
        assert!(exported.contains("main (tid=1)"));
        assert!(exported.len() < 9_000);
    }

    #[test]
    fn low_memory_during_render_keeps_stage_without_classifying_other_exits_as_crashes() {
        for (active, expected) in [(false, false), (true, true)] {
            let temp = tempfile::tempdir().unwrap();
            let first = launch(temp.path(), 1, None);
            if active {
                atomic_write(&first.session.join(RENDER_STAGE), |file| {
                    write!(file, "creating scene render targets")
                })
                .unwrap();
            }
            drop(first);
            let second = launch(
                temp.path(),
                2,
                Some(PreviousExit::Interrupted(ExitDetails {
                    cause: Some("low memory".into()),
                    reason: Some(3),
                    ..Default::default()
                })),
            );
            assert_eq!(second.has_previous().unwrap(), expected);
            if active {
                let report = fs::read_to_string(second.export(true).unwrap()).unwrap();
                assert!(report.contains("creating scene render targets"));
                assert!(report.contains("low memory"));
            }
        }
    }

    #[test]
    fn capped_utf8_snapshots_keep_crash_details_even_after_limit_changes() {
        let temp = tempfile::tempdir().unwrap();
        let mut first = launch(temp.path(), 1, None);
        first.set_max_kb(128).unwrap();
        assert!(first.set_max_kb(1).is_err());
        first.set_collection(true).unwrap();
        let line = "诊断🙂".repeat(2500);
        let routine = first.session.join(ROUTINE);
        for _ in 0..40 {
            first.append(&line).unwrap();
            assert!(fs::metadata(&routine).unwrap().len() <= 128 * 1024);
        }
        first.append("most recent diagnostic").unwrap();
        let current = first.export(false).unwrap();
        assert!(fs::metadata(&current).unwrap().len() <= 128 * 1024);
        assert!(fs::read_to_string(current)
            .unwrap()
            .ends_with("most recent diagnostic\n"));
        persist_fatal(&first.session, RUST_PANIC, "last fatal panic\n").unwrap();
        drop(first);

        let mut second = launch(temp.path(), 2, None);
        assert_eq!(second.prefs.max_kb, 128);
        second.append(&line).unwrap();
        second.set_max_kb(64).unwrap();
        let prior = second.export(true).unwrap();
        assert!(fs::metadata(&prior).unwrap().len() <= 64 * 1024);
        let prior = fs::read_to_string(prior).unwrap();
        assert!(prior.contains("most recent diagnostic"));
        assert!(prior.ends_with("last fatal panic\n"));
        assert!(fs::metadata(second.dir.join(PREVIOUS)).unwrap().len() <= 64 * 1024);
    }

    #[test]
    fn export_cache_prunes_its_own_files_only() {
        let temp = tempfile::tempdir().unwrap();
        let mut store = launch(temp.path(), 1, None);
        store.set_collection(true).unwrap();
        store.append("diagnostics").unwrap();
        ensure_dir(&store.export_dir).unwrap();
        let unrelated = store.export_dir.join("unrelated.log");
        fs::write(&unrelated, b"do not delete").unwrap();
        let expired = store.export_dir.join("crash-1-1-1.log");
        let file = File::create(&expired).unwrap();
        file.set_times(fs::FileTimes::new().set_modified(UNIX_EPOCH))
            .unwrap();
        drop(file);
        for _ in 0..(MAX_EXPORTS + 4) {
            let path = store.export(false).unwrap();
            assert!(path.exists());
        }
        assert!(!expired.exists());
        assert!(unrelated.exists());
        assert_eq!(
            fs::read_dir(&store.export_dir).unwrap().count(),
            MAX_EXPORTS + 1
        );
    }

    #[test]
    fn panic_hook_writes_early_and_live_panics_but_not_known_recoveries() {
        const CHILD_DIR: &str = "PHITKC_TEST_MOBILE_PANIC_DIR";
        if let Some(dir) = std::env::var_os(CHILD_DIR) {
            let dir = PathBuf::from(dir);
            install_panic_hook();
            assert!(catch_recoverable(|| panic!("recoverable before init")).is_err());
            assert!(panic::catch_unwind(|| panic!("early panic fallback")).is_err());
            initialize(dir.join("private"), dir.join("cache"), None).unwrap();
            assert!(native_fatal_marker_path().is_some());
            assert!(!collection_enabled());
            assert_eq!(max_kb(), log_limit::DEFAULT_KB);
            assert!(catch_recoverable(|| panic!("recoverable after init")).is_err());
            assert!(panic::catch_unwind(|| panic!("live panic breadcrumb")).is_err());
            return;
        }
        let temp = tempfile::tempdir().unwrap();
        let out = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                concat!(
                    module_path!(),
                    "::panic_hook_writes_early_and_live_panics_but_not_known_recoveries"
                )
                .split_once("::")
                .unwrap()
                .1,
                "--nocapture",
            ])
            .env(CHILD_DIR, temp.path())
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let next = launch(temp.path(), 2, None);
        let text = fs::read_to_string(next.export(true).unwrap()).unwrap();
        assert!(text.contains("early panic fallback"));
        assert!(text.contains("live panic breadcrumb"));
        assert!(!text.contains("recoverable"));
    }
}
