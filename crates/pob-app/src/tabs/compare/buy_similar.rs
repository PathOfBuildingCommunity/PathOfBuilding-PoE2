//! Trade search links for an item of the compared build (`CompareBuySimilar.lua`): the
//! Buy Similar popup and the mods it can search for.

mod leagues;
pub(super) mod trade_url;

use std::collections::HashMap;
use std::sync::OnceLock;

use eframe::egui::{self, Color32, FontId, Ui};
use pob_items::{Item, ItemContext};
use pob_trade::category::{SlotItem, trade_category};

use self::leagues::Leagues;
use self::trade_url::{DefenceEntry, LISTED_STATUS, ModEntry, RangeFilter, SearchItem, SearchOptions, build_url};
use crate::format::{ColorCode, colored_job};
use crate::tabs::items::rarity_code;

const DEFENCES: [(&str, &str, &str); 4] =
    [("Armour", "Armour", "ar"), ("Evasion", "Evasion", "ev"), ("EnergyShield", "Energy Shield", "es"), ("Ward", "Runic Ward", "ward")];
const FIELD_WIDTH: f32 = 74.0;
/// `REALM_API_IDS["PoE2"]`, the only realm offered.
const REALM: &str = "poe2";
const MAX_LINE_CHARS: usize = 62;

/// Trade site stat ids for mod lines. Mods without ids are shown but cannot be searched.
pub trait TradeStatResolver {
    /// A stat the trade site lists as a dropdown option, with the option's value.
    fn option(&self, line: &str, mod_type: &str) -> Option<(String, Option<f64>)>;

    /// The trade stats matching the line, `<mod type>.stat_<hash>` ids that exist.
    fn stats(&self, line: &str, mod_type: &str) -> Option<TradeStats>;
}

pub struct TradeStats {
    pub ids: Vec<String>,
    pub value: Option<f64>,
    pub invert: bool,
}

/// The trade site's stat list (`findTradeIdOption`, then `findTradeHash`).
pub struct SiteStats;

impl TradeStatResolver for SiteStats {
    fn option(&self, line: &str, mod_type: &str) -> Option<(String, Option<f64>)> {
        pob_trade::helpers::find_trade_id_option(line, mod_type)
    }

    /// Hashes the site lists, only those whose text is the line when one is.
    fn stats(&self, line: &str, mod_type: &str) -> Option<TradeStats> {
        let found = pob_trade::trade_hash::find_trade_hash(line);
        let trade_line = line.replace('\n', " ").to_ascii_lowercase();
        let mut out = TradeStats { ids: Vec::new(), value: found.value, invert: found.negate };
        let mut exact = false;
        for hash in found.hashes {
            let id = format!("{mod_type}.stat_{hash}");
            match site_stat_texts().get(&id) {
                Some(text) if *text == trade_line => {
                    if !exact {
                        out = TradeStats { ids: Vec::new(), value: None, invert: false };
                        exact = true;
                    }
                    out.ids.push(id);
                }
                Some(_) if !exact => out.ids.push(id),
                _ => {}
            }
        }
        Some(out)
    }
}

/// `existingStats`: trade stat id to its lowercased text.
fn site_stat_texts() -> &'static HashMap<String, String> {
    static CELL: OnceLock<HashMap<String, String>> = OnceLock::new();
    CELL.get_or_init(|| pob_trade::data::trade_stats().iter().flat_map(|c| &c.entries).map(|e| (e.id.clone(), e.text.to_ascii_lowercase())).collect())
}

/// The league index and listed status, kept between popups (`M.lastLeagueIdx`,
/// `M.lastListedIndex`).
#[derive(Default)]
pub struct TradePrefs {
    pub last_league: Option<usize>,
    pub listed: usize,
}

#[derive(Default)]
struct Fields {
    checked: bool,
    min: String,
    max: String,
}

impl Fields {
    fn filter(&self) -> RangeFilter {
        RangeFilter { checked: self.checked, min: parse(&self.min), max: parse(&self.max) }
    }
}

/// `openPopup`.
pub struct BuySimilarPopup {
    item: SearchItem,
    name_line: String,
    category_label: String,
    defences: Vec<DefenceEntry>,
    mods: Vec<ModEntry>,
    defence_fields: Vec<Fields>,
    mod_fields: Vec<Fields>,
    use_base_type: bool,
    ilvl: Fields,
    url: String,
    /// Fetched when the popup first shows.
    leagues: Option<Leagues>,
}

impl BuySimilarPopup {
    pub fn new(ctx: &ItemContext, item: &Item, slot_name: &str, stats: &dyn TradeStatResolver) -> Self {
        let unique = matches!(item.rarity.as_str(), "UNIQUE" | "RELIC");
        let base = item.base;
        let search = SearchItem {
            title: item.title.clone().unwrap_or_else(|| item.name.clone()),
            base_name: item.base_name.clone(),
            unique,
            category: trade_category(slot_name, SlotItem { item_type: item.item_type.as_deref().or(base.map(|b| b.item_type.as_str())), sub_type: base.and_then(|b| b.sub_type.as_deref()) }).map(|(query, _)| query),
        };
        let defences = if unique { Vec::new() } else { defence_entries(item) };
        let mods = mod_entries(ctx, item, stats);
        Self {
            item: search,
            name_line: format!("{}{}", rarity_code(&item.rarity), item.name),
            category_label: base.map_or_else(|| "Item".into(), |b| b.item_type.clone()),
            defence_fields: defences.iter().map(|d| Fields { min: format!("{}", d.value.floor()), ..Default::default() }).collect(),
            mod_fields: mods.iter().map(|m| Fields { min: m.value.filter(|v| *v != 0.0).map(pob_core::modifier::fmt_num).unwrap_or_default(), ..Default::default() }).collect(),
            defences,
            mods,
            use_base_type: false,
            ilvl: Fields::default(),
            url: String::new(),
            leagues: None,
        }
    }

    /// Draws the popup; false once closed.
    pub fn show(&mut self, ctx: &egui::Context, prefs: &mut TradePrefs) -> bool {
        self.leagues.get_or_insert_with(|| Leagues::fetch(ctx, REALM));
        self.url = build_url(&self.item, &self.defences, &self.mods, &self.options(prefs)).unwrap_or_default();
        let mut open = true;
        crate::build_list::modal(ctx, "Buy Similar", |ui| {
            ui.set_width(660.0);
            self.header(ui, prefs);
            egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                if self.item.unique {
                    ui.vertical_centered(|ui| ui.label(rich(&self.name_line, 16.0)));
                } else {
                    self.item_filters(ui);
                }
                self.mod_rows(ui);
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let ready = !self.url.is_empty();
                if ui.add_enabled(ready, egui::Button::new("Open URL")).on_hover_text("The URL is also copied to the clipboard.").clicked() || (ready && crate::widgets::popup::enter(ui)) {
                    ui.ctx().copy_text(self.url.clone());
                    ui.ctx().open_url(egui::OpenUrl::new_tab(&self.url));
                }
                if ui.add_enabled(ready, egui::Button::new("Copy URL")).clicked() {
                    ui.ctx().copy_text(self.url.clone());
                }
                if ui.button("Close").clicked() || crate::widgets::popup::escape(ui) {
                    open = false;
                }
            });
            ui.add(egui::TextEdit::singleline(&mut self.url.as_str()).desired_width(f32::INFINITY).font(egui::TextStyle::Small));
        });
        open
    }

    fn options(&self, prefs: &TradePrefs) -> SearchOptions {
        let ilvl = self.ilvl.filter();
        SearchOptions {
            league: self.leagues.as_ref().map_or_else(String::new, |l| l.selected().to_string()),
            listed: prefs.listed,
            use_base_type: self.use_base_type,
            ilvl_min: ilvl.min,
            ilvl_max: ilvl.max,
            defences: self.defence_fields.iter().map(Fields::filter).collect(),
            mods: self.mod_fields.iter().map(Fields::filter).collect(),
        }
    }

    fn header(&mut self, ui: &mut Ui, prefs: &mut TradePrefs) {
        ui.horizontal(|ui| {
            ui.label("Realm:");
            ui.add_enabled_ui(false, |ui| crate::widgets::dropdown::Dropdown::new("buy_similar_realm").width(80.0).show(ui, Some(0), &["PoE2"]));
            ui.label("League:");
            if let Some(leagues) = self.leagues.as_mut() {
                leagues.ui(ui, &mut prefs.last_league);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let labels: Vec<&str> = LISTED_STATUS.iter().map(|(l, _)| *l).collect();
                prefs.listed = prefs.listed.min(LISTED_STATUS.len() - 1);
                crate::widgets::dropdown::Dropdown::new("buy_similar_listed").width(230.0).show_index(ui, &mut prefs.listed, &labels);
                ui.label("Listed:");
            });
        });
        ui.add_space(4.0);
    }

    /// Category, base type, item level and defences of a non-unique item.
    fn item_filters(&mut self, ui: &mut Ui) {
        ui.label(format!("Category: {}", self.category_label));
        ui.checkbox(&mut self.use_base_type, format!("Use specific base: {}", self.item.base_name.as_deref().unwrap_or("Unknown")));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Item Level:");
            min_max_fields(ui, &mut self.ilvl.min, &mut self.ilvl.max, true);
        });
        for (defence, fields) in self.defences.iter().zip(&mut self.defence_fields) {
            ui.horizontal(|ui| {
                ui.checkbox(&mut fields.checked, defence.label);
                min_max_fields(ui, &mut fields.min, &mut fields.max, true);
            });
        }
        if !self.defences.is_empty() {
            ui.add_space(8.0);
        }
    }

    fn mod_rows(&mut self, ui: &mut Ui) {
        let mut prev_type = None;
        for (entry, fields) in self.mods.iter().zip(&mut self.mod_fields) {
            if prev_type.is_some_and(|t| t != entry.mod_type) {
                ui.add_space(16.0);
            }
            prev_type = Some(entry.mod_type);
            let searchable = !entry.trade_ids.is_empty();
            ui.horizontal(|ui| {
                ui.add_enabled(searchable, egui::Checkbox::without_text(&mut fields.checked));
                let text = entry.formatted_lines.iter().map(|line| display_line(line, searchable)).collect::<Vec<_>>().join("\n");
                ui.label(rich(&text, 14.0));
                if !entry.is_option && entry.value.is_some() {
                    ui.add_enabled_ui(searchable, |ui| min_max_fields(ui, &mut fields.min, &mut fields.max, false));
                }
            });
        }
    }
}

/// `addModEntries`: the enchant, implicit and explicit lines with their trade stats, lines
/// matching the same stats summed into one entry.
pub fn mod_entries(ctx: &ItemContext, item: &Item, stats: &dyn TradeStatResolver) -> Vec<ModEntry> {
    let mut entries: Vec<ModEntry> = Vec::new();
    for (lines, mod_type) in [(&item.enchant_mod_lines, "enchant"), (&item.implicit_mod_lines, "implicit"), (&item.explicit_mod_lines, "explicit")] {
        for line in lines.iter().filter(|l| item.check_mod_line_variant(l)) {
            let mut plain = line.clone();
            plain.extra = None;
            let Some(formatted) = pob_items::tools::format_mod_line(ctx, &plain, false, false) else { continue };
            let resolved = match line.range {
                Some(range) => pob_items::tools::apply_range(ctx, &line.line, range, line.value_scalar, None),
                None => line.line.clone(),
            };
            let mut entry = ModEntry { formatted_lines: vec![formatted], mod_type, ..Default::default() };
            if let Some((id, value)) = stats.option(&resolved, mod_type) {
                entry.is_option = true;
                entry.trade_ids = vec![id];
                entry.value = value;
            } else if let Some(found) = stats.stats(&resolved, mod_type) {
                entry.trade_ids = found.ids;
                entry.value = found.value;
                entry.invert = found.invert;
            }
            insert_or_add(&mut entries, entry);
        }
    }
    entries
}

/// `insertOrAddToExisting`.
fn insert_or_add(entries: &mut Vec<ModEntry>, entry: ModEntry) {
    let existing = entries.iter_mut().find(|e| !entry.trade_ids.is_empty() && e.trade_ids == entry.trade_ids && e.mod_type == entry.mod_type);
    let Some(existing) = existing else {
        entries.push(entry);
        return;
    };
    if let Some(value) = entry.value {
        let value = if entry.invert != existing.invert { -value } else { value };
        existing.value = Some(existing.value.unwrap_or(0.0) + value);
    }
    existing.formatted_lines.extend(entry.formatted_lines);
}

fn defence_entries(item: &Item) -> Vec<DefenceEntry> {
    let (Some(data), true) = (&item.armour_data, item.base.is_some_and(|b| b.armour.is_some())) else { return Vec::new() };
    DEFENCES
        .iter()
        .filter_map(|(key, label, trade_key)| {
            let value = data.get(key).and_then(pob_core::Value::as_num).filter(|v| *v > 0.0)?;
            Some(DefenceEntry { label, value, trade_key })
        })
        .collect()
}

/// Shortens time-lost jewel lines, greys out unsearchable lines and truncates long ones.
fn display_line(line: &str, searchable: bool) -> String {
    let mut text = line.replace(" Passive Skills in Radius also grant", ":");
    if !searchable {
        text = format!("^8{}", crate::format::plain_text(&text));
    }
    let plain = crate::format::plain_text(&text);
    if plain.chars().count() <= MAX_LINE_CHARS {
        return text;
    }
    let color = if searchable { ColorCode::Magic.escape() } else { "^8" };
    format!("{color}{}...", plain.chars().take(MAX_LINE_CHARS - 8).collect::<String>())
}

fn min_max_fields(ui: &mut Ui, min: &mut String, max: &mut String, integer: bool) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        for (value, hint) in [(max, "Max"), (min, "Min")] {
            if ui.add(crate::widgets::edit::Edit::singleline(value).hint(hint).width(FIELD_WIDTH)).changed() {
                value.retain(|c| c.is_ascii_digit() || (!integer && (c == '.' || c == '-')));
            }
        }
    });
}

fn parse(text: &str) -> Option<f64> {
    pob_build::lua::lua_tonumber(text)
}

fn rich(text: &str, size: f32) -> egui::text::LayoutJob {
    colored_job(text, FontId::proportional(size), Color32::WHITE)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed;

    impl TradeStatResolver for Fixed {
        fn option(&self, _line: &str, _mod_type: &str) -> Option<(String, Option<f64>)> {
            None
        }

        fn stats(&self, line: &str, mod_type: &str) -> Option<TradeStats> {
            let id = if line.contains("Life") { "stat_life" } else if line.contains("Resistance") { "stat_res" } else { return None };
            Some(TradeStats { ids: vec![format!("{mod_type}.{id}")], value: pob_trade::helpers::mod_line_value(line, false), invert: false })
        }
    }

    fn item(raw: &str) -> (ItemContext<'static>, Item) {
        let ctx = crate::tabs::import::character::item_context();
        let mut item = Item::new(&ctx, raw, None, false);
        item.build_mod_list(&ctx);
        (ctx, item)
    }

    #[test]
    fn mod_entries_sum_matching_stats_and_keep_unmatched() {
        let (ctx, item) = item("Rarity: RARE\nGrim Loop\nEmerald Ring\n--\n+40 to maximum Life\n+12 to maximum Life\n+25% to Cold Resistance\n+10 to Strength");
        let entries = mod_entries(&ctx, &item, &Fixed);
        let life = entries.iter().find(|e| e.trade_ids == ["explicit.stat_life"]).expect("life entry");
        assert_eq!(life.value, Some(52.0));
        assert_eq!(life.formatted_lines.len(), 2);
        let strength = entries.iter().find(|e| e.formatted_lines[0].contains("Strength")).expect("strength entry");
        assert!(strength.trade_ids.is_empty());
        let site = mod_entries(&ctx, &item, &SiteStats);
        let ids = |text: &str| site.iter().find(|e| e.formatted_lines[0].contains(text)).map(|e| e.trade_ids.clone()).unwrap_or_default();
        assert_eq!(ids("Life"), ["explicit.stat_3299347043"]);
        assert_eq!(ids("Cold Resistance"), ["explicit.stat_4220027924"]);
        assert_eq!(ids("Strength"), ["explicit.stat_4080418644"]);
    }

    #[test]
    fn popup_url_uses_category_and_checked_mods() {
        let (ctx, item) = item("Rarity: RARE\nGrim Loop\nEmerald Ring\n--\n+40 to maximum Life");
        let mut popup = BuySimilarPopup::new(&ctx, &item, "Ring 1", &Fixed);
        let life = popup.mods.iter().position(|m| m.trade_ids == ["explicit.stat_life"]).expect("life entry");
        popup.mod_fields[life].checked = true;
        let url = build_url(&popup.item, &popup.defences, &popup.mods, &popup.options(&TradePrefs::default())).unwrap();
        assert!(url.starts_with("https://www.pathofexile.com/trade2/search/poe2/Standard/"), "{url}");
        assert_eq!(popup.item.category, Some("accessory.ring"));
        assert_eq!(popup.mod_fields[life].min, "40");
    }

    fn site_entries(raw: &str) -> Vec<ModEntry> {
        let (ctx, item) = item(raw);
        mod_entries(&ctx, &item, &SiteStats)
    }

    /// "prefers the exact Instant Recovery trade stat over its percentage alternative".
    #[test]
    fn instant_recovery_prefers_the_exact_stat() {
        let entries = site_entries("Rarity: Unique\nOlroth's Resolve\nUltimate Life Flask\nImplicits: 0\nInstant Recovery");
        let [entry] = &entries[..] else { panic!("one entry: {entries:?}") };
        assert_eq!(entry.trade_ids, ["explicit.stat_1526933524"]);
        assert_eq!(entry.value, None);
        assert!(!entry.is_option);
    }

    /// "keeps the numeric stat for partial instant recovery".
    #[test]
    fn partial_instant_recovery_keeps_the_numeric_stat() {
        let entries = site_entries("Rarity: Magic\nUltimate Life Flask\nImplicits: 0\n25% of Recovery applied Instantly");
        let [entry] = &entries[..] else { panic!("one entry: {entries:?}") };
        assert_eq!(entry.trade_ids, ["explicit.stat_2503377690"]);
        assert_eq!(entry.value, Some(25.0));
    }

    /// "matches from nothing mods as options".
    #[test]
    fn from_nothing_matches_as_an_option() {
        let entries = site_entries(
            "From Nothing\nDiamond\nLevelReq: 0\nRadius: Small\nLimited to: 1\nImplicits: 0\nPassives in radius of Zealot's Oath can be Allocated without being connected to your tree\nCorrupted",
        );
        let [entry] = &entries[..] else { panic!("one entry: {entries:?}") };
        let line = "Passives in radius of Zealot's Oath can be Allocated without being connected to your tree";
        assert_eq!(entry.formatted_lines, [format!("{}{line}", ColorCode::Magic.escape())]);
        assert_eq!((entry.mod_type, entry.is_option, entry.invert, entry.value), ("explicit", true, false, None));
        assert_eq!(entry.trade_ids, ["explicit.stat_2422708892|52"]);
    }

    /// "is not case-sensitive".
    #[test]
    fn stat_matching_ignores_case() {
        let entries = site_entries("Test Subject\nDiamond\nImplicits: 1\n+50 tO MaxIMum lifE");
        let [entry] = &entries[..] else { panic!("one entry: {entries:?}") };
        assert_eq!(entry.trade_ids, ["implicit.stat_3299347043"]);
    }

    /// "does not combine implicit and explicit mods".
    #[test]
    fn implicit_and_explicit_mods_stay_apart() {
        let entries = site_entries("Test Subject\nDiamond\nImplicits: 1\n-100 to Maximum Life\n+50 to Maximum Life");
        let values: Vec<_> = entries.iter().map(|e| (e.mod_type, e.value)).collect();
        assert_eq!(values, [("implicit", Some(-100.0)), ("explicit", Some(50.0))]);
    }

    /// "searches for Instant Recovery without a percentage minimum": the checked stat goes in
    /// the query with no minimum.
    #[test]
    fn instant_recovery_search_has_no_minimum() {
        let (ctx, item) = item("Rarity: Unique\nOlroth's Resolve\nUltimate Life Flask\nImplicits: 0\nInstant Recovery");
        let mut popup = BuySimilarPopup::new(&ctx, &item, "Flask 1", &SiteStats);
        assert_eq!(popup.mod_fields[0].min, "");
        popup.mod_fields[0].checked = true;
        let url = build_url(&popup.item, &popup.defences, &popup.mods, &popup.options(&TradePrefs::default())).expect("search URL");
        let query = pob_trade::requests::url::b64_gzip_decode(url.rsplit('/').next().unwrap()).expect("query");
        assert!(query.contains(r#"{"id":"explicit.stat_1526933524"}"#), "{query}");
    }

    /// "persists popup selector choices": the listed status (and the league, see `leagues.rs`)
    /// live in the `TradePrefs` every popup reads. The realm dropdown has the one disabled
    /// entry "PoE2", so it has no choice to keep.
    #[test]
    fn listed_status_persists_between_popups() {
        let (ctx, item) = item("Rarity: Rare\nTest Ring\nRuby Ring\nImplicits: 0\n+50 to maximum Life");
        let prefs = TradePrefs { listed: 3, ..TradePrefs::default() };
        let reopened = BuySimilarPopup::new(&ctx, &item, "Ring", &SiteStats);
        assert_eq!(LISTED_STATUS[reopened.options(&prefs).listed].0, "Any");
    }
}
