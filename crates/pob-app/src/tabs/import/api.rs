//! The Path of Exile API (`Classes/PoEAPI.lua` and `LaunchServer.lua`): OAuth login with PKCE
//! through a local callback server, token refresh, and the rate-limited character endpoints.
//! Every call blocks, so the tab runs them on worker threads. Requests go through a
//! `Transport` (`launch:DownloadPage`), so tests run without the network.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use pob_build::share::base64_encode;
use pob_trade::RateLimiter;
use pob_trade::transport::{HttpRequest, HttpResponse, HttpTransport, Transport};
use serde_json::Value as Json;
use sha2::{Digest, Sha256};

use super::sites::{connection, url_decode};

const CLIENT_ID: &str = "pob";
const SCOPES: [&str; 4] = ["account:profile", "account:leagues", "account:characters", "account:trade"];
const AUTHORIZE_URL: &str = "https://www.pathofexile.com/oauth/authorize";
const TOKEN_URL: &str = "https://www.pathofexile.com/oauth/token";
const API_URL: &str = "https://api.pathofexile.com";
const CALLBACK_PORTS: [u16; 3] = [49082, 49083, 49084];
/// How long `LaunchServer.lua` waits for the browser (`stopAt = os.time() + 60`).
pub const LOGIN_TIMEOUT: Duration = Duration::from_secs(60);

/// The realm the character endpoints use (`realmList`).
pub const REALM_CODE: &str = "poe2";

pub use crate::settings::ApiTokens as Tokens;

impl Tokens {
    pub(super) fn expired(&self) -> bool {
        self.expiry < now()
    }

    /// The token endpoint's JSON response.
    fn from_response(body: &str) -> Result<Self> {
        let json: Json = serde_json::from_str(body).context("parsing the token response")?;
        let field = |k: &str| json.get(k).and_then(Json::as_str).map(str::to_string).ok_or_else(|| anyhow!("token response has no {k}"));
        let expires_in = json.get("expires_in").and_then(Json::as_i64).unwrap_or(0);
        Ok(Self { access: field("access_token")?, refresh: field("refresh_token")?, expiry: now() + expires_in })
    }
}

/// Why a request failed, as the import tab reports it.
#[derive(Debug, PartialEq)]
pub enum ApiError {
    /// No valid token, or it could not be refreshed: the user must log in.
    NoAuth,
    /// HTTP 429, or a request the rate limiter held back: when requests may go out again
    /// (seconds since the epoch).
    RateLimited(i64),
    /// Another HTTP status.
    Status(u16),
    Other(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::NoAuth => write!(f, "No auth token"),
            ApiError::RateLimited(_) => write!(f, "Response code: 429"),
            ApiError::Status(code) => write!(f, "Response code: {code}"),
            ApiError::Other(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ApiError {}

/// A PKCE login attempt: the verifier stays here, the challenge and state go in the URL.
pub struct Pkce {
    verifier: String,
    challenge: String,
    state: String,
}

impl Pkce {
    pub fn new() -> Result<Self> {
        let mut secret = [0u8; 32];
        getrandom::fill(&mut secret).map_err(|e| anyhow!("no random source: {e}"))?;
        let verifier = base64_url(&secret);
        let challenge = base64_url(&Sha256::digest(verifier.as_bytes()));
        let mut state = [0u8; 8];
        getrandom::fill(&mut state).map_err(|e| anyhow!("no random source: {e}"))?;
        let state = state.iter().map(|b| format!("{b:02x}")).collect();
        Ok(Self { verifier, challenge, state })
    }

    pub fn authorize_url(&self, port: u16) -> String {
        format!(
            "{AUTHORIZE_URL}?client_id={CLIENT_ID}&response_type=code&scope={}&state={}&code_challenge={}&code_challenge_method=S256&redirect_uri=http://localhost:{port}",
            SCOPES.join("%20"),
            self.state,
            self.challenge
        )
    }
}

/// `launch:DownloadPage` with the options' protocol and proxy.
pub fn transport() -> Result<HttpTransport> {
    HttpTransport::with_connection(&connection())
}

/// `FetchAuthToken`: waits up to `timeout` for the browser to come back to the local
/// server, then exchanges the code for tokens. `open` receives the authorization URL to show.
pub fn login(transport: &mut dyn Transport, pkce: &Pkce, timeout: Duration, open: impl FnOnce(&str)) -> Result<Tokens> {
    let (listener, port) = bind_callback_server()?;
    open(&pkce.authorize_url(port));
    let callback = wait_for_callback(&listener, timeout)?;
    if callback.state.as_deref() != Some(pkce.state.as_str()) {
        bail!("OAuth state mismatch");
    }
    let code = callback.code.ok_or_else(|| anyhow!(callback.error.unwrap_or_else(|| "No auth token".into())))?;
    let form = format!(
        "client_id={CLIENT_ID}&grant_type=authorization_code&code={code}&redirect_uri=http://localhost:{port}&scope={}&code_verifier={}",
        SCOPES.join(" "),
        pkce.verifier
    );
    request_tokens(transport, form)
}

/// `ValidateAuth`'s refresh: new tokens from the refresh token.
pub fn refresh(transport: &mut dyn Transport, tokens: &Tokens) -> Result<Tokens> {
    request_tokens(transport, format!("client_id={CLIENT_ID}&grant_type=refresh_token&refresh_token={}", tokens.refresh))
}

/// `/character/<realm>`: the account's characters.
pub fn character_list(transport: &mut dyn Transport, tokens: &mut Tokens) -> Result<String, ApiError> {
    download_with_rate_limit(transport, tokens, "character-list-request-limit-poe2", &format!("/character/{REALM_CODE}"))
}

/// `/character/<realm>/<name>`: a character with its passives, items and skills.
pub fn character(transport: &mut dyn Transport, tokens: &mut Tokens, name: &str) -> Result<String, ApiError> {
    download_with_rate_limit(transport, tokens, "character-request-limit-poe2", &format!("/character/{REALM_CODE}/{name}"))
}

/// `main.api.rateLimiter`: one for the whole app, as the limits are per account and IP.
static RATE_LIMITER: OnceLock<Mutex<RateLimiter>> = OnceLock::new();

/// `DownloadWithRateLimit`: waits for no one; a request the policy doesn't allow yet fails
/// with the time it would.
fn download_with_rate_limit(transport: &mut dyn Transport, tokens: &mut Tokens, policy: &str, endpoint: &str) -> Result<String, ApiError> {
    let start = now();
    let next = limiter().next_request_time(policy, start);
    if start < next {
        return Err(ApiError::RateLimited(next));
    }
    let id = limiter().insert_request(policy, None, start);
    let result = get(transport, tokens, endpoint);
    let mut limiter = limiter();
    limiter.finish_request(policy, id);
    let response = result?;
    limiter.update_from_header(&response.header, policy, now());
    match response.status() {
        Some(429) => Err(ApiError::RateLimited(limiter.next_request_time(policy, start))),
        Some(200..=299) => Ok(response.body),
        Some(status) => Err(ApiError::Status(status)),
        None => Err(ApiError::Other(response.error.unwrap_or_else(|| "no response".into()))),
    }
}

fn limiter() -> MutexGuard<'static, RateLimiter> {
    RATE_LIMITER.get_or_init(|| Mutex::new(RateLimiter::new())).lock().unwrap_or_else(PoisonError::into_inner)
}

/// `DownloadWithRefresh`: refreshes an expired token first, and once more after a 401. A
/// failed refresh is `NoAuth`, for the caller to forget the tokens.
fn get(transport: &mut dyn Transport, tokens: &mut Tokens, endpoint: &str) -> Result<HttpResponse, ApiError> {
    if tokens.expired() {
        *tokens = refresh(transport, tokens).map_err(|_| ApiError::NoAuth)?;
    }
    let response = get_once(transport, tokens, endpoint);
    if response.status() != Some(401) {
        return Ok(response);
    }
    *tokens = refresh(transport, tokens).map_err(|_| ApiError::NoAuth)?;
    Ok(get_once(transport, tokens, endpoint))
}

fn get_once(transport: &mut dyn Transport, tokens: &Tokens, endpoint: &str) -> HttpResponse {
    transport.send(&HttpRequest {
        url: format!("{API_URL}{endpoint}"),
        body: None,
        headers: vec![("Authorization".into(), format!("Bearer {}", tokens.access))],
    })
}

/// A token endpoint POST; the body is sent as Lua builds it, unescaped. Fails with the
/// transport's message (`errMsg`).
fn request_tokens(transport: &mut dyn Transport, form: String) -> Result<Tokens> {
    let response = transport.send(&HttpRequest {
        url: TOKEN_URL.into(),
        body: Some(form),
        headers: vec![("Content-Type".into(), "application/x-www-form-urlencoded".into())],
    });
    if let Some(error) = response.error {
        bail!(error);
    }
    Tokens::from_response(&response.body)
}

/// Binds the first free callback port on localhost (IPv4, as the redirect URI says).
fn bind_callback_server() -> Result<(TcpListener, u16)> {
    for port in CALLBACK_PORTS {
        if let Ok(listener) = TcpListener::bind(("127.0.0.1", port)) {
            return Ok((listener, port));
        }
    }
    bail!("could not start the login server on ports {CALLBACK_PORTS:?}")
}

/// What the browser's redirect carried.
#[derive(Debug, Default, PartialEq)]
struct Callback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// Accepts connections until one is the OAuth redirect or the minute is up. Other software
/// sometimes connects to new sockets, so unusable requests don't end the wait.
fn wait_for_callback(listener: &TcpListener, timeout: Duration) -> Result<Callback> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        match listener.accept() {
            Ok((stream, _)) => {
                if let Some(callback) = handle_connection(stream) {
                    return Ok(callback);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(e.into()),
        }
    }
    bail!("Timeout reached without a response received by the local server")
}

fn handle_connection(mut stream: TcpStream) -> Option<Callback> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).ok()?;
    let callback = parse_request_line(&line)?;
    let page = match (&callback.code, &callback.error) {
        (Some(_), _) => "<h1>PoB 2 - Authentication Successful</h1><p>Your authentication is complete! You can now return to the app.</p>".to_string(),
        (None, error) => format!("<h1>PoB 2 - Authentication Failed</h1><p>Authentication failed. Please try again.</p><code>{}</code>", error.as_deref().unwrap_or_default()),
    };
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\n<!DOCTYPE html><html><head><title>PoB 2 - Authentication</title></head><body style=\"background:#121212;color:#fff;font-family:Arial,sans-serif;text-align:center\">{page}</body></html>"
    );
    Some(callback)
}

/// The query of a `GET <path> HTTP/1.1` request line; `None` for anything else.
fn parse_request_line(line: &str) -> Option<Callback> {
    let mut parts = line.split_whitespace();
    if parts.next()? != "GET" {
        return None;
    }
    let path = parts.next()?;
    let query = path.split_once('?').map_or("", |(_, q)| q);
    let mut callback = Callback::default();
    let mut description = None;
    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else { continue };
        let value = url_decode(value);
        match key {
            "code" => callback.code = Some(value),
            "state" => callback.state = Some(value),
            "error" => callback.error = Some(value),
            "error_description" => description = Some(value),
            _ => {}
        }
    }
    if let (Some(error), Some(description)) = (&mut callback.error, description) {
        *error = format!("{error}: {description}");
    }
    Some(callback)
}

/// Base64 with the URL-safe alphabet and no padding (RFC 7636).
fn base64_url(data: &[u8]) -> String {
    base64_encode(data).replace('+', "-").replace('/', "_").trim_end_matches('=').to_string()
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `launch.DownloadPage` replaced: records the requests and answers each with `respond`.
    struct FakeTransport<F> {
        respond: F,
        requests: Vec<HttpRequest>,
    }

    impl<F: FnMut(&HttpRequest) -> HttpResponse + Send> Transport for FakeTransport<F> {
        fn send(&mut self, request: &HttpRequest) -> HttpResponse {
            self.requests.push(request.clone());
            (self.respond)(request)
        }
    }

    fn fake<F: FnMut(&HttpRequest) -> HttpResponse + Send>(respond: F) -> FakeTransport<F> {
        FakeTransport { respond, requests: Vec::new() }
    }

    fn failure(error: &str) -> HttpResponse {
        HttpResponse { error: Some(error.into()), ..Default::default() }
    }

    /// The browser coming back to the login server with `query`.
    fn redirect(port: u16, query: String) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(stream, "GET /?{query} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
            let mut response = String::new();
            BufReader::new(stream).read_line(&mut response).unwrap();
        })
    }

    /// The login server has three ports; tests that start it take turns.
    fn server_turn() -> MutexGuard<'static, ()> {
        static SERVER: Mutex<()> = Mutex::new(());
        SERVER.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn port_of(url: &str) -> u16 {
        url.rsplit(':').next().unwrap().parse().unwrap()
    }

    #[test]
    fn pkce_challenge_is_the_verifiers_sha256() {
        let pkce = Pkce::new().unwrap();
        assert_eq!(pkce.challenge, base64_url(&Sha256::digest(pkce.verifier.as_bytes())));
        assert_eq!(pkce.state.len(), 16);
        let url = pkce.authorize_url(49082);
        assert!(url.starts_with("https://www.pathofexile.com/oauth/authorize?client_id=pob&response_type=code&scope=account:profile%20account:leagues"));
        assert!(url.contains(&format!("state={}", pkce.state)));
        assert!(url.ends_with("&code_challenge_method=S256&redirect_uri=http://localhost:49082"));
    }

    #[test]
    fn rfc7636_example_challenge() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(base64_url(&Sha256::digest(verifier.as_bytes())), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn parses_redirects() {
        let ok = parse_request_line("GET /?code=abc%2F1&state=0123 HTTP/1.1\r\n").unwrap();
        assert_eq!(ok, Callback { code: Some("abc/1".into()), state: Some("0123".into()), error: None });
        let denied = parse_request_line("GET /?error=access_denied&error_description=User%20denied HTTP/1.1").unwrap();
        assert_eq!(denied.error.as_deref(), Some("access_denied: User denied"));
        assert!(parse_request_line("POST / HTTP/1.1").is_none());
        assert_eq!(parse_request_line("GET /favicon.ico HTTP/1.1"), Some(Callback::default()));
    }

    #[test]
    fn callback_server_receives_the_redirect() {
        let _turn = server_turn();
        let (listener, port) = bind_callback_server().unwrap();
        let client = std::thread::spawn(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(stream, "GET /?code=c&state=s HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
            let mut response = String::new();
            BufReader::new(stream).read_line(&mut response).unwrap();
            response
        });
        let callback = wait_for_callback(&listener, LOGIN_TIMEOUT).unwrap();
        assert_eq!(callback.code.as_deref(), Some("c"));
        assert_eq!(client.join().unwrap().trim(), "HTTP/1.1 200 OK");
    }

    #[test]
    fn reads_tokens() {
        let tokens = Tokens::from_response(r#"{"access_token":"a","refresh_token":"r","expires_in":3600}"#).unwrap();
        assert_eq!((tokens.access.as_str(), tokens.refresh.as_str()), ("a", "r"));
        assert!(!tokens.expired());
    }

    /// "passes token exchange errors to the auth callback".
    #[test]
    fn passes_token_exchange_errors_to_the_auth_callback() {
        let _turn = server_turn();
        let pkce = Pkce::new().unwrap();
        let mut transport = fake(|_: &HttpRequest| failure("SSL connect error"));
        let mut browser = None;
        let state = pkce.state.clone();
        let error = login(&mut transport, &pkce, LOGIN_TIMEOUT, |url| {
            browser = Some(redirect(port_of(url), format!("code=auth-code&state={state}")));
        })
        .unwrap_err();
        browser.expect("the authorize URL was opened").join().unwrap();
        assert_eq!(error.to_string(), "SSL connect error");
        let [request] = &transport.requests[..] else { panic!("one token request: {:?}", transport.requests) };
        assert_eq!(request.url, "https://www.pathofexile.com/oauth/token");
        let body = request.body.as_deref().unwrap();
        assert!(body.starts_with("client_id=pob&grant_type=authorization_code&code=auth-code&redirect_uri=http://localhost:"), "{body}");
        assert!(body.ends_with(&format!("&scope=account:profile account:leagues account:characters account:trade&code_verifier={}", pkce.verifier)), "{body}");
    }

    /// "reports OAuth state mismatches without exchanging a token".
    #[test]
    fn reports_oauth_state_mismatches_without_exchanging_a_token() {
        let _turn = server_turn();
        let pkce = Pkce::new().unwrap();
        let mut transport = fake(|_: &HttpRequest| panic!("token exchange should not run for mismatched OAuth state"));
        let mut browser = None;
        let error = login(&mut transport, &pkce, LOGIN_TIMEOUT, |url| {
            browser = Some(redirect(port_of(url), "code=auth-code&state=wrong-state".into()));
        })
        .unwrap_err();
        assert_eq!(error.to_string(), "OAuth state mismatch");
        browser.expect("the authorize URL was opened").join().unwrap();
    }

    /// "reports a failed token refresh to rate-limited requests instead of crashing": the
    /// request fails with `NoAuth` (the tab then forgets the tokens) and doesn't hold back
    /// the next one.
    #[test]
    fn reports_a_failed_token_refresh_to_rate_limited_requests() {
        let mut transport = fake(|request: &HttpRequest| {
            assert_eq!(request.url, "https://www.pathofexile.com/oauth/token");
            failure("Response code: 400")
        });
        let mut tokens = Tokens { access: "expired-token".into(), refresh: "revoked-refresh-token".into(), expiry: now() - 60 };
        assert_eq!(character_list(&mut transport, &mut tokens), Err(ApiError::NoAuth));
        assert_eq!(transport.requests[0].body.as_deref(), Some("client_id=pob&grant_type=refresh_token&refresh_token=revoked-refresh-token"));
        let now = now();
        assert_eq!(limiter().next_request_time("character-list-request-limit-poe2", now), now);
    }

    /// "configures the callback server clipboard fallback for 60 seconds": the URL goes to
    /// `open` (which copies it) and the server gives up after the timeout.
    #[test]
    fn login_server_waits_for_the_timeout() {
        let _turn = server_turn();
        assert_eq!(LOGIN_TIMEOUT, Duration::from_secs(60));
        let pkce = Pkce::new().unwrap();
        let mut transport = fake(|_: &HttpRequest| panic!("no token exchange without a redirect"));
        let mut opened = None;
        let started = Instant::now();
        let error = login(&mut transport, &pkce, Duration::from_millis(300), |url| opened = Some(url.to_string())).unwrap_err();
        assert!(started.elapsed() >= Duration::from_millis(300));
        assert_eq!(error.to_string(), "Timeout reached without a response received by the local server");
        assert!(opened.unwrap().starts_with(AUTHORIZE_URL));
    }

    /// `DownloadWithRefresh` retries once with a refreshed token after a 401.
    #[test]
    fn refreshes_the_token_once_after_a_401() {
        let mut transport = fake(|request: &HttpRequest| match (request.url.as_str(), request.headers.first()) {
            (TOKEN_URL, _) => HttpResponse { header: "HTTP/1.1 200\n".into(), body: r#"{"access_token":"new","refresh_token":"r2","expires_in":60}"#.into(), error: None },
            (_, Some((_, auth))) if auth == "Bearer old" => HttpResponse { header: "HTTP/1.1 401\n".into(), error: Some("Response code: 401".into()), ..Default::default() },
            _ => HttpResponse { header: "HTTP/1.1 200\n".into(), body: "[]".into(), error: None },
        });
        let mut tokens = Tokens { access: "old".into(), refresh: "r".into(), expiry: now() + 600 };
        assert_eq!(character(&mut transport, &mut tokens, "Name").as_deref(), Ok("[]"));
        assert_eq!(tokens.access, "new");
        assert_eq!(transport.requests.len(), 3);
        assert_eq!(transport.requests[0].url, "https://api.pathofexile.com/character/poe2/Name");
    }
}
