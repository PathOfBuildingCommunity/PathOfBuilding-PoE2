//! The Items view of the Compare tab (`CompareTab:DrawItems`): each slot's item in both
//! builds with Buy, Copy and Equip buttons for the compared build's item, compact or with
//! every mod line, then the tree sets and the tree jewels.

mod expanded;
pub(super) mod slots;
#[cfg(test)]
mod undo_tests;

use eframe::egui::{self, Align, Color32, FontId, Layout, Rect, Sense, Ui, UiBuilder, pos2, vec2};
use eframe::epaint::text::TextWrapping;
use pob_calc::model::ItemRef;

use self::expanded::{Line, item_lines, mod_map, show};
use self::slots::{ItemCache, SlotRow, base_slots, copy_item_to_primary, equip_override, slot_rows};
use super::buy_similar::trade_url::slot_diff_label;
use super::buy_similar::{BuySimilarPopup, SiteStats, TradePrefs};
use super::entry::short_build_name;
use super::{ViewContext, set_combo, set_title, tree_view};
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::stats::{CompareContext, compare_lines};
use crate::tabs::import::character::item_context;
use crate::tabs::items::{BuildTooltips, rarity_code};
use crate::tabs::outside_undo::OutsideUndo;
use crate::tabs::tree::preview;
use crate::widgets::dropdown::Dropdown;

const ROW_HEIGHT: f32 = 20.0;
const ITEM_BOX_W: f32 = 310.0;
const BUTTON_W: f32 = 60.0;
const BUTTON_H: f32 = 18.0;
const COLUMN_GAP: f32 = 48.0;
const SOCKET_VIEWER: f32 = 250.0;

#[derive(Default)]
pub struct ItemsView {
    expanded: bool,
    items: ItemCache,
    popup: Option<BuySimilarPopup>,
    prefs: TradePrefs,
    /// Item tooltips of the open and the compared build.
    tips: (BuildTooltips, BuildTooltips),
    /// The last Equip button comparison, recomputed when the slot, item or builds change.
    equip_tip: Option<(EquipKey, Vec<String>)>,
    /// The open build's items before each item set switch, Copy and Equip.
    outside_undo: OutsideUndo,
}

#[derive(PartialEq)]
struct EquipKey {
    slot: String,
    item: i64,
    revisions: (u64, u64),
}

enum Action {
    Copy(String),
    Equip(String),
    Buy(String),
    PrimaryItemSet(u32),
    CompareItemSet(u32),
    PrimarySpec(usize),
    CompareSpec(usize),
}

/// Column geometry, from the widest slot label and diff label.
struct ColumnLayout {
    col_w: f32,
    label_w: f32,
}

impl ItemsView {
    /// The Items tab undo states of the edits since the last call.
    pub fn take_outside_undo(&mut self) -> OutsideUndo {
        std::mem::take(&mut self.outside_undo)
    }

    pub fn ui(&mut self, ui: &mut Ui, cx: &mut ViewContext) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.checkbox(&mut self.expanded, "Expanded mode");
        });
        ui.separator();
        let layout = column_layout(ui);
        let rows = slot_rows(cx.primary, &cx.entry.state);
        let mut actions = Vec::new();
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            ui.set_min_width(layout.col_w * 2.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            set_headers(ui, cx, &layout, &mut actions);
            ui.add_space(8.0);
            for row in &rows.equipment {
                self.slot_row(ui, cx, &layout, row, &mut actions);
            }
            ui.add_space(22.0);
            tree_sets(ui, cx, &layout, &mut actions);
            ui.add_space(4.0);
            if !rows.jewels.is_empty() {
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(colored_job("^7-- Jewels --", FontId::proportional(16.0), Color32::WHITE));
                });
                ui.add_space(4.0);
                for row in &rows.jewels {
                    self.slot_row(ui, cx, &layout, row, &mut actions);
                }
            }
            ui.add_space(36.0);
        });
        for action in actions {
            self.apply(action, cx);
        }
        if let Some(popup) = &mut self.popup
            && !popup.show(ui.ctx(), &mut self.prefs)
        {
            self.popup = None;
        }
    }

    fn slot_row(&mut self, ui: &mut Ui, cx: &ViewContext, layout: &ColumnLayout, row: &SlotRow, actions: &mut Vec<Action>) {
        if self.expanded {
            self.expanded_row(ui, cx, layout, row, actions);
        } else {
            self.compact_row(ui, cx, layout, row, actions);
        }
    }

    /// `drawCompactSlotRow`: the label, both item boxes, the diff label and the buttons.
    fn compact_row(&mut self, ui: &mut Ui, cx: &ViewContext, layout: &ColumnLayout, row: &SlotRow, actions: &mut Vec<Action>) {
        let (rect, _) = ui.allocate_exact_size(vec2(layout.col_w * 2.0, ROW_HEIGHT), Sense::hover());
        let x = rect.min.x + 10.0;
        let label_w = paint_text(ui, pos2(x, rect.min.y + 2.0), &format!("^7{}:", row.label), 16.0, None);
        if let Some(node) = socket_node(cx.primary, &row.equip_slot) {
            ui.painter().rect_filled(Rect::from_min_size(pos2(x, rect.min.y + 18.0), vec2(label_w, 1.0)), 0.0, Color32::WHITE);
            if ui.rect_contains_pointer(Rect::from_min_size(pos2(x, rect.min.y), vec2(layout.label_w, ROW_HEIGHT))) {
                preview::socket_viewer(ui.ctx(), pos2(x, rect.min.y - SOCKET_VIEWER), SOCKET_VIEWER, cx.primary, cx.ctx.settings, node);
            }
        }
        let p_box = Rect::from_min_size(pos2(x + layout.label_w + 4.0, rect.min.y), vec2(ITEM_BOX_W, ROW_HEIGHT));
        let c_box = Rect::from_min_size(pos2(rect.min.x + layout.col_w + 10.0, rect.min.y), vec2(ITEM_BOX_W, ROW_HEIGHT));
        self.item_box(ui, cx, true, p_box, row.primary.as_ref(), warning(row.primary.is_some() && !row.primary_allocated), (&row.equip_slot, "p"));
        paint_text(ui, pos2(p_box.max.x + 6.0, rect.min.y + 3.0), &diff_label(row), 14.0, None);
        self.item_box(ui, cx, false, c_box, row.compare.as_ref(), warning(row.compare.is_some() && !row.compare_allocated), (&row.copy_slot, "c"));
        if row.compare.is_some() {
            self.buttons(ui, cx, pos2(c_box.max.x + 6.0, rect.min.y + 1.0), row, actions);
        }
    }

    /// The expanded entry: label and diff label, then both items' lines side by side.
    fn expanded_row(&mut self, ui: &mut Ui, cx: &ViewContext, layout: &ColumnLayout, row: &SlotRow, actions: &mut Vec<Action>) {
        let width = layout.col_w * 2.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_HEIGHT), Sense::hover());
        let label = format!("^7{}:{}", row.label, warning(row.primary.is_some() && !row.primary_allocated));
        let label_w = paint_text(ui, pos2(rect.min.x + 10.0, rect.min.y), &label, 16.0, None);
        paint_text(ui, pos2(rect.min.x + 18.0 + label_w, rect.min.y + 2.0), &diff_label(row), 14.0, None);
        if row.compare.is_some() {
            self.buttons(ui, cx, pos2(rect.min.x + width - 214.0, rect.min.y + 1.0), row, actions);
        }
        let ctx = item_context();
        let primary = row.primary.as_ref().and_then(|i| self.items.get(&cx.primary.doc.items, i.id));
        let compare = row.compare.as_ref().and_then(|i| self.items.get(&cx.entry.state.doc.items, i.id));
        let level = cx.primary.doc.build.character_level;
        let (p_map, c_map) = (mod_map(&ctx, primary.as_deref()), mod_map(&ctx, compare.as_deref()));
        let left = item_lines(&ctx, primary.as_deref(), Some(&c_map), level);
        let right = item_lines(&ctx, compare.as_deref(), Some(&p_map), level);
        let top = ui.cursor().min;
        let column = |ui: &mut Ui, x: f32, lines: &[Line]| {
            let max_rect = Rect::from_min_size(pos2(x, top.y), vec2(layout.col_w - 30.0, f32::INFINITY));
            ui.scope_builder(UiBuilder::new().max_rect(max_rect).layout(Layout::top_down(Align::Min)), |ui| show(ui, lines)).inner
        };
        let height = column(ui, top.x + 20.0, &left).max(column(ui, top.x + layout.col_w + 20.0, &right));
        let divider = Rect::from_min_size(pos2(top.x + layout.col_w, top.y), vec2(1.0, height));
        ui.painter().rect_filled(divider, 0.0, Color32::from_gray(64));
        ui.allocate_exact_size(vec2(width, height + 6.0), Sense::hover());
    }

    /// An item name in a box, with the item's tooltip on hover.
    #[allow(clippy::too_many_arguments)]
    fn item_box(&mut self, ui: &mut Ui, cx: &ViewContext, primary: bool, rect: Rect, item: Option<&ItemRef>, warn: String, key: (&str, &str)) {
        let response = ui.interact(rect, ui.scope_id().with(key), Sense::hover());
        let border = if item.is_some() && response.hovered() { 128 } else { 84 };
        ui.painter().rect_filled(rect, 0.0, Color32::from_gray(border));
        ui.painter().rect_filled(rect.shrink(1.0), 0.0, Color32::from_gray(13));
        let name = item.map_or_else(|| "^7(empty)".to_string(), |i| format!("{}{}", rarity_code(&i.rarity), i.name));
        paint_text(ui, pos2(rect.min.x + 4.0, rect.min.y + 2.0), &format!("{name}{warn}"), 16.0, Some(rect.width() - 8.0));
        let Some(item) = item else { return };
        let (build, tips) = if primary { (&*cx.primary, &mut self.tips.0) } else { (&cx.entry.state, &mut self.tips.1) };
        tips.on_hover(ui, &response, build, cx.ctx.settings, item.id);
    }

    /// `drawCopyButtons`: Buy, Copy and Equip (or "Missing slot").
    fn buttons(&mut self, ui: &mut Ui, cx: &ViewContext, at: egui::Pos2, row: &SlotRow, actions: &mut Vec<Action>) {
        let button = |ui: &mut Ui, x: f32, label: &str| ui.put(Rect::from_min_size(pos2(x, at.y), vec2(BUTTON_W, BUTTON_H)), egui::Button::new(label).small());
        if button(ui, at.x, "Buy").clicked() {
            actions.push(Action::Buy(row.equip_slot.clone()));
        }
        if button(ui, at.x + BUTTON_W + 4.0, "Copy").clicked() {
            actions.push(Action::Copy(row.copy_slot.clone()));
        }
        let equip_x = at.x + 2.0 * (BUTTON_W + 4.0);
        if row.slot_missing {
            paint_text(ui, pos2(equip_x, at.y + 1.0), "^xBBBBBBMissing slot", 14.0, None);
            return;
        }
        let equip = button(ui, equip_x, "Equip");
        if equip.clicked() {
            actions.push(Action::Equip(row.copy_slot.clone()));
        }
        if !equip.hovered() {
            return;
        }
        let lines = self.equip_lines(cx, row);
        equip.on_hover_ui(|ui| {
            ui.set_max_width(600.0);
            for line in lines {
                ui.label(colored_job(&line, FontId::proportional(14.0), Color32::WHITE));
            }
        });
    }

    /// What equipping the compared build's item in the open build's slot changes.
    fn equip_lines(&mut self, cx: &ViewContext, row: &SlotRow) -> Vec<String> {
        let (primary, compare) = (&*cx.primary, &cx.entry.state);
        let Some(item) = &row.compare else { return Vec::new() };
        let key = EquipKey { slot: row.equip_slot.clone(), item: item.id, revisions: (primary.revision, compare.revision) };
        if let Some((cached, lines)) = &self.equip_tip
            && *cached == key
        {
            return lines.clone();
        }
        let lines = self.compute_equip_lines(cx, row, item).unwrap_or_default();
        self.equip_tip = Some((key, lines.clone()));
        lines
    }

    fn compute_equip_lines(&mut self, cx: &ViewContext, row: &SlotRow, item: &ItemRef) -> Option<Vec<String>> {
        let primary = &*cx.primary;
        let parsed = self.items.get(&cx.entry.state.doc.items, item.id)?;
        let base = primary.compare_base()?;
        let output = primary.compare(&equip_override(primary, &row.equip_slot, &parsed))?;
        let slot_label = row.label.trim_end_matches(" Swap");
        let mut header = format!("^7Equipping this item in {slot_label} will give you:");
        if let Some(current) = primary.calc.items_tab.slot_item(&row.equip_slot) {
            header.push_str(&format!("\n(replacing {}{}^7)", rarity_code(&current.rarity), current.name));
        }
        let ctx = CompareContext {
            player_flags: &primary.stats.player.skill_flags,
            minion_flags: primary.stats.minion.as_ref().map(|m| &m.skill_flags),
            fmt: &cx.ctx.settings.number_format,
        };
        let lines = compare_lines(&ctx, &base, &output, &header, None);
        Some(if lines.is_empty() { vec![header, "^7No changes.".into()] } else { lines })
    }

    fn apply(&mut self, action: Action, cx: &mut ViewContext) {
        match action {
            Action::Copy(slot) => {
                self.outside_undo.items_before(cx.primary);
                copy_item_to_primary(cx.primary, &cx.entry.state, &mut self.items, &slot, false);
            }
            Action::Equip(slot) => {
                self.outside_undo.items_before(cx.primary);
                copy_item_to_primary(cx.primary, &cx.entry.state, &mut self.items, &slot, true);
            }
            Action::Buy(slot) => {
                let compare = &cx.entry.state;
                let Some(item) = compare.calc.items_tab.slot_item(&slot).and_then(|i| self.items.get(&compare.doc.items, i.id)) else { return };
                self.popup = Some(BuySimilarPopup::new(&item_context(), &item, &slot, &SiteStats));
            }
            Action::PrimaryItemSet(id) => {
                self.outside_undo.items_before(cx.primary);
                let primary = &mut *cx.primary;
                primary.sync_spec_to_doc();
                primary.doc.items.active_item_set_id = id;
                primary.unsaved = true;
                primary.reload();
            }
            Action::CompareItemSet(id) => cx.entry.set_active_item_set(id),
            Action::PrimarySpec(index) => cx.primary.switch_spec(index),
            Action::CompareSpec(index) => cx.entry.set_active_spec(index),
        }
    }
}

fn column_layout(ui: &Ui) -> ColumnLayout {
    let width = |text: &str, size: f32| ui.fonts_mut(|f| f.layout_job(colored_job(text, FontId::proportional(size), Color32::WHITE)).size().x);
    let label_w = base_slots(true).iter().map(|l| width(&format!("^7{l}:"), 16.0)).fold(0.0, f32::max) + 2.0;
    let diff_w = [(None, None), (Some("a"), Some("a")), (None, Some("a")), (Some("a"), None), (Some("a"), Some("b"))]
        .iter()
        .map(|(p, c)| width(&slot_diff_label(*p, *c), 14.0))
        .fold(0.0, f32::max);
    ColumnLayout { col_w: 10.0 + label_w + 4.0 + ITEM_BOX_W + 6.0 + diff_w + COLUMN_GAP, label_w }
}

/// The build names and item set dropdowns above each column.
fn set_headers(ui: &mut Ui, cx: &ViewContext, layout: &ColumnLayout, actions: &mut Vec<Action>) {
    let primary_name = format!("{}{}", ColorCode::Positive.escape(), short_build_name(cx.primary_name));
    let compare_name = format!("{}{}", ColorCode::Warning.escape(), cx.entry.label);
    columns(ui, layout, 24.0, |ui| {
        ui.label(colored_job(&primary_name, FontId::proportional(18.0), Color32::WHITE));
    }, |ui| {
        ui.label(colored_job(&compare_name, FontId::proportional(18.0), Color32::WHITE));
    });
    let mut chosen = (None, None);
    columns(ui, layout, 24.0, |ui| {
        ui.label("Item set:");
        chosen.0 = set_combo(ui, Dropdown::new("compare_items_primary_set"), &item_sets(cx.primary), cx.primary.doc.items.active_item_set_id);
    }, |ui| {
        ui.label("Item set:");
        chosen.1 = set_combo(ui, Dropdown::new("compare_items_compare_set"), &item_sets(&cx.entry.state), cx.entry.state.doc.items.active_item_set_id);
    });
    actions.extend(chosen.0.map(Action::PrimaryItemSet));
    actions.extend(chosen.1.map(Action::CompareItemSet));
}

fn tree_sets(ui: &mut Ui, cx: &ViewContext, layout: &ColumnLayout, actions: &mut Vec<Action>) {
    let mut chosen = (None, None);
    columns(ui, layout, 24.0, |ui| {
        ui.label("Tree set:");
        chosen.0 = tree_view::spec_select(ui, "compare_items_primary_spec", cx.primary);
    }, |ui| {
        ui.label("Tree set:");
        chosen.1 = tree_view::spec_select(ui, "compare_items_compare_spec", &cx.entry.state);
    });
    actions.extend(chosen.0.map(Action::PrimarySpec));
    actions.extend(chosen.1.map(Action::CompareSpec));
}

fn item_sets(build: &BuildState) -> Vec<(u32, String)> {
    let items = &build.doc.items;
    items.item_set_order.iter().map(|id| (*id, set_title(items.item_sets.get(id).map(|s| s.title.clone())))).collect()
}

/// A line split at the column boundary, each side starting 10 px into its column.
fn columns(ui: &mut Ui, layout: &ColumnLayout, height: f32, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    let (rect, _) = ui.allocate_exact_size(vec2(layout.col_w * 2.0, height), Sense::hover());
    let cell = |x: f32| UiBuilder::new().max_rect(Rect::from_min_size(pos2(x, rect.min.y), vec2(layout.col_w - 20.0, height))).layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(cell(rect.min.x + 10.0), left);
    ui.scope_builder(cell(rect.min.x + layout.col_w + 10.0), right);
}

/// The tree socket of the open build's `slot`, when it is a tree jewel slot.
fn socket_node(primary: &BuildState, slot: &str) -> Option<pob_tree::NodeId> {
    let id = slot.strip_prefix("Jewel ")?.parse().ok()?;
    primary.spec().tree.sockets.contains(&id).then_some(id)
}

fn diff_label(row: &SlotRow) -> String {
    slot_diff_label(row.primary.as_ref().map(|i| i.name.as_str()), row.compare.as_ref().map(|i| i.name.as_str()))
}

/// The tree allocation warning after a jewel's name.
fn warning(missing_node: bool) -> String {
    if missing_node { format!("{}  (tree missing allocated node)", ColorCode::Warning.escape()) } else { String::new() }
}

/// Paints coloured text, truncated with an ellipsis to `max_width`; returns its width.
fn paint_text(ui: &Ui, at: egui::Pos2, text: &str, size: f32, max_width: Option<f32>) -> f32 {
    let mut job = colored_job(text, FontId::proportional(size), Color32::WHITE);
    if let Some(width) = max_width {
        job.wrap = TextWrapping::truncate_at_width(width);
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let width = galley.size().x;
    ui.painter().galley(at, galley, Color32::WHITE);
    width
}
