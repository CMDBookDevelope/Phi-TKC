// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use app_lib::render::{render_cli, CliArgs};
use clap::{CommandFactory, Parser};

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
use app_lib::desktop_diagnostics;

fn build_conf() -> macroquad::window::Conf {
    // Everything except the preview window is headless. The Vulkan backend now
    // builds a surface-less context (`VulkanContext::new_headless`), so the CLI
    // and the `render` subprocess never create an X11/Wayland window.
    let is_preview = std::env::args().skip(1).next().as_deref() == Some("preview");
    let rendering_backend = if cfg!(target_os = "macos")
        && is_preview
        && std::env::var_os("PRPR_PREVIEW_HDR").is_some()
    {
        macroquad::miniquad::conf::RenderingBackend::Metal
    } else {
        macroquad::miniquad::conf::RenderingBackend::Vulkan
    };
    macroquad::window::Conf {
        window_title: "Phi-TKC (GUI/CLI)".to_string(),
        window_width: 1920,
        window_height: 1440,
        headless: !is_preview,
        platform: macroquad::miniquad::conf::Platform {
            rendering_backend,
            swap_interval: is_preview.then_some(0),
            #[cfg(target_os = "linux")]
            linux_backend: if is_preview
                && std::env::var_os("PRPR_PREVIEW_HDR").is_some()
                && std::env::var_os("WAYLAND_DISPLAY").is_some()
            {
                macroquad::miniquad::conf::LinuxBackend::WaylandWithX11Fallback
            } else {
                macroquad::miniquad::conf::LinuxBackend::X11Only
            },
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Flags that mean "the user wanted the CLI". `--help`/`--version` are included so they
/// are not swallowed by the GUI fallback (previously `Phi-TKC --help` opened the GUI).
fn has_cli_intent(args: &[String]) -> bool {
    // The GUI process spawns itself with these internal subcommands; they are not CLI.
    if is_internal(args) {
        return false;
    }
    // Any `-`/`--` flag means the user wanted the CLI. macOS Finder passes
    // `-psn_...` when opening the .app, which must not be mistaken for a flag.
    args.iter()
        .any(|arg| arg.starts_with('-') && !arg.starts_with("-psn_"))
}

fn is_internal(args: &[String]) -> bool {
    matches!(
        args.first().map(String::as_str),
        Some("render" | "preview" | "server" | "--server")
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let (args, gui_worker) = match args.split_first() {
        Some((first, rest)) if first == desktop_diagnostics::GUI_WORKER_ARG => (rest, true),
        _ => (args.as_slice(), false),
    };
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    let args = args.as_slice();
    #[cfg(target_os = "macos")]
    if let Some((_, watchdog_args)) = args
        .split_first()
        .filter(|(arg, _)| arg.as_str() == desktop_diagnostics::WATCHDOG_ARG)
    {
        desktop_diagnostics::run_watchdog(watchdog_args);
        return;
    }

    let desktop_ui = !is_internal(args) && !has_cli_intent(args);
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    if desktop_ui && !gui_worker {
        desktop_diagnostics::supervise_gui(args);
    }
    #[cfg(target_os = "macos")]
    if desktop_ui {
        if let Err(error) = desktop_diagnostics::start_watchdog() {
            eprintln!("Phi-TKC: could not start the desktop watchdog: {error}");
        }
    }
    #[cfg(target_os = "windows")]
    if desktop_ui {
        desktop_diagnostics::suppress_system_crash_box();
    }
    #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
    if desktop_ui {
        desktop_diagnostics::init_gui();
    }

    #[cfg(windows)]
    unsafe {
        // Keep the GUI console hidden, but let CLI/server calls use their parent
        // terminal even though the release executable uses the Windows subsystem.
        if !desktop_ui {
            #[link(name = "kernel32")]
            extern "system" {
                fn AttachConsole(process_id: u32) -> i32;
                fn GetStdHandle(id: u32) -> *mut std::ffi::c_void;
                fn SetStdHandle(id: u32, handle: *mut std::ffi::c_void) -> i32;
                fn GetFileType(handle: *mut std::ffi::c_void) -> u32;
            }
            let handles = [(-10_i32) as u32, (-11_i32) as u32, (-12_i32) as u32]
                .map(|id| (id, GetStdHandle(id)));
            AttachConsole(u32::MAX);
            // Attaching can replace standard handles. Keep redirected files and
            // pipes intact, especially the render child's JSON IPC streams.
            for (id, handle) in handles {
                if matches!(GetFileType(handle), 1 | 3) {
                    SetStdHandle(id, handle);
                }
            }
        }
    }
    app_lib::logger::init();
    // Handle help/version before macroquad/miniquad initializes: its startup prints
    // GL_VERSION and the renderer name to stdout, which would corrupt CLI output.

    // `Phi-TKC server ...` / `Phi-TKC --server ...` must not initialise miniquad: it is a pure HTTP process
    // that spawns the existing `render` child for each job.
    if matches!(args.first().map(String::as_str), Some("server" | "--server")) {
        // Drop the `server` / `--server` token: ServerArgs only describes its own flags.
        let mut argv: Vec<String> = std::env::args().collect();
        if argv.len() > 1 {
            argv.remove(1);
        }
        let server_args = app_lib::server::ServerArgs::try_parse_from(argv)
            .unwrap_or_else(|error| app_lib::logger::clap_error(error));
        let rt = match tokio::runtime::Runtime::new() {
            Ok(rt) => rt,
            Err(err) => {
                log::error!("cannot start the runtime: {err:?}");
                std::process::exit(1);
            }
        };
        if let Err(err) = rt.block_on(app_lib::server::run(server_args)) {
            log::error!("server error: {err:?}");
            std::process::exit(1);
        }
        return;
    }

    if args == ["--encoder-diagnostics"] {
        if let Err(error) = app_lib::render::print_encoder_diagnostics() {
            eprintln!("Encoder diagnostics failed: {error:#}");
            std::process::exit(1);
        }
        return;
    }
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        log::info!("{}", CliArgs::command().render_help());
        return;
    }
    if args.iter().any(|arg| arg == "-V" || arg == "--version") {
        log::info!("{}", CliArgs::command().render_version().trim_end());
        return;
    }

    // Parse before creating the window: a typo like `--dark` must produce a clap
    // error (exit 2) even on a machine without a display, instead of failing inside
    // miniquad's X11/Wayland init.
    let cli_args = if has_cli_intent(args) {
        match CliArgs::try_parse() {
            Ok(args) => Some(args),
            Err(e) => app_lib::logger::clap_error(e),
        }
    } else {
        None
    };

    macroquad::Window::from_config(build_conf(), async move {
        let result = match cli_args {
            Some(cli_args) => {
                // A separate runtime: rendering blocks on tokio and must not share
                // the GUI's runtime.
                let rt = match tokio::runtime::Runtime::new() {
                    Ok(rt) => rt,
                    Err(err) => {
                        log::error!("cannot start the runtime: {err:?}");
                        std::process::exit(1);
                    }
                };
                rt.block_on(render_cli(cli_args))
            }
            // GUI mode.
            None => app_lib::run().await,
        };
        if let Err(err) = result {
            // A failed CLI render must exit non-zero for scripts; macroquad's attribute
            // macro used to ignore the returned Result and exit with status 0.
            log::error!("Error: {err:?}");
            #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
            if desktop_ui {
                desktop_diagnostics::exit_fatal(&format!("{err:#}"));
            }
            std::process::exit(1);
        }
    });
    #[cfg(target_os = "macos")]
    if desktop_ui {
        desktop_diagnostics::mark_expected_exit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_gui_launches_use_desktop_diagnostics() {
        for (argv, gui) in [
            (&[][..], true),
            (&["-psn_1234"][..], true),
            (&["--help"][..], false),
            (&["--encoder-diagnostics"][..], false),
            (&["-i", "chart.zip"][..], false),
            (&["server", "--port", "1234"][..], false),
            (&["--server", "--port", "1234"][..], false),
            (&["render", "assets"][..], false),
            (&["preview", "assets"][..], false),
        ] {
            let args: Vec<String> = argv.iter().map(|arg| (*arg).to_owned()).collect();
            assert_eq!(
                !is_internal(&args) && !has_cli_intent(&args),
                gui,
                "{argv:?}"
            );
        }
    }
}
