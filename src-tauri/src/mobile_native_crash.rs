//! Preserve one byte of evidence for native mobile crashes whose signal still
//! has the default action. Never intercept a signal owned by the OS/runtime,
//! and do not infer a crash from an ordinary suspension/kill.
use std::{
    fs::OpenOptions,
    io,
    os::fd::IntoRawFd,
    os::unix::fs::OpenOptionsExt,
    path::Path,
    sync::{
        atomic::{AtomicI32, Ordering},
        OnceLock,
    },
};

static FD: AtomicI32 = AtomicI32::new(-1);
static INSTALLED: OnceLock<()> = OnceLock::new();

extern "C" fn mark_and_reraise(signal: libc::c_int) {
    let fd = FD.load(Ordering::Relaxed);
    let byte = signal as u8;
    if fd >= 0 {
        // File opened during normal setup in app-owned storage. No Rust IO,
        // allocation, formatting, locking or configuration access in a handler.
        unsafe {
            libc::write(fd, (&byte as *const u8).cast(), 1);
        }
    }
    // Some signals are exempt from SA_RESETHAND on POSIX systems. Restore the
    // original default action explicitly before re-raising the same signal.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = libc::SIG_DFL;
        libc::sigemptyset(&mut action.sa_mask);
        if libc::sigaction(signal, &action, std::ptr::null_mut()) != 0 || libc::raise(signal) != 0 {
            libc::_exit(128 + signal);
        }
    }
}

pub(crate) fn install(marker: &Path) -> io::Result<()> {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(marker)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "The native crash marker is not a file",
        ));
    }
    INSTALLED.get_or_init(|| {
        // The process owns this descriptor until exit. Its OS-level lifetime
        // must outlast Rust values in case the handler runs during teardown.
        FD.store(file.into_raw_fd(), Ordering::Release);
        for signal in [
            libc::SIGABRT,
            libc::SIGILL,
            libc::SIGBUS,
            libc::SIGFPE,
            libc::SIGSEGV,
            libc::SIGTRAP,
        ] {
            // SAFETY: sigaction values have integer fields, and zero is a valid
            // initialization. Only install for an existing default disposition.
            unsafe {
                let mut old: libc::sigaction = std::mem::zeroed();
                if libc::sigaction(signal, std::ptr::null(), &mut old) == 0
                    && old.sa_sigaction == libc::SIG_DFL
                {
                    let mut action: libc::sigaction = std::mem::zeroed();
                    action.sa_sigaction = mark_and_reraise as *const () as usize;
                    action.sa_flags = libc::SA_RESETHAND | libc::SA_ONSTACK;
                    libc::sigemptyset(&mut action.sa_mask);
                    libc::sigaction(signal, &action, std::ptr::null_mut());
                }
            }
        }
    });
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;

    #[test]
    fn preserves_the_native_signal_and_records_its_evidence() {
        const FIXTURE: &str = "PHI_TKC_TEST_SIGNAL_MARKER";
        if let Some(marker) = std::env::var_os(FIXTURE) {
            let no_core = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_CORE, &no_core) }, 0);
            install(Path::new(&marker)).unwrap();
            unsafe { libc::raise(libc::SIGABRT) };
            panic!("the crash signal should not return");
        }
        let root = tempfile::tempdir().unwrap();
        let marker = root.path().join("native-fault");
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "mobile_native_crash::tests::preserves_the_native_signal_and_records_its_evidence",
            ])
            .env(FIXTURE, &marker)
            .output()
            .unwrap();
        assert_eq!(run.status.signal(), Some(libc::SIGABRT));
        assert_eq!(std::fs::read(marker).unwrap(), [libc::SIGABRT as u8]);
    }
}
