//! The update's requests: blocking `reqwest` with the options' connection settings, and the
//! smoke test's releases fixture.

use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use pob_trade::transport::Connection;
use pob_update::Fetch;

use super::RELEASES_URL;

const USER_AGENT: &str = concat!("Path of Building Rust/", env!("CARGO_PKG_VERSION"));
const GITHUB_API: &str = "https://api.github.com/";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

/// Over HTTP; run it on a worker thread. A release zip takes minutes on a slow line, so only
/// connecting has a time limit.
pub struct HttpFetch {
    client: reqwest::blocking::Client,
}

impl HttpFetch {
    pub fn new(connection: &Connection) -> anyhow::Result<Self> {
        let builder = reqwest::blocking::Client::builder().user_agent(USER_AGENT).connect_timeout(CONNECT_TIMEOUT).timeout(None);
        Ok(Self { client: connection.configure(builder)?.build()? })
    }
}

impl Fetch for HttpFetch {
    fn get(&mut self, url: &str, sink: &mut dyn Write) -> Result<(), String> {
        let mut request = self.client.get(url);
        if url.starts_with(GITHUB_API) {
            request = request.header("Accept", "application/vnd.github+json");
        }
        let mut response = request.send().map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("Response code: {}", response.status().as_u16()));
        }
        std::io::copy(&mut response, sink).map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// A client that couldn't be built (a bad proxy URL); every request fails with why.
pub struct Unusable(pub String);

impl Fetch for Unusable {
    fn get(&mut self, _url: &str, _sink: &mut dyn Write) -> Result<(), String> {
        Err(self.0.clone())
    }
}

/// `--update-fixture`: answers the releases list with a JSON file, so a smoke test shows the
/// update states without the network.
pub struct FixtureFile(pub PathBuf);

impl Fetch for FixtureFile {
    fn get(&mut self, url: &str, sink: &mut dyn Write) -> Result<(), String> {
        if url != RELEASES_URL {
            return Err("Response code: 404".into());
        }
        let body = std::fs::read(&self.0).map_err(|e| format!("{}: {e}", self.0.display()))?;
        sink.write_all(&body).map_err(|e| e.to_string())
    }
}
