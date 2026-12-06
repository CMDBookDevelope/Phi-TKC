//! Shared formatting for terminal diagnostics, including early startup failures.
use colored::Colorize;
use log::Level;
use std::{io::Write, sync::Once};

static INIT: Once = Once::new();

/// Library INFO records describe rendering internals rather than task progress.
/// Reclassify them before filtering, so `RUST_LOG=debug` restores diagnostics.
fn terminal_level(level: Level, target: &str) -> Level {
    if level == Level::Info
        && ["prpr", "miniquad", "macroquad"].iter().any(|module| {
            target
                .strip_prefix(*module)
                .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with("::"))
        })
    {
        Level::Debug
    } else {
        level
    }
}

struct TerminalLogger {
    terminal: env_logger::Logger,
    #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
    desktop: bool,
}

impl log::Log for TerminalLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        let level = terminal_level(metadata.level(), metadata.target());
        self.terminal.enabled(
            &log::Metadata::builder()
                .level(level)
                .target(metadata.target())
                .build(),
        ) || self.file_level_enabled(level, metadata.target())
            || (cfg!(mobile)
                && level <= Level::Info
                && (level <= Level::Warn || !metadata.target().starts_with("symphonia")))
    }

    fn log(&self, record: &log::Record<'_>) {
        let level = terminal_level(record.level(), record.target());
        #[cfg(mobile)]
        if level <= Level::Info
            && (level <= Level::Warn || !record.target().starts_with("symphonia"))
        {
            let message = format!("{level} {}: {}", record.target(), record.args());
            #[cfg(target_os = "android")]
            crate::android_uri::debug_log(&message);
            #[cfg(target_os = "ios")]
            crate::apple_platform::debug_log(&message);
        }
        let terminal_record = log::Record::builder()
            .args(*record.args())
            .level(level)
            .target(record.target())
            .module_path(record.module_path())
            .file(record.file())
            .line(record.line())
            .build();
        self.terminal.log(&terminal_record);
        #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
        if self.file_level_enabled(level, record.target()) {
            crate::desktop_diagnostics::record(
                level,
                record.target(),
                *record.args(),
                !self.terminal.matches(&terminal_record),
            );
        }
    }

    fn flush(&self) {
        self.terminal.flush();
    }
}

impl TerminalLogger {
    #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
    fn file_level_enabled(&self, level: Level, target: &str) -> bool {
        self.desktop
            && level <= Level::Info
            && (level <= Level::Warn || !target.starts_with("symphonia"))
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    fn file_level_enabled(&self, _: Level, _: &str) -> bool {
        false
    }
}

pub fn prefix(level: Level) -> String {
    let (face, label) = match level {
        Level::Error => ("(｀皿´＃).", "ERROR!".red()),
        Level::Warn => ("(╬ Ò﹏Ó).", "WARN!".yellow()),
        Level::Info => ("(*・ω・)っ.", "INFO♪".cyan()),
        Level::Debug => ("≽^•⩊•^≼.", "DEBUG:".green()),
        Level::Trace => ("(◎_◎).", "TRACE~".magenta()),
    };
    format!(
        "{}{}{}",
        face.bright_black(),
        label.bold(),
        " ♡ ".bright_magenta()
    )
}

pub fn init() {
    INIT.call_once(|| {
        let mut builder =
            env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"));
        builder.filter(Some("symphonia"), log::LevelFilter::Warn);
        builder.target(env_logger::Target::Stdout);
        builder.format(|buf, record| {
            let prefix = prefix(record.level());
            // Errors, panic backtraces and help text can span several lines.
            for line in record.args().to_string().split('\n') {
                writeln!(buf, "{prefix}{line}")?;
            }
            Ok(())
        });
        let terminal = builder.build();
        let filter = terminal.filter();
        #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
        let desktop = crate::desktop_diagnostics::is_gui();
        let logger = TerminalLogger {
            terminal,
            #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
            desktop,
        };
        #[cfg(mobile)]
        let filter = filter.max(log::LevelFilter::Info);
        #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
        let filter = if desktop {
            filter.max(log::LevelFilter::Info)
        } else {
            filter
        };
        if log::set_boxed_logger(Box::new(logger)).is_ok() {
            log::set_max_level(filter);
        }
        std::panic::set_hook(Box::new(|panic| {
            log::error!("{panic}\n{}", std::backtrace::Backtrace::force_capture());
            #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
            if crate::desktop_diagnostics::is_gui() {
                // Keep the short panic reason after any backtrace sent to stderr.
                let message = panic.to_string();
                let reason = panic
                    .payload()
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| panic.payload().downcast_ref::<&str>().copied())
                    .unwrap_or(&message);
                crate::desktop_diagnostics::report_fatal(&message, reason);
            }
        }));
    });
}

pub fn clap_error(error: clap::Error) -> ! {
    let code = error.exit_code();
    if error.use_stderr() {
        log::error!("{}", error.render());
    } else {
        log::info!("{}", error.render());
    }
    std::process::exit(code);
}

/// Relay child records at their original severity, with one logger prefix.
pub fn relay(context: &str, line: &str, fallback: Level) {
    let (level, message) = match line.split_once(" ♡ ") {
        Some((head, message)) => {
            let level = if head.contains("ERROR!") {
                Level::Error
            } else if head.contains("WARN!") {
                Level::Warn
            } else if head.contains("INFO♪") {
                Level::Info
            } else if head.contains("DEBUG:") {
                Level::Debug
            } else if head.contains("TRACE~") {
                Level::Trace
            } else {
                fallback
            };
            (level, message.trim_start_matches("\x1b[0m"))
        }
        None => (fallback, line),
    };
    log::log!(level, "{context}: {message}");
}
