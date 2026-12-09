//! Browser login and native bearer authentication for the render server.
use anyhow::{bail, Result};
use axum::{
    extract::{DefaultBodyLimit, Form, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;

const SESSION_TTL: Duration = Duration::from_secs(12 * 60 * 60);
const MAX_SESSIONS: usize = 128;
const LOGIN_HTML: &str = include_str!("server_login.html");
const TOKEN_SETTINGS: &str = "/settings/token";
const INVALID_TOKEN: &str = "Use 8–256 printable ASCII characters without spaces. / 请输入 8–256 个不含空格的可打印 ASCII 字符。";

#[derive(Clone)]
pub(crate) struct Auth(Arc<Gate>);

#[derive(Clone)]
pub(crate) struct WebSession(Auth, String);

impl WebSession {
    pub(crate) fn valid(&self) -> bool {
        self.0.session_valid(&self.1)
    }
}

struct Gate {
    cookie_name: String,
    state: Mutex<Credentials>,
    failed_logins: Mutex<VecDeque<Instant>>,
}

struct Credentials {
    token: String,
    sessions: VecDeque<(String, Instant)>,
}

fn valid_token(token: &str) -> bool {
    (8..=256).contains(&token.len()) && token.bytes().all(|byte| byte.is_ascii_graphic())
}

impl Credentials {
    fn matches_token(&self, token: &str) -> bool {
        bool::from(self.token.as_bytes().ct_eq(token.as_bytes()))
    }

    fn session_valid(&self, supplied: &str) -> bool {
        let now = Instant::now();
        supplied.len() == 64
            && self.sessions.iter().any(|(key, expiry)| {
                *expiry > now && bool::from(key.as_bytes().ct_eq(supplied.as_bytes()))
            })
    }

    fn insert_session(&mut self, key: String) {
        let now = Instant::now();
        self.sessions.retain(|(_, expiry)| *expiry > now);
        if self.sessions.len() >= MAX_SESSIONS {
            self.sessions.pop_front();
        }
        self.sessions.push_back((key, now + SESSION_TTL));
    }
}

impl Auth {
    pub(crate) fn new(token: Option<String>) -> Result<Self> {
        let configured = token.filter(|token| !token.is_empty());
        let generated = configured.is_none();
        let token = match configured {
            Some(token) if valid_token(&token) => token,
            Some(_) => bail!("The render server access token must be 8–256 printable ASCII characters without spaces"),
            None => {
                const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
                random_bytes::<16>()?.into_iter().map(|byte| ALPHABET[(byte & 63) as usize] as char).collect()
            }
        };
        let cookie_name = format!("phitkc_render_{}", random_hex::<8>()?);
        if generated {
            log::info!("[server] Generated WebUI access token: {token}");
        }
        Ok(Self(Arc::new(Gate {
            cookie_name,
            state: Mutex::new(Credentials {
                token,
                sessions: VecDeque::new(),
            }),
            failed_logins: Mutex::new(VecDeque::new()),
        })))
    }

    fn state(&self) -> MutexGuard<'_, Credentials> {
        self.0.state.lock().unwrap_or_else(|err| err.into_inner())
    }

    pub(crate) fn access_token(&self) -> String {
        self.state().token.clone()
    }

    pub(crate) fn protect(&self, mut router: Router, allow_token_change: bool) -> Router {
        if allow_token_change {
            router = router.merge(
                Router::new()
                    .route(TOKEN_SETTINGS, get(token_page).post(change_token))
                    .layer(DefaultBodyLimit::max(4096))
                    .with_state(self.clone()),
            );
        }
        router
            .layer(middleware::from_fn_with_state(self.clone(), authorize))
            .merge(
                Router::new()
                    .route("/login", get(login_page).post(login))
                    .route("/logout", post(logout))
                    .layer(DefaultBodyLimit::max(4096))
                    .with_state(self.clone()),
            )
    }

    fn session(&self, headers: &HeaderMap) -> Option<String> {
        let supplied = headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find_map(|(name, value)| (name == self.0.cookie_name).then_some(value))?;
        self.session_valid(supplied).then(|| supplied.to_owned())
    }

    fn session_valid(&self, key: &str) -> bool {
        self.state().session_valid(key)
    }

    fn allow_failed_login(&self) -> bool {
        let now = Instant::now();
        let mut failures = self
            .0
            .failed_logins
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        while failures
            .front()
            .is_some_and(|time| now.duration_since(*time) >= Duration::from_secs(60))
        {
            failures.pop_front();
        }
        if failures.len() >= 16 {
            return false;
        }
        failures.push_back(now);
        true
    }

    fn cookie(&self, value: &str, age: u64, secure: bool) -> HeaderValue {
        let secure = if secure { "; Secure" } else { "" };
        HeaderValue::from_str(&format!(
            "{}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={age}{secure}",
            self.0.cookie_name
        ))
        .expect("generated cookie uses only ASCII")
    }
}

fn random_bytes<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|error| anyhow::anyhow!("OS randomness unavailable: {error}"))?;
    Ok(bytes)
}

fn random_hex<const N: usize>() -> Result<String> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    Ok(random_bytes::<N>()?
        .into_iter()
        .flat_map(|b| {
            [
                HEX[(b >> 4) as usize] as char,
                HEX[(b & 15) as usize] as char,
            ]
        })
        .collect())
}

fn host(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
}

/// Returns the browser's validated origin scheme when present. An Origin from
/// another host/port (including `null`) never has render-server access, even on
/// loopback. Native API clients need not send Origin.
fn origin(headers: &HeaderMap) -> Result<Option<&str>, StatusCode> {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return Ok(None);
    };
    let denied = StatusCode::FORBIDDEN;
    let (scheme, authority) = origin
        .to_str()
        .map_err(|_| denied)?
        .split_once("://")
        .ok_or(denied)?;
    if !matches!(scheme, "http" | "https")
        || authority.is_empty()
        || authority.contains(['/', '?', '#', '@', '\\'])
    {
        return Err(denied);
    }
    let request_host = host(headers).ok_or(denied)?;
    if authority.eq_ignore_ascii_case(request_host) {
        return Ok(Some(scheme));
    }
    // Browsers omit the default port when serializing Origin.
    let port = if scheme == "https" { ":443" } else { ":80" };
    if request_host
        .strip_suffix(port)
        .is_some_and(|value| authority.eq_ignore_ascii_case(value))
    {
        return Ok(Some(scheme));
    }
    Err(denied)
}

fn safe_next(value: Option<&str>) -> &str {
    let value = value.unwrap_or("/");
    let (path, query) = value.split_once('?').unwrap_or((value, ""));
    if path == TOKEN_SETTINGS && query.is_empty() {
        return TOKEN_SETTINGS;
    }
    if !matches!(query, "" | "inline=1" | "inline=true") {
        return "/";
    }
    if let Some(id) = path
        .strip_prefix("/api/jobs/")
        .and_then(|p| p.strip_suffix("/download"))
    {
        if (1..=96).contains(&id.len())
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return value;
        }
    }
    "/"
}

fn escape_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn uncached(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
        .headers_mut()
        .entry(header::REFERRER_POLICY)
        .or_insert(HeaderValue::from_static("no-referrer"));
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

async fn authorize(State(auth): State<Auth>, mut req: Request, next: Next) -> Response {
    let headers = req.headers();
    let websocket = req.uri().path() == "/render";
    let mutating = !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    let Ok(browser_origin) = origin(headers) else {
        return uncached(StatusCode::FORBIDDEN.into_response());
    };
    let token_matches = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split_once(' '))
        .is_some_and(|(scheme, token)| {
            scheme.eq_ignore_ascii_case("bearer") && auth.state().matches_token(token)
        });
    if !token_matches {
        let Some(key) = auth.session(headers) else {
            if headers.contains_key(header::AUTHORIZATION) && !auth.allow_failed_login() {
                return uncached(
                    (StatusCode::TOO_MANY_REQUESTS, [(header::RETRY_AFTER, "60")]).into_response(),
                );
            }
            let document = req.method() == Method::GET
                && (req.uri().path() == "/"
                    || req.uri().path() == TOKEN_SETTINGS
                    || (!websocket
                        && headers
                            .get(header::ACCEPT)
                            .and_then(|v| v.to_str().ok())
                            .is_some_and(|v| v.contains("text/html"))));
            if document {
                let target = safe_next(req.uri().path_and_query().map(|v| v.as_str()));
                // Safe paths contain ASCII only. The only embedded query is the
                // download's inline flag; urlencoded form decoding preserves it.
                let target = target.replace('?', "%3F").replace('=', "%3D");
                return uncached(Redirect::to(&format!("/login?next={target}")).into_response());
            }
            return uncached(
                (
                    StatusCode::UNAUTHORIZED,
                    [(header::WWW_AUTHENTICATE, "Bearer realm=\"Phi-TKC\"")],
                    "Render server authentication required",
                )
                    .into_response(),
            );
        };
        if (mutating || websocket) && browser_origin.is_none() {
            return uncached(StatusCode::FORBIDDEN.into_response());
        }
        if websocket {
            req.extensions_mut().insert(WebSession(auth.clone(), key));
        }
    }
    uncached(next.run(req).await)
}

#[derive(Default, Deserialize)]
struct ReturnTo {
    next: Option<String>,
}

#[derive(Deserialize)]
struct Login {
    token: String,
    next: Option<String>,
}

#[derive(Clone, Copy)]
enum FormPage {
    Login,
    ChangeToken,
}

fn page(status: StatusCode, target: &str, message: &str, form: FormPage) -> Response {
    let (title, intro, action, label, autocomplete, button, link) = match form {
        FormPage::Login => (
            "Phi-TKC Render Server",
            "Enter the server access token to continue. / 输入访问令牌后进入渲染界面。",
            "/login",
            "Access token / 访问令牌",
            "current-password",
            "Sign in / 登录",
            "",
        ),
        FormPage::ChangeToken => (
            "Change access token / 修改访问令牌",
            INVALID_TOKEN,
            TOKEN_SETTINGS,
            "New access token / 新访问令牌",
            "new-password",
            "Save / 保存",
            r#"<p><a href="/">Back to renderer / 返回渲染界面</a></p>"#,
        ),
    };
    let html = LOGIN_HTML
        .replace("%%TITLE%%", title)
        .replace("%%INTRO%%", intro)
        .replace("%%ACTION%%", action)
        .replace("%%LABEL%%", label)
        .replace("%%AUTOCOMPLETE%%", autocomplete)
        .replace("%%SUBMIT%%", button)
        .replace("%%LINK%%", link)
        .replace("%%NEXT%%", &escape_attribute(target))
        .replace("%%ERROR%%", message);
    let mut response = uncached((status, Html(html)).into_response());
    // no-referrer makes a browser's form POST serialize Origin as `null`.
    // This form only submits to this origin and still requires its Origin.
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'"));
    response
}

fn session_redirect(auth: &Auth, target: &str, key: &str, secure: bool) -> Response {
    let mut response = uncached(Redirect::to(target).into_response());
    response.headers_mut().insert(
        header::SET_COOKIE,
        auth.cookie(key, SESSION_TTL.as_secs(), secure),
    );
    response
}

async fn login_page(
    State(auth): State<Auth>,
    headers: HeaderMap,
    Query(query): Query<ReturnTo>,
) -> Response {
    let target = safe_next(query.next.as_deref());
    if auth.session(&headers).is_some() {
        return uncached(Redirect::to(target).into_response());
    }
    page(StatusCode::OK, target, "", FormPage::Login)
}

async fn login(
    State(auth): State<Auth>,
    headers: HeaderMap,
    form: Result<Form<Login>, axum::extract::rejection::FormRejection>,
) -> Response {
    use FormPage::Login as LoginPage;
    let Ok(Form(form)) = form else {
        return page(
            StatusCode::BAD_REQUEST,
            "/",
            "Invalid login form. / 登录表单无效。",
            LoginPage,
        );
    };
    let target = safe_next(form.next.as_deref());
    let Ok(Some(scheme)) = origin(&headers) else {
        return page(StatusCode::FORBIDDEN, target, "Open the login page from the render server and try again. / 请直接打开渲染服务器的登录页后重试。", LoginPage);
    };
    let mut state = auth.state();
    if !state.matches_token(&form.token) {
        if !auth.allow_failed_login() {
            return page(
                StatusCode::TOO_MANY_REQUESTS,
                target,
                "Too many attempts. Try again in a minute. / 尝试过多，请稍后再试。",
                LoginPage,
            );
        }
        return page(
            StatusCode::UNAUTHORIZED,
            target,
            "Invalid access token. / 访问令牌不正确。",
            LoginPage,
        );
    }
    let Ok(key) = random_hex::<32>() else {
        return page(
            StatusCode::INTERNAL_SERVER_ERROR,
            target,
            "Unable to create a session. / 无法创建会话。",
            LoginPage,
        );
    };
    state.insert_session(key.clone());
    session_redirect(&auth, target, &key, scheme == "https")
}

async fn token_page(Query(query): Query<TokenPageQuery>) -> Response {
    let message = if query.saved == Some(1) {
        "Access token updated. / 访问令牌已更新。"
    } else {
        ""
    };
    page(StatusCode::OK, "/", message, FormPage::ChangeToken)
}

#[derive(Deserialize)]
struct TokenPageQuery {
    saved: Option<u8>,
}

async fn change_token(
    State(auth): State<Auth>,
    headers: HeaderMap,
    form: Result<Form<Login>, axum::extract::rejection::FormRejection>,
) -> Response {
    use FormPage::ChangeToken as TokenPage;
    let (Ok(Some(scheme)), Some(session)) = (origin(&headers), auth.session(&headers)) else {
        return page(
            StatusCode::FORBIDDEN,
            "/",
            "Sign in again to change the access token. / 请重新登录后修改令牌。",
            TokenPage,
        );
    };
    let Ok(Form(form)) = form else {
        return page(StatusCode::BAD_REQUEST, "/", INVALID_TOKEN, TokenPage);
    };
    if !valid_token(&form.token) {
        return page(StatusCode::BAD_REQUEST, "/", INVALID_TOKEN, TokenPage);
    }
    let Ok(key) = random_hex::<32>() else {
        return page(
            StatusCode::INTERNAL_SERVER_ERROR,
            "/",
            "Unable to create a session. / 无法创建会话。",
            TokenPage,
        );
    };
    let mut state = auth.state();
    // Recheck after acquiring the lock in case a concurrent edit or logout revoked this session.
    if !state.session_valid(&session) {
        return page(
            StatusCode::FORBIDDEN,
            "/",
            "Sign in again to change the access token. / 请重新登录后修改令牌。",
            TokenPage,
        );
    }
    state.token = form.token;
    state.sessions.clear();
    state.insert_session(key.clone());
    session_redirect(&auth, "/settings/token?saved=1", &key, scheme == "https")
}

async fn logout(State(auth): State<Auth>, headers: HeaderMap) -> Response {
    let Ok(Some(scheme)) = origin(&headers) else {
        return page(
            StatusCode::FORBIDDEN,
            "/",
            "Unable to sign out from this page. / 无法从此页面退出登录。",
            FormPage::Login,
        );
    };
    if let Some(key) = auth.session(&headers) {
        auth.state().sessions.retain(|(stored, _)| stored != &key);
    }
    let mut response = uncached(Redirect::to("/").into_response());
    response
        .headers_mut()
        .insert(header::SET_COOKIE, auth.cookie("", 0, scheme == "https"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use tower::ServiceExt;

    const TOKEN: &str = "safe-test-token-0000";

    fn setup(token: Option<&str>) -> Router {
        Auth::new(token.map(str::to_owned)).unwrap().protect(
            Router::new()
                .route("/", get(|| async { "WebUI" }))
                .route("/render", get(|| async { "socket handler" }))
                .route("/api/render", post(|| async { "render handler" }))
                .route(
                    "/api/jobs/{id}/download",
                    get(|| async { "download handler" }),
                ),
            true,
        )
    }

    #[test]
    fn validates_and_generates_access_tokens() {
        let token = Auth::new(None).unwrap().access_token();
        assert_eq!(token.len(), 16);
        assert!(token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')));
        assert_ne!(
            token,
            Auth::new(Some(String::new())).unwrap().access_token()
        );
        assert!(Auth::new(Some("seven77".into())).is_err());
        assert!(Auth::new(Some("not valid".into())).is_err());
        for text in ["valid888".to_owned(), "x".repeat(256)] {
            assert_eq!(Auth::new(Some(text.clone())).unwrap().access_token(), text);
        }
        assert!(Auth::new(Some("x".repeat(257))).is_err());
        for next in [
            "//other",
            "/api/jobs/../download",
            "/api/jobs/a/download?inline=1&key=x",
            "/api/jobs/evil%2ftext/download",
        ] {
            assert_eq!(safe_next(Some(next)), "/");
        }
    }

    #[tokio::test]
    async fn protects_entire_service_and_rejects_foreign_origins() {
        let app = setup(Some(TOKEN));
        let request = |method, path| {
            Request::builder()
                .method(method)
                .uri(path)
                .header(header::HOST, "127.0.0.1:6787")
        };
        for (method, path) in [
            ("POST", "/api/render"),
            ("GET", "/render"),
            ("GET", "/api/jobs/abc/download"),
        ] {
            let result = app
                .clone()
                .oneshot(request(method, path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(result.status(), StatusCode::UNAUTHORIZED);
        }
        let result = app
            .clone()
            .oneshot(
                request("POST", "/api/render")
                    .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(result.status(), StatusCode::OK);
        let result = app
            .oneshot(
                request("GET", "/render")
                    .header(header::ORIGIN, "https://other.example")
                    .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(result.status(), StatusCode::FORBIDDEN);
        let result = setup(None)
            .oneshot(
                Request::builder()
                    .uri("/api/render")
                    .header(header::HOST, "other.example:6787")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(result.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn browser_login_preserves_download_and_issues_revocable_cookie() {
        let app = setup(Some(TOKEN));
        let request = |method, path| {
            Request::builder()
                .method(method)
                .uri(path)
                .header(header::HOST, "127.0.0.1:6787")
        };
        let path = "/api/jobs/abc-1/download?inline=1";
        let response = app
            .clone()
            .oneshot(
                request("GET", path)
                    .header(header::ACCEPT, "text/html")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let location = response.headers()[header::LOCATION]
            .to_str()
            .unwrap()
            .to_owned();
        assert!(location.starts_with("/login?next="));
        let response = app
            .clone()
            .oneshot(request("GET", &location).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.headers()[header::REFERRER_POLICY], "same-origin");
        let html = to_bytes(response.into_body(), 16 * 1024).await.unwrap();
        assert!(String::from_utf8_lossy(&html).contains(path));
        let response = app
            .clone()
            .oneshot(
                request("POST", "/login")
                    .header(header::ORIGIN, "http://127.0.0.1:6787")
                    .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                    .body(Body::from(format!(
                        "token={TOKEN}&next=%2Fapi%2Fjobs%2Fabc-1%2Fdownload%3Finline%3D1"
                    )))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(response.headers()[header::LOCATION], path);
        let header = response.headers()[header::SET_COOKIE].to_str().unwrap();
        assert!(
            header.contains("HttpOnly")
                && header.contains("SameSite=Strict")
                && !header.contains(TOKEN)
        );
        let cookie = header.split(';').next().unwrap().to_owned();
        let response = app
            .clone()
            .oneshot(
                request("GET", path)
                    .header(header::COOKIE, &cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let response = app
            .clone()
            .oneshot(
                request("POST", "/api/render")
                    .header(header::COOKIE, &cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        let response = app
            .clone()
            .oneshot(
                request("POST", "/logout")
                    .header(header::ORIGIN, "http://127.0.0.1:6787")
                    .header(header::COOKIE, &cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let response = app
            .oneshot(
                request("GET", path)
                    .header(header::COOKIE, &cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
    #[tokio::test]
    async fn token_change_revokes_old_credentials_and_keeps_the_submitting_browser() {
        let app = setup(Some(TOKEN));
        let address = "127.0.0.1:6787";
        let same_origin = "http://127.0.0.1:6787";
        let submit = |path, value: &str, origin: &str| {
            Request::builder()
                .method("POST")
                .uri(path)
                .header(header::HOST, address)
                .header(header::ORIGIN, origin)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(format!("token={value}")))
                .unwrap()
        };
        let rejected = app
            .clone()
            .oneshot(submit("/login", TOKEN, "null"))
            .await
            .unwrap();
        assert_eq!(rejected.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            rejected.headers()[header::CONTENT_TYPE],
            "text/html; charset=utf-8"
        );
        let login = app
            .clone()
            .oneshot(submit("/login", TOKEN, same_origin))
            .await
            .unwrap();
        let cookie = login.headers()[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap();
        let change_page = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(TOKEN_SETTINGS)
                    .header(header::HOST, address)
                    .header(header::COOKIE, cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(change_page.status(), StatusCode::OK);
        assert_eq!(
            change_page.headers()[header::REFERRER_POLICY],
            "same-origin"
        );
        let mut change = submit(TOKEN_SETTINGS, "newtok88", "https://foreign.example");
        change
            .headers_mut()
            .insert(header::COOKIE, cookie.parse().unwrap());
        assert_eq!(
            app.clone().oneshot(change).await.unwrap().status(),
            StatusCode::FORBIDDEN
        );
        let mut change = submit(TOKEN_SETTINGS, "newtok88", same_origin);
        change
            .headers_mut()
            .insert(header::COOKIE, cookie.parse().unwrap());
        let saved = app.clone().oneshot(change).await.unwrap();
        assert_eq!(saved.status(), StatusCode::SEE_OTHER);
        let new_cookie = saved.headers()[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap();
        assert_ne!(new_cookie, cookie);
        let get = |name, value: &str| {
            Request::builder()
                .uri("/api/jobs/abc/download")
                .header(header::HOST, address)
                .header(name, value)
                .body(Body::empty())
                .unwrap()
        };
        for (header, value, code) in [
            (header::COOKIE, cookie.to_owned(), StatusCode::UNAUTHORIZED),
            (header::COOKIE, new_cookie.to_owned(), StatusCode::OK),
            (
                header::AUTHORIZATION,
                format!("Bearer {TOKEN}"),
                StatusCode::UNAUTHORIZED,
            ),
            (
                header::AUTHORIZATION,
                "Bearer newtok88".to_owned(),
                StatusCode::OK,
            ),
        ] {
            assert_eq!(
                app.clone()
                    .oneshot(get(header, &value))
                    .await
                    .unwrap()
                    .status(),
                code
            );
        }
    }
}
