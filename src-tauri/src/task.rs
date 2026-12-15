use crate::{
    common::output_dir,
    render::{IPCEvent, RenderParams},
    ASSET_PATH,
};
use anyhow::{Context, Result};
use chrono::Local;
use prpr::fs;
use serde::Serialize;
use std::{
    io::Write,
    ops::DerefMut,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tempfile::NamedTempFile;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    sync::{mpsc, Mutex},
    task::JoinHandle,
};
use tracing::{error, info};

#[cfg(any(target_os = "android", target_os = "ios", feature = "apple-render-check"))]
struct NativeCancelOnDrop(Arc<AtomicBool>);
#[cfg(any(target_os = "android", target_os = "ios", feature = "apple-render-check"))]
impl Drop for NativeCancelOnDrop {
    fn drop(&mut self) { self.0.store(true, Ordering::Relaxed); }
}

fn create_task_cover(cover_dir: Option<&Path>) -> Result<NamedTempFile> {
    if let Some(dir) = cover_dir {
        // Android's default /data/local/tmp is not writable by app UIDs. Use
        // the app's cache on mobile, recreating it if the OS evicted it.
        std::fs::create_dir_all(dir)
            .with_context(|| format!("Failed to create task cover directory {}", dir.display()))?;
        NamedTempFile::new_in(dir)
            .with_context(|| format!("Failed to create task cover in {}", dir.display()))
    } else {
        Ok(NamedTempFile::new()?)
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum TaskStatus {
    Pending,
    Loading,
    Mixing {
        #[serde(skip_serializing_if = "Option::is_none")]
        progress: Option<f32>,
    },
    Finalizing,
    Rendering {
        progress: f64,
        fps: u64,
        estimate: f64,
    },
    Done {
        duration: f64,
        average_fps: f64,
        output: String,
    },
    Canceled,
    Failed {
        error: String,
    },
}

pub struct Task {
    id: u32,
    name: String,
    charter: String,
    cover: NamedTempFile,
    output: PathBuf,

    params: RenderParams,
    status: Mutex<TaskStatus>,
    request_cancel: AtomicBool,
    last_fps_update: Mutex<Instant>,
}

impl Task {
    async fn new(
        id: u32,
        params: RenderParams,
        output_path: Option<PathBuf>,
        cover_dir: Option<&Path>,
    ) -> Result<Self> {
        #[cfg(any(target_os = "android", target_os = "ios", feature = "apple-render-check"))]
        let video = params.config.native_output_extension(!cfg!(target_os = "android")).map_err(anyhow::Error::msg)?;
        #[cfg(not(any(target_os = "android", target_os = "ios", feature = "apple-render-check")))]
        let video = params.config.output_extension().map_err(anyhow::Error::msg)?;
        let mut fs = fs::fs_from_file(&params.path)?;
        let info = fs::load_info(fs.deref_mut()).await?;
        let mut cover = create_task_cover(cover_dir)?;
        cover.write_all(&fs.load_file(&info.illustration).await?)?;

        let level: String = info
            .level
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_string();
        let safe_name: String = info
            .name
            .chars()
            .filter(|&it| it == '-' || it == '_' || it == ' ' || it.is_alphanumeric())
            .collect();
        let file_name = format!(
            "{} {safe_name}_{level}-{id}.{video}",
            Local::now().format("%Y-%m-%d %H-%M-%S%.3f")
        );

        let output = if let Some(path) = output_path {
            // The custom output directory comes from a free-text setting and may not
            // exist yet; create it instead of letting ffmpeg fail with a vague error.
            if !path.exists() {
                std::fs::create_dir_all(&path)?;
            } else if !path.is_dir() {
                anyhow::bail!("output path is not a directory: {}", path.display());
            }
            path.join(file_name)
        } else {
            output_dir()?.join(file_name)
        };

        Ok(Self {
            id,
            name: params.info.name.clone(),
            charter: params.info.charter.clone(),
            cover,
            output,

            params,
            status: Mutex::new(TaskStatus::Pending),
            request_cancel: AtomicBool::default(),
            last_fps_update: Mutex::new(Instant::now()),
        })
    }

    /// Android has no `fork`/`exec`, so the renderer runs in-process with the
    /// NDK MediaCodec/MediaMuxer pipeline (no ffmpeg). Progress is polled from
    /// atomic counters that the render thread updates.
    #[cfg(any(target_os = "android", target_os = "ios", feature = "apple-render-check"))]
    async fn run_mobile(&self) -> Result<()> {
        use crate::common::RenderProgress;
        #[cfg(target_os = "android")]
        use crate::android_render as native_render;
        #[cfg(any(target_os = "ios", feature = "apple-render-check"))]
        use crate::apple_render as native_render;

        if self.request_cancel.load(Ordering::Relaxed) {
            *self.status.lock().await = TaskStatus::Canceled;
            return Ok(());
        }
        *self.status.lock().await = TaskStatus::Loading;

        let output = Arc::new(crate::output_guard::OutputGuard::new(&self.output)?);
        let worker_output = Arc::clone(&output);
        let progress = Arc::new(std::sync::Mutex::new(RenderProgress::Preparing));
        let progress_out = Arc::clone(&progress);
        let cancel = Arc::new(AtomicBool::new(false));
        let _cancel_on_drop = NativeCancelOnDrop(Arc::clone(&cancel));
        let cancel_out = Arc::clone(&cancel);
        let request = native_render::RenderRequest {
            params: self.params.clone(),
            output_path: output.path().to_owned(),
            asset_dir: ASSET_PATH
                .get()
                .cloned()
                .unwrap_or_else(|| PathBuf::from("assets")),
            request_cancel: Some(cancel_out),
        };

        let finished = Arc::new(std::sync::Mutex::new(None::<Result<crate::common::RenderStats>>));
        let finished_out = Arc::clone(&finished);
        let runtime = tokio::runtime::Handle::current();
        let mut worker = Some(std::thread::Builder::new().name("native-render".into()).spawn(move || {
            // If the async task is aborted, this clone keeps staging alive until
            // native encoders have closed and the render thread really exits.
            let _output = worker_output;
            let _runtime = runtime.enter();
            let result = crate::mobile_diagnostics::catch_recoverable(std::panic::AssertUnwindSafe(|| {
                let _diagnostic = crate::mobile_diagnostics::RenderDiagnosticGuard::begin();
                let _graphics = loop {
                    if let Some(guard) = crate::common::NativeGraphicsGuard::try_acquire() {
                        break guard;
                    }
                    if request.request_cancel.as_ref().is_some_and(|cancel| cancel.load(Ordering::Relaxed)) {
                        anyhow::bail!("render canceled while waiting for the preview");
                    }
                    std::thread::sleep(Duration::from_millis(25));
                };
                native_render::run(request, move |value| {
                    if let Ok(mut progress) = progress_out.lock() {
                        *progress = value;
                    }
                })
            })).unwrap_or_else(|panic| {
                let message = panic.downcast_ref::<String>().map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied()).unwrap_or("unknown panic");
                Err(anyhow::anyhow!("Native renderer panicked: {message}"))
            });
            if let Ok(mut guard) = finished_out.lock() {
                *guard = Some(result);
            }
        })?);

        let mut encoding_start: Option<Instant> = None;
        loop {
            if self.request_cancel.load(Ordering::Relaxed) {
                cancel.store(true, Ordering::Relaxed);
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
            let phase = *progress.lock().unwrap_or_else(|error| error.into_inner());
            let done = finished.lock().ok().and_then(|mut guard| guard.take());
            if done.is_some() {
                // Publishing/cleanup must not race native thread teardown after
                // it stores the result. Join before exposing a terminal status.
                let handle = worker.take().context("native render worker is missing")?;
                tokio::task::spawn_blocking(move || handle.join().map_err(|_| anyhow::anyhow!("native render worker panicked"))).await??;
            }
            match done {
                Some(Ok(stats)) => {
                    // Serialize completion with cancel(). Once a complete video
                    // starts publishing, late cancellation cannot delete it.
                    let mut status = self.status.lock().await;
                    if self.request_cancel.load(Ordering::Relaxed) {
                        Arc::try_unwrap(output).map_err(|_| anyhow::anyhow!("native output is still in use"))?.cleanup()?;
                        *status = TaskStatus::Canceled;
                        return Ok(());
                    }
                    *status = TaskStatus::Finalizing;
                    output.commit()?;
                    let log = tokio::fs::read(output.path().with_extension("log"))
                        .await
                        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                        .unwrap_or_default();
                    Arc::try_unwrap(output).map_err(|_| anyhow::anyhow!("native output is still in use"))?.cleanup()?;
                    let name = self
                        .output
                        .file_name()
                        .map(|value| value.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "output.mp4".to_string());
                    let source = self.output.clone();
                    let published = tokio::task::spawn_blocking(move || -> Result<(String, String)> {
                        #[cfg(target_os = "android")]
                        { crate::android_uri::publish_video(&source, &name).map(|path| (path, String::new())) }
                        #[cfg(target_os = "ios")]
                        { let _ = name; let publication = crate::apple_platform::save_to_photos(&source); Ok((publication.target, publication.note)) }
                        #[cfg(all(not(any(target_os = "ios", target_os = "android")), feature = "apple-render-check"))]
                        { let _ = name; Ok((source.to_string_lossy().into_owned(), String::new())) }
                    })
                    .await
                    .unwrap_or_else(|error| Err(anyhow::anyhow!("publish task failed: {error}")));
                    let (target, mut photo_note) = match published {
                        Ok(target) => target,
                        Err(error) => {
                            *status = TaskStatus::Failed {
                                error: format!("无法保存到相册。原视频保留在：{}\n\n{error:#}\n\n{log}", self.output.display()),
                            };
                            return Ok(());
                        }
                    };
                    // Both platforms return a media URI only after successful
                    // publication. Photos failure returns the private path.
                    if PathBuf::from(&target) != self.output {
                        if let Err(error) = tokio::fs::remove_file(&self.output).await {
                            photo_note.push_str(&format!("\n相册已保存；应用内副本未能清理：{} ({error})", self.output.display()));
                        }
                    }
                    *status = TaskStatus::Done {
                        duration: stats.duration,
                        average_fps: stats.average_fps(),
                        output: format!("{log}\n\nSaved to: {target}\n{photo_note}"),
                    };
                    return Ok(());
                }
                Some(Err(error)) => {
                    let log = tokio::fs::read(output.path().with_extension("log"))
                        .await
                        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                        .unwrap_or_default();
                    Arc::try_unwrap(output).map_err(|_| anyhow::anyhow!("native output is still in use"))?.cleanup()?;
                    let mut status = self.status.lock().await;
                    if self.request_cancel.load(Ordering::Relaxed) {
                        *status = TaskStatus::Canceled;
                    } else {
                        *status = TaskStatus::Failed { error: format!("{error:#}\n\n{log}") };
                    }
                    return Ok(());
                }
                None => {
                    *self.status.lock().await = match phase {
                        RenderProgress::Preparing => TaskStatus::Loading,
                        RenderProgress::Mixing(fraction) => TaskStatus::Mixing { progress: Some(fraction.clamp(0., 1.)) },
                        RenderProgress::Finalizing => TaskStatus::Finalizing,
                        RenderProgress::Encoding { fraction, fps } => {
                            let value = f64::from(fraction).clamp(0., 1.);
                            let elapsed = encoding_start.get_or_insert_with(Instant::now).elapsed().as_secs_f64();
                            TaskStatus::Rendering {
                                progress: value,
                                fps: fps.max(0.).round() as u64,
                                estimate: if value > 0.01 { elapsed * (1. - value) / value } else { 0. },
                            }
                        }
                    };
                }
            }
        }
    }

    pub async fn run(&self) -> Result<()> {
        info!("Task #{} started ({})", self.id, self.params.path.display());

        // Android cannot spawn itself plus ffmpeg, so it renders in-process.
        #[cfg(any(target_os = "android", target_os = "ios", feature = "apple-render-check"))]
        return self.run_mobile().await;

        if self.request_cancel.load(Ordering::Relaxed) {
            *self.status.lock().await = TaskStatus::Canceled;
            return Ok(());
        }
        let output = crate::output_guard::OutputGuard::new(&self.output)?;
        let result = self.run_desktop(output.path()).await;
        let mut status = self.status.lock().await;
        match result {
            Ok(next) => {
                if self.request_cancel.load(Ordering::Relaxed) {
                    *status = TaskStatus::Canceled;
                } else {
                    if matches!(&next, TaskStatus::Done { .. }) {
                        output.commit()?;
                    }
                    *status = next;
                }
                output.cleanup()?;
                Ok(())
            }
            Err(error) => {
                output.cleanup()?;
                Err(error)
            }
        }
    }

    async fn run_desktop(&self, output: &Path) -> Result<TaskStatus> {
        // A task canceled while it was still queued must not spawn a renderer at all.
        if self.request_cancel.load(Ordering::Relaxed) {
            return Ok(TaskStatus::Canceled);
        }

        *self.status.lock().await = TaskStatus::Loading;

        let mut command = tokio::process::Command::new(std::env::current_exe()?);
        #[cfg(target_os = "windows")]
        command.creation_flags(0x08000000);
        let mut child = command
            .arg("render")
            .env("PHI_TKC_IPC", "1")
            .arg(ASSET_PATH.get().unwrap())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let mut stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let stderr_reader = tokio::spawn(crate::process_output::drain(child.stderr.take().unwrap()));

        let mut stop_sent = false;
        let stream_result: Result<(Option<f64>, u64, String)> = async {
        stdin
            .write_all(format!("{}\n", serde_json::to_string(&self.params)?).as_bytes())
            .await?;
        stdin
            .write_all(format!("{}\n", serde_json::to_string(output)?).as_bytes())
            .await?;
        stdin.flush().await?;

        let mut lines = BufReader::new(stdout).lines();
        // Non-JSON lines on stdout are the renderer's log records (they go through
        // `log`, which `init_colored_logger` sends to stdout). Collect them so the
        // task's output dialog shows the render log instead of dropping it.
        let mut child_log = String::new();
        let mut total = 0;
        let mut frame_count: u64 = 0;
        // A task can sit in the queue for minutes; measure FPS from when it actually
        // starts, and seed the estimate with the requested frame rate.
        *self.last_fps_update.lock().await = Instant::now();
        let mut last_fps: usize = self.params.config.fps as usize;
        let mut completed_duration = None;
        loop {
            // Log-only output can keep next_line ready forever. Check before
            // reading too, so cancellation never depends on an IPC event.
            if !stop_sent && self.request_cancel.load(Ordering::Relaxed) {
                let _ = crate::output_guard::request_stop(&mut stdin).await;
                stop_sent = true;
            }
            // If the renderer stalls (or emits no lines), a plain `next_line().await`
            // would make cancellation impossible. Wake up periodically to check the flag.
            let line = match tokio::time::timeout(Duration::from_millis(250), lines.next_line()).await {
                Ok(line) => line?,
                Err(_) => continue,
            };
            let Some(line) = line else { break };
            let Ok(event): Result<IPCEvent, _> = serde_json::from_str(line.trim()) else {
                if child_log.len() < (1 << 20) {
                    child_log.push_str(&line);
                    child_log.push('\n');
                }
                continue;
            };
            match event {
                IPCEvent::StartMixing => {
                    *self.status.lock().await = TaskStatus::Mixing { progress: None };
                }
                IPCEvent::PrepareEncoder => *self.status.lock().await = TaskStatus::Loading,
                IPCEvent::Finalizing => *self.status.lock().await = TaskStatus::Finalizing,
                IPCEvent::StartRender(total_frame) => {
                    *self.last_fps_update.lock().await = Instant::now();
                    *self.status.lock().await = TaskStatus::Rendering {
                        progress: 0.,
                        fps: 0,
                        estimate: 0.,
                    };
                    total = total_frame;
                }
                IPCEvent::Frame => {
                    frame_count += 1;
                    // Re-measure every 10 frames instead of once a second, so the
                    // displayed FPS and ETA react to speed changes much sooner.
                    if frame_count % 10 == 0 {
                        let now = Instant::now();
                        let mut last_update = self.last_fps_update.lock().await;
                        let elapsed = now.duration_since(*last_update).as_secs_f64();
                        if elapsed > 0.0 {
                            last_fps = (10.0 / elapsed) as usize;
                        }
                        *last_update = now;
                    }

                    let estimate =
                        total.saturating_sub(frame_count).max(1) as f64 / last_fps.max(1) as f64;
                    *self.status.lock().await = TaskStatus::Rendering {
                        progress: if total > 0 { (frame_count as f64 / total as f64).min(1.) } else { 0. },
                        fps: last_fps as u64,
                        estimate,
                    };
                }
                IPCEvent::EncoderFps(fps) => {
                    // Encoder-side FPS (frames actually written to the pipe); it is a
                    // better estimate than the render loop's frame counter when the
                    // encoder is the bottleneck.
                    let mut status = self.status.lock().await;
                    let next = match &*status {
                        TaskStatus::Rendering { progress, estimate, .. } => Some(TaskStatus::Rendering {
                            progress: *progress,
                            fps: fps.max(0.0) as u64,
                            estimate: *estimate,
                        }),
                        _ => None,
                    };
                    if let Some(next) = next {
                        *status = next;
                    }
                }
                IPCEvent::Done(duration) => {
                    // Continue draining stdout and stderr through process exit.
                    // A final frame or Done event does not prove muxing succeeded.
                    completed_duration = Some(duration);
                }
            }
            if !stop_sent && self.request_cancel.load(Ordering::Relaxed) {
                let _ = crate::output_guard::request_stop(&mut stdin).await;
                stop_sent = true;
            }
        }
        Ok((completed_duration, frame_count, child_log))
        }.await;
        if stream_result.is_err() && !stop_sent {
            let _ = crate::output_guard::request_stop(&mut stdin).await;
            stop_sent = true;
        }
        // Both waits run even if IPC failed: kill_on_drop alone only terminates
        // the renderer, not the encoder it owns, and does not join diagnostics.
        let exit_status = crate::output_guard::wait_for_renderer(&mut child, &mut stdin, &self.request_cancel, &mut stop_sent).await;
        let stderr = stderr_reader.await;
        let exit_status = exit_status?;
        let stderr = stderr??;
        if self.request_cancel.load(Ordering::Relaxed) {
            return Ok(TaskStatus::Canceled);
        }
        let (completed_duration, frame_count, child_log) = stream_result?;
        if !exit_status.success() {
            return Ok(TaskStatus::Failed {
                error: format!(
                    "Child process exited abnormally ({:?})\n\n[LOG]\n{}\n\n[STDERR]\n{}",
                    exit_status.code(),
                    child_log,
                    stderr
                ),
            });
        }

        Ok(match completed_duration {
            Some(duration) => TaskStatus::Done {
                duration,
                average_fps: crate::common::RenderStats { frames: frame_count, duration }.average_fps(),
                output: format!("[LOG]\n{child_log}\n\n[STDERR]\n{stderr}"),
            },
            None => TaskStatus::Failed {
                error: format!("The renderer exited without reporting completion\n\n[LOG]\n{child_log}\n\n[STDERR]\n{stderr}"),
            },
        })
    }

    pub async fn cancel(&self) {
        let status = self.status.lock().await;
        if !matches!(&*status, TaskStatus::Done { .. } | TaskStatus::Canceled | TaskStatus::Failed { .. }) {
            self.request_cancel.store(true, Ordering::Relaxed);
        }
    }

    pub async fn to_view(&self) -> TaskView {
        TaskView {
            id: self.id,
            name: self.name.clone(),
            charter: self.charter.clone(),
            composer: self.params.info.composer.clone(),
            illustrator: self.params.info.illustrator.clone(),
            level: self.params.info.level.clone(),
            output: self.output.clone(),
            path: self.params.path.display().to_string(),
            cover: self.cover.path().display().to_string(),
            status: self.status.lock().await.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct TaskView {
    id: u32,
    name: String,
    charter: String,
    composer: String,
    illustrator: String,
    level: String,
    output: PathBuf,
    path: String,
    cover: String,
    status: TaskStatus,
}

pub struct TaskQueue {
    sender: mpsc::UnboundedSender<Arc<Task>>,
    worker: JoinHandle<()>,

    tasks: Mutex<Vec<Arc<Task>>>,
    cover_dir: Option<PathBuf>,
    next_id: AtomicU64,
}
impl TaskQueue {
    pub fn new(cover_dir: Option<PathBuf>) -> Self {
        let (sender, mut receiver) = mpsc::unbounded_channel::<Arc<Task>>();
        let task = tokio::spawn(async move {
            while let Some(task) = receiver.recv().await {
                if let Err(err) = task.run().await {
                    error!("Failed to render: {err:?}");
                    *task.status.lock().await = TaskStatus::Failed {
                        error: format!("{err:?}"),
                    };
                }
            }
        });

        Self {
            sender,
            worker: task,

            tasks: Mutex::default(),
            cover_dir,
            next_id: AtomicU64::new(0),
        }
    }

    pub async fn post(&self, params: RenderParams, output_path: Option<PathBuf>) -> Result<u32> {
        let mut guard = self.tasks.lock().await;
        let id = u32::try_from(self.next_id.fetch_add(1, Ordering::Relaxed))
            .context("Task ID space exhausted")?;
        let task = Arc::new(Task::new(id, params, output_path, self.cover_dir.as_deref()).await?);
        guard.push(Arc::clone(&task));
        self.sender.send(task)?;

        Ok(id)
    }

    pub async fn tasks(&self) -> Vec<TaskView> {
        let guard = self.tasks.lock().await;
        let mut result = Vec::with_capacity(guard.capacity());
        for task in guard.iter() {
            result.push(task.to_view().await);
        }
        result.reverse();
        result
    }

    pub async fn cancel(&self, id: u32) {
        if let Some(task) = self.tasks.lock().await.iter().find(|task| task.id == id) {
            task.cancel().await;
        }
    }

    pub async fn remove_completed(&self, id: u32) -> Result<()> {
        let mut tasks = self.tasks.lock().await;
        let index = tasks
            .iter()
            .position(|task| task.id == id)
            .context("Task not found")?;
        let task = &tasks[index];
        let status = task.status.lock().await;
        if !matches!(
            &*status,
            TaskStatus::Done { .. } | TaskStatus::Canceled | TaskStatus::Failed { .. }
        ) {
            anyhow::bail!("Only completed tasks can be removed");
        }
        drop(status);
        tasks.remove(index);
        Ok(())
    }
}

impl Drop for TaskQueue {
    fn drop(&mut self) {
        // Do not abort run(): it would drop the output guard before detached
        // encoders finish. Detach the queue worker and let cooperative cancel
        // join renderers first; dropping sender then drains the canceled queue.
        if let Ok(tasks) = self.tasks.try_lock() {
            for task in tasks.iter() {
                task.request_cancel.store(true, Ordering::Relaxed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{create_task_cover, Task, TaskQueue, TaskStatus};
    use std::io::Write;
    use std::path::Path;
    use std::sync::Arc;

    fn write_test_chart(root: &Path) -> prpr::info::ChartInfo {
        let info = prpr::info::ChartInfo::default();
        std::fs::write(root.join("info.yml"), serde_yaml::to_string(&info).unwrap()).unwrap();
        std::fs::write(root.join(&info.illustration), b"cover").unwrap();
        std::fs::write(root.join(&info.chart), b"{}").unwrap();
        std::fs::write(root.join(&info.music), b"music").unwrap();
        info
    }

    async fn test_task(id: u32, root: &Path) -> Task {
        let info = write_test_chart(root);
        Task::new(
            id,
            crate::render::RenderParams {
                path: root.to_owned(),
                info,
                config: Default::default(),
            },
            Some(root.join("output")),
            Some(root),
        )
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn task_view_preserves_edited_metadata_and_completed_average() {
        let root = tempfile::tempdir().unwrap();
        let original = prpr::info::ChartInfo::default();
        std::fs::write(root.path().join("info.yml"), serde_yaml::to_string(&original).unwrap()).unwrap();
        std::fs::write(root.path().join(&original.illustration), b"cover").unwrap();
        std::fs::write(root.path().join(&original.chart), b"{}").unwrap();
        std::fs::write(root.path().join(&original.music), b"music").unwrap();
        let mut edited = original;
        edited.name = "Edited title".into();
        edited.charter = "Edited charter".into();
        edited.composer = "Edited composer".into();
        edited.illustrator = "Edited artist".into();
        edited.level = "AT Lv.17.5".into();
        let task = Task::new(0, crate::render::RenderParams {
            path: root.path().to_owned(), info: edited, config: Default::default(),
        }, Some(root.path().join("output")), Some(root.path())).await.unwrap();
        *task.status.lock().await = TaskStatus::Done {
            duration: 2.5,
            average_fps: crate::common::RenderStats { frames: 100, duration: 2.5 }.average_fps(),
            output: "complete".into(),
        };
        let view = serde_json::to_value(task.to_view().await).unwrap();
        assert_eq!(view["name"], "Edited title");
        assert_eq!(view["charter"], "Edited charter");
        assert_eq!(view["composer"], "Edited composer");
        assert_eq!(view["illustrator"], "Edited artist");
        assert_eq!(view["level"], "AT Lv.17.5");
        assert_eq!(view["status"]["average_fps"], 40.0);
        assert_eq!(view["status"]["duration"], 2.5);
    }

    #[tokio::test]
    async fn removing_finished_task_keeps_other_task_ids_stable() {
        let finished_root = tempfile::tempdir().unwrap();
        let pending_root = tempfile::tempdir().unwrap();
        let finished = Arc::new(test_task(7, finished_root.path()).await);
        let pending = Arc::new(test_task(8, pending_root.path()).await);
        *finished.status.lock().await = TaskStatus::Canceled;

        let queue = TaskQueue::new(None);
        queue.tasks.lock().await.extend([finished, pending]);

        assert!(queue.remove_completed(8).await.is_err());
        queue.remove_completed(7).await.unwrap();
        let remaining = queue.tasks.lock().await;
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, 8);
        drop(remaining);

        queue.cancel(8).await;
        assert!(queue.tasks.lock().await[0]
            .request_cancel
            .load(std::sync::atomic::Ordering::Relaxed));
    }

    #[tokio::test]
    async fn queued_cancel_preserves_existing_output_and_done_cancel_is_noop() {
        let root = tempfile::tempdir().unwrap();
        let task = test_task(9, root.path()).await;
        std::fs::write(&task.output, b"old successful output").unwrap();
        task.cancel().await;
        task.run().await.unwrap();
        assert!(matches!(&*task.status.lock().await, TaskStatus::Canceled));
        assert_eq!(std::fs::read(&task.output).unwrap(), b"old successful output");
        task.request_cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        *task.status.lock().await = TaskStatus::Done { duration: 1., average_fps: 30., output: "done".into() };
        task.cancel().await;
        task.cancel().await;
        assert!(!task.request_cancel.load(std::sync::atomic::Ordering::Relaxed));
        assert_eq!(std::fs::read(&task.output).unwrap(), b"old successful output");
    }

    #[test]
    fn private_cover_cache_is_created_and_files_are_cleaned_up() {
        let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
        let cache = root.path().join("cache/task-covers");
        let mut cover = create_task_cover(Some(&cache)).unwrap();
        let other = create_task_cover(Some(&cache)).unwrap();
        let path = cover.path().to_owned();
        assert_eq!(path.parent(), Some(cache.as_path()));
        assert_ne!(path, other.path());
        cover.write_all(b"chart cover").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"chart cover");
        drop(cover);
        assert!(!path.exists());
        drop(other);
        std::fs::remove_dir(&cache).unwrap();
        let restored = create_task_cover(Some(&cache)).unwrap();
        assert_eq!(restored.path().parent(), Some(cache.as_path()));
    }

    #[test]
    fn invalid_private_cache_does_not_fall_back_to_system_temp() {
        let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
        let cache = root.path().join("task-covers");
        std::fs::write(&cache, b"not a directory").unwrap();
        let error = create_task_cover(Some(&cache)).unwrap_err();
        assert!(error.to_string().contains("task cover directory"));
    }
}
