//! Build sharing websites (`Modules/BuildSiteTools.lua`): recognising their links and
//! `pob2://` protocol links, and downloading and uploading build codes through the
//! connection protocol and proxy chosen in the options.

use std::sync::RwLock;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use pob_lua_pattern::{matches, replace};
use pob_trade::transport::Connection;

use crate::settings::Settings;

/// A website builds can be imported from, and exported to when it has a `post_url`.
pub struct BuildSite {
    pub label: &'static str,
    /// The site's name in `pob2://<id>/<build id>` protocol links (matched lowercased).
    pub id: &'static str,
    /// Lua pattern recognising the site's links.
    pub match_url: &'static str,
    /// Lua pattern capturing the build id from a link.
    pub regex_url: &'static str,
    /// Replacement giving the raw build code's address.
    pub download_url: &'static str,
    /// Replacement giving the build's page from its id.
    pub link_url: &'static str,
    /// Prefix of the link the upload response is appended to.
    pub code_out: Option<&'static str>,
    pub post_url: Option<&'static str>,
    pub post_fields: Option<&'static str>,
}

impl BuildSite {
    pub fn can_export(&self) -> bool {
        self.post_url.is_some() && self.post_fields.is_some() && self.code_out.is_some()
    }

    pub fn matches(&self, url: &str) -> bool {
        matches(url, self.match_url).is_some()
    }

    /// `link:gsub(regexURL, downloadURL)`.
    pub fn raw_url(&self, link: &str) -> String {
        replace(link, self.regex_url, self.download_url)
    }
}

pub const SITES: &[BuildSite] = &[
    BuildSite {
        label: "Maxroll",
        id: "Maxroll",
        match_url: "^https://maxroll%.gg/poe2/pob/.*",
        regex_url: "maxroll%.gg/poe2/pob/(.+)%s*$",
        download_url: "maxroll%.gg/poe2/api/pob/%1",
        link_url: "maxroll%.gg/poe2/pob/%1",
        code_out: Some("https://maxroll.gg/poe2/pob/"),
        post_url: Some("https://maxroll.gg/poe2/api/pob"),
        post_fields: Some("pobCode="),
    },
    BuildSite {
        label: "pob.codes",
        id: "PoBCodes",
        match_url: "^https://pob%.codes/b/[%w_-]+%f[/?#%s%z]",
        regex_url: "pob%.codes/b/([%w_-]+)%f[/?#%s%z].*$",
        download_url: "api.pob.codes/%1/raw",
        link_url: "pob.codes/b/%1",
        code_out: Some("https://pob.codes/b/"),
        post_url: Some("https://api.pob.codes/pob/plain"),
        post_fields: Some(""),
    },
    BuildSite {
        label: "pobb.in",
        id: "POBBin",
        match_url: "^https://pobb%.in/.+",
        regex_url: "pobb%.in/(.+)%s*$",
        download_url: "pobb.in/pob/%1",
        link_url: "pobb.in/%1",
        code_out: Some("https://pobb.in/"),
        post_url: Some("https://pobb.in/pob/"),
        post_fields: Some(""),
    },
    BuildSite {
        label: "poe.ninja",
        id: "PoeNinja",
        match_url: "^https://poe2?%.ninja/?p?o?e?2?/pob/.+",
        regex_url: "poe2?%.ninja/?p?o?e?2?/pob/(.+)%s*$",
        download_url: "poe.ninja/poe2/pob/raw/%1",
        link_url: "poe.ninja/poe2/pob/%1",
        code_out: Some(""),
        post_url: Some("https://poe.ninja/poe2/pob/api/upload"),
        post_fields: Some("code="),
    },
    BuildSite {
        label: "poe2db.tw",
        id: "PoE2DB",
        match_url: "^https://poe2db%.tw/pob/.+",
        regex_url: "poe2db%.tw/pob/(.+)%s*$",
        download_url: "poe2db.tw/pob/%1/raw",
        link_url: "poe2db.tw/pob/%1",
        code_out: Some(""),
        post_url: Some("https://poe2db.tw/pob/api/gen"),
        post_fields: Some(""),
    },
    BuildSite {
        label: "Pastebin.com",
        id: "pastebin",
        match_url: "^https://pastebin%.com/%w+",
        regex_url: "pastebin%.com/(%w+)%s*$",
        download_url: "pastebin.com/raw/%1",
        link_url: "pastebin.com/%1",
        code_out: None,
        post_url: None,
        post_fields: None,
    },
    BuildSite {
        label: "PastebinP.com",
        id: "pastebinProxy",
        match_url: "^https://pastebinp%.com/%w+",
        regex_url: "pastebinp%.com/(%w+)%s*$",
        download_url: "pastebinp.com/raw/%1",
        link_url: "pastebin.com/%1",
        code_out: None,
        post_url: None,
        post_fields: None,
    },
    BuildSite {
        label: "Rentry.co",
        id: "rentry",
        match_url: "rentry%.co/%w+",
        regex_url: "rentry%.co/(%w+)%s*$",
        download_url: "rentry.co/paste/%1/raw",
        link_url: "rentry.co/%1",
        code_out: None,
        post_url: None,
        post_fields: None,
    },
];

/// The sites the export drop-down lists.
pub fn export_sites() -> impl Iterator<Item = (usize, &'static BuildSite)> {
    SITES.iter().enumerate().filter(|(_, s)| s.can_export())
}

pub fn site_for_url(url: &str) -> Option<usize> {
    SITES.iter().position(|s| s.matches(url))
}

/// The options' connection protocol and proxy (Lua's `launch.connectionProtocol` and
/// `launch.proxyURL`), used by every build site request.
static CONNECTION: RwLock<Option<Connection>> = RwLock::new(None);

/// Takes the connection protocol and proxy from the settings.
pub fn use_connection_settings(settings: &Settings) {
    let connection = Connection { protocol: settings.connection_protocol.unwrap_or(0.0) as u8, proxy_url: settings.proxy_url.clone() };
    *CONNECTION.write().unwrap_or_else(|e| e.into_inner()) = Some(connection);
}

/// The connection set by [`use_connection_settings`].
pub fn connection() -> Connection {
    CONNECTION.read().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

/// `buildSites.ParseImportLinkFromURI`: the site link a `pob2://<site id>/<build id>`
/// protocol URI stands for.
pub fn parse_import_link_from_uri(uri: &str) -> Option<String> {
    SITES.iter().find_map(|site| {
        let pattern = protocol_pattern(site);
        matches(uri, &pattern)?;
        Some(replace(uri, &pattern, &format!("https://{}", site.link_url)))
    })
}

/// The raw build code address behind a link: a site link when `site` is given (the
/// Import tab), else a `pob2://` protocol link (a launch argument), as in `DownloadBuild`.
pub fn download_url(link: &str, site: Option<&BuildSite>) -> Option<String> {
    if let Some(site) = site {
        return Some(site.raw_url(link));
    }
    SITES.iter().find_map(|site| {
        let pattern = protocol_pattern(site);
        matches(link, &pattern)?;
        Some(replace(link, &pattern, &format!("https://{}", site.download_url)))
    })
}

/// `^pob2:[/\]*<id>[/\]+(.+)`: slashes or backslashes around the lowercased site id.
fn protocol_pattern(site: &BuildSite) -> String {
    format!("^pob2:[/\\]*{}[/\\]+(.+)", site.id.to_lowercase())
}

/// `buildSites.DownloadBuild`: fetches the raw build code behind a site link, or behind a
/// `pob2://` link when `site` is `None`.
pub fn download_build(link: &str, site: Option<&BuildSite>, connection: &Connection) -> Result<String> {
    let url = download_url(link, site).ok_or_else(|| anyhow!("Download information not found"))?;
    let response = client(connection)?.get(url).send()?;
    let status = response.status();
    let body = response.text()?;
    if !status.is_success() {
        bail!("Response code: {}", status.as_u16());
    }
    Ok(body)
}

/// `buildSites.UploadBuild`: posts a build code and returns the site's link to it.
pub fn upload_build(code: &str, site: &BuildSite, connection: &Connection) -> Result<String> {
    let (Some(post_url), Some(fields), Some(code_out)) = (site.post_url, site.post_fields, site.code_out) else {
        bail!("{} does not accept uploads", site.label);
    };
    let response = client(connection)?
        .post(post_url)
        .header(reqwest::header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(format!("{fields}{code}"))
        .send()?;
    let status = response.status();
    let page = response.text()?;
    if status.as_u16() != 200 {
        bail!("{}", if page.is_empty() { format!("Response code: {}", status.as_u16()) } else { page });
    }
    Ok(format!("{code_out}{}", page.trim()))
}

fn client(connection: &Connection) -> Result<reqwest::blocking::Client> {
    let builder = reqwest::blocking::Client::builder()
        .user_agent(format!("Path of Building/{}", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(30));
    Ok(connection.configure(builder)?.build()?)
}

/// `UrlDecode`: `+` as space and `%XX` escapes.
pub fn url_decode(url: &str) -> String {
    let url = url.replace('+', " ");
    let bytes = url.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%').then(|| url.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(b) => {
                out.push(b);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use serde_json::Value as Json;

    use super::*;

    #[test]
    fn pob_codes_link_with_query_and_fragment() {
        let url = "https://pob.codes/b/Build-ID_01?compareShare=example#skills";
        let site = &SITES[site_for_url(url).unwrap()];
        assert_eq!(site.label, "pob.codes");
        assert_eq!(site.raw_url(url), "https://api.pob.codes/Build-ID_01/raw");
    }

    #[test]
    fn raw_urls() {
        let cases = [
            ("https://maxroll.gg/poe2/pob/abc123", "https://maxroll.gg/poe2/api/pob/abc123"),
            ("https://pobb.in/xyz", "https://pobb.in/pob/xyz"),
            ("https://poe.ninja/poe2/pob/1a2b", "https://poe.ninja/poe2/pob/raw/1a2b"),
            ("https://poe2db.tw/pob/q1", "https://poe2db.tw/pob/q1/raw"),
            ("https://pastebin.com/AbC", "https://pastebin.com/raw/AbC"),
            ("https://rentry.co/foo", "https://rentry.co/paste/foo/raw"),
        ];
        for (link, raw) in cases {
            let site = &SITES[site_for_url(link).unwrap_or_else(|| panic!("{link}"))];
            assert_eq!(site.raw_url(link), raw);
        }
        assert!(site_for_url("https://example.com/b/1").is_none());
    }

    #[test]
    fn export_list() {
        let labels: Vec<_> = export_sites().map(|(_, s)| s.label).collect();
        assert_eq!(labels, ["Maxroll", "pob.codes", "pobb.in", "poe.ninja", "poe2db.tw"]);
    }

    #[test]
    fn protocol_links_match_lua() {
        let oracle = pob_oracle::Oracle::boot(&pob_oracle::Oracle::repo_root()).expect("boot oracle");
        let uris = [
            "pob2://pobbin/abc123",
            "pob2://poeninja/xyz",
            "pob2:\\\\maxroll\\build-1",
            "pob2:pobcodes/Build_ID",
            "pob2://poe2db/q1",
            "pob2://pastebin/AbC",
            "pob2://pastebinproxy/AbC",
            "pob2://rentry/foo",
            "pob2://POBBin/abc",
            "pob2://unknown/abc",
            "https://pobb.in/abc",
        ];
        for uri in uris {
            oracle.lua().globals().set("__uri", uri).unwrap();
            let link = oracle.eval_json("return buildSites.ParseImportLinkFromURI(__uri)").unwrap();
            assert_eq!(parse_import_link_from_uri(uri).as_deref(), link.as_str(), "{uri}");
            let url = oracle
                .eval_json(
                    r#"local url
                    local download = launch.DownloadPage
                    launch.DownloadPage = function(_, _, callback) callback({ body = "" }) end
                    buildSites.DownloadBuild(__uri, nil, function(ok, body, siteUrl) url = siteUrl end)
                    launch.DownloadPage = download
                    return url"#,
                )
                .unwrap_or(Json::Null);
            assert_eq!(download_url(uri, None).as_deref(), url.as_str(), "{uri}");
        }
    }

    #[test]
    fn site_links_download_from_their_raw_url() {
        let link = "https://pobb.in/xyz";
        let site = &SITES[site_for_url(link).unwrap()];
        assert_eq!(download_url(link, Some(site)).as_deref(), Some("https://pobb.in/pob/xyz"));
    }

    #[test]
    fn unknown_protocol_link_fails_without_a_request() {
        let err = download_build("pob2://nowhere/1", None, &Connection::default()).unwrap_err();
        assert_eq!(err.to_string(), "Download information not found");
    }

    #[test]
    fn connection_comes_from_the_settings() {
        let settings = Settings { connection_protocol: Some(1.0), proxy_url: Some("socks5h://proxy:8080".into()), ..Settings::default() };
        use_connection_settings(&settings);
        assert_eq!(connection(), Connection { protocol: 1, proxy_url: Some("socks5h://proxy:8080".into()) });
        assert!(client(&connection()).is_ok());
    }

    #[test]
    fn decodes_urls() {
        assert_eq!(url_decode("https%3A%2F%2Fpobb.in%2Fa+b"), "https://pobb.in/a b");
    }
}
