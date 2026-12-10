//! Opening links with the system's handler (`OpenURL`) and the wiki keys (`itemLib.wiki`).

use eframe::egui;
use pob_items::Item;

const WIKI_URL: &str = "https://www.poe2wiki.net/wiki/";

/// `OpenURL`: opens a link or folder with the system's handler.
pub fn open_url(url: &str) {
    if let Err(e) = try_open_url(url) {
        eprintln!("opening {url}: {e}");
    }
}

/// `OpenURL` for callers that report its error.
pub fn try_open_url(url: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    let result = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let result = std::process::Command::new("xdg-open").arg(url).spawn();
    result.map(drop)
}

/// `itemLib.wiki.matchesKey` on key up, for the hovered entry. A match marks the key as
/// used this frame (`itemLib.wiki.triggered`), so F1 doesn't also open the help.
pub fn wiki_key_released(ctx: &egui::Context) -> bool {
    let released = ctx.input(|i| i.key_released(egui::Key::F1));
    if released {
        let frame = ctx.cumulative_frame_nr();
        ctx.data_mut(|d| d.insert_temp(wiki_triggered_id(), frame));
    }
    released
}

/// Whether a wiki lookup took this frame's F1.
pub fn wiki_triggered(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<u64>(wiki_triggered_id())) == Some(ctx.cumulative_frame_nr())
}

fn wiki_triggered_id() -> egui::Id {
    egui::Id::unique("wiki_key_triggered")
}

/// `itemLib.wiki.open`.
pub fn wiki_url(name: &str) -> String {
    format!("{WIKI_URL}{}", name.replace(' ', "_"))
}

/// `itemLib.wiki.openItem`: uniques and relics by title, everything else by base.
pub fn open_item_wiki(item: &Item) {
    let name = if item.is_unique_or_relic() { item.title.as_deref() } else { item.base_name.as_deref() };
    if let Some(name) = name {
        open_url(&wiki_url(name));
    }
}

/// `itemLib.wiki.openGem`: support gems by their full name.
pub fn open_gem_wiki(name: &str, support: bool) {
    let name = if support { format!("{name} Support") } else { name.to_string() };
    open_url(&wiki_url(&name));
}

pub fn open_wiki(name: &str) {
    open_url(&wiki_url(name));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wiki_routes_replace_spaces() {
        assert_eq!(wiki_url("Heart of the Well"), "https://www.poe2wiki.net/wiki/Heart_of_the_Well");
    }
}
