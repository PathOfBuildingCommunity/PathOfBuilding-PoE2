//! The gem name field of a gem slot (`GemSelectControl.lua`): a search box whose dropdown
//! lists matching gems, supports for the group's skills first and sorted by the DPS they
//! give, with a tooltip comparing the build with each gem.

use std::time::Duration;

use eframe::egui::{self, Color32, FontId, Key, Rect, Sense, Ui, vec2};
use pob_build::skills::gem_name;
use pob_calc::model::{GemRef, GroupRef};

use super::context::{tooltip_context, tooltip_gem};
use super::edit::GemChange;
use super::gem_dropdown::{HoverSettle, Scroll, dropdown_list, open_gem_wiki};
use super::gem_search::{GemFilter, build_list, populate};
use super::gem_sort::{SortCache, SortSettings};
use super::gem_tooltip::{TipOptions, gem_tooltip};
use super::tooltip::{Tip, TipLine, hover_tip};
use crate::build::state::BuildState;
use crate::format::colored_job;
use crate::settings::Settings;

const SEARCH_TIP: &str = "Prefix tag searches with a colon and exclude tags with a dash. e.g. :fire:lightning:-cold:area";
/// The dropdown scroll bar's step (`(height - 4) * 4`): PageUp/PageDown move four rows.
const PAGE_ROWS: f32 = 4.0;
/// Time per frame given to the DPS sort, as the Lua coroutine yields after 50 ms.
const SORT_BUDGET: Duration = Duration::from_millis(40);

/// What the field asks the slot to do.
pub enum SelectEvent {
    Change(GemChange),
    EditNote,
}

/// The open dropdown.
pub(super) struct Dropdown {
    pub(super) slot: usize,
    pub(super) text: String,
    /// `initialBuf`: the text when the dropdown opened, restored on cancel.
    pub(super) initial: String,
    /// `searchStr`: the typed text the list is filtered by; arrows change the text only.
    pub(super) search: String,
    pub(super) focus_pending: bool,
    pub(super) list: Vec<String>,
    /// 1-based selection, 0 for none.
    pub(super) sel: usize,
    pub(super) listed_for: Option<(String, u64)>,
    pub(super) rect: Option<Rect>,
    pub(super) hover_tip: Option<(String, u64, Tip)>,
    /// The list's scroll offset as last drawn.
    pub(super) scroll_offset: f32,
    /// A scroll the next draw applies: rows to move by, or the selection to bring into view.
    pub(super) scroll: Option<Scroll>,
    pub(super) hover_settle: HoverSettle,
}

impl Dropdown {
    /// `UpdateGem(setText, addUndo, focusLost)`.
    fn update_gem(&mut self, set_text: bool, add_undo: bool, focus_lost: bool) -> SelectEvent {
        let (change, gem_name) = gem_update(&self.list, self.sel, &self.text, &self.initial, add_undo, focus_lost);
        if set_text {
            self.text = gem_name;
        }
        SelectEvent::Change(change)
    }

    /// `CancelSelection`: the opening text back, with its gem.
    fn cancel(&mut self, cache: &SortCache, filter: &GemFilter) -> SelectEvent {
        self.text = self.initial.clone();
        self.search.clear();
        self.list = build_list(&cache.gems, filter, "", &cache.keys);
        self.sel = sync_selection(&self.list, &self.text);
        self.update_gem(false, true, true)
    }

    fn select_text(&mut self) {
        let data = pob_data::global();
        self.text = match self.sel {
            0 => self.search.clone(),
            sel => self.list.get(sel - 1).and_then(|id| data.gem(id)).map(|g| gem_name(g).into_owned()).unwrap_or_default(),
        };
    }
}

#[derive(Default)]
pub struct GemSelect {
    dropdown: Option<Dropdown>,
    only_tag: Option<&'static str>,
    cache: Option<SortCache>,
    /// The slot under the pointer and the frame it was seen in; slots drawn above it read
    /// the previous frame's.
    hovered: Option<(u64, usize)>,
    /// The control drawn for the last slot (its tab group member).
    pub last_id: Option<egui::Id>,
}

impl GemSelect {
    /// Closes the dropdown (the displayed group changed).
    pub fn close(&mut self) {
        self.dropdown = None;
    }

    /// Focuses the slot's field, opening its dropdown (the list's New button returns the
    /// first gem slot's `nameSpec` as the control to select).
    pub fn focus_slot(&mut self, build: &BuildState, group: &GroupRef, slot: usize) {
        let name = group.borrow().gem_list.get(slot).map(|g| g.borrow().name_spec.clone()).unwrap_or_default();
        self.open(build, group, slot, name);
    }

    pub fn ui(&mut self, ui: &mut Ui, build: &mut BuildState, settings: &Settings, group: &GroupRef, slot: usize, enabled: bool) -> Option<SelectEvent> {
        let open = self.dropdown.as_ref().is_some_and(|d| d.slot == slot);
        if open && enabled {
            return self.open_ui(ui, build, settings, group);
        }
        self.closed_ui(ui, build, settings, group, slot, enabled)
    }

    fn closed_ui(&mut self, ui: &mut Ui, build: &mut BuildState, settings: &Settings, group: &GroupRef, slot: usize, enabled: bool) -> Option<SelectEvent> {
        let gem = group.borrow().gem_list.get(slot).cloned();
        let (name, color) = gem.as_ref().map_or((String::new(), String::new()), |g| {
            let g = g.borrow();
            (g.name_spec.clone(), g.color.clone())
        });
        let (rect, response) = ui.allocate_exact_size(vec2(300.0, 20.0), if enabled { Sense::click() } else { Sense::hover() });
        self.last_id = Some(response.id);
        let visuals = ui.style().interact(&response);
        ui.painter().rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);
        let frame = ui.ctx().cumulative_frame_nr();
        if response.hovered() {
            self.hovered = Some((frame, slot));
        }
        if self.supports_hovered(group, slot, frame) {
            ui.painter().rect_filled(rect, 2.0, Color32::from_rgba_unmultiplied(84, 255, 84, 64));
        }
        ui.painter().rect_stroke(rect, 2.0, visuals.bg_stroke, egui::StrokeKind::Inside);
        let job = colored_job(&format!("{color}{name}"), FontId::proportional(14.0), if enabled { Color32::WHITE } else { Color32::GRAY });
        let galley = ui.painter().layout_job(job);
        ui.painter().with_clip_rect(rect.shrink(2.0)).galley(rect.left_center() + vec2(4.0, -galley.size().y / 2.0), galley, Color32::WHITE);
        let shortcuts = self.tag_shortcuts(ui, rect, enabled);
        if response.hovered() && crate::links::wiki_key_released(ui.ctx()) {
            if let Some(data) = gem.as_ref().and_then(|g| g.borrow().gem_data) {
                open_gem_wiki(data);
            }
        }
        if response.hovered() && !shortcuts {
            let tip = match gem.as_ref().and_then(|g| tooltip_gem(&g.borrow(), build.skills_link.note(g).map(str::to_string))) {
                Some(tg) => gem_tooltip(&tooltip_context(build, settings), &tg, TipOptions { note: true, ..Default::default() }),
                None => Tip { lines: vec![TipLine::text(16.0, SEARCH_TIP)], ..Tip::default() },
            };
            hover_tip(&response, &tip);
        }
        if response.secondary_clicked() && ui.input(|i| i.modifiers.shift) && gem.is_some() {
            return Some(SelectEvent::EditNote);
        }
        let tabbed_in = response.gained_focus() && !ui.input(|i| i.pointer.any_down() || i.pointer.any_released());
        if response.clicked() || tabbed_in || (response.secondary_clicked() && !ui.input(|i| i.modifiers.shift)) {
            self.open(build, group, slot, name);
        }
        None
    }

    /// Whether the slot's gem supports, or is supported by, the gem of the open or hovered
    /// slot.
    fn supports_hovered(&self, group: &GroupRef, slot: usize, frame: u64) -> bool {
        let other = self.dropdown.as_ref().map(|d| d.slot).or_else(|| self.hovered.filter(|(seen, _)| seen + 1 >= frame).map(|(_, s)| s));
        let Some(other) = other.filter(|o| *o != slot) else { return false };
        let group = group.borrow();
        let (Some(this), Some(hover)) = (group.gem_list.get(slot), group.gem_list.get(other)) else { return false };
        supporting(this, hover) || supporting(hover, this)
    }

    /// The "A" and "S" overlays: show only active or only support gems. Returns whether
    /// the pointer is over one.
    fn tag_shortcuts(&mut self, ui: &mut Ui, rect: Rect, enabled: bool) -> bool {
        let mut hovered = false;
        for (offset, label, tag, tip) in [(18.0, "S", "support", "Only show Support gems"), (38.0, "A", "grants_active_skill", "Only show Active gems")] {
            let r = Rect::from_min_size(rect.right_top() + vec2(-offset, 2.0), vec2(16.0, 16.0));
            let id = ui.scope_id().with(("gem_tag", label, rect.min.y as i64));
            let response = ui.interact(r, id, if enabled { Sense::click() } else { Sense::hover() });
            let active = self.only_tag == Some(tag);
            let shade = if response.hovered() || active { Color32::WHITE } else { Color32::GRAY };
            ui.painter().rect_stroke(r, 1.0, (1.0, shade), egui::StrokeKind::Inside);
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, FontId::proportional(12.0), shade);
            if response.clicked() {
                self.only_tag = if active { None } else { Some(tag) };
                self.cache = None;
            }
            if response.hovered() {
                hovered = true;
                response.on_hover_text(tip);
            }
        }
        hovered
    }

    /// `OnFocusGained`: every gem listed, the current one selected.
    fn open(&mut self, build: &BuildState, group: &GroupRef, slot: usize, name: String) {
        self.refresh_cache(build, group, slot);
        self.dropdown = Some(Dropdown {
            slot,
            initial: name.clone(),
            text: name,
            search: String::new(),
            focus_pending: true,
            list: Vec::new(),
            sel: 0,
            listed_for: None,
            rect: None,
            hover_tip: None,
            scroll_offset: 0.0,
            scroll: None,
            hover_settle: HoverSettle::default(),
        });
    }

    fn settings(&self, build: &BuildState, group: &GroupRef, slot: usize) -> SortSettings {
        let skills = &build.doc.skills;
        SortSettings {
            revision: build.revision,
            group: std::rc::Rc::as_ptr(group),
            slot,
            gem: group.borrow().gem_list.get(slot).map(std::rc::Rc::as_ptr),
            default_level: skills.default_gem_level.clone(),
            character_level: build.doc.build.character_level,
            default_quality: skills.default_gem_quality,
            field: skills.sort_gems_by_dps_field.clone(),
            support_types: skills.show_support_gem_types.clone(),
            legacy: skills.show_legacy_gems,
            only_tag: self.only_tag.map(str::to_string),
        }
    }

    /// `UpdateSortCache`: rebuilt whenever the build or a gem option changed.
    fn refresh_cache(&mut self, build: &BuildState, group: &GroupRef, slot: usize) {
        let settings = self.settings(build, group, slot);
        if self.cache.as_ref().is_some_and(|c| c.settings == settings) {
            return;
        }
        let filter = GemFilter::new(&build.doc.skills, build.doc.build.character_level, self.only_tag);
        let gems = populate(&filter);
        self.cache = Some(SortCache::new(build, settings, gems, group));
    }

    fn open_ui(&mut self, ui: &mut Ui, build: &mut BuildState, settings: &Settings, group: &GroupRef) -> Option<SelectEvent> {
        let slot = self.dropdown.as_ref()?.slot;
        self.refresh_cache(build, group, slot);
        let cache = self.cache.as_mut()?;
        let sorting = !cache.is_done();
        if sorting && cache.step(build, group, SORT_BUDGET) {
            ui.ctx().request_repaint();
        }
        let dropdown = self.dropdown.as_mut()?;
        let filter = GemFilter::new(&build.doc.skills, build.doc.build.character_level, self.only_tag);
        let id = ui.scope_id().with(("gem_select_edit", slot));
        let response = ui.add(egui::TextEdit::singleline(&mut dropdown.text).id(id).desired_width(300.0 - 8.0));
        self.last_id = Some(id);
        if dropdown.focus_pending {
            dropdown.focus_pending = false;
            response.request_focus();
            select_all(ui.ctx(), id, dropdown.text.chars().count());
        }
        let mut event = None;
        if response.changed() {
            dropdown.text.retain(|c| c.is_ascii_alphabetic() || matches!(c, ' ' | '\'' | ':' | '-'));
            dropdown.search = dropdown.text.clone();
            dropdown.sel = 0;
            dropdown.list = build_list(&cache.gems, &filter, &dropdown.search, &cache.keys);
            dropdown.listed_for = Some((dropdown.search.clone(), cache.version));
            event = Some(dropdown.update_gem(false, false, false));
        }
        if dropdown.listed_for.as_ref() != Some(&(dropdown.search.clone(), cache.version)) {
            dropdown.list = build_list(&cache.gems, &filter, &dropdown.search, &cache.keys);
            if dropdown.search.is_empty() {
                dropdown.sel = sync_selection(&dropdown.list, &dropdown.text);
            }
            dropdown.listed_for = Some((dropdown.search.clone(), cache.version));
        }
        let (up, down, enter, escape) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
        let no_matches = dropdown.list.is_empty();
        if (down && dropdown.sel < dropdown.list.len() || up && dropdown.sel > 0) && !no_matches {
            dropdown.sel = if down { dropdown.sel + 1 } else { dropdown.sel - 1 };
            dropdown.select_text();
            dropdown.scroll = Some(Scroll::Selection);
            event = Some(dropdown.update_gem(false, false, false));
        }
        let pages = ui.input_mut(|i| i.count_and_consume_key(egui::Modifiers::NONE, Key::PageDown) as f32 - i.count_and_consume_key(egui::Modifiers::NONE, Key::PageUp) as f32);
        if pages != 0.0 {
            dropdown.scroll = Some(Scroll::Rows(pages * PAGE_ROWS));
        }
        if escape {
            let event = dropdown.cancel(cache, &filter);
            self.dropdown = None;
            return Some(event);
        }
        if enter {
            if no_matches {
                dropdown.text.clear();
            }
            dropdown.sel = dropdown.sel.max(1);
            if let Some(gem) = dropdown.list.get(dropdown.sel - 1).and_then(|id| pob_data::global().gem(id)) {
                dropdown.text = gem_name(gem).into_owned();
            }
            let event = dropdown.update_gem(true, true, true);
            self.dropdown = None;
            return Some(event);
        }
        let progress = (!cache.is_done()).then(|| cache.progress());
        if let Some(index) = dropdown_list(ui, build, settings, group, response.rect, dropdown, cache, progress) {
            dropdown.sel = index;
            dropdown.select_text();
            let event = dropdown.update_gem(false, true, false);
            self.dropdown = None;
            return Some(event);
        }
        let pointer_in_list = dropdown.rect.zip(ui.input(|i| i.pointer.hover_pos())).is_some_and(|(r, p)| r.contains(p));
        if (pointer_in_list || response.hovered()) && !crate::links::wiki_triggered(ui.ctx()) && crate::links::wiki_key_released(ui.ctx()) {
            open_selected_wiki(dropdown);
        }
        if response.lost_focus() && !pointer_in_list {
            let filter = GemFilter::new(&build.doc.skills, build.doc.build.character_level, self.only_tag);
            let event = dropdown.cancel(cache, &filter);
            self.dropdown = None;
            return Some(event);
        }
        event
    }
}

/// What `UpdateGem` reports for the selected (or else top) entry, and the gem's name when
/// the text names it.
pub(super) fn gem_update(list: &[String], sel: usize, text: &str, initial: &str, add_undo: bool, focus_lost: bool) -> (GemChange, String) {
    let data = pob_data::global();
    let listed = list.get(sel.max(1) - 1).filter(|id| data.gem(id).is_some());
    let buf_matches = listed.and_then(|id| data.gem(id)).is_some_and(|g| gem_name(g).to_lowercase() == text.to_lowercase());
    let gem_id = listed.filter(|_| text.chars().any(|c| !c.is_whitespace())).cloned();
    let name = gem_id.as_deref().and_then(|id| data.gem(id)).filter(|_| buf_matches).map(|g| gem_name(g).into_owned()).unwrap_or_default();
    let change = GemChange { gem_id, add_undo: add_undo && name != initial, focus_lost, buf_matches };
    (change, name)
}

/// F1 over the open dropdown with no row hovered: the selected gem, else the top match.
fn open_selected_wiki(dropdown: &Dropdown) {
    if dropdown.list.is_empty() {
        return;
    }
    let data = pob_data::global();
    if let Some(gem) = dropdown.list.get(dropdown.sel.max(1) - 1).and_then(|id| data.gem(id)) {
        open_gem_wiki(gem);
    }
}

/// `SyncSelection`: the entry named like the field, 1-based, or 0.
pub(super) fn sync_selection(list: &[String], text: &str) -> usize {
    let data = pob_data::global();
    let text = text.to_lowercase();
    list.iter().position(|id| data.gem(id).is_some_and(|g| gem_name(g).to_lowercase() == text)).map_or(0, |i| i + 1)
}

fn select_all(ctx: &egui::Context, id: egui::Id, len: usize) {
    let Some(mut state) = egui::TextEdit::load_state(ctx, id) else { return };
    let range = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(len));
    state.cursor.set_char_range(Some(range));
    state.store(ctx, id);
}

/// `CheckSupporting`: `a` is an enabled support gem applying to the enabled active gem `b`.
fn supporting(a: &GemRef, b: &GemRef) -> bool {
    let data = pob_data::global();
    let (gem_a, gem_b) = (a.borrow(), b.borrow());
    let (Some(data_a), Some(data_b)) = (gem_a.gem_data, gem_b.gem_data) else { return false };
    if !gem_a.enabled || !gem_b.enabled || data.gem_effect(data_b).is_none_or(|e| e.support) {
        return false;
    }
    let secondary_support = data_a.secondary_granted_effect_id.as_deref().and_then(|id| data.skill(id)).is_some_and(|e| e.support);
    let support = data.gem_effect(data_a).is_some_and(|e| e.support) || secondary_support;
    support && gem_a.support_effect().is_some_and(|e| e.is_supporting(b))
}
