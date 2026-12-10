//! The unique and rare template databases (`ItemDBControl`).

use std::collections::BTreeSet;

use eframe::egui::{self, Color32, FontId, Response, Sense, Ui};
use pob_core::Value;
use pob_items::Item;

use super::actions::Action;
use super::db::{ItemDbs, item_dbs};
use super::db_sort::{SortJob, name_cmp, sort_options};
use super::display::{DisplayState, from_raw};
use super::rarity_code;
use super::slots_ui::DragItem;
use super::tooltip::{ItemOrigin, TipContext};
use super::tooltip_ui::{TooltipCache, on_hover};
use crate::links::{open_item_wiki, wiki_key_released};
use crate::format::colored_job;
use crate::tabs::tree::search::match_or_pattern;
use crate::widgets::dropdown::{DropEntry, Dropdown};
use crate::widgets::list::{self, List, drag_text};

const SLOTS: [&str; 11] = ["Any slot", "Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring", "Belt", "Jewel"];
const FIXED_TYPES: [&str; 5] = ["Any type", "Armour", "Jewellery", "One Handed Melee", "Two Handed Melee"];
const REQUIREMENTS: [&str; 4] = ["Any requirements", "Current level", "Current attributes", "Current useable"];
const OBTAINABLE: [&str; 7] = ["Obtainable", "Any source", "Unobtainable", "Vendor Recipe", "Upgraded", "Boss Item", "Corruption"];
const SEARCH_MODES: [&str; 3] = ["Anywhere", "Names", "Modifiers"];
/// The list heights of `ItemDBControl` (`m_min(244, ...)`, `m_min(284, ...)`).
const UNIQUE_LIST_HEIGHT: f32 = 244.0;
const RARE_LIST_HEIGHT: f32 = 284.0;
const MIN_LIST_HEIGHT: f32 = 60.0;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum DbKind {
    #[default]
    Unique,
    Rare,
}

#[derive(Default, Clone, PartialEq)]
struct Filters {
    slot: usize,
    item_type: usize,
    league: usize,
    requirement: usize,
    obtainable: usize,
    search: String,
    search_mode: usize,
    /// Index into `sort_options()`; only the unique database has the control.
    sort: usize,
}

/// One database's list: its filters, selection and sorted rows.
#[derive(Default)]
struct DbView {
    filters: Filters,
    selected: Option<String>,
    /// The sorted list and the filters and build revision it was built for.
    cache: Option<(Filters, u64, Vec<usize>)>,
    sorting: Option<SortJob>,
}

#[derive(Default)]
pub struct DbState {
    /// `selectedDB`: the database shown when there is room for only one.
    kind: DbKind,
    unique: DbView,
    rare: DbView,
    /// The raw text of the item under the pointer this frame, for Ctrl+C.
    pub hovered: Option<String>,
    pub focus_search: bool,
}

impl DbState {
    pub fn selected_raw(&self) -> Option<String> {
        let name = self.view(self.kind).selected.as_ref()?;
        entries(item_dbs()?, self.kind).find(|i| &i.name == name).map(|i| i.raw.clone())
    }

    fn view(&self, kind: DbKind) -> &DbView {
        if kind == DbKind::Unique { &self.unique } else { &self.rare }
    }

    fn view_mut(&mut self, kind: DbKind) -> &mut DbView {
        if kind == DbKind::Unique { &mut self.unique } else { &mut self.rare }
    }
}

/// The databases below the item list: both stacked when the tab is at least 980 px tall,
/// else the "Import from:" buttons and the chosen one. `bottom` is where the tab's view
/// ends; the lists shrink to stay above it.
pub fn show(ui: &mut Ui, cx: &TipContext, state: &mut DbState, tips: &mut TooltipCache, display: &mut Option<DisplayState>, actions: &mut Vec<Action>, stacked: bool, bottom: f32) {
    state.hovered = None;
    if stacked {
        show_db(ui, cx, state, tips, display, actions, DbKind::Unique, bottom);
        ui.add_space(12.0);
        show_db(ui, cx, state, tips, display, actions, DbKind::Rare, bottom);
        return;
    }
    ui.horizontal(|ui| {
        ui.label("Import from:");
        ui.selectable_value(&mut state.kind, DbKind::Unique, "Uniques");
        ui.selectable_value(&mut state.kind, DbKind::Rare, "Rare Templates");
    });
    show_db(ui, cx, state, tips, display, actions, state.kind, bottom);
}

#[allow(clippy::too_many_arguments)]
fn show_db(ui: &mut Ui, cx: &TipContext, state: &mut DbState, tips: &mut TooltipCache, display: &mut Option<DisplayState>, actions: &mut Vec<Action>, kind: DbKind, bottom: f32) {
    let Some(dbs) = item_dbs() else {
        ui.label(colored_job("^7Loading...", FontId::proportional(14.0), Color32::WHITE));
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        return;
    };
    let (types, leagues) = types_and_leagues(dbs, kind);
    let focus = state.focus_search && kind == state.kind;
    if focus {
        state.focus_search = false;
    }
    let view = state.view_mut(kind);
    filter_controls(ui, &mut view.filters, kind, &types, &leagues, focus);
    let filters = view.filters.clone();
    let revision = cx.build.revision;
    let all: Vec<&Item> = entries(dbs, kind).collect();
    let stat = sort_stat(kind, &filters);
    let needs_revision = filters.requirement > 0 || stat.is_some();
    let stale = view.cache.as_ref().is_none_or(|(f, r, _)| *f != filters || (needs_revision && *r != revision));
    if stale {
        let mut list: Vec<usize> = all.iter().enumerate().filter(|(_, item)| matches(cx, item, &filters, kind, &types, &leagues)).map(|(i, _)| i).collect();
        list.sort_by(|a, b| name_cmp(all[*a], all[*b]));
        view.sorting = stat.map(|stat| SortJob::new(std::mem::take(&mut list), stat));
        view.cache = Some((filters, revision, list));
    }
    if let Some(job) = view.sorting.as_mut()
        && let Some(sorted) = job.step(cx, &all)
    {
        view.sorting = None;
        if let Some(cache) = view.cache.as_mut() {
            cache.2 = sorted;
        }
    }
    let list = view.cache.as_ref().map(|c| c.2.clone()).unwrap_or_default();
    let db_list = List::new(ui, ("item_db", kind as u8));
    let selected = view.selected.as_ref().and_then(|name| list.iter().position(|i| all[*i].name == *name));
    if let Some(index) = db_list.keys(ui, selected, list.len()).select {
        view.selected = Some(all[list[index]].name.clone());
    }
    let cap = if kind == DbKind::Unique { UNIQUE_LIST_HEIGHT } else { RARE_LIST_HEIGHT };
    let height = cap.min(bottom - ui.cursor().top() - 8.0).max(MIN_LIST_HEIGHT);
    let frame = list::frame(db_list.has_focus(ui.ctx()), false).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let view = state.view(kind);
        if let Some(job) = &view.sorting {
            ui.label(colored_job(&format!("^7Sorting... ({}%)", job.percent()), FontId::proportional(14.0), Color32::WHITE));
            ui.ctx().request_repaint();
        } else if list.is_empty() {
            ui.label(colored_job("^7No items found that match those filters.", FontId::proportional(14.0), Color32::WHITE));
        }
        let area = egui::ScrollArea::vertical().id_salt(("item_db_scroll", kind as u8)).max_height(height).min_scrolled_height(height).auto_shrink([false, false]);
        let area = db_list.scroll_rows(ui, area, ("item_db_scroll", kind as u8), 18.0 + ui.spacing().item_spacing.y, height);
        area.show_rows(ui, 18.0, list.len(), |ui, range| {
            for (row_index, &index) in list.iter().enumerate().skip(range.start).take(range.len()) {
                let response = row(ui, cx, state, kind, tips, display, actions, all[index]);
                db_list.row(&response, row_index);
            }
        });
    });
    db_list.finish(ui, frame.response.rect);
}

/// The stat of the chosen sort; `None` for the name sort.
fn sort_stat(kind: DbKind, filters: &Filters) -> Option<&'static crate::tabs::tree::power::PowerStat> {
    if kind != DbKind::Unique {
        return None;
    }
    sort_options().nth(filters.sort).filter(|s| s.stat.is_some())
}

fn entries(dbs: &ItemDbs, kind: DbKind) -> Box<dyn Iterator<Item = &Item> + '_> {
    match kind {
        DbKind::Unique => Box::new(dbs.unique_list.iter().filter_map(|name| dbs.uniques.list.get(name))),
        DbKind::Rare => Box::new(dbs.rares.iter()),
    }
}

#[allow(clippy::too_many_arguments)]
fn row(ui: &mut Ui, cx: &TipContext, state: &mut DbState, kind: DbKind, tips: &mut TooltipCache, display: &mut Option<DisplayState>, actions: &mut Vec<Action>, item: &Item) -> Response {
    let text = format!("{}{}", rarity_code(&item.rarity), item.name);
    let selected = state.view(kind).selected.as_ref() == Some(&item.name);
    let button = egui::Button::selectable(selected, colored_job(&text, FontId::proportional(14.0), Color32::WHITE)).min_size(egui::vec2(ui.available_width(), 18.0));
    let response = ui.add(button).interact(Sense::click_and_drag());
    response.dnd_set_drag_payload(DragItem::Raw(item.raw.clone()));
    drag_text(&response, &text, None);
    if response.drag_started() {
        state.view_mut(kind).selected = Some(item.name.clone());
    }
    if response.hovered() {
        state.hovered = Some(item.raw.clone());
        let tt = tips.get(cx, item, ItemOrigin::Other, None, true);
        on_hover(&response, &tt);
        if wiki_key_released(ui.ctx()) {
            open_item_wiki(item);
        }
    }
    if response.double_clicked() {
        if let Some(set_item) = from_raw(cx.item_ctx, &item.raw, true, cx.model, &cx.build.doc.items, cx.settings.migrate_augments) {
            *display = Some(DisplayState::new(set_item));
        }
        return response;
    }
    if !response.clicked() {
        return response;
    }
    state.view_mut(kind).selected = Some(item.name.clone());
    let mods = ui.input(|i| i.modifiers);
    if mods.command {
        let mut copy = Item::new(cx.item_ctx, &item.raw, None, false);
        copy.normalise_quality(cx.item_ctx);
        actions.push(Action::AddAndEquip { item: Box::new(copy), second: mods.shift });
    }
    response
}

fn combo<E: DropEntry>(ui: &mut Ui, dropdown: Dropdown, width: f32, list: &[E], index: &mut usize) {
    *index = (*index).min(list.len().saturating_sub(1));
    dropdown.width(width).show_index(ui, index, list);
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn filter_controls(ui: &mut Ui, filters: &mut Filters, kind: DbKind, types: &[String], leagues: &[String], focus: bool) {
    let id = |name: &str| format!("item_db_{name}_{}", kind as u8);
    ui.horizontal(|ui| {
        combo(ui, Dropdown::new(id("slot")), 170.0, &SLOTS, &mut filters.slot);
        combo(ui, Dropdown::new(id("type")), 170.0, types, &mut filters.item_type);
    });
    if kind == DbKind::Unique {
        let sorts: Vec<String> = sort_options().map(|s| format!("Sort by {}", s.label)).collect();
        ui.horizontal(|ui| {
            combo(ui, Dropdown::new(id("sort")).fit_entries(), 170.0, &sorts, &mut filters.sort);
            combo(ui, Dropdown::new(id("league")), 170.0, leagues, &mut filters.league);
        });
        ui.horizontal(|ui| {
            combo(ui, Dropdown::new(id("requirement")), 170.0, &REQUIREMENTS, &mut filters.requirement);
            combo(ui, Dropdown::new(id("obtainable")), 170.0, &OBTAINABLE, &mut filters.obtainable);
        });
    }
    ui.horizontal(|ui| {
        let response = ui.add(crate::widgets::edit::Edit::singleline(&mut filters.search).hint("Search").width(240.0).clearable());
        if focus {
            response.request_focus();
        }
        combo(ui, Dropdown::new(id("search_mode")), 100.0, &SEARCH_MODES, &mut filters.search_mode);
    });
}

/// `LoadLeaguesAndTypes`: the fixed type filters plus each item type, and the leagues.
fn types_and_leagues(dbs: &ItemDbs, kind: DbKind) -> (Vec<String>, Vec<String>) {
    let mut leagues = BTreeSet::new();
    let mut types = BTreeSet::new();
    for item in entries(dbs, kind) {
        for league in item.league.as_deref().unwrap_or("").split(',').map(str::trim).filter(|l| !l.is_empty()) {
            leagues.insert(league.to_string());
        }
        if let Some(t) = &item.item_type {
            types.insert(t.clone());
        }
    }
    let mut type_list = strings(&FIXED_TYPES);
    type_list.extend(types);
    let mut league_list = strings(&["Any league", "No league"]);
    league_list.extend(leagues);
    (type_list, league_list)
}

/// `DoesItemMatchFilters`.
fn matches(cx: &TipContext, item: &Item, f: &Filters, kind: DbKind, types: &[String], leagues: &[String]) -> bool {
    let Some(base) = item.base else { return false };
    if f.slot > 0 {
        let primary = item.get_primary_slot();
        let wanted = SLOTS[f.slot];
        if primary != wanted && pob_lua_pattern::replace(&primary, " %d", "") != wanted {
            return false;
        }
    }
    let item_type = item.item_type.as_deref().unwrap_or("");
    match f.item_type {
        0 => {}
        1 if base.armour.is_none() => return false,
        2 if !matches!(item_type, "Amulet" | "Ring" | "Belt") => return false,
        3 | 4 => {
            let info = pob_data::global().constant("weaponTypeInfo").get(item_type);
            let one_hand = info.get("oneHand").truthy();
            if !(info.get("melee").truthy() && (f.item_type == 3) == one_hand) {
                return false;
            }
            if item_type == "Staff" && base.sub_type.as_deref() != Some("Warstaff") {
                return false;
            }
        }
        1 | 2 => {}
        n if types.get(n).map(String::as_str) != Some(item_type) => return false,
        _ => {}
    }
    if kind == DbKind::Unique && !unique_filters(cx, item, f, leagues) {
        return false;
    }
    search_matches(item, &f.search, f.search_mode)
}

fn unique_filters(cx: &TipContext, item: &Item, f: &Filters, leagues: &[String]) -> bool {
    match f.league {
        0 => {}
        1 if item.league.is_some() => return false,
        1 => {}
        n => {
            let wanted = leagues.get(n).map(String::as_str).unwrap_or("");
            if !item.league.as_deref().is_some_and(|l| pob_lua_pattern::find(l, wanted, 1, false).is_some()) {
                return false;
            }
        }
    }
    if f.obtainable != 1 {
        let source = item.source.as_deref().unwrap_or("");
        let obtainable = !(source == "No longer obtainable" || item.league.as_deref() == Some("Race Events"));
        let ok = match f.obtainable {
            0 => obtainable,
            2 => !obtainable,
            3 => source == "Vendor Recipe",
            4 => source.contains("Upgraded from"),
            5 => source.contains("Drops from unique"),
            _ => source.contains("Vaal Orb"),
        };
        if !ok {
            return false;
        }
    }
    if f.requirement == 0 {
        return true;
    }
    let req = &item.requirements;
    if matches!(f.requirement, 1 | 3) && req.level.is_some_and(|l| l > cx.build.doc.build.character_level) {
        return false;
    }
    let out = |key: &str| cx.build.stats.player.output.get(key).and_then(Value::as_num).unwrap_or(0.0);
    let over = |need: Option<f64>, key: &str| need.unwrap_or(0.0) > out(key);
    !(f.requirement > 1 && (over(req.str_mod, "Str") || over(req.dex_mod, "Dex") || over(req.int_mod, "Int")))
}

/// The search box: a case-insensitive `matchOrPattern` over the name and/or mod lines,
/// then over the parsed mod names with spaces removed.
fn search_matches(item: &Item, search: &str, mode: usize) -> bool {
    if search.trim().is_empty() {
        return true;
    }
    let mut pattern = escape(&search.to_lowercase());
    let test = |s: &str, p: &str| match_or_pattern(&s.to_lowercase(), p).unwrap_or(false);
    if mode != 2 && test(&item.name, &pattern) {
        return true;
    }
    if mode == 1 {
        return false;
    }
    let sections = [&item.enchant_mod_lines, &item.rune_mod_lines, &item.implicit_mod_lines, &item.explicit_mod_lines];
    if sections.iter().any(|lines| lines.iter().any(|l| test(&l.line, &pattern))) {
        return true;
    }
    pattern.retain(|c| c != ' ');
    item.base_mod_list.iter().any(|m| test(&m.name, &pattern))
}

/// `[%-%.%+%[%]%$%^%%%?%*]` escaped with `%`.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if "-.+[]$^%?*".contains(c) {
            out.push('%');
        }
        out.push(c);
    }
    out
}
