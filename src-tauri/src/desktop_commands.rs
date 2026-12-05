//! IPC for desktop settings and diagnostics; mobile keeps its existing storage.
use crate::{desktop_diagnostics as diagnostics, desktop_storage as storage};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};
use tauri::ipc::InvokeError;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

fn frontend_setting(key: &str, value: &Value) -> bool {
    match key {
        "locale" | "outputPath" | "mainColor" | "bgColor" | "subColor" | "customBackground"
        | "serverHost" | "remoteRenderer" => value.is_string() || value.is_null(),
        "autoColorOnRefresh" | "remoteConnected" => value.is_boolean() || value.is_null(),
        "serverPort" => {
            value
                .as_u64()
                .is_some_and(|port| port <= u64::from(u16::MAX))
                || value.is_null()
        }
        "defaultRenderConfig" => value.is_object() || value.is_null(),
        _ => false,
    }
}

#[tauri::command]
pub(crate) fn desktop_load_settings(
    mut legacy: storage::Settings,
) -> Result<storage::Settings, InvokeError> {
    legacy.retain(|key, value| frontend_setting(key, value));
    let mut settings = storage::load_settings(Some(legacy)).map_err(InvokeError::from_anyhow)?;
    settings.retain(|key, value| frontend_setting(key, value));
    Ok(settings)
}

#[tauri::command]
pub(crate) fn desktop_write_settings(
    changes: BTreeMap<String, Option<Value>>,
) -> Result<(), InvokeError> {
    if changes
        .iter()
        .any(|(key, value)| !frontend_setting(key, value.as_ref().unwrap_or(&Value::Null)))
    {
        return Err(InvokeError::from(
            "Not a supported desktop setting or value type",
        ));
    }
    storage::write_settings(changes).map_err(InvokeError::from_anyhow)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LoggingStatus {
    enabled: bool,
    path: String,
    startup_error: Option<String>,
}

fn logging_status(path: std::path::PathBuf, startup_error: Option<String>) -> LoggingStatus {
    LoggingStatus {
        enabled: diagnostics::file_logging_enabled(),
        path: path.display().to_string(),
        startup_error,
    }
}

#[tauri::command]
pub(crate) fn desktop_logging_status() -> Result<LoggingStatus, InvokeError> {
    let path = diagnostics::log_path().map_err(|error| error.to_string())?;
    Ok(logging_status(path, diagnostics::startup_logging_error()))
}

#[tauri::command]
pub(crate) fn desktop_set_logging(enabled: bool) -> Result<LoggingStatus, InvokeError> {
    static CHANGE_LOGGING: Mutex<()> = Mutex::new(());
    let _guard = CHANGE_LOGGING
        .lock()
        .map_err(|_| "File logging settings are unavailable")?;
    let path = diagnostics::log_path().map_err(|error| error.to_string())?;
    let previous = diagnostics::file_logging_enabled();
    // Do not store a newly enabled preference if we can't open the requested path.
    diagnostics::set_file_logging(enabled).map_err(|error| error.to_string())?;
    if let Err(error) = storage::set_file_logging(enabled) {
        if let Err(rollback) = diagnostics::set_file_logging(previous) {
            log::warn!("Could not restore the previous file logging state: {rollback}");
        }
        return Err(InvokeError::from_anyhow(error));
    }
    if enabled && !previous {
        log::info!(
            "Phi-TKC {}: desktop file logging enabled",
            env!("CARGO_PKG_VERSION")
        );
    }
    Ok(logging_status(path, diagnostics::startup_logging_error()))
}

#[tauri::command]
pub(crate) fn desktop_report_ui_error(window: tauri::WebviewWindow, detail: String, fatal: bool) {
    static SHOWN: AtomicBool = AtomicBool::new(false);
    if window.label() != "main" {
        return;
    }
    let detail: String = detail.chars().take(8_000).collect();
    diagnostics::report_frontend_error(&detail);
    if fatal && !SHOWN.swap(true, Ordering::Relaxed) {
        let short_detail: String = detail.chars().take(1_600).collect();
        window
            .dialog()
            .message(format!(
                "The Phi-TKC interface could not start.\nPhi-TKC 界面无法启动。\n\n{short_detail}"
            ))
            .parent(&window)
            .title("Phi-TKC")
            .kind(MessageDialogKind::Error)
            .show(|_| {});
    }
}
