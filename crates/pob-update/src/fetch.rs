//! `downloadFileText` and `downloadFile`: GETs behind a trait so tests fake the releases
//! API and the downloads.

use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Lua's 5 tries per download.
const ATTEMPTS: usize = 5;

pub trait Fetch: Send {
    /// Writes the body of `url` into `sink`. The error says why the request failed
    /// (`"Response code: 404"`, a connection error).
    fn get(&mut self, url: &str, sink: &mut dyn Write) -> Result<(), String>;
}

/// The body of `url` as text, retried on failure.
pub fn get_text(fetch: &mut dyn Fetch, url: &str) -> Result<String, String> {
    let body = retry(url, || {
        let mut body = Vec::new();
        fetch.get(url, &mut body).map(|()| body)
    })?;
    String::from_utf8(body).map_err(|_| "the response is not text".to_string())
}

/// `url` saved to `path`, retried on failure; each try starts the file over.
pub fn download(fetch: &mut dyn Fetch, url: &str, path: &Path) -> Result<(), String> {
    retry(url, || {
        let mut file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        fetch.get(url, &mut file)?;
        file.flush().map_err(|e| format!("{}: {e}", path.display()))
    })
}

fn retry<T>(url: &str, mut attempt: impl FnMut() -> Result<T, String>) -> Result<T, String> {
    let mut last = String::new();
    for i in 1..=ATTEMPTS {
        if i > 1 {
            eprintln!("Retrying {url}... ({i} of {ATTEMPTS})");
        }
        match attempt() {
            Ok(value) => return Ok(value),
            Err(e) => {
                eprintln!("Download failed ({e})");
                last = e;
            }
        }
    }
    Err(last)
}
