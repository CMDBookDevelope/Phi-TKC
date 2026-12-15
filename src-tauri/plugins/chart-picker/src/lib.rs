#[cfg(any(target_os = "android", target_os = "ios"))]
use std::path::Path;

use tauri::{
    plugin::{Builder, TauriPlugin},
    Runtime,
};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_chart_picker);

#[cfg(any(target_os = "android", target_os = "ios"))]
pub struct ChartPicker<R: Runtime>(tauri::plugin::PluginHandle<R>);

#[cfg(target_os = "android")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidExitInfo {
    pub crashed: bool,
    #[serde(default)]
    pub interrupted: bool,
    pub cause: Option<String>,
    pub reason: Option<i32>,
    pub status: Option<i32>,
    pub timestamp_ms: Option<i64>,
    pub description: Option<String>,
    pub trace: Option<String>,
}

#[cfg(any(target_os = "android", target_os = "ios"))]
impl<R: Runtime> ChartPicker<R> {
    pub fn share_log(
        &self,
        path: impl AsRef<Path>,
    ) -> Result<(), tauri::plugin::mobile::PluginInvokeError> {
        self.0
            .run_mobile_plugin::<serde_json::Value>(
                "shareLog",
                serde_json::json!({
                    "path": path.as_ref().to_string_lossy()
                }),
            )
            .map(|_| ())
    }

    #[cfg(target_os = "android")]
    pub fn previous_exit_reason(
        &self,
        pid: i32,
        started_at_ms: i64,
    ) -> Result<Option<AndroidExitInfo>, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(serde::Deserialize)]
        struct Response {
            value: Option<AndroidExitInfo>,
        }
        self.0
            .run_mobile_plugin(
                "previousExitReason",
                serde_json::json!({
                    "pid": pid,
                    "startedAtMs": started_at_ms,
                }),
            )
            .map(|response: Response| response.value)
    }

    pub fn preview(
        &self,
        session: u64,
        width: u32,
        height: u32,
        show_fps: bool,
        color_space: &str,
    ) -> Result<(), tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin::<serde_json::Value>("preview", serde_json::json!({ "session": session, "width": width, "height": height, "showFps": show_fps, "colorSpace": color_space }))
            .map(|_| ())
    }

    #[cfg(target_os = "ios")]
    pub fn save_video(
        &self,
        path: &str,
    ) -> Result<PhotoSave, tauri::plugin::mobile::PluginInvokeError> {
        self.0
            .run_mobile_plugin("saveVideo", serde_json::json!({ "path": path }))
    }
    #[cfg(target_os = "android")]
    pub fn assets(
        &self,
        for_render: bool,
    ) -> Result<String, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(serde::Deserialize)]
        struct Response {
            path: String,
        }
        self.0
            .run_mobile_plugin::<Response>(
                "prepareAssets",
                serde_json::json!({ "saveVideo": for_render }),
            )
            .map(|response| response.path)
    }

    pub fn pick(&self) -> Result<Option<String>, tauri::plugin::mobile::PluginInvokeError> {
        self.pick_document("pick")
    }

    pub fn pick_video(&self) -> Result<Option<String>, tauri::plugin::mobile::PluginInvokeError> {
        self.pick_document("pickVideo")
    }

    #[cfg(target_os = "ios")]
    pub fn pick_resource_pack(&self) -> Result<Option<String>, tauri::plugin::mobile::PluginInvokeError> {
        self.pick_document("pickResourcePack")
    }

    fn pick_document(
        &self,
        command: &str,
    ) -> Result<Option<String>, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(serde::Deserialize)]
        struct Response {
            path: Option<String>,
        }
        self.0
            .run_mobile_plugin::<Response>(command, serde_json::json!({}))
            .map(|response| response.path)
    }

    pub fn pick_folder(&self) -> Result<Option<String>, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(serde::Deserialize)]
        struct Response {
            path: Option<String>,
        }
        self.0
            .run_mobile_plugin::<Response>("pickFolder", serde_json::json!({}))
            .map(|response| response.path)
    }
}

#[cfg(target_os = "ios")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoSave {
    pub saved: bool,
    pub asset_id: Option<String>,
    pub message: Option<String>,
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("chart-picker")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle =
                    _api.register_android_plugin("com.cnmdbook.chartpicker", "ChartPickerPlugin")?;
                _app.manage(ChartPicker(handle));
            }
            #[cfg(target_os = "ios")]
            {
                use tauri::Manager;
                let handle = _api.register_ios_plugin(init_plugin_chart_picker)?;
                _app.manage(ChartPicker(handle));
            }
            Ok(())
        })
        .build()
}
