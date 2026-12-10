//! `TradeQueryGenerator:InitMods`: when there is no mod table (or a refresh is asked for),
//! downloads the trade site's stat list, builds the table from the game data and writes both
//! to the user data folder, where [`crate::data`] reads them from first.

mod categories;
mod generate;

use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;

pub use self::generate::generate;
use crate::data::{QUERY_MODS_FILE, QueryMods, StatCategory, TRADE_STATS_FILE, install_query_mods, install_trade_stats, query_mods_available};
use crate::transport::{HttpRequest, Transport};

pub const STATS_URL: &str = "https://www.pathofexile.com/api/trade2/data/stats";

/// The stats endpoint's reply.
#[derive(Deserialize)]
struct StatsBody {
    #[serde(default)]
    result: Vec<StatCategory>,
    error: Option<ApiError>,
}

#[derive(Deserialize)]
struct ApiError {
    message: String,
}

/// Makes sure a mod table is available: keeps the one on disk unless `refresh`, else
/// downloads the stats, rebuilds the table into `dir` and installs both.
pub fn init_mods(transport: &mut dyn Transport, dir: &Path, refresh: bool) -> Result<()> {
    if !refresh && query_mods_available() {
        return Ok(());
    }
    let stats = download_stats(transport)?;
    let mods = generate(&stats, pob_data::global());
    write_files(dir, &stats, &mods)?;
    install_trade_stats(stats);
    install_query_mods(mods);
    Ok(())
}

/// `api/trade2/data/stats`, each category's entries sorted by text, then id.
pub fn download_stats(transport: &mut dyn Transport) -> Result<Vec<StatCategory>> {
    let response = transport.send(&HttpRequest { url: STATS_URL.to_string(), ..Default::default() });
    if let Some(e) = response.error {
        bail!("Error while downloading stats.json: {e}");
    }
    if response.body.is_empty() {
        bail!("Error while downloading stats.json");
    }
    parse_stats(&response.body)
}

pub fn parse_stats(body: &str) -> Result<Vec<StatCategory>> {
    let body: StatsBody = serde_json::from_str(body).context("parsing the trade stats")?;
    if let Some(e) = body.error {
        return Err(anyhow!("Error received from api/trade2/data/stats: {}", e.message));
    }
    let mut stats = body.result;
    for category in &mut stats {
        category.entries.sort_by(|a, b| a.text.cmp(&b.text).then_with(|| a.id.cmp(&b.id)));
    }
    Ok(stats)
}

fn write_files(dir: &Path, stats: &[StatCategory], mods: &QueryMods) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    for (name, json) in [(TRADE_STATS_FILE, serde_json::to_string(stats)?), (QUERY_MODS_FILE, serde_json::to_string(mods)?)] {
        let path = dir.join(name);
        std::fs::write(&path, json).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}
