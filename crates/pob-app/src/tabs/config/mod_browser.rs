//! The "Add Mod" browser of a custom modifier group (`Modules/ConfigModBrowser.lua`):
//! supported mod lines from tree nodes and item modifiers, searchable, added to the group's
//! text on "Add".

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::OnceLock;

use eframe::egui::{self, Color32, FontId};
use pob_core::Value;
use pob_items::ItemContext;
use pob_items::tools::apply_range;
use pob_lua_pattern::replace;
use pob_tree::{NodeType, PassiveTree};

use crate::build_list::modal;
use crate::format::{ColorCode, colored_job};
use crate::widgets::list::{self, List};

const NO_MATCH_TEXT: &str = "No matching modifiers found";
/// Item mod categories the browser leaves out.
const IGNORED_CATEGORIES: [&str; 2] = ["Item", "Runes"];
const HELP: &str = "This menu currently contains supported mod lines from tree nodes and item modifiers only.\n\n\
This menu is not a representation of what PoB can parse, and this is only a limited list of mods. Additionally, some mods might be local to items and might not function in custom modifiers.\n\n\
A mod being supported does not necessarily mean that it will be included in calculations, and only means that the mod parser accepts it.";

#[derive(Clone, Debug)]
struct ModEntry {
    text: String,
    sources: BTreeSet<String>,
    supported: bool,
    template: String,
    sort_key: String,
}

pub struct ModBrowser {
    /// The custom modifier group the chosen line goes to.
    pub block: usize,
    entries: Vec<ModEntry>,
    search: String,
    shown: Vec<usize>,
    selected: usize,
}

pub enum BrowserOutcome {
    Open,
    Cancel,
    Add(String),
}

impl ModBrowser {
    pub fn new(block: usize, tree: &PassiveTree) -> Self {
        let mut set = BTreeMap::new();
        add_tree_lines(&mut set, tree);
        for (template, entry) in item_lines() {
            match set.get_mut(template) {
                None => {
                    set.insert(template.clone(), entry.clone());
                }
                Some(existing) => {
                    existing.sources.extend(entry.sources.iter().cloned());
                    if entry.supported && !existing.supported {
                        existing.text = entry.text.clone();
                    }
                    existing.supported |= entry.supported;
                }
            }
        }
        let mut entries: Vec<ModEntry> = set
            .into_iter()
            .filter(|(_, e)| e.supported)
            .map(|(template, mut e)| {
                e.sort_key = sort_key(&template);
                e.template = template;
                e
            })
            .collect();
        entries.sort_by(alphabetical);
        let mut browser = Self { block, entries, search: String::new(), shown: Vec::new(), selected: 0 };
        browser.update_display();
        browser
    }

    pub fn show(&mut self, ctx: &egui::Context) -> BrowserOutcome {
        let mut outcome = BrowserOutcome::Open;
        modal(ctx, "Mod Browser", |ui| {
            ui.set_width(700.0);
            let font = FontId::proportional(14.0);
            let list = List::new(ui, "mod_browser");
            let keys = list.keys(ui, Some(self.selected), self.rows());
            if let Some(row) = keys.select {
                self.selected = row;
            }
            if keys.enter && let Some(line) = self.chosen() {
                outcome = BrowserOutcome::Add(line);
            }
            let frame = list::frame(list.has_focus(ui.ctx()), false).show(ui, |ui| {
                ui.set_min_size(egui::vec2(690.0, 454.0));
                let row_height = 18.0;
                let area = egui::ScrollArea::vertical().id_salt("mod_browser_rows").max_height(454.0).auto_shrink([false, false]);
                let area = list.scroll_rows(ui, area, "mod_browser_rows", row_height + ui.spacing().item_spacing.y, 454.0);
                area.show_rows(ui, row_height, self.rows(), |ui, range| {
                    for row in range {
                        let (text, sources) = match self.shown.get(row) {
                            Some(&i) => (format!("{}{}", ColorCode::Magic.escape(), self.entries[i].text), Some(&self.entries[i].sources)),
                            None => (NO_MATCH_TEXT.to_string(), None),
                        };
                        let item = ui.add(egui::Button::selectable(self.selected == row, colored_job(&text, font.clone(), Color32::WHITE)));
                        list.row(&item, row);
                        if item.clicked() {
                            self.selected = row;
                        }
                        if item.double_clicked() && let Some(line) = self.chosen() {
                            outcome = BrowserOutcome::Add(line);
                        }
                        if let Some(sources) = sources {
                            item.on_hover_ui(|ui| {
                                for source in sources {
                                    ui.label(source);
                                }
                            });
                        }
                    }
                });
            });
            list.finish(ui, frame.response.rect);
            ui.horizontal(|ui| {
                ui.label("Search:");
                let search = ui.add(crate::widgets::edit::Edit::singleline(&mut self.search).limit(100).width(600.0).clearable());
                if search.changed() {
                    self.update_display();
                }
                crate::widgets::popup::default_focus(&search);
            });
            ui.horizontal(|ui| {
                ui.add_space(270.0);
                if ui.add_enabled(self.chosen().is_some(), egui::Button::new("Add")).clicked()
                    && let Some(line) = self.chosen()
                {
                    outcome = BrowserOutcome::Add(line);
                }
                ui.button("?").on_hover_text(HELP);
                if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                    outcome = BrowserOutcome::Cancel;
                }
            });
            if crate::widgets::popup::enter(ui) && let Some(line) = self.chosen() {
                outcome = BrowserOutcome::Add(line);
            }
        });
        outcome
    }

    #[cfg(test)]
    pub fn shown_templates(&self) -> Vec<&str> {
        self.shown.iter().map(|&i| self.entries[i].template.as_str()).collect()
    }

    #[cfg(test)]
    pub fn tree_templates(&self) -> Vec<&str> {
        self.entries.iter().filter(|e| e.sources.iter().any(|s| s.ends_with("Node"))).map(|e| e.template.as_str()).collect()
    }

    #[cfg(test)]
    pub fn shown_texts(&self) -> Vec<&str> {
        self.shown.iter().map(|&i| self.entries[i].text.as_str()).collect()
    }

    #[cfg(test)]
    pub fn search_text(&self) -> &str {
        &self.search
    }

    #[cfg(test)]
    pub fn search(&mut self, text: &str) -> Option<String> {
        self.search = text.to_string();
        self.update_display();
        self.chosen()
    }

    fn rows(&self) -> usize {
        self.shown.len().max(1)
    }

    fn chosen(&self) -> Option<String> {
        self.shown.get(self.selected).map(|&i| self.entries[i].text.clone())
    }

    /// `updateDisplayList`: every entry, or the fuzzy matches ranked best first.
    fn update_display(&mut self) {
        self.selected = 0;
        let search = self.search.to_lowercase().trim().to_string();
        if search.is_empty() {
            self.shown = (0..self.entries.len()).collect();
            return;
        }
        let words: Vec<&str> = search.split_whitespace().collect();
        let mut ranked: Vec<(u8, usize)> =
            self.entries.iter().enumerate().filter_map(|(i, e)| fuzzy_score(&e.text, &search, &words).map(|r| (r, i))).collect();
        ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| alphabetical(&self.entries[a.1], &self.entries[b.1])));
        self.shown = ranked.into_iter().map(|(_, i)| i).collect();
    }
}

/// `fuzzyScore`: 1 for a substring match, 2 when every word appears, 3 when a single
/// search word spans the starts of two adjacent words of the text.
fn fuzzy_score(text: &str, search: &str, words: &[&str]) -> Option<u8> {
    let lower = text.to_lowercase();
    if lower.contains(search) {
        return Some(1);
    }
    if words.len() > 1 && words.iter().all(|w| lower.contains(w)) {
        return Some(2);
    }
    if words.len() != 1 || search.len() < 3 {
        return None;
    }
    let text_words: Vec<&str> = lower.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect();
    for pair in text_words.windows(2) {
        for split in 2..search.len() {
            let (first, second) = search.split_at(split);
            if pair[0].starts_with(first) && pair[1].starts_with(second) {
                return Some(3);
            }
        }
    }
    None
}

fn alphabetical(a: &ModEntry, b: &ModEntry) -> std::cmp::Ordering {
    a.sort_key.cmp(&b.sort_key).then_with(|| a.template.cmp(&b.template)).then_with(|| a.text.cmp(&b.text))
}

/// `addModLine`: adds the line under its template, or adds the source to the existing
/// entry; a supported line replaces the text of an unsupported one.
fn add_mod_line(set: &mut BTreeMap<String, ModEntry>, line: &str, source: &str, supported: bool) {
    let template = mod_template(line);
    let entry = set.entry(template).or_insert_with(|| ModEntry {
        text: line.to_string(),
        sources: BTreeSet::new(),
        supported: false,
        template: String::new(),
        sort_key: String::new(),
    });
    entry.sources.insert(source.to_string());
    if supported && !entry.supported {
        entry.text = line.to_string();
    }
    entry.supported |= supported;
}

/// The line with every value and range replaced by `#`, lowercased.
fn mod_template(line: &str) -> String {
    let ranges = replace(line, "([%+-]?)%((%-?%d+%.?%d*)%-(%-?%d+%.?%d*)%)", "%1#");
    replace(&ranges, "%d+%.?%d*", "#").to_lowercase()
}

/// The template reduced to its words, for sorting.
fn sort_key(template: &str) -> String {
    let words = replace(&replace(template, "#", " "), "[^%a]+", " ");
    words.trim_matches(|c: char| c.is_ascii_whitespace()).to_string()
}

/// Node stat lines, joining lines the tree combined into one mod.
fn add_tree_lines(set: &mut BTreeMap<String, ModEntry>, tree: &PassiveTree) {
    for node in tree.nodes.values() {
        if node.node_type == NodeType::Mastery && !node.mastery_effects.is_empty() {
            for line in node.mastery_effects.iter().flat_map(|e| &e.stats) {
                add_mod_line(set, line, "Mastery Node", parses(line));
            }
            continue;
        }
        let stats = node.sd();
        let mods = &node.content.mods;
        let mut i = 0;
        while i < stats.len() {
            let mut line = stats[i].clone();
            while let Some(Some(next)) = mods.get(i + 1) {
                if !next.combined || i + 1 >= stats.len() {
                    break;
                }
                line = format!("{line} {}", stats[i + 1]);
                i += 1;
            }
            let supported = mods.get(i).and_then(Option::as_ref).is_some_and(|m| m.list.is_some() && m.extra.is_none());
            let prefix = if node.ascendancy_name.is_some() { "Ascendancy " } else { "" };
            add_mod_line(set, &line, &format!("{prefix}{} Node", node.node_type.as_str()), supported);
            i += 1;
        }
    }
}

/// Item modifier lines at a mid roll, one mod per group, computed once.
fn item_lines() -> &'static BTreeMap<String, ModEntry> {
    static LINES: OnceLock<BTreeMap<String, ModEntry>> = OnceLock::new();
    LINES.get_or_init(|| {
        let parse = |line: &str| pob_modparser::parse_mod(line, false);
        let ctx = ItemContext::new(&parse);
        let mut set = BTreeMap::new();
        let mut seen_groups = HashSet::new();
        for (category, mods) in &pob_data::global().item_mods {
            if IGNORED_CATEGORIES.contains(&category.as_str()) {
                continue;
            }
            let Some(mods) = mods.as_table() else { continue };
            for m in mods.map.values() {
                let group = m.get("group").as_str().unwrap_or_default().to_string();
                if !seen_groups.insert(group) {
                    continue;
                }
                for line in mod_lines(m) {
                    let ranged = apply_range(&ctx, &line, 0.5, None, None);
                    add_mod_line(&mut set, &ranged, "Item mod", parses(&ranged));
                }
            }
        }
        set
    })
}

/// A mod's lines: each stat description joined, or the plain lines of crafted mods.
fn mod_lines(m: &Value) -> Vec<String> {
    let lines_of = |v: &Value| v.as_table().map(|t| t.seq.iter().filter_map(|l| l.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default();
    match m.get("tradeHashes").as_table() {
        Some(hashes) => hashes.map.values().map(|desc| lines_of(desc).join(" ")).collect(),
        None => lines_of(m),
    }
}

fn parses(line: &str) -> bool {
    matches!(pob_modparser::parse_mod(line, false), (Some(_), None))
}
