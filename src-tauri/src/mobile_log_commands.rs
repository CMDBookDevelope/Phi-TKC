//! Mobile diagnostics commands. Run file IO and synchronous native calls off the UI thread.
use crate::mobile_diagnostics as diagnostics;
use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_chart_picker::ChartPicker;

static READY: tokio::sync::OnceCell<Result<(), String>> = tokio::sync::OnceCell::const_new();

fn initialize(app: AppHandle) -> Result<(), String> {
    let private = app
        .path()
        .app_local_data_dir()
        .map_err(|e| e.to_string())?
        .join("mobile-diagnostics");
    // Match the roots used by the native share file validators: Context.cacheDir
    // on Android and the sandbox Library/Caches folder on Apple mobile.
    #[cfg(target_os = "android")]
    let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    #[cfg(target_os = "ios")]
    let cache = app.path().cache_dir().map_err(|e| e.to_string())?;
    #[cfg(target_os = "android")]
    let previous = diagnostics::previous_session_identity(&private).and_then(|(pid, started)| {
        match app
            .state::<ChartPicker<tauri::Wry>>()
            .previous_exit_reason(pid, started)
        {
            Ok(Some(info)) if info.crashed || info.interrupted => {
                let detail = diagnostics::ExitDetails {
                    cause: info.cause,
                    reason: info.reason,
                    status: info.status,
                    timestamp_ms: info.timestamp_ms,
                    description: info.description,
                    trace: info.trace,
                };
                Some(if info.crashed {
                    diagnostics::PreviousExit::Crash(detail)
                } else {
                    diagnostics::PreviousExit::Interrupted(detail)
                })
            }
            Ok(Some(_)) => Some(diagnostics::PreviousExit::NotCrash),
            Ok(None) => None,
            Err(error) => {
                log::warn!("Android exit history unavailable: {error}");
                None
            }
        }
    });
    #[cfg(target_os = "ios")]
    let previous = None;
    diagnostics::initialize(private, cache, previous)?;
    #[cfg(target_os = "ios")]
    if let Some(marker) = diagnostics::native_fatal_marker_path() {
        if let Err(error) = crate::mobile_native_crash::install(&marker) {
            log::warn!("Could not initialize the native crash marker: {error}");
        }
    }
    Ok(())
}

pub(crate) async fn prepare(app: AppHandle) -> Result<(), String> {
    READY
        .get_or_init(|| async move {
            let initialized = tokio::task::spawn_blocking(move || initialize(app))
                .await
                .map_err(|err| err.to_string())
                .and_then(|result| result);
            if let Err(error) = &initialized {
                log::warn!("Could not initialize mobile diagnostics: {error}");
            }
            initialized
        })
        .await
        .clone()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MobileLoggingStatus {
    enabled: bool,
    max_kb: u32,
    previous_crash: bool,
    startup_error: Option<String>,
}

fn status(startup_error: Option<String>) -> MobileLoggingStatus {
    MobileLoggingStatus {
        enabled: diagnostics::collection_enabled(),
        max_kb: diagnostics::max_kb(),
        previous_crash: diagnostics::has_previous_crash(),
        startup_error,
    }
}

#[tauri::command]
pub(crate) async fn mobile_logging_status(app: AppHandle) -> MobileLoggingStatus {
    status(prepare(app).await.err())
}

#[tauri::command]
pub(crate) async fn mobile_set_logging(
    app: AppHandle,
    enabled: bool,
) -> Result<MobileLoggingStatus, String> {
    prepare(app).await?;
    diagnostics::set_collection_enabled(enabled)?;
    Ok(status(None))
}

#[tauri::command]
pub(crate) async fn set_log_limit(app: AppHandle, max_kb: u32) -> Result<u32, String> {
    prepare(app).await?;
    diagnostics::set_max_kb(max_kb)
}

#[tauri::command]
pub(crate) async fn mobile_export_log(app: AppHandle, previous: bool) -> Result<(), String> {
    prepare(app.clone()).await?;
    tokio::task::spawn_blocking(move || {
        let path = if previous {
            diagnostics::export_previous()
        } else {
            diagnostics::export_current()
        }?;
        app.state::<ChartPicker<tauri::Wry>>()
            .share_log(&path)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn mobile_acknowledge_crash(app: AppHandle) -> Result<(), String> {
    prepare(app).await?;
    diagnostics::acknowledge_previous_crash()
}

#[tauri::command]
pub(crate) async fn mobile_report_ui_error(
    app: AppHandle,
    window: WebviewWindow,
    detail: String,
    fatal: bool,
) {
    if window.label() != "main" {
        return;
    }
    let detail: String = detail.chars().take(8_000).collect();
    if fatal {
        let _ = prepare(app).await;
        diagnostics::record_fatal(&format!("UI startup failed: {detail}"));
    } else {
        log::error!(target: "frontend", "{detail}");
    }
}
