//! HTTP and time for the requests: `launch:DownloadPage` and `os.time()`, behind traits so
//! tests run without the network or real waiting.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::Result;

const USER_AGENT: &str = concat!("Path of Building Rust/", env!("CARGO_PKG_VERSION"));
const TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HttpRequest {
    pub url: String,
    /// A POST body; `None` makes a GET.
    pub body: Option<String>,
    pub headers: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HttpResponse {
    /// The status line and headers, one per line, as `DownloadPage` hands them over.
    pub header: String,
    pub body: String,
    /// `"Response code: <status>"` for a non-2xx status, or the transport error.
    pub error: Option<String>,
}

impl HttpResponse {
    /// `header:match("HTTP/[%d%.]+ (%d+)")`.
    pub fn status(&self) -> Option<u16> {
        pob_lua_pattern::matches(&self.header, "HTTP/[%d%.]+ (%d+)").and_then(|c| c.str(0).parse().ok())
    }
}

pub trait Transport: Send {
    fn send(&mut self, request: &HttpRequest) -> HttpResponse;
}

pub trait Clock: Send {
    /// Unix time in whole seconds.
    fn now(&self) -> i64;
    fn sleep(&self, seconds: i64);
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> i64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
    }

    fn sleep(&self, seconds: i64) {
        std::thread::sleep(Duration::from_secs(seconds.max(0) as u64));
    }
}

/// Blocking `reqwest`; use it from a worker thread.
pub struct HttpTransport {
    client: reqwest::blocking::Client,
}

impl HttpTransport {
    pub fn new() -> Result<Self> {
        Self::with_connection(&Connection::default())
    }

    /// A client using the options' protocol and proxy (`DownloadPage`'s `OPT_IPRESOLVE` and
    /// `OPT_PROXY`).
    pub fn with_connection(connection: &Connection) -> Result<Self> {
        let builder = reqwest::blocking::Client::builder().user_agent(USER_AGENT).timeout(TIMEOUT);
        Ok(Self { client: connection.configure(builder)?.build()? })
    }
}

/// `launch.connectionProtocol` (0 any, 1 IPv4, 2 IPv6) and `launch.proxyURL`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Connection {
    pub protocol: u8,
    pub proxy_url: Option<String>,
}

impl Connection {
    /// Applies the protocol (curl's `OPT_IPRESOLVE`) and the proxy (`OPT_PROXY`).
    pub fn configure(&self, mut builder: reqwest::blocking::ClientBuilder) -> Result<reqwest::blocking::ClientBuilder> {
        match self.protocol {
            1 => builder = builder.local_address(std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED)),
            2 => builder = builder.local_address(std::net::IpAddr::V6(std::net::Ipv6Addr::UNSPECIFIED)),
            _ => {}
        }
        if let Some(proxy) = &self.proxy_url {
            builder = builder.proxy(reqwest::Proxy::all(proxy)?);
        }
        Ok(builder)
    }
}

impl Transport for HttpTransport {
    fn send(&mut self, request: &HttpRequest) -> HttpResponse {
        let mut builder = match &request.body {
            Some(body) => self.client.post(&request.url).body(body.clone()),
            None => self.client.get(&request.url),
        };
        for (name, value) in &request.headers {
            builder = builder.header(name, value);
        }
        let response = match builder.send() {
            Ok(r) => r,
            Err(e) => return HttpResponse { error: Some(e.to_string()), ..Default::default() },
        };
        let status = response.status();
        let mut header = format!("HTTP/1.1 {}\n", status.as_u16());
        for (name, value) in response.headers() {
            header.push_str(&format!("{}: {}\n", name, value.to_str().unwrap_or("")));
        }
        let error = (!status.is_success()).then(|| format!("Response code: {}", status.as_u16()));
        match response.text() {
            Ok(body) => HttpResponse { header, body, error },
            Err(e) => HttpResponse { header, body: String::new(), error: Some(error.unwrap_or_else(|| e.to_string())) },
        }
    }
}
