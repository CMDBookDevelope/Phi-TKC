//! Phone-facing render server: `phi-tkc server --host 0.0.0.0 --port 6787`.
//!
//! Runs an HTTP API plus a small WebUI (`/` and `/render`) so an Android/iOS device
//! on the same network can upload a chart and let this machine render it. The server
//! process itself never touches the GPU: every job is handed to the existing
//! `current_exe render` child pipeline (the same one the GUI task queue uses), which
//! is what owns the Vulkan context.

use anyhow::{ensure, Context, Result};
use axum::{
    body::{Body, Bytes},
    extract::{
        multipart::MultipartError,
        ws::{Message, WebSocket, WebSocketUpgrade},
        DefaultBodyLimit, FromRequest, Multipart, Path as UrlPath, Query, Request, State,
    },
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use clap::Parser;
use futures::{future::BoxFuture, Stream, StreamExt};
use prpr::{fs, info::ChartInfo};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    future::{Future, IntoFuture},
    io::{self, Read, Seek},
    ops::DerefMut,
    path::{Path, PathBuf},
    pin::Pin,
    process::Stdio,
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        Arc,
    },
    task::Poll,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tempfile::TempDir;
use tokio::{
    io::{
        AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncSeekExt, AsyncWrite, AsyncWriteExt,
        BufReader, ReadBuf,
    },
    sync::{broadcast, Mutex, OwnedSemaphorePermit, Semaphore},
    task::JoinSet,
};
use tokio_util::{io::ReaderStream, sync::CancellationToken};

use crate::{
    render::{IPCEvent, RenderConfig, RenderParams},
    server_auth::Auth,
};

const WEBUI: &str = include_str!("server_webui.html");
const WEBUI_OPTIONS_JS: &str = include_str!("server_webui_options.js");
/// The desktop stylesheet is served as-is so the WebUI shares the PC UI's glass
/// classes, colour variables, scrollbars and transitions instead of re-implementing
/// them. `include_str!` keeps the single-file server binary self-contained.
const WEBUI_CSS: &str = concat!(
    include_str!("../../src/assets/main.css"),
    "\n",
    include_str!("../../src/components/categoryWheel.css"),
);
const THEME_COLOR_JS: &str = include_str!("../../src/themeColor.js");
const LOGO_PNG: &[u8] = include_bytes!("../../public/phi-tklogo.png");
const MIB: u64 = 1024 * 1024;
const MAX_UPLOAD: usize = (256 * MIB) as usize;
const MAX_PARTS: usize = 64;
const MAX_HEADERS: usize = 32 * 1024;
const BODY_CHUNK: usize = 16 * 1024;
const UPLOAD_TIME: Duration = Duration::from_secs(90);
const MAX_ADMITTED: u32 = 2; // including uploads, validation, queued jobs and renderer
const MAX_CONNECTIONS: usize = 64;
const STALLED_WRITE: Duration = Duration::from_secs(15);
const MAX_SOCKETS: u32 = 12;
const MAX_DOWNLOADS: usize = 4;
const DOWNLOAD_TIME: Duration = Duration::from_secs(180);
const MAX_COMPLETED: usize = 12;
const COMPLETED_TTL: Duration = Duration::from_secs(60 * 60);
const RETAINED_MIB: u32 = 2048; // includes evicted videos with a live download
const MAX_OUTPUT: u64 = 1536 * MIB;
const MAX_WORK: u64 = 2048 * MIB; // output plus renderer/encoder scratch space
const MIN_FREE: u64 = 384 * MIB;
const RENDER_TIME: Duration = Duration::from_secs(30 * 60);
const MAX_RENDER_FRAMES: u64 = 120_000;
const CANCEL_GRACE: Duration = Duration::from_secs(5);

#[derive(Parser, Debug, Clone)]
#[command(
    name = "phi-tkc server",
    about = "Serve the phone render WebUI + JSON API",
    long_about = "Starts an HTTP server so Android/iOS clients can upload charts and \
                  let this machine render them.\n\n\
                  The default host only accepts local connections; pass \
                  `--host 0.0.0.0` to reach it from a phone on the same network. \
                  Set PHI_TKC_SERVER_TOKEN (8–256 non-space \
                  printable ASCII characters), or use the generated 16-character token in the startup log."
)]
pub struct ServerArgs {
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,
    #[arg(long, default_value_t = 6787)]
    pub port: u16,
    /// Assets folder; auto-detected (exe dir, /usr/lib/ptkc-assets) when empty.
    #[arg(long, default_value = "")]
    pub assets: String,
    /// Prevent changing the access token from the WebUI.
    #[arg(long)]
    pub disable_token_change: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct JobView {
    id: String,
    name: String,
    charter: String,
    composer: String,
    illustrator: String,
    level: String,
    status: &'static str,
    progress: f64,
    fps: u64,
    eta: f64,
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    download: Option<String>,
    created_at: u64,
    /// Seconds the render took; only present once the job is `done`.
    #[serde(skip_serializing_if = "Option::is_none")]
    duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    average_fps: Option<f64>,
}

struct Job {
    view: JobView,
    cancel: CancellationToken,
    finished: Option<Instant>,
    artifact: Option<Arc<Artifact>>,
}

/// Hold the reservation even after expiry until all readers close the file.
struct Artifact {
    output: PathBuf,
    _directory: TempDir,
    _space: OwnedSemaphorePermit,
    _root: Arc<TempDir>,
}

/// JSON body the app posts in the `params` multipart field: the whole
/// `RenderParams` minus the local chart path.
#[derive(serde::Deserialize)]
struct PostedParams {
    info: ChartInfo,
    config: RenderConfig,
}

type Jobs = HashMap<String, Job>;

#[derive(Clone)]
struct AppState {
    jobs: Arc<Mutex<Jobs>>,
    tasks: Arc<std::sync::Mutex<JoinSet<()>>>,
    events: broadcast::Sender<String>,
    root: Arc<TempDir>,
    admitted: Arc<Semaphore>,
    renderer: Arc<Semaphore>,
    retained: Arc<Semaphore>,
    sockets: Arc<Semaphore>,
    downloads: Arc<Semaphore>,
    stop: CancellationToken,
    assets: PathBuf,
    capabilities: Arc<tokio::sync::OnceCell<Result<Capabilities, ()>>>,
    audio_formats: Arc<tokio::sync::OnceCell<Vec<&'static str>>>,
    allow_token_change: bool,
    server_id: String,
}

impl AppState {
    fn new(assets: PathBuf, stop: CancellationToken) -> io::Result<Self> {
        let (events, _) = broadcast::channel(8);
        Ok(Self {
            jobs: Arc::default(),
            tasks: Arc::default(),
            events,
            // No predictable persistent parent shared by different server runs.
            root: Arc::new(
                tempfile::Builder::new()
                    .prefix("phi-tkc-server-")
                    .tempdir()?,
            ),
            admitted: Arc::new(Semaphore::new(MAX_ADMITTED as usize)),
            renderer: Arc::new(Semaphore::new(1)),
            retained: Arc::new(Semaphore::new(RETAINED_MIB as usize)),
            sockets: Arc::new(Semaphore::new(MAX_SOCKETS as usize)),
            downloads: Arc::new(Semaphore::new(MAX_DOWNLOADS)),
            stop,
            assets,
            capabilities: Arc::default(),
            audio_formats: Arc::default(),
            allow_token_change: true,
            server_id: format!(
                "{}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos(),
                next_id()
            ),
        })
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub running: bool,
    pub host: String,
    pub connect_host: String,
    pub port: u16,
    pub server_id: Option<String>,
    pub auth_required: bool,
}

struct Managed {
    host: String,
    address: std::net::SocketAddr,
    server_id: String,
    auth: Auth,
    stop: CancellationToken,
}

static MANAGED: std::sync::OnceLock<std::sync::Mutex<Option<Managed>>> = std::sync::OnceLock::new();

fn managed() -> &'static std::sync::Mutex<Option<Managed>> {
    MANAGED.get_or_init(|| std::sync::Mutex::new(None))
}

/// Binds before spawning so a startup error can be shown by the GUI.
pub async fn start_managed(
    host: String,
    port: u16,
    access_token: Option<String>,
) -> Result<ServerStatus> {
    let listener = tokio::net::TcpListener::bind((host.as_str(), port))
        .await
        .with_context(|| format!("cannot bind {host}:{port}"))?;
    let address = listener.local_addr()?;
    let auth = Auth::new(match access_token {
        Some(value) if !value.is_empty() => Some(value),
        _ => configured_token()?,
    })?;
    let stop = CancellationToken::new();
    let state = AppState::new(resolve_assets(""), stop.clone())?;
    let app = build_app(&state, &auth);
    let mut managed = managed().lock().unwrap();
    ensure!(managed.is_none(), "server is already running or stopping");
    let status = ServerStatus {
        running: true,
        host: host.clone(),
        connect_host: connect_ip(address.ip()).to_string(),
        port: address.port(),
        server_id: Some(state.server_id.clone()),
        auth_required: true,
    };
    *managed = Some(Managed {
        host,
        address,
        server_id: state.server_id.clone(),
        auth,
        stop,
    });
    tokio::spawn(async move {
        if let Err(error) = serve(listener, app, state).await {
            log::error!("[server] {error:#}");
        }
        *self::managed().lock().unwrap() = None;
    });
    Ok(status)
}

/// Request shutdown without blocking the GUI thread. The slot is retained until
/// all connections, upload validation and renderer processes have been drained.
pub fn stop_managed() -> bool {
    let slot = managed().lock().unwrap();
    match slot.as_ref() {
        Some(server) if !server.stop.is_cancelled() => {
            server.stop.cancel();
            true
        }
        _ => false,
    }
}

pub fn managed_status() -> ServerStatus {
    match managed().lock().unwrap().as_ref() {
        Some(server) => ServerStatus {
            running: !server.stop.is_cancelled(),
            host: server.host.clone(),
            connect_host: connect_ip(server.address.ip()).to_string(),
            port: server.address.port(),
            server_id: Some(server.server_id.clone()),
            auth_required: true,
        },
        None => ServerStatus {
            running: false,
            host: "127.0.0.1".to_string(),
            connect_host: "127.0.0.1".to_string(),
            port: 6787,
            server_id: None,
            auth_required: false,
        },
    }
}

fn connect_ip(address: std::net::IpAddr) -> std::net::IpAddr {
    match address {
        std::net::IpAddr::V4(ip) if ip.is_unspecified() => std::net::Ipv4Addr::LOCALHOST.into(),
        std::net::IpAddr::V6(ip) if ip.is_unspecified() => std::net::Ipv6Addr::LOCALHOST.into(),
        ip => ip,
    }
}

/// Resolve a managed credential only for the matching live server's exact local
/// endpoint. The caller must disable HTTP redirects on credentialed requests.
pub(crate) fn managed_access_token(server_id: &str, base: &reqwest::Url) -> Option<String> {
    let slot = managed().lock().unwrap();
    let server = slot.as_ref()?;
    let expected = connect_ip(server.address.ip());
    let actual = base
        .host_str()?
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<std::net::IpAddr>()
        .ok()?;
    (server.server_id == server_id
        && !server.stop.is_cancelled()
        && base.scheme() == "http"
        && base.port_or_known_default() == Some(server.address.port())
        && base.username().is_empty()
        && base.password().is_none()
        && actual == expected)
        .then(|| server.auth.access_token())
}

fn configured_token() -> Result<Option<String>> {
    match std::env::var("PHI_TKC_SERVER_TOKEN") {
        Ok(token) => Ok(Some(token)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => {
            anyhow::bail!("PHI_TKC_SERVER_TOKEN must be printable ASCII")
        }
    }
}

/// CLI entry: Ctrl+C (and TERM on Unix) uses the same drain path as the GUI.
pub async fn run(args: ServerArgs) -> Result<()> {
    crate::logger::init();
    let token = configured_token()?;
    let addr = format!("{}:{}", args.host, args.port);
    let listener = tokio::net::TcpListener::bind((args.host.as_str(), args.port))
        .await
        .with_context(|| format!("cannot bind {addr}"))?;
    let address = listener.local_addr()?;
    let auth = Auth::new(token)?;
    let stop = CancellationToken::new();
    let mut state = AppState::new(resolve_assets(&args.assets), stop.clone())?;
    state.allow_token_change = !args.disable_token_change;
    let app = build_app(&state, &auth);
    log::info!("Phi-TKC render server listening on http://{address}/");
    let signals = tokio::spawn(async move {
        #[cfg(unix)]
        {
            if let Ok(mut term) =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            {
                tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = term.recv() => {} }
            } else {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
        #[cfg(not(unix))]
        let _ = tokio::signal::ctrl_c().await;
        stop.cancel();
    });
    let result = serve(listener, app, state).await;
    signals.abort();
    let _ = signals.await;
    result
}

fn build_app(state: &AppState, auth: &Auth) -> Router {
    let app = Router::new()
        .route("/", get(webui))
        .route("/webui.css", get(webui_css))
        .route("/theme-color.js", get(theme_color_js))
        .route("/phi-tklogo.png", get(logo))
        .route("/webui-options.js", get(webui_options_js))
        .route("/api/capabilities", get(capabilities))
        .route("/api/status", get(status))
        .route("/api/jobs", get(list_jobs))
        .route(
            "/api/render",
            post(upload).layer(DefaultBodyLimit::max(MAX_UPLOAD)),
        )
        .route("/api/jobs/{id}", get(get_job))
        .route("/api/jobs/{id}/download", get(download))
        .route("/api/jobs/{id}/cancel", post(cancel))
        .route("/render", get(ws))
        .with_state(state.clone());
    auth.protect(app, state.allow_token_change)
}

async fn serve(listener: tokio::net::TcpListener, app: Router, state: AppState) -> Result<()> {
    let hard_stop = CancellationToken::new();
    let ticker = tokio::spawn(maintain(state.clone()));
    let mut http = Box::pin(
        axum::serve(
            BoundedListener {
                listener,
                hard_stop: hard_stop.clone(),
                connections: Arc::new(Semaphore::new(MAX_CONNECTIONS)),
            },
            app,
        )
        .with_graceful_shutdown(state.stop.clone().cancelled_owned())
        .into_future(),
    );
    let result = tokio::select! {
        result = &mut http => result,
        _ = state.stop.cancelled() => {
            tokio::select! {
                result = &mut http => result,
                _ = tokio::time::sleep(Duration::from_secs(2)) => {
                    // A client may stop reading a buffered response. Don't
                    // let Hyper's graceful drain wait for that socket forever.
                    hard_stop.cancel();
                    http.await
                }
            }
        }
    };
    state.stop.cancel();
    hard_stop.cancel();
    ticker.await?;
    // After HTTP is drained no request can admit more jobs or WebSockets.
    let mut tasks = std::mem::take(&mut *state.tasks.lock().unwrap());
    while let Some(result) = tasks.join_next().await {
        if let Err(error) = result {
            log::error!("[server] renderer task: {error}");
        }
    }
    let _admitted = state
        .admitted
        .clone()
        .acquire_many_owned(MAX_ADMITTED)
        .await?;
    let _sockets = state
        .sockets
        .clone()
        .acquire_many_owned(MAX_SOCKETS)
        .await?;
    state.jobs.lock().await.clear();
    result?;
    Ok(())
}

async fn maintain(st: AppState) {
    let mut interval = tokio::time::interval(Duration::from_millis(500));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            _ = st.stop.cancelled() => return,
            _ = interval.tick() => {}
        }
        let mut jobs = st.jobs.lock().await;
        reap_jobs(&mut jobs, Instant::now());
        if st.events.receiver_count() != 0 {
            let mut views: Vec<_> = jobs.values().map(|job| job.view.clone()).collect();
            views.sort_by_key(|job| std::cmp::Reverse(job.created_at));
            let payload = serde_json::json!({ "type": "jobs", "jobs": views }).to_string();
            let _ = st.events.send(payload);
        }
        let mut tasks = st.tasks.lock().unwrap();
        while let Some(result) = tasks.try_join_next() {
            if let Err(error) = result {
                log::error!("[server] renderer task: {error}");
            }
        }
    }
}

fn reap_jobs(jobs: &mut Jobs, now: Instant) {
    jobs.retain(|_, job| {
        job.finished
            .map_or(true, |at| now.saturating_duration_since(at) < COMPLETED_TTL)
    });
    while jobs.values().filter(|job| job.finished.is_some()).count() > MAX_COMPLETED {
        let Some(id) = oldest_finished(jobs, false) else {
            break;
        };
        jobs.remove(&id);
    }
}

fn oldest_finished(jobs: &Jobs, artifacts_only: bool) -> Option<String> {
    jobs.iter()
        .filter(|(_, job)| !artifacts_only || job.artifact.is_some())
        .filter_map(|(id, job)| job.finished.map(|at| (at, id)))
        .min()
        .map(|(_, id)| id.clone())
}

struct BoundedListener {
    listener: tokio::net::TcpListener,
    hard_stop: CancellationToken,
    connections: Arc<Semaphore>,
}

struct Connection {
    stream: tokio::net::TcpStream,
    hard_stop: BoxFuture<'static, ()>,
    stalled_write: Option<Pin<Box<tokio::time::Sleep>>>,
    _permit: OwnedSemaphorePermit,
}

impl axum::serve::Listener for BoundedListener {
    type Io = Connection;
    type Addr = std::net::SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        let permit = self
            .connections
            .clone()
            .acquire_owned()
            .await
            .expect("connection limiter isn't closed");
        let (stream, addr) = axum::serve::Listener::accept(&mut self.listener).await;
        (
            Connection {
                stream,
                hard_stop: Box::pin(self.hard_stop.clone().cancelled_owned()),
                stalled_write: None,
                _permit: permit,
            },
            addr,
        )
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.listener.local_addr()
    }
}

impl Connection {
    fn poll_stop(&mut self, cx: &mut std::task::Context<'_>) -> io::Result<()> {
        if self.hard_stop.as_mut().poll(cx).is_ready() {
            Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "server is stopping",
            ))
        } else {
            Ok(())
        }
    }
    fn watch_write<T>(
        &mut self,
        result: Poll<io::Result<T>>,
        cx: &mut std::task::Context<'_>,
    ) -> Poll<io::Result<T>> {
        if result.is_ready() {
            self.stalled_write = None;
        } else if self
            .stalled_write
            .get_or_insert_with(|| Box::pin(tokio::time::sleep(STALLED_WRITE)))
            .as_mut()
            .poll(cx)
            .is_ready()
        {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "client stopped reading",
            )));
        }
        result
    }
}

impl AsyncRead for Connection {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        self.poll_stop(cx)?;
        Pin::new(&mut self.stream).poll_read(cx, buf)
    }
}

impl AsyncWrite for Connection {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.poll_stop(cx)?;
        let write = Pin::new(&mut self.stream).poll_write(cx, buf);
        self.watch_write(write, cx)
    }
    fn poll_flush(
        mut self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> Poll<io::Result<()>> {
        self.poll_stop(cx)?;
        let flush = Pin::new(&mut self.stream).poll_flush(cx);
        self.watch_write(flush, cx)
    }
    fn poll_shutdown(
        mut self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

/// Resolve the renderer's asset folder.
///
/// The documented install location is `/usr/lib/ptkc-assets`; a `cargo build`
/// binary keeps them next to the executable. An unrelated `assets` directory
/// next to the binary (common on developer machines) must not win: a folder
/// without `ending.mp3` makes every job die with "Couldn't load file
/// /usr/bin/assets/ending.mp3", so candidates are validated first.
fn resolve_assets(arg: &str) -> PathBuf {
    let is_assets_dir = |path: &Path| path.join("ending.mp3").is_file();
    let exe_assets = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("assets")));

    // An explicit --assets wins as long as it is a real directory.
    let explicit = PathBuf::from(arg);
    if arg != "/usr/lib/ptkc-assets" && !arg.trim().is_empty() && explicit.is_dir() {
        return explicit;
    }

    let mut candidates = vec![
        exe_assets.unwrap_or_default(),
        PathBuf::from("/usr/lib/ptkc-assets"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"),
    ];
    candidates.retain(|path| !path.as_os_str().is_empty());
    candidates
        .iter()
        .find(|path| is_assets_dir(path))
        .or_else(|| candidates.iter().find(|path| path.is_dir()))
        .cloned()
        .unwrap_or_else(|| PathBuf::from("/usr/lib/ptkc-assets"))
}

async fn webui(State(state): State<AppState>) -> Html<String> {
    let token_control = if state.allow_token_change {
        r#"<a class="btn ghost" href="/settings/token">修改访问令牌</a>"#
    } else {
        r#"<button class="btn ghost" type="button" disabled>修改访问令牌</button><span class="hint">服务器已禁用网页令牌修改</span>"#
    };
    Html(WEBUI.replace("%%TOKEN_CHANGE_CONTROL%%", token_control))
}

async fn webui_css() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        WEBUI_CSS,
    )
}

async fn webui_options_js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        WEBUI_OPTIONS_JS,
    )
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Capabilities {
    encoders: HashMap<String, Vec<String>>,
    sample_counts: Vec<u32>,
    audio_formats: Vec<&'static str>,
}

async fn server_audio_formats(state: &AppState) -> &[&'static str] {
    state.audio_formats.get_or_init(|| async {
        tokio::task::spawn_blocking(crate::render::webui_audio_formats)
            .await
            .unwrap_or_default()
    }).await
}

async fn capabilities(State(state): State<AppState>) -> Response {
    // Share discovery between browser tabs. The operation has no user-supplied
    // arguments, and the resulting probe is stable for this server process.
    let audio_formats = server_audio_formats(&state).await;
    let result = state
        .capabilities
        .get_or_init(|| async {
            let audio_formats = audio_formats.to_vec();
            tokio::task::spawn_blocking(move || -> anyhow::Result<Capabilities> {
                Ok(Capabilities {
                    audio_formats,
                    encoders: crate::render::webui_encoder_availability()?,
                    sample_counts: crate::gpu_info::query()
                        .map(|support| support.counts)
                        .unwrap_or_else(|_| vec![1]),
                })
            })
            .await
            .map_err(|error| {
                log::warn!("[server] capability worker stopped: {error}");
            })?
            .map_err(|error| {
                log::warn!("[server] could not discover WebUI encoders: {error:#}");
            })
        })
        .await;
    match result {
        Ok(options) => Json(options).into_response(),
        Err(()) => (
            StatusCode::SERVICE_UNAVAILABLE,
            "encoder capabilities unavailable",
        )
            .into_response(),
    }
}

async fn logo() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "image/png")], LOGO_PNG)
}

async fn theme_color_js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        THEME_COLOR_JS,
    )
}

/// Live job snapshots for the mobile app (`ws://<host>/render`).
async fn ws(
    upgrade: WebSocketUpgrade,
    State(st): State<AppState>,
    session: Option<axum::Extension<crate::server_auth::WebSession>>,
) -> Response {
    let Ok(permit) = st.sockets.clone().try_acquire_owned() else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "too many WebSocket connections",
        )
            .into_response();
    };
    if st.stop.is_cancelled() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    upgrade
        .max_frame_size(4096)
        .max_message_size(8192)
        .max_write_buffer_size(1024 * 1024)
        .on_upgrade(move |socket| {
            ws_loop(
                socket,
                st.events.subscribe(),
                st.stop,
                permit,
                session.map(|value| value.0),
            )
        })
}

async fn ws_loop(
    mut socket: WebSocket,
    mut events: broadcast::Receiver<String>,
    stop: CancellationToken,
    _permit: OwnedSemaphorePermit,
    session: Option<crate::server_auth::WebSession>,
) {
    loop {
        tokio::select! {
            biased;
            _ = stop.cancelled() => {
                let _ = tokio::time::timeout(Duration::from_millis(250), socket.send(Message::Close(None))).await;
                break;
            }
            event = events.recv() => match event {
                Ok(text) => {
                    if session.as_ref().is_some_and(|session| !session.valid()) {
                        let _ = tokio::time::timeout(Duration::from_millis(250), socket.send(Message::Close(None))).await;
                        break;
                    }
                    if !matches!(tokio::time::timeout(Duration::from_secs(1), socket.send(Message::Text(text.into()))).await, Ok(Ok(()))) {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            },
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                _ => {}
            },
        }
    }
}

async fn status(State(st): State<AppState>) -> Json<serde_json::Value> {
    let audio_formats = server_audio_formats(&st).await;
    let jobs = st.jobs.lock().await;
    let running = jobs
        .values()
        .any(|job| matches!(job.view.status, "running" | "mixing"));
    let queued = jobs
        .values()
        .filter(|job| job.view.status == "queued")
        .count();
    Json(serde_json::json!({
        "name": "Phi-TKC",
        "version": env!("CARGO_PKG_VERSION"),
        "serverId": st.server_id,
        "audioFormats": audio_formats,
        "busy": running,
        "queued": queued,
        "jobs": jobs.len(),
        // Surfaced in the WebUI settings page: the first thing to check when a
        // render fails with "Couldn't load file .../ending.mp3".
        "assets": st.assets.display().to_string(),
    }))
}

async fn list_jobs(State(st): State<AppState>) -> Json<Vec<JobView>> {
    let jobs = st.jobs.lock().await;
    let mut out: Vec<_> = jobs.values().map(|job| job.view.clone()).collect();
    out.sort_by_key(|job| std::cmp::Reverse(job.created_at));
    Json(out)
}

async fn get_job(State(st): State<AppState>, UrlPath(id): UrlPath<String>) -> Response {
    let jobs = st.jobs.lock().await;
    match jobs.get(&id) {
        Some(job) => Json(job.view.clone()).into_response(),
        None => (StatusCode::NOT_FOUND, "job not found").into_response(),
    }
}

async fn cancel(State(st): State<AppState>, UrlPath(id): UrlPath<String>) -> Response {
    let jobs = st.jobs.lock().await;
    match jobs.get(&id) {
        Some(job) => {
            if job.finished.is_none() {
                job.cancel.cancel();
            }
            StatusCode::NO_CONTENT.into_response()
        }
        None => (StatusCode::NOT_FOUND, "job not found").into_response(),
    }
}

#[derive(serde::Deserialize)]
struct DownloadQuery {
    /// `?inline=1` streams the file for in-page playback instead of forcing a
    /// download (the WebUI player uses this). Kept as a string because the UI
    /// sends `1`, not `true`.
    inline: Option<String>,
}

impl DownloadQuery {
    fn is_inline(&self) -> bool {
        matches!(
            self.inline.as_deref(),
            Some("1") | Some("true") | Some("yes")
        )
    }
}

/// Parse `Range: bytes=start-end`. Returns `None` for absent/unsupported
/// ranges, in which case the whole file is served.
fn parse_range(value: &str, total: u64) -> Option<(u64, u64)> {
    let spec = value.trim().strip_prefix("bytes=")?;
    let (start, end) = spec.split_once('-')?;
    let start: u64 = start.trim().parse().ok()?;
    let end: u64 = if end.trim().is_empty() {
        total.saturating_sub(1)
    } else {
        end.trim().parse().ok()?
    };
    if start > end || start >= total {
        return None;
    }
    Some((start, end.min(total - 1)))
}

fn artifact_content_type(output: &Path) -> &'static str {
    match output.extension() {
        Some(ext) if ext.eq_ignore_ascii_case("mov") => "video/quicktime",
        Some(ext) if ext.eq_ignore_ascii_case("mp4") => "video/mp4",
        _ => "application/octet-stream",
    }
}

async fn download(
    State(st): State<AppState>,
    UrlPath(id): UrlPath<String>,
    Query(query): Query<DownloadQuery>,
    headers: HeaderMap,
) -> Response {
    let Ok(permit) = st.downloads.clone().try_acquire_owned() else {
        return (StatusCode::SERVICE_UNAVAILABLE, "too many downloads").into_response();
    };
    let artifact = {
        let jobs = st.jobs.lock().await;
        match jobs.get(&id).and_then(|job| job.artifact.clone()) {
            Some(artifact) => artifact,
            None => return (StatusCode::NOT_FOUND, "job not ready").into_response(),
        }
    };
    let output = &artifact.output;
    let Ok(mut file) = tokio::fs::File::open(output).await else {
        return (StatusCode::NOT_FOUND, "output missing").into_response();
    };
    let Ok(meta) = file.metadata().await else {
        return (StatusCode::NOT_FOUND, "output missing").into_response();
    };
    let total = meta.len();
    let name = output
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("output.mp4");
    // Use the actual container MIME for both inline and attachment responses.
    let inline = query.is_inline();
    let content_type = artifact_content_type(output);
    let disposition = if inline {
        format!("inline; filename=\"{name}\"")
    } else {
        format!("attachment; filename=\"{name}\"")
    };
    let range = headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| parse_range(value, total));

    let builder = Response::builder()
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_DISPOSITION, disposition)
        .header(header::ACCEPT_RANGES, "bytes");

    if let Some((start, end)) = range {
        if file.seek(std::io::SeekFrom::Start(start)).await.is_err() {
            return (StatusCode::INTERNAL_SERVER_ERROR, "seek failed").into_response();
        }
        let len = end - start + 1;
        return builder
            .status(StatusCode::PARTIAL_CONTENT)
            .header(
                header::CONTENT_RANGE,
                format!("bytes {start}-{end}/{total}"),
            )
            .header(header::CONTENT_LENGTH, len)
            .body(download_body(file.take(len), artifact, permit, st.stop))
            .unwrap();
    }

    builder
        .header(header::CONTENT_LENGTH, total)
        .body(download_body(file, artifact, permit, st.stop))
        .unwrap()
}

fn download_body(
    file: impl AsyncRead + Unpin + Send + 'static,
    artifact: Arc<Artifact>,
    permit: OwnedSemaphorePermit,
    stop: CancellationToken,
) -> Body {
    let deadline = tokio::time::Instant::now() + DOWNLOAD_TIME;
    Body::from_stream(futures::stream::unfold(
        (ReaderStream::new(file), artifact, permit, stop),
        move |mut state| async move {
            let next = tokio::select! {
                biased;
                _ = state.3.cancelled() => None,
                next = tokio::time::timeout_at(deadline, state.0.next()) => next.ok().flatten(),
            };
            next.map(|chunk| (chunk, state))
        },
    ))
}

type UploadError = (StatusCode, &'static str);
type UploadResult<T> = std::result::Result<T, UploadError>;
const BAD_MULTIPART: UploadError = (StatusCode::BAD_REQUEST, "invalid multipart upload");
const TOO_LARGE: UploadError = (
    StatusCode::PAYLOAD_TOO_LARGE,
    "upload exceeds a size or count limit",
);
const TIMEOUT: UploadError = (StatusCode::REQUEST_TIMEOUT, "upload deadline expired");
const STOPPING: UploadError = (StatusCode::SERVICE_UNAVAILABLE, "server is stopping");
const LOW_SPACE: UploadError = (
    StatusCode::INSUFFICIENT_STORAGE,
    "not enough free disk space",
);

#[derive(Default)]
struct BodyLimits {
    // While next_field searches for a boundary or header terminator, multer
    // doesn't emit chunks. Bound that search as well as file bytes. At most
    // one additional BODY_CHUNK can already be buffered by the parser.
    framing_left: AtomicUsize,
    hit: AtomicBool,
}

fn guarded_upload_body(body: Body, limits: Arc<BodyLimits>) -> Body {
    let mut body = Box::pin(body.into_data_stream());
    let mut chunk = Bytes::new();
    let mut received = 0usize;
    let mut yield_once = false;
    let mut finished = false;
    Body::from_stream(futures::stream::poll_fn(move |cx| {
        if finished {
            return Poll::Ready(None);
        }
        // Multer eagerly polls its source until Pending. Yield between bounded
        // chunks so it cannot copy a fast stream into its internal buffer.
        if yield_once {
            yield_once = false;
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        if chunk.is_empty() {
            match body.as_mut().poll_next(cx) {
                Poll::Ready(Some(Ok(bytes))) if bytes.is_empty() => {
                    cx.waker().wake_by_ref();
                    return Poll::Pending;
                }
                Poll::Ready(Some(Ok(bytes))) if bytes.len() <= MAX_UPLOAD - received => {
                    received += bytes.len();
                    chunk = bytes;
                }
                Poll::Ready(Some(Ok(_))) => {
                    limits.hit.store(true, Ordering::Relaxed);
                    finished = true;
                    return Poll::Ready(Some(Err(io::Error::other("multipart body too large"))));
                }
                Poll::Ready(Some(Err(error))) => {
                    finished = true;
                    return Poll::Ready(Some(Err(io::Error::other(error))));
                }
                Poll::Ready(None) => {
                    finished = true;
                    return Poll::Ready(None);
                }
                Poll::Pending => return Poll::Pending,
            }
        }
        let len = chunk.len().min(BODY_CHUNK);
        let left = limits.framing_left.load(Ordering::Relaxed);
        if left != usize::MAX {
            if len > left {
                limits.hit.store(true, Ordering::Relaxed);
                finished = true;
                return Poll::Ready(Some(Err(io::Error::other("multipart headers too large"))));
            }
            limits.framing_left.store(left - len, Ordering::Relaxed);
        }
        yield_once = true;
        Poll::Ready(Some(Ok(chunk.split_to(len))))
    }))
}

fn multipart_error(error: MultipartError, limits: &BodyLimits) -> UploadError {
    if limits.hit.load(Ordering::Relaxed) || error.status() == StatusCode::PAYLOAD_TOO_LARGE {
        TOO_LARGE
    } else {
        BAD_MULTIPART
    }
}

#[derive(Default)]
struct UploadParts {
    chart: Option<PathBuf>,
    respack: Option<PathBuf>,
    avatar: Option<PathBuf>,
    background: Option<PathBuf>,
    fields: HashMap<String, String>,
}

struct Draft {
    parts: UploadParts,
    input: TempDir,
    _permit: OwnedSemaphorePermit,
    root: Arc<TempDir>,
}

fn file_part(name: &str) -> Option<(&'static str, u64)> {
    match name {
        "file" => Some(("chart.zip", 128 * MIB)),
        "respack" => Some(("respack.zip", 48 * MIB)),
        "avatar" => Some(("avatar.img", 8 * MIB)),
        "backgroundVideo" => Some(("background.video", 192 * MIB)),
        _ => None,
    }
}

fn text_part(name: &str) -> Option<usize> {
    match name {
        "params" => Some(32 * 1024),
        "resolution" | "fps" | "bitrate-control" | "bitrate" | "crf" | "no-hw-accel" | "codec"
        | "encoder" | "preset" | "format" | "ffmpeg-thread" | "target-audio" | "audio-format"
        | "audio-bit" | "audio-delay-frames" | "combo" | "name" | "rks" | "watermark" | "bar"
        | "score-aim" | "ui-above-ba" | "rhythm-analysis" | "rhythm-tap" | "rhythm-drag"
        | "rhythm-hold" | "rhythm-flick" | "rhythm-speed" | "chart-debug" | "flid-x"
        | "chart-ratio" | "background" | "speed" | "note-scale" | "volume-music" | "volume-sfx"
        | "fxaa" | "no-particle" | "no-effect" | "no-double-hint" | "aggressive" | "hand-split"
        | "sample-count" | "load" | "result" | "ending" | "ui" | "hide-ui" | "dim" => Some(1024),
        _ => None,
    }
}

async fn receive_parts(
    mut multipart: Multipart,
    dir: &Path,
    limits: &BodyLimits,
) -> UploadResult<UploadParts> {
    let mut parts = UploadParts::default();
    let mut seen = HashSet::new();
    let mut check_space = 0;
    loop {
        limits.framing_left.store(MAX_HEADERS, Ordering::Relaxed);
        let Some(mut field) = multipart
            .next_field()
            .await
            .map_err(|e| multipart_error(e, limits))?
        else {
            break;
        };
        limits.framing_left.store(usize::MAX, Ordering::Relaxed);
        if seen.len() >= MAX_PARTS {
            return Err(TOO_LARGE);
        }
        let name = field
            .name()
            .filter(|name| name.len() <= 32)
            .ok_or(BAD_MULTIPART)?
            .to_owned();
        if !seen.insert(name.clone()) {
            return Err((StatusCode::BAD_REQUEST, "duplicate multipart part"));
        }
        if let Some((filename, max_size)) = file_part(&name) {
            // Never use a client filename as a local path, even for the suffix.
            let path = dir.join(filename);
            let mut file = None;
            let mut size = 0u64;
            while let Some(chunk) = field
                .chunk()
                .await
                .map_err(|e| multipart_error(e, limits))?
            {
                if chunk.is_empty() {
                    continue;
                }
                size += chunk.len() as u64;
                if size > max_size {
                    return Err(TOO_LARGE);
                }
                if check_space <= chunk.len() {
                    if !has_free_space(dir, MIN_FREE) {
                        return Err(LOW_SPACE);
                    }
                    check_space = (8 * MIB) as usize;
                }
                check_space -= chunk.len();
                // Small writes to this local private temp directory are synchronous
                // so cancellation can't leave a detached write or open handle
                // racing TempDir deletion, particularly on Windows.
                if file.is_none() {
                    file = Some(std::fs::File::create_new(&path).map_err(upload_io_error)?);
                }
                io::Write::write_all(file.as_mut().unwrap(), &chunk).map_err(upload_io_error)?;
            }
            if size == 0 {
                continue;
            } // The WebUI includes empty optional file inputs.
            match name.as_str() {
                "file" => parts.chart = Some(path),
                "respack" => parts.respack = Some(path),
                "avatar" => parts.avatar = Some(path),
                "backgroundVideo" => parts.background = Some(path),
                _ => unreachable!(),
            }
        } else {
            let limit =
                text_part(&name).ok_or((StatusCode::BAD_REQUEST, "unknown multipart field"))?;
            if field.file_name().is_some() {
                return Err(BAD_MULTIPART);
            }
            let mut data = Vec::new();
            while let Some(chunk) = field
                .chunk()
                .await
                .map_err(|e| multipart_error(e, limits))?
            {
                if chunk.len() > limit - data.len() {
                    return Err(TOO_LARGE);
                }
                data.extend_from_slice(&chunk);
            }
            parts
                .fields
                .insert(name, String::from_utf8(data).map_err(|_| BAD_MULTIPART)?);
        }
    }
    if parts.chart.is_none() {
        return Err((StatusCode::BAD_REQUEST, "missing `file` part"));
    }
    Ok(parts)
}

fn has_free_space(dir: &Path, bytes: u64) -> bool {
    fs4::available_space(dir).is_ok_and(|space| space >= bytes)
}

fn upload_io_error(error: io::Error) -> UploadError {
    log::warn!("[server] could not store upload: {error}");
    (StatusCode::INSUFFICIENT_STORAGE, "could not store upload")
}

async fn upload(State(st): State<AppState>, request: Request) -> Response {
    let mut response = match accept_upload(st, request).await {
        Ok(id) => (StatusCode::ACCEPTED, Json(serde_json::json!({ "id": id }))).into_response(),
        Err(error) => error.into_response(),
    };
    // Rejected uploads and multipart epilogues can leave an unread request
    // body. Close this HTTP/1 connection instead of trying to drain it.
    response.headers_mut().insert(
        header::CONNECTION,
        axum::http::HeaderValue::from_static("close"),
    );
    response
}

async fn accept_upload(st: AppState, request: Request) -> UploadResult<String> {
    if st.stop.is_cancelled() {
        return Err(STOPPING);
    }
    let permit = st.admitted.clone().try_acquire_owned().map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "server queue is full; try again later",
        )
    })?;
    if request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|n| n.to_str().ok())
        .and_then(|n| n.parse::<usize>().ok())
        .is_some_and(|n| n > MAX_UPLOAD)
    {
        return Err(TOO_LARGE);
    }
    if request
        .headers()
        .get(header::CONTENT_TYPE)
        .map_or(true, |v| v.as_bytes().len() > 256)
    {
        return Err(BAD_MULTIPART);
    }
    if !has_free_space(st.root.path(), MIN_FREE + MAX_UPLOAD as u64) {
        return Err(LOW_SPACE);
    }
    let deadline = tokio::time::Instant::now() + UPLOAD_TIME;
    let id = next_id();
    let limits = Arc::new(BodyLimits::default());
    let request = request.map(|body| guarded_upload_body(body, limits.clone()));
    let multipart = Multipart::from_request(request, &st)
        .await
        .map_err(|_| BAD_MULTIPART)?;
    let input = tempfile::Builder::new()
        .prefix("upload-")
        .tempdir_in(st.root.path())
        .map_err(upload_io_error)?;
    let parts = tokio::select! {
        biased;
        _ = st.stop.cancelled() => return Err(STOPPING),
        parts = tokio::time::timeout_at(deadline, receive_parts(multipart, input.path(), &limits)) => parts.map_err(|_| TIMEOUT)??,
    };
    let draft = Draft {
        parts,
        input,
        _permit: permit,
        root: st.root.clone(),
    };
    let mut config = match draft.parts.fields.get("params") {
        Some(text) => serde_json::from_str::<PostedParams>(text)
            .map(|posted| (posted.config, Some(posted.info)))
            .map_err(|_| (StatusCode::BAD_REQUEST, "invalid `params` JSON"))?,
        None => (build_config(&draft.parts.fields), None),
    };
    configure_upload_paths(&mut config.0, &draft.parts)?;
    validate_config(&config.0).map_err(|reason| (StatusCode::BAD_REQUEST, reason))?;
    let audio = config.0.requested_audio_format().map_err(|reason| (StatusCode::BAD_REQUEST, reason))?;
    if let Some(format) = audio.lossless_name() {
        if !server_audio_formats(&st).await.contains(&format) {
            return Err((StatusCode::BAD_REQUEST, "requested lossless audio format is unavailable on this server"));
        }
    }
    // Keep the admission permit and the directory with the blocking operation:
    // an HTTP disconnect or timeout can't clean a ZIP while it is being read,
    // or allow unbounded detached validation operations.
    let stop = st.stop.child_token();
    let _cancel_validation = stop.clone().drop_guard();
    let runtime = tokio::runtime::Handle::current();
    let validation = tokio::task::spawn_blocking(move || {
        let entries = validate_archives(&draft.parts, &stop, deadline.into_std())?;
        let mut chart = fs::fs_from_file(draft.parts.chart.as_ref().unwrap())?;
        let mut info = runtime.block_on(fs::load_info(chart.deref_mut()))?;
        ensure!(
            safe_archive_name(&info.chart)
                && safe_archive_name(&info.music)
                && safe_archive_name(&info.illustration),
            "unsafe chart paths"
        );
        ensure!(
            entries
                .get(&info.chart)
                .is_some_and(|&(n, _)| (1..=MAX_CHART_DOC).contains(&n))
                && entries.get(&info.music).is_some_and(|&(n, _)| n > 0)
                && entries.get(&info.illustration).is_some_and(|&(n, _)| n > 0),
            "missing or oversized chart media"
        );
        if let Some(posted) = config.1.take() {
            // Archive paths and non-editable chart internals stay authoritative.
            info.name = posted.name;
            info.level = posted.level;
            info.charter = posted.charter;
            info.composer = posted.composer;
            info.illustrator = posted.illustrator;
            info.background_dim = posted.background_dim;
            info.tip = posted.tip;
            info.hold_partial_cover = posted.hold_partial_cover;
        } else if let Some(dim) = draft
            .parts
            .fields
            .get("dim")
            .and_then(|v| v.parse::<f32>().ok())
        {
            if dim > 0.0 {
                info.background_dim = dim.clamp(0.0, 100.0) / 100.0;
            }
        }
        validate_info(&mut info);
        Ok::<_, anyhow::Error>((draft, info, config.0))
    });
    let result = tokio::select! {
        biased;
        _ = st.stop.cancelled() => return Err(STOPPING),
        result = tokio::time::timeout_at(deadline, validation) => result.map_err(|_| TIMEOUT)?
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "chart validation worker failed"))?,
    };
    let (draft, info, config) = result.map_err(|error| {
        log::debug!("[server] rejected upload archive: {error:#}");
        if Instant::now() >= deadline.into_std() {
            TIMEOUT
        } else {
            (
                StatusCode::BAD_REQUEST,
                "invalid or unsupported chart/resource archive or media",
            )
        }
    })?;

    let cancel = st.stop.child_token();
    let mut jobs = st.jobs.lock().await;
    if st.stop.is_cancelled() {
        return Err(STOPPING);
    }
    let view = JobView {
        id: id.clone(),
        name: info.name.clone(),
        charter: info.charter.clone(),
        composer: info.composer.clone(),
        illustrator: info.illustrator.clone(),
        level: info.level.clone(),
        status: "queued",
        progress: 0.0,
        fps: 0,
        eta: 0.0,
        error: None,
        download: None,
        created_at: now_secs(),
        duration: None,
        average_fps: None,
    };
    jobs.insert(
        id.clone(),
        Job {
            view,
            cancel: cancel.clone(),
            finished: None,
            artifact: None,
        },
    );
    let id_for_run = id.clone();
    let state = st.clone();
    st.tasks.lock().unwrap().spawn(async move {
        run_job(state, id_for_run, draft, config, info, cancel).await;
    });
    Ok(id)
}

fn configure_upload_paths(config: &mut RenderConfig, parts: &UploadParts) -> UploadResult<()> {
    let owned = |path: &Option<PathBuf>| {
        path.as_ref()
            .map(|p| {
                p.to_str().map(str::to_owned).ok_or((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cannot encode upload path",
                ))
            })
            .transpose()
    };
    config.res_pack_path = owned(&parts.respack)?;
    config.player_avatar = owned(&parts.avatar)?;
    config.background_video = owned(&parts.background)?;
    if config.background_mode.eq_ignore_ascii_case("video") && config.background_video.is_none() {
        return Err((StatusCode::BAD_REQUEST, "missing background video upload"));
    }
    Ok(())
}

fn build_config(fields: &HashMap<String, String>) -> RenderConfig {
    let text = |key: &str| {
        fields
            .get(key)
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    };
    let flag = |key: &str, default: bool| match text(key) {
        Some(v) => matches!(v.to_ascii_lowercase().as_str(), "true" | "1" | "on" | "yes"),
        None => default,
    };
    let number = |key: &str| text(key).and_then(|v| v.parse::<f32>().ok());

    // Defaults mirror `render_cli` so a job submitted from the WebUI renders exactly
    // like `Phi-TKC -i ... -o ...` with the same flags.
    let mut config = RenderConfig::default();
    if let Some((w, h)) = text("resolution").and_then(|res| {
        let (w, h) = res.split_once(['x', 'X'])?;
        Some((w.parse().ok()?, h.parse().ok()?))
    }) {
        config.resolution = (w, h);
    }
    if let Some(fps) = number("fps") {
        config.fps = fps as u32;
    }
    config.bitrate_control = text("bitrate-control")
        .unwrap_or("CRF")
        .to_ascii_uppercase();
    if text("bitrate").is_some_and(|rate| rate.ends_with(['k', 'K', 'm', 'M'])) {
        config.bitrate_control = "CBR".to_owned();
    }
    config.bitrate = text("bitrate")
        .map(str::to_owned)
        .unwrap_or_else(|| text("crf").unwrap_or("20").to_owned());
    config.hardware_accel = !flag("no-hw-accel", false);
    config.video_codec = text("codec").unwrap_or("h264").to_owned();
    config.encoder = text("encoder").unwrap_or("auto").to_owned();
    config.ffmpeg_preset = text("preset").unwrap_or("medium").to_owned();
    config.video = text("format")
        .map(|format| format.eq_ignore_ascii_case("mov"))
        .unwrap_or(false);
    config.ffmpeg_thread = flag("ffmpeg-thread", false);

    config.target_audio = number("target-audio").map(|v| v as u32).unwrap_or(48000);
    config.audio_format = text("audio-format").unwrap_or("flac").to_owned();
    config.audio_bit = text("audio-bit").map(|v| v.parse::<u32>().unwrap_or(0));
    config.audio_delay_frames = number("audio-delay-frames").map(|v| v as i32).unwrap_or(0);

    config.combo = text("combo").unwrap_or("AUTOPLAY").to_owned();
    config.player_name = text("name").unwrap_or("").to_owned();
    config.player_rks = number("rks").unwrap_or(6.16);
    config.watermark = text("watermark").unwrap_or("").to_owned();
    config.bar = flag("bar", false);
    config.score_aim = flag("score-aim", false);
    config.block_area_ui = flag("ui-above-ba", false);
    config.rhythm_analysis = flag("rhythm-analysis", false);
    config.rhythm_tap = flag("rhythm-tap", true);
    config.rhythm_drag = flag("rhythm-drag", false);
    config.rhythm_hold = flag("rhythm-hold", true);
    config.rhythm_flick = flag("rhythm-flick", false);
    config.rhythm_speed = text("rhythm-speed")
        .map(|value| value.parse::<f32>().unwrap_or(f32::NAN))
        .unwrap_or(1.0);
    if let Some((tw, th)) = text("rhythm-target-resolution").and_then(|res| {
        let (w, h) = res.split_once(['x', 'X'])?;
        Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
    }) {
        config.rhythm_target_resolution = Some((tw, th));
    }
    config.judgment_zone_display = flag("judgment-zone-display", false);
    config.judgment_zone_sweep_union = flag("judgment-zone-sweep-union", true);
    config.challenge_judge = flag("challenge-judge", false);
    let (jz_min, jz_max) = crate::render::normalize_judgment_zone_opacity(
        number("judgment-zone-opacity-min").unwrap_or(0.0),
        number("judgment-zone-opacity-max").unwrap_or(100.0),
    );
    config.judgment_zone_opacity_min = jz_min;
    config.judgment_zone_opacity_max = jz_max;
    config.judgment_zone_early_bad = flag("judgment-zone-early-bad", true);
    config.judgment_zone_early_good = flag("judgment-zone-early-good", true);
    config.judgment_zone_perfect = flag("judgment-zone-perfect", true);
    config.judgment_zone_late_good = flag("judgment-zone-late-good", true);
    config.judgment_zone_late_bad = flag("judgment-zone-late-bad", true);
    config.judgment_zone_tap = flag("judgment-zone-tap", true);
    config.judgment_zone_hold = flag("judgment-zone-hold", true);
    config.judgment_zone_drag = flag("judgment-zone-drag", true);
    config.judgment_zone_flick = flag("judgment-zone-flick", true);
    config.chart_debug = flag("chart-debug", false);
    config.flid_x = flag("flid-x", false);
    config.chart_ratio = number("chart-ratio").unwrap_or(1.0);
    config.background = flag("background", false);

    config.speed = number("speed").unwrap_or(1.0);
    config.note_scale = number("note-scale").unwrap_or(1.0);
    config.volume_music = number("volume-music").unwrap_or(1.0);
    config.volume_sfx = number("volume-sfx").unwrap_or(1.0);
    config.fxaa = flag("fxaa", false);
    config.particle = !flag("no-particle", false);
    config.disable_effect = flag("no-effect", false);
    config.double_hint = !flag("no-double-hint", false);
    config.aggressive = flag("aggressive", false);
    config.hand_split = flag("hand-split", false);
    config.sample_count = number("sample-count").map(|v| v as u32).unwrap_or(4);

    config.disable_loading = !flag("load", false);
    let result = flag("result", false);
    config.ending_length =
        number("ending")
            .map(|v| v as f64)
            .unwrap_or(if result { 3.0 } else { -2.0 });
    if result {
        config.ui_score = true;
        config.ui_combo = true;
        config.ui_pb = true;
        config.ui_level = true;
        config.ui_name = true;
    }
    crate::render::apply_ui(&mut config, text("ui"), text("hide-ui"));
    config
}

fn validate_config(config: &RenderConfig) -> std::result::Result<(), &'static str> {
    let (w, h) = config
        .output_resolution()
        .map_err(|_| "invalid resolution or rhythm speed")?;
    let pixels = u64::from(w) * u64::from(h);
    if w > 4096
        || h > 4096
        || pixels > 4096 * 2160
        || !(1..=240).contains(&config.fps)
        || pixels * u64::from(config.fps) > 4096 * 2160 * 120
    {
        return Err("resolution or frame rate exceeds server limits");
    }
    if !matches!(config.sample_count, 1 | 2 | 4 | 8 | 16)
        || pixels * u64::from(config.sample_count) > 64 * MIB
    {
        return Err("sample count exceeds server limits for this resolution");
    }
    if !(8_000..=192_000).contains(&config.target_audio)
        || config.audio_delay_frames.unsigned_abs() > 2400
        || !(-2.0..=30.0).contains(&config.ending_length)
        || !(0.25..=4.0).contains(&config.speed)
        || !(0.1..=5.0).contains(&config.chart_ratio)
        || !(0.1..=5.0).contains(&config.note_scale)
        || !(16.0..=4096.0).contains(&config.buffer_size)
    {
        return Err("audio, playback or timing settings exceed server limits");
    }
    if !matches!(config.video_codec.as_str(), "h264" | "hevc" | "av1")
        && crate::render::prores_profile(&config.video_codec).is_none()
    {
        return Err("unsupported video codec");
    }
    if !matches!(
        config.encoder.as_str(),
        "auto"
            | "cpu"
            | "nvenc"
            | "qsv"
            | "amf"
            | "vulkan"
            | "dx12"
            | "videotoolbox"
            | "metal"
            | "mediacodec"
            | "qualcomm"
            | "mediatek"
    ) {
        return Err("unsupported encoder");
    }
    config.requested_audio_format()?;
    // The renderer interpolates these arguments and then splits on whitespace.
    // Validate each value/slot before the config can reach that code path.
    let mut preset = config.ffmpeg_preset.split_ascii_whitespace();
    if !matches!(
        preset.next(),
        Some(
            "ultrafast"
                | "superfast"
                | "veryfast"
                | "faster"
                | "fast"
                | "medium"
                | "slow"
                | "slower"
                | "veryslow"
                | "placebo"
        )
    ) || !matches!(
        preset.next(),
        None | Some("p1" | "p2" | "p3" | "p4" | "p5" | "p6" | "p7")
    ) || !matches!(preset.next(), None | Some("speed" | "balanced" | "quality"))
        || preset.next().is_some()
    {
        return Err("invalid encoder preset");
    }
    let raw = config.bitrate.as_str();
    let (number, multiplier) = match raw.as_bytes().last() {
        Some(b'k' | b'K') => (&raw[..raw.len() - 1], 1_000.0),
        Some(b'm' | b'M') => (&raw[..raw.len() - 1], 1_000_000.0),
        _ => (raw, 1.0),
    };
    let value = (number.len() <= 12 && number.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
        .then(|| number.parse::<f64>().ok())
        .flatten()
        .ok_or("invalid encoder bitrate")?;
    let valid = match config.bitrate_control.as_str() {
        "CRF" => multiplier == 1.0 && (0.0..=63.0).contains(&value),
        "CBR" => (1_000.0..=160_000_000.0).contains(&(value * multiplier)),
        _ => false,
    };
    if !valid {
        return Err("invalid encoder bitrate");
    }
    Ok(())
}

fn shrink_text(text: &mut String, cap: usize) {
    if text.len() > cap {
        let mut end = cap;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    text.retain(|c| !c.is_control());
}

fn validate_info(info: &mut ChartInfo) {
    for text in [
        &mut info.name,
        &mut info.level,
        &mut info.charter,
        &mut info.composer,
        &mut info.illustrator,
    ] {
        shrink_text(text, 256);
    }
    if let Some(tip) = &mut info.tip {
        shrink_text(tip, 1024);
    }
    info.tags.clear();
    info.intro.clear();
    info.background_dim = if info.background_dim.is_finite() {
        info.background_dim.clamp(0.0, 1.0)
    } else {
        0.3
    };
    if !info.offset.is_finite() || info.offset.abs() > 60.0 {
        info.offset = 0.0;
    }
    if !info.difficulty.is_finite() {
        info.difficulty = 0.0;
    }
    if !info.line_length.is_finite() {
        info.line_length = 6.0;
    }
    if !info.preview_start.is_finite() {
        info.preview_start = 0.0;
    }
    info.preview_end = info.preview_end.filter(|end| end.is_finite());
}

const MAX_ZIP_ENTRIES: usize = 1024;
// Some authored charts exceed 8 MiB of JSON; keep a bounded but compatible cap.
const MAX_CHART_DOC: u64 = 16 * MIB;
const MAX_ARCHIVE_MEDIA: u64 = 96 * MIB;

fn safe_archive_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 512
        && !name.contains('\\')
        && !name.chars().any(char::is_control)
        && name.split('/').count() <= 16
        && name.split('/').all(|part| {
            !matches!(part, "" | "." | "..") && (!part.contains(':') || part == ":info")
        })
}

// ZIP's constructor collects all central-directory entries before exposing len().
// Inspect the same last EOCD signature before constructing it; we don't need ZIP64
// or multi-disk support within the server's input limits.
fn check_zip_footer(file: &mut std::fs::File) -> Result<usize> {
    let len = file.metadata()?.len();
    let mut tail = vec![0; len.min(65_577) as usize];
    file.seek(io::SeekFrom::End(-(tail.len() as i64)))?;
    file.read_exact(&mut tail)?;
    ensure!(tail.len() >= 22, "invalid ZIP footer");
    let lower = tail.len().saturating_sub(65_557);
    let pos = tail[lower..]
        .windows(4)
        .take(tail.len() - lower - 21)
        .rposition(|bytes| bytes == b"PK\x05\x06")
        .context("missing ZIP footer")?
        + lower;
    let footer = &tail[pos..];
    let u16_at = |n| u16::from_le_bytes(footer[n..n + 2].try_into().unwrap()) as usize;
    let u32_at = |n| u32::from_le_bytes(footer[n..n + 4].try_into().unwrap()) as u64;
    let entries = u16_at(10);
    ensure!(
        u16_at(4) == 0
            && u16_at(6) == 0
            && u16_at(8) == entries
            && (1..=MAX_ZIP_ENTRIES).contains(&entries)
            && u16_at(20) + 22 == footer.len(),
        "unsupported ZIP directory"
    );
    ensure!(
        pos < 20 || &tail[pos - 20..pos - 16] != b"PK\x06\x07",
        "ZIP64 is unsupported"
    );
    let size = u32_at(12);
    let offset = u32_at(16);
    ensure!(
        size <= MIB && offset + size == len - tail.len() as u64 + pos as u64,
        "invalid ZIP directory bounds"
    );
    Ok(entries)
}

#[derive(Default, serde::Deserialize)]
struct ExtraUpload {
    #[serde(default)]
    effects: Vec<ExtraShader>,
    #[serde(default)]
    videos: Vec<ExtraVideo>,
}
#[derive(serde::Deserialize)]
struct ExtraShader {
    shader: String,
}
#[derive(serde::Deserialize)]
struct ExtraVideo {
    path: String,
}

type ArchiveMedia = HashMap<String, (u64, bool)>;

fn validate_archive(
    path: &Path,
    max_unpacked: u64,
    chart: bool,
    stop: &CancellationToken,
    deadline: Instant,
) -> Result<ArchiveMedia> {
    let mut file = std::fs::File::open(path)?;
    let count = check_zip_footer(&mut file)?;
    let mut zip = zip::ZipArchive::new(file)?;
    ensure!(zip.len() == count, "invalid ZIP record count");
    // Match prpr's one-folder wrapper convention for path resolution.
    let prefix = {
        let mut roots = zip
            .file_names()
            .filter(|name| name.ends_with('/') && name.find('/') == Some(name.len() - 1));
        roots
            .next()
            .filter(|_| roots.next().is_none())
            .unwrap_or("")
            .to_owned()
    };
    let mut entries = HashMap::new();
    let mut extras = Vec::new();
    let mut total = 0u64;
    let mut buf = [0u8; 32 * 1024];
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        let directory = entry.is_dir();
        let name = entry
            .name()
            .strip_suffix('/')
            .unwrap_or(entry.name())
            .to_owned();
        ensure!(
            safe_archive_name(&name) && !entries.contains_key(&name),
            "unsafe or duplicate ZIP path"
        );
        let mode = entry.unix_mode().unwrap_or(0) & 0o170000;
        ensure!(
            mode == 0 || mode == if directory { 0o040000 } else { 0o100000 },
            "special files are not supported"
        );
        let leaf = name.rsplit('/').next().unwrap().to_ascii_lowercase();
        let ext = leaf.rsplit_once('.').map(|(_, ext)| ext).unwrap_or("");
        let extra = chart && name.strip_prefix(&prefix) == Some("extra.json");
        let limit = if directory {
            0
        } else if leaf == ":info" || matches!(ext, "txt" | "yaml" | "yml" | "csv") || extra {
            512 * 1024
        } else if matches!(ext, "json" | "pec") {
            MAX_CHART_DOC
        } else {
            MAX_ARCHIVE_MEDIA
        };
        let declared = entry.size();
        let limit = limit.min(max_unpacked - total);
        ensure!(declared <= limit, "ZIP entry exceeds its expansion budget");
        let mut actual = 0u64;
        let mut is_video = false;
        let mut document = Vec::new();
        loop {
            ensure!(
                !stop.is_cancelled() && Instant::now() < deadline,
                "validation stopped"
            );
            let want = buf.len().min((limit - actual + 1) as usize);
            let n = entry.read(&mut buf[..want])?;
            if n == 0 {
                break;
            }
            if actual == 0 {
                is_video = video_header(&buf[..n]);
            }
            actual += n as u64;
            ensure!(actual <= limit, "ZIP entry exceeds its expansion budget");
            if extra {
                document.extend_from_slice(&buf[..n]);
            }
        }
        ensure!(actual == declared, "invalid ZIP entry length");
        if extra {
            extras.push(serde_json::from_slice::<ExtraUpload>(&document)?);
        }
        total += actual;
        entries.insert(name, (actual, is_video));
    }
    for extra in extras {
        ensure!(
            extra.effects.len() <= 64 && extra.videos.len() <= 4,
            "too many chart effects"
        );
        for effect in extra.effects {
            if let Some(path) = effect.shader.strip_prefix('/') {
                ensure!(
                    safe_archive_name(path) && !entries.contains_key(&format!("{prefix}{path}")),
                    "uploaded GPU shader programs are not supported"
                );
            }
        }
        for video in extra.videos {
            ensure!(
                safe_archive_name(&video.path)
                    && entries
                        .get(&format!("{prefix}{}", video.path))
                        .is_some_and(|&(size, video)| video && size <= 64 * MIB),
                "unsupported embedded video; use a standalone MP4/MOV or WebM/MKV"
            );
        }
    }
    Ok(entries
        .into_iter()
        .filter_map(|(name, content)| {
            name.strip_prefix(&prefix)
                .map(|path| (path.to_owned(), content))
        })
        .collect())
}

fn video_header(data: &[u8]) -> bool {
    // Prevent format auto-detection from interpreting local uploads as HLS,
    // concatenation instructions or other URL-bearing playlist formats.
    if data.starts_with(b"\x1a\x45\xdf\xa3") {
        let header = &data[..data.len().min(128)];
        return header.windows(4).any(|v| v == b"webm")
            || header.windows(8).any(|w| w == b"matroska");
    }
    data.get(..16).is_some_and(|header| {
        &header[4..8] == b"ftyp"
            && (16..=1024).contains(&u32::from_be_bytes(header[..4].try_into().unwrap()))
            && header[8..12]
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || *b == b' ')
    })
}

fn validate_archives(
    parts: &UploadParts,
    stop: &CancellationToken,
    deadline: Instant,
) -> Result<ArchiveMedia> {
    if let Some(path) = &parts.background {
        let mut buf = [0u8; 128];
        let n = std::fs::File::open(path)?.read(&mut buf)?;
        ensure!(
            video_header(&buf[..n]),
            "upload a standalone MP4/MOV or WebM/MKV"
        );
    }
    if let Some(path) = &parts.respack {
        validate_archive(path, 128 * MIB, false, stop, deadline)?;
    }
    validate_archive(
        parts.chart.as_ref().unwrap(),
        384 * MIB,
        true,
        stop,
        deadline,
    )
}

async fn run_job(
    state: AppState,
    id: String,
    draft: Draft,
    config: RenderConfig,
    info: ChartInfo,
    cancel: CancellationToken,
) {
    let slot = tokio::select! {
        biased;
        _ = cancel.cancelled() => None,
        slot = state.renderer.clone().acquire_owned() => slot.ok(),
    };
    let result = if slot.is_some() {
        if let Some(job) = state.jobs.lock().await.get_mut(&id) {
            job.view.status = "running";
        }
        render_to_private_dir(&state, &id, &draft, config, info, &cancel).await
    } else {
        Err(anyhow::anyhow!("render canceled before it started"))
    };
    // Drop all input files after the renderer and its descendants have closed.
    // The admission permit lives until after temp directory cleanup.
    drop(draft.input);
    let mut jobs = state.jobs.lock().await;
    let canceled = cancel.is_cancelled();
    let result = if canceled {
        Err(anyhow::anyhow!("render canceled"))
    } else {
        result
    };
    match result.and_then(|prepared| publish(&state, &mut jobs, prepared)) {
        Ok((stats, artifact)) => {
            if let Some(job) = jobs.get_mut(&id) {
                job.view.status = "done";
                job.view.progress = 1.0;
                job.view.eta = 0.0;
                job.view.duration = Some(stats.duration);
                job.view.average_fps = Some(stats.average_fps());
                job.view.download = Some(format!("/api/jobs/{id}/download"));
                job.artifact = Some(Arc::new(artifact));
            }
        }
        Err(error) => {
            if let Some(job) = jobs.get_mut(&id) {
                job.view.status = if canceled { "canceled" } else { "failed" };
                if !canceled {
                    log::warn!("[server] render job {id}: {error:#}");
                    let user_error = error
                        .downcast_ref::<LimitFailure>()
                        .map(|error| error.0)
                        .unwrap_or("render failed; check server logs");
                    job.view.error = Some(user_error.into());
                }
            }
        }
    }
    let now = Instant::now();
    if let Some(job) = jobs.get_mut(&id) {
        job.finished = Some(now);
    }
    reap_jobs(&mut jobs, now);
}

struct Prepared {
    stats: crate::common::RenderStats,
    output: PathBuf,
    size: u64,
    guard: crate::output_guard::OutputGuard,
    directory: TempDir,
}

#[derive(Debug)]
struct LimitFailure(&'static str);
impl std::fmt::Display for LimitFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for LimitFailure {}

async fn render_to_private_dir(
    state: &AppState,
    id: &str,
    draft: &Draft,
    config: RenderConfig,
    info: ChartInfo,
    cancel: &CancellationToken,
) -> Result<Prepared> {
    if !has_free_space(state.root.path(), MIN_FREE + 128 * MIB) {
        return Err(LimitFailure("not enough free disk space").into());
    }
    let directory = tempfile::Builder::new()
        .prefix("render-")
        .tempdir_in(draft.root.path())?;
    let path = draft.parts.chart.as_ref().unwrap().clone();
    let name: String = info
        .name
        .chars()
        .filter(|&c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .take(64)
        .collect();
    let extension = config.output_extension().map_err(anyhow::Error::msg)?;
    let output = directory.path().join(format!(
        "render-{}.{extension}",
        if name.is_empty() { "chart" } else { &name }
    ));
    let guard = crate::output_guard::OutputGuard::new(&output)?;
    let stats = render_one(
        state,
        id,
        guard.path(),
        RenderParams { path, info, config },
        cancel,
    )
    .await?;
    check_work(guard.path())?;
    let metadata = std::fs::symlink_metadata(guard.path())?;
    ensure!(
        metadata.is_file() && metadata.len() != 0,
        "renderer did not create a regular output file"
    );
    Ok(Prepared {
        stats,
        output,
        size: metadata.len(),
        guard,
        directory,
    })
}

fn publish(
    state: &AppState,
    jobs: &mut Jobs,
    prepared: Prepared,
) -> Result<(crate::common::RenderStats, Artifact)> {
    // Published bytes are charged in MiB, rounded up. A removed job's open
    // download keeps its reservation; it can't make room by unlinking the file.
    let units = prepared.size.div_ceil(MIB) as u32;
    let space = loop {
        if let Ok(permit) = state.retained.clone().try_acquire_many_owned(units) {
            break permit;
        }
        let Some(id) = oldest_finished(jobs, true) else {
            return Err(LimitFailure("download storage is full").into());
        };
        jobs.remove(&id);
    };
    prepared.guard.commit()?;
    prepared.guard.cleanup()?;
    Ok((
        prepared.stats,
        Artifact {
            output: prepared.output,
            _directory: prepared.directory,
            _space: space,
            _root: state.root.clone(),
        },
    ))
}

fn check_work(output: &Path) -> Result<()> {
    let root = output.parent().context("output has no parent")?;
    if !has_free_space(root, MIN_FREE) {
        return Err(LimitFailure("not enough free disk space").into());
    }
    if let Ok(meta) = std::fs::symlink_metadata(output) {
        if meta.len() >= MAX_OUTPUT {
            return Err(LimitFailure("render output exceeds 1.5 GiB").into());
        }
        ensure!(meta.is_file(), "renderer created a non-regular output");
    }
    let mut count = 0;
    let mut size = 0;
    fn measure(dir: &Path, count: &mut usize, size: &mut u64, depth: usize) -> Result<()> {
        if depth > 8 {
            return Err(LimitFailure("renderer temporary storage limit exceeded").into());
        }
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            *count += 1;
            if *count > 256 {
                return Err(LimitFailure("renderer created too many temporary files").into());
            }
            // An audio or encoder temporary file can disappear during this scan.
            let meta = match entry.metadata() {
                Ok(meta) => meta,
                Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
                Err(err) => return Err(err.into()),
            };
            if meta.is_dir() {
                match measure(&entry.path(), count, size, depth + 1) {
                    Err(err)
                        if err
                            .downcast_ref::<io::Error>()
                            .is_some_and(|e| e.kind() == io::ErrorKind::NotFound) => {}
                    result => result?,
                }
            } else {
                ensure!(
                    meta.is_file(),
                    "renderer created a non-regular temporary file"
                );
                *size = size.saturating_add(meta.len());
                if *size > MAX_WORK {
                    return Err(LimitFailure("renderer temporary storage exceeds 2 GiB").into());
                }
            }
        }
        Ok(())
    }
    measure(root, &mut count, &mut size, 0)
}

const MAX_LOG_LINE: usize = 4096;

// BufRead::lines grows without bound. Keep only a prefix and continue draining
// oversized lines; keep partial state across select-driven cancellation.
struct BoundedLines<R> {
    reader: BufReader<R>,
    line: Vec<u8>,
    clipped: bool,
}

impl<R: AsyncRead + Unpin> BoundedLines<R> {
    fn new(reader: R) -> Self {
        Self {
            reader: BufReader::new(reader),
            line: Vec::new(),
            clipped: false,
        }
    }
    async fn next(&mut self) -> io::Result<Option<(String, bool)>> {
        loop {
            let buffer = self.reader.fill_buf().await?;
            if buffer.is_empty() && self.line.is_empty() {
                return Ok(None);
            }
            let end = buffer.iter().position(|&byte| byte == b'\n');
            let bytes = &buffer[..end.unwrap_or(buffer.len())];
            let take = bytes.len().min(MAX_LOG_LINE - self.line.len());
            self.line.extend_from_slice(&bytes[..take]);
            self.clipped |= take != bytes.len();
            let done = end.is_some() || buffer.is_empty();
            let consumed = bytes.len() + usize::from(end.is_some());
            self.reader.consume(consumed);
            if done {
                let text = String::from_utf8_lossy(&self.line).into_owned();
                self.line.clear();
                return Ok(Some((text, std::mem::take(&mut self.clipped))));
            }
        }
    }
}

async fn render_one(
    state: &AppState,
    id: &str,
    output: &Path,
    params: RenderParams,
    cancel: &CancellationToken,
) -> Result<crate::common::RenderStats> {
    let mut command = tokio::process::Command::new(std::env::current_exe()?);
    let scratch = output.parent().context("missing render work directory")?;
    #[cfg(unix)]
    {
        command.process_group(0);
        // Hard per-file bound inherited by the renderer and ffmpeg. Only
        // async-signal-safe calls are used between fork and exec.
        unsafe {
            command.pre_exec(|| {
                let mut limit = libc::rlimit {
                    rlim_cur: 0,
                    rlim_max: 0,
                };
                if libc::getrlimit(libc::RLIMIT_FSIZE, &mut limit) != 0 {
                    return Err(io::Error::last_os_error());
                }
                limit.rlim_cur = limit.rlim_cur.min(MAX_OUTPUT as libc::rlim_t);
                if libc::setrlimit(libc::RLIMIT_FSIZE, &limit) != 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    #[cfg(target_os = "windows")]
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    let mut child = command
        .arg("render")
        .arg(&state.assets)
        .env("PHI_TKC_IPC", "1")
        .env("PHI_TKC_SERVER_RENDER", "1")
        .env_remove("PHI_TKC_SERVER_TOKEN")
        .env("TMPDIR", scratch)
        .env("TMP", scratch)
        .env("TEMP", scratch)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .context("failed to spawn the renderer")?;
    // Before we send IPC the child is waiting for its parameters, so it has
    // not started any encoders. Fail closed if it can't be supervised.
    let mut tree = match ProcessTree::attach(&child) {
        Ok(tree) => tree,
        Err(error) => {
            let _ = child.kill().await;
            return Err(error.into());
        }
    };
    let mut stdin = child.stdin.take().unwrap();
    let mut lines = BoundedLines::new(child.stdout.take().unwrap());
    let mut stderr = BoundedLines::new(child.stderr.take().unwrap());
    let tag = format!("[server] job {id}");
    let mut drain = tokio::spawn(async move {
        let mut tail = VecDeque::with_capacity(8);
        while let Ok(Some((mut line, _))) = stderr.next().await {
            shrink_text(&mut line, 1024);
            if tail.len() == 8 {
                tail.pop_front();
            }
            tail.push_back(line);
        }
        tail
    });
    let result = async {
        let payload = format!("{}\n{}\n", serde_json::to_string(&params)?, serde_json::to_string(output)?);
        tokio::select! {
            _ = cancel.cancelled() => anyhow::bail!("render canceled"),
            result = tokio::time::timeout(CANCEL_GRACE, stdin.write_all(payload.as_bytes())) => result??,
        }
        let deadline = tokio::time::Instant::now() + RENDER_TIME;
        let mut watchdog = tokio::time::interval(Duration::from_millis(250));
        watchdog.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut progress = Progress::new(params.config.fps as u64);
        let mut eof = false;
        let mut exited = None;
        loop {
            tokio::select! {
                biased;
                _ = cancel.cancelled() => anyhow::bail!("render canceled"),
                _ = tokio::time::sleep_until(deadline) => return Err(LimitFailure("render exceeded 30 minutes").into()),
                _ = watchdog.tick() => {
                    check_work(output)?;
                    if exited.is_none() {
                        exited = child.try_wait()?.map(|status| (status, Instant::now()));
                    }
                    if let Some((status, ended)) = &exited {
                        if eof {
                            ensure!(status.success(), "renderer exited with {status}");
                            return Ok(crate::common::RenderStats { frames: progress.frames, duration: progress.duration.context("renderer exited without reporting completion")? });
                        }
                        ensure!(ended.elapsed() < Duration::from_secs(1), "renderer exited but its stdout is still open");
                    }
                }
                line = lines.next(), if !eof => {
                    let Some((line, clipped)) = line? else { eof = true; continue; };
                    if clipped { continue; }
                    let Ok(event) = serde_json::from_str::<IPCEvent>(line.trim()) else { continue; };
                    let mut jobs = state.jobs.lock().await;
                    if let Some(job) = jobs.get_mut(id) { progress.update(&mut job.view, event)?; }
                }
            }
        }
    }.await;

    if result.is_err() {
        let _ = tokio::time::timeout(
            Duration::from_millis(500),
            crate::output_guard::request_stop(&mut stdin),
        )
        .await;
        if !matches!(
            tokio::time::timeout(CANCEL_GRACE, child.wait()).await,
            Ok(Ok(_))
        ) {
            tree.terminate();
            let _ = child.kill().await; // reap the main child even if group termination failed
        } else {
            tree.terminate();
        }
    }
    drop(stdin);
    let tail = match tokio::time::timeout(Duration::from_secs(1), &mut drain).await {
        Ok(Ok(tail)) => tail,
        Ok(Err(_)) => VecDeque::new(),
        Err(_) => {
            // A descendant still owns stderr; don't leave it or a pipe reader
            // running after the job's private storage is released.
            tree.terminate();
            drain.abort();
            let _ = drain.await;
            return Err(anyhow::anyhow!("renderer stderr did not close"));
        }
    };
    tree.disarm();
    if result.is_err() && !cancel.is_cancelled() {
        for line in tail {
            crate::logger::relay(&tag, &line, log::Level::Warn);
        }
    }
    result
}

struct Progress {
    frames: u64,
    total: u64,
    fps: u64,
    last: Instant,
    duration: Option<f64>,
}
impl Progress {
    fn new(fps: u64) -> Self {
        Self {
            frames: 0,
            total: 0,
            fps,
            last: Instant::now(),
            duration: None,
        }
    }
    fn update(&mut self, view: &mut JobView, event: IPCEvent) -> Result<()> {
        match event {
            IPCEvent::StartMixing => view.status = "mixing",
            IPCEvent::PrepareEncoder => view.status = "running",
            IPCEvent::Finalizing => {
                view.status = "running";
                view.progress = 1.0;
                view.eta = 0.0;
            }
            IPCEvent::StartRender(count) => {
                if count > MAX_RENDER_FRAMES {
                    return Err(LimitFailure("chart exceeds the render frame limit").into());
                }
                self.last = Instant::now();
                self.total = count;
                view.status = "running";
            }
            IPCEvent::Frame => {
                self.frames += 1;
                if self.frames > MAX_RENDER_FRAMES {
                    return Err(LimitFailure("chart exceeds the render frame limit").into());
                }
                if self.frames % 10 == 0 {
                    self.fps = (10.0 / self.last.elapsed().as_secs_f64().max(0.001)).round() as u64;
                    self.last = Instant::now();
                }
                view.progress = if self.total > 0 {
                    (self.frames as f64 / self.total as f64).min(1.0)
                } else {
                    0.0
                };
                view.fps = self.fps;
                view.eta = self.total.saturating_sub(self.frames) as f64 / self.fps.max(1) as f64;
            }
            IPCEvent::EncoderFps(fps) => view.fps = fps.max(0.0) as u64,
            IPCEvent::Done(duration) if duration.is_finite() && duration >= 0.0 => {
                self.duration = Some(duration)
            }
            IPCEvent::Done(_) => anyhow::bail!("invalid renderer duration"),
        }
        Ok(())
    }
}

#[cfg(unix)]
struct ProcessTree(Option<libc::pid_t>);
#[cfg(unix)]
impl ProcessTree {
    fn attach(child: &tokio::process::Child) -> io::Result<Self> {
        child
            .id()
            .map(|pid| Self(Some(pid as libc::pid_t)))
            .ok_or_else(|| io::Error::other("missing renderer PID"))
    }
    fn terminate(&mut self) {
        // The renderer was started as the leader of a private process group.
        if let Some(pid) = self.0.take() {
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
            }
        }
    }
    fn disarm(&mut self) {
        self.0 = None;
    }
}
#[cfg(unix)]
impl Drop for ProcessTree {
    fn drop(&mut self) {
        self.terminate();
    }
}

#[cfg(windows)]
struct ProcessTree(std::os::windows::io::OwnedHandle);
#[cfg(windows)]
mod windows_job {
    use std::{ffi::c_void, os::windows::io::RawHandle};
    #[link(name = "kernel32")]
    extern "system" {
        pub(super) fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> RawHandle;
        pub(super) fn AssignProcessToJobObject(job: RawHandle, process: RawHandle) -> i32;
        pub(super) fn TerminateJobObject(job: RawHandle, exit_code: u32) -> i32;
    }
}
#[cfg(windows)]
impl ProcessTree {
    fn attach(child: &tokio::process::Child) -> io::Result<Self> {
        use std::os::windows::io::{FromRawHandle, OwnedHandle};
        let process = child
            .raw_handle()
            .ok_or_else(|| io::Error::other("missing renderer process handle"))?;
        let raw = unsafe { windows_job::CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
        if unsafe { windows_job::AssignProcessToJobObject(raw, process) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle))
    }
    fn disarm(&mut self) {} // Drop still reaps descendants of the completed root.
    fn terminate(&self) {
        use std::os::windows::io::AsRawHandle;
        unsafe {
            windows_job::TerminateJobObject(self.0.as_raw_handle(), 1);
        }
    }
}
#[cfg(windows)]
impl Drop for ProcessTree {
    fn drop(&mut self) {
        self.terminate();
    }
}

fn next_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{}-{n}", now_secs())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_TOKEN: &str = "test-token-0000";

    fn test_state() -> AppState {
        AppState::new(PathBuf::from("unused"), CancellationToken::new()).unwrap()
    }

    async fn start_test_server(
        st: &AppState,
    ) -> (std::net::SocketAddr, tokio::task::JoinHandle<Result<()>>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let auth = Auth::new(Some(TEST_TOKEN.to_owned())).unwrap();
        let app = build_app(st, &auth);
        (addr, tokio::spawn(serve(listener, app, st.clone())))
    }

    #[tokio::test]
    async fn cli_can_disable_webui_token_changes() {
        use axum::{
            body::{to_bytes, Body},
            http::Request,
        };
        use tower::ServiceExt;

        for disabled in [false, true] {
            let args = if disabled {
                vec!["server", "--disable-token-change"]
            } else {
                vec!["server"]
            };
            let settings = ServerArgs::try_parse_from(args).unwrap();
            assert_eq!(settings.disable_token_change, disabled);
            let mut state = test_state();
            state.allow_token_change = !settings.disable_token_change;
            let auth = Auth::new(Some(TEST_TOKEN.to_owned())).unwrap();
            let app = build_app(&state, &auth);
            let login = app
                .clone()
                .oneshot(
                    Request::post("/login")
                        .header(header::HOST, "localhost:6787")
                        .header(header::ORIGIN, "http://localhost:6787")
                        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                        .body(Body::from(format!("token={TEST_TOKEN}")))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(login.status(), StatusCode::SEE_OTHER);
            let cookie = login.headers()[header::SET_COOKIE]
                .to_str()
                .unwrap()
                .split(';')
                .next()
                .unwrap();
            let page = app
                .clone()
                .oneshot(
                    Request::get("/")
                        .header(header::COOKIE, cookie)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(page.status(), StatusCode::OK);
            let body = to_bytes(page.into_body(), 512 * 1024).await.unwrap();
            let html = std::str::from_utf8(&body).unwrap();
            assert_eq!(html.contains(r#"href="/settings/token""#), !disabled);
            assert_eq!(html.contains("disabled>修改访问令牌"), disabled);
            let changed = app
                .oneshot(
                    Request::post("/settings/token")
                        .header(header::HOST, "localhost:6787")
                        .header(header::ORIGIN, "http://localhost:6787")
                        .header(header::COOKIE, cookie)
                        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                        .body(Body::from("token=next-token-0000"))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                changed.status(),
                if disabled {
                    StatusCode::NOT_FOUND
                } else {
                    StatusCode::SEE_OTHER
                }
            );
            assert_eq!(
                auth.access_token(),
                if disabled {
                    TEST_TOKEN
                } else {
                    "next-token-0000"
                }
            );
        }
    }

    fn test_job(finished: Option<Instant>, artifact: Option<Arc<Artifact>>) -> Job {
        Job {
            view: JobView {
                id: "test".to_owned(),
                name: String::new(),
                charter: String::new(),
                composer: String::new(),
                illustrator: String::new(),
                level: String::new(),
                status: "done",
                progress: 1.0,
                fps: 30,
                eta: 0.0,
                error: None,
                download: None,
                created_at: 0,
                duration: None,
                average_fps: None,
            },
            cancel: CancellationToken::new(),
            finished,
            artifact,
        }
    }

    #[tokio::test]
    async fn failed_multipart_releases_private_storage_and_admission() {
        let st = test_state();
        let (addr, server) = start_test_server(&st).await;
        let client = reqwest::Client::new();
        let post = |body: String| {
            client
                .post(format!("http://{addr}/api/render"))
                .bearer_auth(TEST_TOKEN)
                .header(header::CONTENT_TYPE, "multipart/form-data; boundary=b")
                .body(body)
        };
        let file = "--b\r\nContent-Disposition: form-data; name=\"file\"; filename=\"chart.zip\"\r\n\r\nnot-a-zip\r\n";
        let duplicate = post(format!("{file}{file}--b--\r\n")).send().await.unwrap();
        assert_eq!(duplicate.status(), StatusCode::BAD_REQUEST);
        assert!(duplicate.text().await.unwrap().contains("duplicate"));
        let overlong = post(format!(
            "{file}--b\r\nContent-Disposition: form-data; name=\"fps\"\r\n\r\n{}\r\n--b--\r\n",
            "1".repeat(1025)
        ))
        .send()
        .await
        .unwrap();
        assert_eq!(overlong.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let oversized_header = post(format!(
            "--b\r\nContent-Disposition: form-data; name=\"{}",
            "x".repeat(MAX_HEADERS + BODY_CHUNK)
        ))
        .send()
        .await
        .unwrap();
        assert_eq!(oversized_header.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let invalid_archive = post(format!("{file}--b--\r\n")).send().await.unwrap();
        assert_eq!(invalid_archive.status(), StatusCode::BAD_REQUEST);
        assert_eq!(std::fs::read_dir(st.root.path()).unwrap().count(), 0);
        assert_eq!(st.admitted.available_permits(), MAX_ADMITTED as usize);
        assert!(st.jobs.lock().await.is_empty());
        st.stop.cancel();
        tokio::time::timeout(Duration::from_secs(5), server)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
    }

    #[tokio::test]
    async fn disconnect_and_server_stop_cleanup_incomplete_uploads() {
        let st = test_state();
        let (addr, server) = start_test_server(&st).await;
        async fn open(addr: std::net::SocketAddr) -> tokio::net::TcpStream {
            let mut sock = tokio::net::TcpStream::connect(addr).await.unwrap();
            sock.write_all(format!("POST /api/render HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {TEST_TOKEN}\r\nContent-Type: multipart/form-data; boundary=b\r\nContent-Length: 65536\r\n\r\n--b\r\nContent-Disposition: form-data; name=\"file\"\r\n\r\npartial bytes").as_bytes()).await.unwrap();
            sock
        }
        async fn permits(st: &AppState, count: usize) {
            tokio::time::timeout(Duration::from_secs(5), async {
                while st.admitted.available_permits() != count {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap();
        }
        let first = open(addr).await;
        let second = open(addr).await;
        permits(&st, 0).await;
        let busy = reqwest::Client::new()
            .post(format!("http://{addr}/api/render"))
            .bearer_auth(TEST_TOKEN)
            .send()
            .await
            .unwrap();
        assert_eq!(busy.status(), StatusCode::SERVICE_UNAVAILABLE);
        drop(first);
        permits(&st, 1).await;
        st.stop.cancel();
        tokio::time::timeout(Duration::from_secs(5), server)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        drop(second);
        assert_eq!(st.admitted.available_permits(), MAX_ADMITTED as usize);
        assert_eq!(std::fs::read_dir(st.root.path()).unwrap().count(), 0);
    }

    #[tokio::test]
    async fn server_stop_closes_websocket_and_joins_workers() {
        let st = test_state();
        let (addr, server) = start_test_server(&st).await;
        let mut socket = tokio::net::TcpStream::connect(addr).await.unwrap();
        socket.write_all(format!("GET /render HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {TEST_TOKEN}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n").as_bytes()).await.unwrap();
        let mut reader = BufReader::new(socket);
        let mut first = String::new();
        tokio::time::timeout(Duration::from_secs(5), reader.read_line(&mut first))
            .await
            .unwrap()
            .unwrap();
        assert!(first.contains("101"), "{first}");
        assert_eq!(st.sockets.available_permits(), MAX_SOCKETS as usize - 1);
        let worker_stop = st.stop.clone();
        st.tasks.lock().unwrap().spawn(async move {
            worker_stop.cancelled().await;
        });
        st.stop.cancel();
        tokio::time::timeout(Duration::from_secs(5), server)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(st.sockets.available_permits(), MAX_SOCKETS as usize);
        assert_eq!(st.events.receiver_count(), 0);
        assert!(st.tasks.lock().unwrap().is_empty());
    }

    #[test]
    fn reap_retains_active_jobs_and_download_reservation_until_the_reader_drops() {
        let st = test_state();
        let now = Instant::now();
        let dir = tempfile::tempdir_in(st.root.path()).unwrap();
        let artifact = Arc::new(Artifact {
            output: dir.path().join("clip.mp4"),
            _directory: dir,
            _space: st.retained.clone().try_acquire_owned().unwrap(),
            _root: st.root.clone(),
        });
        std::fs::write(&artifact.output, b"test video").unwrap();
        let mut jobs = HashMap::from([
            (
                "old".into(),
                test_job(
                    Some(now - COMPLETED_TTL - Duration::from_secs(1)),
                    Some(artifact.clone()),
                ),
            ),
            ("active".into(), test_job(None, None)),
        ]);
        for i in 0..MAX_COMPLETED + 2 {
            jobs.insert(
                format!("{i}"),
                test_job(Some(now - Duration::from_millis(i as u64)), None),
            );
        }
        let file = artifact.output.clone();
        reap_jobs(&mut jobs, now);
        assert!(!jobs.contains_key("old"));
        assert!(jobs.contains_key("active"));
        assert_eq!(jobs.len(), MAX_COMPLETED + 1);
        assert!(file.exists());
        assert_eq!(st.retained.available_permits(), RETAINED_MIB as usize - 1);
        drop(artifact);
        assert!(!file.exists());
        assert_eq!(st.retained.available_permits(), RETAINED_MIB as usize);
    }

    #[test]
    fn posted_config_paths_are_never_used_for_host_reads() {
        let mut config = RenderConfig::default();
        config.res_pack_path = Some("/private/pack.zip".into());
        config.player_avatar = Some("/private/avatar.png".into());
        config.background_video = Some("/private/movie.mp4".into());
        config.background_mode = "ViDeO".into();
        assert!(configure_upload_paths(&mut config, &UploadParts::default()).is_err());
        assert!(
            config.res_pack_path.is_none()
                && config.player_avatar.is_none()
                && config.background_video.is_none()
        );
        let parts = UploadParts {
            respack: Some("owned/respack.zip".into()),
            avatar: Some("owned/avatar.img".into()),
            background: Some("owned/background.video".into()),
            ..Default::default()
        };
        configure_upload_paths(&mut config, &parts).unwrap();
        assert_eq!(config.res_pack_path.as_deref(), Some("owned/respack.zip"));
        assert_eq!(config.player_avatar.as_deref(), Some("owned/avatar.img"));
        assert_eq!(
            config.background_video.as_deref(),
            Some("owned/background.video")
        );
    }

    #[test]
    fn chart_archive_rejects_unsafe_paths_expansion_and_unsupported_embedded_references() {
        fn validate(entries: &[(&str, &[u8])], cap: u64) -> Result<ArchiveMedia> {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("test.zip");
            let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
            for &(name, data) in entries {
                zip.start_file(
                    name,
                    zip::write::FileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated),
                )
                .unwrap();
                io::Write::write_all(&mut zip, data).unwrap();
            }
            zip.finish().unwrap();
            drop(zip);
            validate_archive(
                &path,
                cap,
                true,
                &CancellationToken::new(),
                Instant::now() + Duration::from_secs(5),
            )
        }
        assert!(validate(&[("chart.json", b"{}"), ("art.png", b"image")], 1024).is_ok());
        assert!(validate(&[("../chart.json", b"{}")], 1024).is_err());
        assert!(validate(&[("song.bin", &[0; 128]), ("chart.json", b"{}")], 100).is_err());
        assert!(validate(
            &[
                ("extra.json", br#"{"effects":[{"shader":"/custom.glsl"}]}"#),
                ("custom.glsl", b"shader")
            ],
            1024
        )
        .is_err());
        assert!(validate(
            &[
                ("extra.json", br#"{"videos":[{"path":"movie.mp4"}]}"#),
                ("movie.mp4", b"not a video")
            ],
            1024
        )
        .is_err());
    }

    #[test]
    fn lossless_audio_fields_validate_and_resolve_artifact_mime() {
        let mut fields = HashMap::from([
            ("audio-format".to_owned(), "lpcm".to_owned()),
            ("audio-bit".to_owned(), "32".to_owned()),
        ]);
        let config = build_config(&fields);
        assert!(validate_config(&config).is_ok());
        assert_eq!(config.output_extension(), Ok("mov"));
        for invalid in ["24.5", "32.0", "no", "20"] {
            fields.insert("audio-bit".into(), invalid.into());
            assert!(validate_config(&build_config(&fields)).is_err());
        }
        fields.insert("audio-format".into(), "alac".into());
        fields.insert("audio-bit".into(), "24".into());
        assert!(validate_config(&build_config(&fields)).is_err());
        fields.remove("audio-bit");
        let config = build_config(&fields);
        assert!(validate_config(&config).is_ok());
        assert_eq!(config.output_extension(), Ok("mov"));
        assert_eq!(artifact_content_type(Path::new("render.mov")), "video/quicktime");
        assert_eq!(artifact_content_type(Path::new("render.mp4")), "video/mp4");
    }

    #[test]
    fn render_limits_accept_defaults_and_reject_out_of_policy_values() {
        assert!(validate_config(&build_config(&HashMap::new())).is_ok());
        let mut config = RenderConfig::default();
        assert!(validate_config(&config).is_ok());
        config.resolution = (8192, 2160);
        assert!(validate_config(&config).is_err());
        config.resolution = (1920, 1080);
        config.fps = 241;
        assert!(validate_config(&config).is_err());
        config.fps = 60;
        config.bitrate = "invalid rate 20".into();
        assert!(validate_config(&config).is_err());
        config.bitrate = "20".into();
        config.ffmpeg_preset = "medium p4 arbitrary".into();
        assert!(validate_config(&config).is_err());
        let mut progress = Progress::new(60);
        assert!(progress
            .update(
                &mut test_job(None, None).view,
                IPCEvent::StartRender(MAX_RENDER_FRAMES + 1)
            )
            .is_err());
    }

    #[tokio::test]
    async fn oversized_ipc_lines_are_drained_with_bounded_storage() {
        let mut input = vec![b'x'; MAX_LOG_LINE * 6];
        input.extend_from_slice(b"\nnext\n");
        let mut lines = BoundedLines::new(input.as_slice());
        let (line, clipped) = lines.next().await.unwrap().unwrap();
        assert!(clipped);
        assert_eq!(line.len(), MAX_LOG_LINE);
        assert_eq!(lines.next().await.unwrap(), Some(("next".into(), false)));
        assert_eq!(lines.next().await.unwrap(), None);
    }

    #[test]
    fn rhythm_multipart_missing_fields_keeps_legacy_defaults() {
        let config = build_config(&HashMap::new());
        assert!(!config.rhythm_analysis);
        assert!(config.rhythm_tap);
        assert!(!config.rhythm_drag);
        assert!(config.rhythm_hold);
        assert!(!config.rhythm_flick);
        assert_eq!(config.rhythm_speed, 1.0);
    }

    #[test]
    fn rhythm_multipart_explicit_false_deselects_default_notes() {
        let fields = HashMap::from([
            ("rhythm-analysis".into(), "true".into()),
            ("rhythm-tap".into(), "false".into()),
            ("rhythm-drag".into(), "false".into()),
            ("rhythm-hold".into(), "false".into()),
            ("rhythm-flick".into(), "false".into()),
        ]);
        let config = build_config(&fields);
        assert!(config.rhythm_analysis);
        assert!(
            !config.rhythm_tap
                && !config.rhythm_drag
                && !config.rhythm_hold
                && !config.rhythm_flick
        );
    }

    #[test]
    fn rhythm_multipart_selection_keeps_original_chart_resolution() {
        let fields = HashMap::from([
            ("resolution".into(), "320x180".into()),
            ("rhythm-analysis".into(), "on".into()),
            ("rhythm-tap".into(), "0".into()),
            ("rhythm-drag".into(), "yes".into()),
            ("rhythm-hold".into(), "false".into()),
            ("rhythm-flick".into(), "1".into()),
        ]);
        let config = build_config(&fields);
        assert!(config.rhythm_analysis);
        assert!(
            !config.rhythm_tap && config.rhythm_drag && !config.rhythm_hold && config.rhythm_flick
        );
        assert_eq!(config.resolution, (320, 180));
    }

    #[test]
    fn rhythm_flow_speed_is_independent_of_playback_speed() {
        let fields = HashMap::from([
            ("rhythm-analysis".into(), "true".into()),
            ("rhythm-speed".into(), "2.5".into()),
            ("speed".into(), "0.75".into()),
        ]);
        let config = build_config(&fields);
        config.validate_rhythm_speed().unwrap();
        let renderer = config.to_config();
        assert_eq!(renderer.rhythm_speed, 2.5);
        assert_eq!(renderer.speed, 0.75);
        assert_eq!(config.canvas_resolution().unwrap(), (1920, 1080));
        assert_eq!(config.output_resolution().unwrap(), (1920, 1272));
    }

    #[test]
    fn rhythm_flow_speed_rejects_invalid_values_and_accepts_bounds() {
        for value in ["bad", "NaN", "inf", "-1", "0", "0.01", "10.1"] {
            let fields = HashMap::from([
                ("rhythm-analysis".into(), "true".into()),
                ("rhythm-speed".into(), value.into()),
            ]);
            assert!(
                build_config(&fields).validate_rhythm_speed().is_err(),
                "accepted {value}"
            );
        }
        for value in ["0.1", "1", "10"] {
            let fields = HashMap::from([
                ("rhythm-analysis".into(), "true".into()),
                ("rhythm-speed".into(), value.into()),
            ]);
            assert!(
                build_config(&fields).validate_rhythm_speed().is_ok(),
                "rejected {value}"
            );
        }
    }

    #[test]
    fn rhythm_flow_speed_round_trips_and_old_configs_default_to_one() {
        let config = build_config(&HashMap::from([
            ("rhythm-analysis".into(), "true".into()),
            ("rhythm-speed".into(), "3".into()),
        ]));
        let mut json = serde_json::to_value(&config).unwrap();
        assert_eq!(json["rhythmSpeed"], 3.0);
        let loaded: crate::render::RenderConfig = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(loaded.rhythm_speed, 3.0);
        json.as_object_mut().unwrap().remove("rhythmSpeed");
        let legacy: crate::render::RenderConfig = serde_json::from_value(json).unwrap();
        assert_eq!(legacy.rhythm_speed, 1.0);
    }

    #[test]
    fn rhythm_custom_colors_survive_json_and_renderer_conversion() {
        let mut config = crate::render::RenderConfig::default();
        assert!(config.rhythm_colors.is_none());
        config.rhythm_colors = Some(["#243D52".into(), "#E6D9CD".into(), "#82718E".into()]);
        let mut json = serde_json::to_value(&config).unwrap();
        let loaded: crate::render::RenderConfig = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(loaded.rhythm_colors, config.rhythm_colors);
        assert_eq!(loaded.to_config().rhythm_colors, config.rhythm_colors);
        json.as_object_mut().unwrap().remove("rhythmColors");
        let legacy: crate::render::RenderConfig = serde_json::from_value(json).unwrap();
        assert!(legacy.to_config().rhythm_colors.is_none());
    }

    #[test]
    fn judgment_zone_multipart_and_opacity_gap_round_trip() {
        let defaults = build_config(&HashMap::new());
        assert!(!defaults.judgment_zone_display);
        assert!(defaults.judgment_zone_sweep_union);
        assert!(!defaults.challenge_judge);
        assert_eq!(defaults.judgment_zone_opacity_min, 0.0);
        assert_eq!(defaults.judgment_zone_opacity_max, 100.0);
        assert!(defaults.judgment_zone_perfect && defaults.judgment_zone_tap);

        let fields = HashMap::from([
            ("judgment-zone-display".into(), "true".into()),
            ("judgment-zone-sweep-union".into(), "false".into()),
            ("challenge-judge".into(), "true".into()),
            ("judgment-zone-opacity-min".into(), "96".into()),
            ("judgment-zone-opacity-max".into(), "98".into()),
            ("judgment-zone-early-bad".into(), "false".into()),
            ("judgment-zone-drag".into(), "false".into()),
        ]);
        let config = build_config(&fields);
        assert!(config.judgment_zone_display);
        assert!(!config.judgment_zone_sweep_union);
        assert!(config.challenge_judge);
        assert_eq!(config.judgment_zone_opacity_min, 90.0);
        assert_eq!(config.judgment_zone_opacity_max, 100.0);
        assert!(!config.judgment_zone_early_bad);
        assert!(config.judgment_zone_perfect);
        assert!(!config.judgment_zone_drag);
        let renderer = config.to_config();
        assert!(renderer.judgment_zone_display);
        assert!(!renderer.judgment_zone_sweep_union);
        assert!(renderer.challenge_judge);
        assert_eq!(renderer.judgment_zone_opacity_min, 90.0);
        assert_eq!(renderer.judgment_zone_opacity_max, 100.0);
        assert!(!renderer.judgment_zone_early_bad);
        assert!(!renderer.judgment_zone_drag);
    }

    #[test]
    fn rhythm_target_resolution_derives_chart_canvas_and_keeps_total_output() {
        let fields = HashMap::from([
            ("resolution".into(), "1280x720".into()),
            ("rhythm-analysis".into(), "true".into()),
            ("rhythm-target-resolution".into(), "1920x1080".into()),
        ]);
        let config = build_config(&fields);
        assert_eq!(config.rhythm_target_resolution, Some((1920, 1080)));
        assert_eq!(config.canvas_resolution().unwrap(), (1920, 888));
        assert_eq!(config.output_resolution().unwrap(), (1920, 1080));

        let too_short = HashMap::from([
            ("rhythm-analysis".into(), "true".into()),
            ("rhythm-target-resolution".into(), "1920x200".into()),
        ]);
        assert!(build_config(&too_short).canvas_resolution().is_err());
    }
}
