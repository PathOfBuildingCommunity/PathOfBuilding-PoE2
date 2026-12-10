//! The Calcs tab (`Classes/CalcsTab.lua`): every section of `Modules/CalcSections.lua` laid out
//! in columns over a CALCS-mode calculation, with breakdown popups on hover and click, the
//! skill selection controls and sections that pop out as floating panes.

pub(crate) mod breakdown;
pub(crate) mod controls;
pub(crate) mod format;
mod layout;
mod overlay;
pub(crate) mod query;
pub(crate) mod sections;
pub(crate) mod selectors;
pub(crate) mod view;

#[cfg(test)]
mod spec_tests;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use eframe::egui::{self, Color32, Context, Id, Key, Modifiers, Rect, Sense, Ui, pos2, vec2};
use pob_calc::calcs::build_output;
use pob_calc::model::{Env, Mode, TableExt};
use pob_core::{Table, Value};

use super::{AppContext, Tab};
use crate::build::state::{BuildState, guarded};
use crate::settings::Settings;
use crate::tabs::item_tips::ItemTips;
use crate::tabs::skills::group_weapon_set_label;
use crate::widgets::scroll::Scroll;
use breakdown::popup::Popup;
use breakdown::{PopupSource, popup_sections};
use controls::EditBuffers;
use layout::{Placement, arrange, section_size, section_width};
use overlay::Overlays;
use query::{check_flag, shown_actor};
use sections::{SECTIONS, sub_section_id};
use selectors::{Action, apply, restore_input, selectors, set_input};
use view::{CellId, DrawCtx, Drawn, draw_section};

pub struct CalcsTab {
    /// The CALCS-mode calculation and the build revision it was made from.
    env: Option<Rc<Env>>,
    error: Option<String>,
    seen_revision: Option<u64>,
    /// Per section, per subsection.
    collapsed: Vec<Vec<bool>>,
    search: String,
    focus_search: bool,
    /// The cell whose breakdown is shown (`displayData`) and whether it is pinned.
    display: Option<CellId>,
    pinned: bool,
    popup: Option<PopupState>,
    /// The popup's rectangle last frame, for clicks outside it.
    popup_rect: Option<Rect>,
    overlays: Overlays,
    overlay_hover: Option<(CellId, Rect)>,
    overlay_drag: Option<usize>,
    edits: EditBuffers,
    undo: Vec<Table>,
    redo: Vec<Table>,
    cleared_pass: u64,
    item_tips: std::cell::RefCell<ItemTips>,
}

/// The popup of the displayed cell.
struct PopupState {
    cell: CellId,
    popup: Popup,
}

impl CalcsTab {
    /// Collapse state comes from the subsections' defaults and the build's `<Calcs>` section.
    pub fn new(build: &BuildState) -> Self {
        let collapsed = SECTIONS
            .iter()
            .map(|section| {
                section
                    .subs
                    .iter()
                    .map(|sub| {
                        let id = sub_section_id(sub.label);
                        let saved = build.doc.calcs.sections.iter().find(|(s, sub_id, _)| s == section.id && sub_id.as_deref() == Some(&id));
                        saved.map_or(sub.default_collapsed, |(_, _, c)| *c)
                    })
                    .collect()
            })
            .collect();
        Self {
            env: None,
            error: None,
            seen_revision: None,
            collapsed,
            search: String::new(),
            focus_search: false,
            display: None,
            pinned: false,
            popup: None,
            popup_rect: None,
            overlays: Overlays::default(),
            overlay_hover: None,
            overlay_drag: None,
            edits: EditBuffers::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            cleared_pass: u64::MAX,
            item_tips: std::cell::RefCell::default(),
        }
    }

    /// Recalculates in CALCS mode after the build changed (`CalcsTab:BuildOutput`), and
    /// rebuilds the shown breakdown from the new calculation.
    fn refresh(&mut self, build: &BuildState) {
        if self.seen_revision == Some(build.revision) {
            return;
        }
        self.seen_revision = Some(build.revision);
        let calc = build.calc.clone();
        match guarded(|| build_output(&calc, Mode::Calcs)) {
            Ok(env) => {
                self.env = Some(env);
                self.error = None;
            }
            Err(e) => {
                self.env = None;
                self.error = Some(e.to_string());
            }
        }
        self.popup = None;
        if let (Some(cell), Some(env)) = (self.display, self.env.clone()) {
            self.build_popup(cell, build, &env);
        }
    }

    /// Forgets an unpinned breakdown once per frame, before cells are hovered again.
    fn begin_frame(&mut self, ctx: &Context) {
        let pass = ctx.cumulative_pass_nr();
        if self.cleared_pass == pass {
            return;
        }
        self.cleared_pass = pass;
        if !self.pinned {
            self.display = None;
        }
    }

    fn show_minion(&self, build: &BuildState) -> bool {
        build.calc.calcs_input.borrow().flag("showMinion")
    }

    /// `SetDisplayStat(cell, pin)`.
    fn set_display(&mut self, cell: CellId, pin: bool, build: &BuildState, env: &Rc<Env>) {
        if !pin && self.pinned {
            return;
        }
        if pin && self.pinned && self.display == Some(cell) {
            self.clear_display();
            return;
        }
        self.display = Some(cell);
        self.pinned = pin;
        if self.popup.as_ref().is_none_or(|p| p.cell != cell) {
            self.build_popup(cell, build, env);
        }
    }

    /// `ClearDisplayStat`.
    fn clear_display(&mut self) {
        self.display = None;
        self.pinned = false;
        self.popup = None;
    }

    /// `SetBreakdownData`: an empty breakdown clears the display.
    fn build_popup(&mut self, cell: CellId, build: &BuildState, env: &Rc<Env>) {
        let Some(data) = cell.cell() else { return };
        let src = PopupSource { env, actor: shown_actor(env, self.show_minion(build)) };
        let sections = guarded(|| popup_sections(data, &src)).unwrap_or_default();
        if sections.is_empty() {
            self.clear_display();
            return;
        }
        self.popup = Some(PopupState { cell, popup: Popup::new(sections) });
    }

    /// Draws the popup of the displayed cell beside `anchor`.
    fn show_popup(&mut self, ctx: &Context, anchor: Rect, view: Rect, settings: &Settings, build: &BuildState) {
        let border = if self.pinned { breakdown::view::PINNED } else { breakdown::view::BORDER };
        let Some(state) = self.popup.as_mut().filter(|p| Some(p.cell) == self.display) else { return };
        let rect = state.popup.show(ctx, Id::unique("calcs_breakdown"), anchor, view, border, settings, build, &self.item_tips);
        self.popup_rect = Some(rect);
    }

    fn toggle_collapsed(&mut self, section: usize, sub: usize, build: &mut BuildState) {
        let Some(state) = self.collapsed.get_mut(section).and_then(|s| s.get_mut(sub)) else { return };
        *state = !*state;
        self.save_collapsed(build);
        build.unsaved = true;
    }

    /// `CalcsTab:Save`: the collapse state of every subsection.
    fn save_collapsed(&self, build: &mut BuildState) {
        build.doc.calcs.sections = SECTIONS
            .iter()
            .zip(&self.collapsed)
            .flat_map(|(section, collapsed)| section.subs.iter().zip(collapsed).map(|(sub, c)| (section.id.to_string(), Some(sub_section_id(sub.label)), *c)))
            .collect();
    }

    /// Adds inputs from before a change made elsewhere to this tab's undo history.
    pub fn record_undo(&mut self, inputs: Vec<Table>) {
        if inputs.is_empty() {
            return;
        }
        self.undo.extend(inputs);
        self.redo.clear();
    }

    /// Applies a control change, recording the input for undo first (`AddUndoState`).
    fn act(&mut self, action: Action, build: &mut BuildState) {
        if action.undoable() {
            self.undo.push(build.calc.calcs_input.borrow().clone());
            self.redo.clear();
        }
        let recalc = apply(&action, build);
        build.unsaved = true;
        if recalc {
            build.modified();
        }
    }

    fn shortcuts(&mut self, ui: &Ui, build: &mut BuildState) {
        if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F)) {
            self.focus_search = true;
        }
        if ui.ctx().text_edit_focused() {
            return;
        }
        let (from, to) = if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
            (&mut self.undo, &mut self.redo)
        } else if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Y)) {
            (&mut self.redo, &mut self.undo)
        } else {
            return;
        };
        let Some(state) = from.pop() else { return };
        to.push(build.calc.calcs_input.borrow().clone());
        restore_input(build, &state);
        build.modified();
    }

    /// Default inputs the Lua constructor sets before loading the build.
    pub(crate) fn ensure_input_defaults(build: &mut BuildState) {
        let defaults = [("skill_number", Value::Num(1.0)), ("misc_buffMode", Value::Str("EFFECTIVE".into()))];
        for (key, value) in defaults {
            if build.calc.calcs_input.borrow().get(key).is_none() {
                set_input(build, key, value);
            }
        }
    }
}

impl Tab for CalcsTab {
    fn ui(&mut self, ui: &mut Ui, ctx: &AppContext, build: &mut BuildState) {
        Self::ensure_input_defaults(build);
        self.refresh(build);
        self.begin_frame(ui.ctx());
        self.shortcuts(ui, build);
        let view = ui.max_rect();
        ui.painter().rect_filled(view, 0.0, Color32::from_gray(12));
        let Some(env) = self.env.clone() else {
            let message = self.error.clone().unwrap_or_else(|| "No calculation".into());
            ui.colored_label(crate::format::ColorCode::Negative.color(), message);
            return;
        };
        let num = &ctx.settings.number_format;
        let show_minion = self.show_minion(build);
        let actor = shown_actor(&env, show_minion);
        let player = env.player.clone();
        let check = |c: &sections::Cond| check_flag(c, &actor, &player);
        let sizes: Vec<_> = SECTIONS.iter().enumerate().map(|(i, s)| section_size(s, |sub| self.collapsed[i][sub], check)).collect();
        let placements: Vec<Placement> = SECTIONS
            .iter()
            .zip(&sizes)
            .enumerate()
            .map(|(i, (s, size))| Placement { group: s.group, width_cols: s.width, width: section_width(s), height: size.height, shown: size.enabled && !self.overlays.contains(i) })
            .collect();
        let (positions, content_height) = arrange(&placements, view.width(), view.height());
        let selectors = selectors(build, show_minion);
        let mode = build.calc.calcs_input.borrow().opt_str("misc_buffMode").unwrap_or("").to_string();
        let group_label = socket_group_label(build);
        let pressed = mouse_button_pressed(ui);
        let pointer = ui.input(|i| i.pointer.interact_pos());
        if pressed && self.pinned && pointer.is_some_and(|p| !self.popup_rect.is_some_and(|r| r.contains(p))) {
            let in_overlay = self.display.is_some_and(|d| self.overlays.contains(d.section));
            if !in_overlay {
                self.clear_display();
            }
        }
        let mut hovered: Option<(CellId, Rect)> = None;
        let mut anchor = None;
        let mut actions = Vec::new();
        let mut toggles = Vec::new();
        let mut pop_outs = Vec::new();
        // Sections are laid out over the whole view width, as in Lua, where the bar covers
        // their right edge.
        Scroll::new("calcs_sections").step(50.0).auto_hide().show(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(view.width(), content_height.max(view.height() - 4.0)), Sense::hover());
            let origin = rect.min;
            let search_rect = Rect::from_min_size(origin + vec2(4.0, 5.0), vec2(260.0, 20.0));
            let search = ui.put(search_rect, crate::widgets::edit::Edit::singleline(&mut self.search).hint("Search").limit(100).clearable());
            if std::mem::take(&mut self.focus_search) {
                search.request_focus();
            }
            let painter = ui.painter().clone();
            let draw_ctx = DrawCtx {
                actor: &actor,
                player: &player,
                num,
                search: &self.search,
                selected: self.display,
                overlay: false,
                socket_group_label: &group_label,
            };
            for (i, (section, pos)) in SECTIONS.iter().zip(&positions).enumerate() {
                let Some((x, y)) = pos else { continue };
                let size = &sizes[i];
                let rect = Rect::from_min_size(origin + vec2(*x, *y), vec2(section_width(section), size.height));
                if !ui.is_rect_visible(rect) {
                    continue;
                }
                let mut drawn = Drawn::default();
                draw_section(&painter, i, section, rect, size.enabled, &size.rows, &self.collapsed[i], &draw_ctx, &mut drawn);
                for (sub, toggle) in drawn.toggles {
                    let sign = if self.collapsed[i][sub] { "+" } else { "-" };
                    if ui.put(toggle, egui::Button::new(sign).small()).clicked() {
                        toggles.push((i, sub));
                    }
                }
                if size.enabled && !section.has_controls() {
                    let button = Rect::from_min_size(pos2(rect.max.x - 38.0, rect.min.y + 3.0), vec2(16.0, 16.0));
                    if ui.put(button, egui::Button::new("^").small()).on_hover_text("Pop out").clicked() {
                        pop_outs.push((i, rect.min));
                    }
                }
                for (control, cell) in drawn.controls {
                    if let Some(action) = controls::control_ui_with_tips(ui, control, cell, &selectors, &mode, show_minion, &mut self.edits, &|r, i| controls::socket_group_tip(build, r, i), None) {
                        actions.push(action);
                    }
                }
                for (cell, cell_rect) in drawn.cells {
                    if ui.rect_contains_pointer(cell_rect) {
                        hovered = Some((cell, cell_rect));
                    }
                    if self.display == Some(cell) {
                        anchor = Some(cell_rect);
                    }
                }
            }
        });
        if let Some((cell, cell_rect)) = hovered {
            self.set_display(cell, false, build, &env);
            if pressed && !self.pinned {
                self.set_display(cell, true, build, &env);
            }
            if self.display == Some(cell) {
                anchor = Some(cell_rect);
            }
        }
        self.popup_rect = None;
        if let (Some(anchor), Some(display)) = (anchor, self.display)
            && !self.overlays.contains(display.section)
        {
            self.show_popup(ui.ctx(), anchor, view, ctx.settings, build);
        }
        for (section, sub) in toggles {
            self.toggle_collapsed(section, sub, build);
        }
        for (section, pos) in pop_outs {
            self.overlays.toggle(section, pos);
        }
        for action in actions {
            self.act(action, build);
        }
    }
}

/// Any of the buttons Lua's `key:match("BUTTON")` accepts went down this frame: pressing one
/// outside a pinned popup unpins it, and over a cell pins that cell.
pub(crate) fn mouse_button_pressed(ui: &Ui) -> bool {
    use egui::PointerButton::{Middle, Primary, Secondary};
    ui.input(|i| [Primary, Secondary, Middle].into_iter().any(|b| i.pointer.button_pressed(b)))
}

/// `socketGroupRow.label`: "Socket Group: " and the weapon set of the group the tab shows.
pub(crate) fn socket_group_label(build: &BuildState) -> String {
    let group = build.calc.socket_group(selectors::skill_number(build));
    format!("Socket Group: {}", group_weapon_set_label(group.as_ref()))
}
