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
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;

const SESSION_TTL: Duration = Duration::from_secs(12 * 60 * 60);
const MAX_SESSIONS: usize = 128;
const LOGIN_HTML: &str = include_str!("server_login.html");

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
    token: Option<String>,
    cookie_name: String,
    sessions: Mutex<VecDeque<(String, Instant)>>,
    failed_logins: Mutex<VecDeque<Instant>>,
}

impl Auth {
    pub(crate) fn for_listener(addr: SocketAddr, token: Option<String>) -> Result<Self> {
        let token = token.filter(|token| !token.is_empty());
        if let Some(token) = &token {
            if !(16..=256).contains(&token.len()) || !token.bytes().all(|b| b.is_ascii_graphic()) {
                bail!("The render server access token must be 16–256 printable ASCII characters without spaces");
            }
        } else if !loopback(addr.ip()) {
            bail!("Non-loopback render server listeners require an access token (set PHI_TKC_SERVER_TOKEN for the CLI)");
        }
        Ok(Self(Arc::new(Gate {
            cookie_name: format!("phitkc_render_{}", random_hex::<8>()?),
            token,
            sessions: Mutex::new(VecDeque::new()),
            failed_logins: Mutex::new(VecDeque::new()),
        })))
    }

    pub(crate) fn access_token(&self) -> Option<&str> {
        self.0.token.as_deref()
    }

    pub(crate) fn protect(&self, router: Router) -> Router {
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

    fn token_matches(&self, provided: &str) -> bool {
        self.access_token()
            .is_some_and(|token| bool::from(token.as_bytes().ct_eq(provided.as_bytes())))
    }

    fn session(&self, headers: &HeaderMap) -> Option<String> {
        let supplied = headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find_map(|(name, value)| (name == self.0.cookie_name).then_some(value))?;
        self.session_valid(supplied).then(|| supplied.to_owned())
    }

    fn session_valid(&self, supplied: &str) -> bool {
        if supplied.len() != 64 {
            return false;
        }
        let now = Instant::now();
        self.0
            .sessions
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .iter()
            .any(|(key, expires)| {
                *expires > now && bool::from(key.as_bytes().ct_eq(supplied.as_bytes()))
            })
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

fn random_hex<const N: usize>() -> Result<String> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|error| anyhow::anyhow!("OS randomness unavailable: {error}"))?;
    Ok(bytes
        .into_iter()
        .flat_map(|b| {
            [
                HEX[(b >> 4) as usize] as char,
                HEX[(b & 15) as usize] as char,
            ]
        })
        .collect())
}

fn loopback(ip: IpAddr) -> bool {
    ip.is_loopback()
        || matches!(ip, IpAddr::V6(v6) if v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback()))
}

fn host(headers: &HeaderMap) -> Option<&str> {
    headers.get(header::HOST).and_then(|v| v.to_str().ok())
}

fn local_host(headers: &HeaderMap) -> bool {
    host(headers)
        .and_then(|v| v.parse::<axum::http::uri::Authority>().ok())
        .is_some_and(|authority| {
            let name = authority.host().trim_matches(['[', ']']);
            name.eq_ignore_ascii_case("localhost") || name.parse::<IpAddr>().is_ok_and(loopback)
        })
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
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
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
            scheme.eq_ignore_ascii_case("bearer") && auth.token_matches(token)
        });
    if auth.access_token().is_none() {
        // Disallow remote domains which resolve (or rebind) to the loopback listener.
        if !local_host(headers) {
            return uncached(StatusCode::FORBIDDEN.into_response());
        }
    } else if !token_matches {
        let Some(key) = auth.session(headers) else {
            if headers.contains_key(header::AUTHORIZATION) && !auth.allow_failed_login() {
                return uncached(
                    (StatusCode::TOO_MANY_REQUESTS, [(header::RETRY_AFTER, "60")]).into_response(),
                );
            }
            let document = req.method() == Method::GET
                && (req.uri().path() == "/"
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

fn page(status: StatusCode, target: &str, error: &str) -> Response {
    let html = LOGIN_HTML
        .replace("%%NEXT%%", &escape_attribute(target))
        .replace("%%ERROR%%", error);
    let mut response = uncached((status, Html(html)).into_response());
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'"));
    response
}

async fn login_page(
    State(auth): State<Auth>,
    headers: HeaderMap,
    Query(query): Query<ReturnTo>,
) -> Response {
    let target = safe_next(query.next.as_deref());
    if auth.access_token().is_none() {
        if !local_host(&headers) {
            return uncached(StatusCode::FORBIDDEN.into_response());
        }
        return uncached(Redirect::to(target).into_response());
    }
    if auth.session(&headers).is_some() {
        return uncached(Redirect::to(target).into_response());
    }
    page(StatusCode::OK, target, "")
}

async fn login(State(auth): State<Auth>, headers: HeaderMap, Form(form): Form<Login>) -> Response {
    let Ok(Some(scheme)) = origin(&headers) else {
        return uncached(StatusCode::FORBIDDEN.into_response());
    };
    let target = safe_next(form.next.as_deref());
    if auth.access_token().is_none() {
        if !local_host(&headers) {
            return uncached(StatusCode::FORBIDDEN.into_response());
        }
        return uncached(Redirect::to(target).into_response());
    }
    if !auth.token_matches(&form.token) {
        if !auth.allow_failed_login() {
            return page(
                StatusCode::TOO_MANY_REQUESTS,
                target,
                "Too many attempts. Try again in a minute. / 尝试过多，请稍后再试。",
            );
        }
        return page(
            StatusCode::UNAUTHORIZED,
            target,
            "Invalid access token. / 访问令牌不正确。",
        );
    }
    let Ok(key) = random_hex::<32>() else {
        return page(
            StatusCode::INTERNAL_SERVER_ERROR,
            target,
            "Unable to create a session. / 无法创建会话。",
        );
    };
    let mut sessions = auth
        .0
        .sessions
        .lock()
        .unwrap_or_else(|err| err.into_inner());
    let now = Instant::now();
    sessions.retain(|(_, expiry)| *expiry > now);
    if sessions.len() >= MAX_SESSIONS {
        sessions.pop_front();
    }
    sessions.push_back((key.clone(), now + SESSION_TTL));
    let mut response = uncached(Redirect::to(target).into_response());
    response.headers_mut().insert(
        header::SET_COOKIE,
        auth.cookie(&key, SESSION_TTL.as_secs(), scheme == "https"),
    );
    response
}

async fn logout(State(auth): State<Auth>, headers: HeaderMap) -> Response {
    let Ok(Some(scheme)) = origin(&headers) else {
        return uncached(StatusCode::FORBIDDEN.into_response());
    };
    if let Some(key) = auth.session(&headers) {
        auth.0
            .sessions
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .retain(|(stored, _)| stored != &key);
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
        let addr = if token.is_some() {
            "0.0.0.0:6787"
        } else {
            "127.0.0.1:6787"
        };
        Auth::for_listener(addr.parse().unwrap(), token.map(str::to_owned))
            .unwrap()
            .protect(
                Router::new()
                    .route("/", get(|| async { "WebUI" }))
                    .route("/render", get(|| async { "socket handler" }))
                    .route("/api/render", post(|| async { "render handler" }))
                    .route(
                        "/api/jobs/{id}/download",
                        get(|| async { "download handler" }),
                    ),
            )
    }

    #[test]
    fn non_loopback_needs_valid_token() {
        for addr in ["0.0.0.0:1", "[::]:1", "192.168.0.2:1"] {
            assert!(Auth::for_listener(addr.parse().unwrap(), None).is_err());
            assert!(Auth::for_listener(addr.parse().unwrap(), Some("short".into())).is_err());
            assert!(Auth::for_listener(addr.parse().unwrap(), Some(TOKEN.into())).is_ok());
        }
        for addr in ["127.0.0.1:1", "[::1]:1", "[::ffff:127.0.0.1]:1"] {
            assert!(Auth::for_listener(addr.parse().unwrap(), None).is_ok());
        }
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
                    .uri("/")
                    .header(header::HOST, "other.example:6787")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(result.status(), StatusCode::FORBIDDEN);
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
}
