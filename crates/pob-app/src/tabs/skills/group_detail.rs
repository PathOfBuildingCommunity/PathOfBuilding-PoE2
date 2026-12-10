//! The displayed socket group: label, weapon sets, enabled and Full DPS toggles, count,
//! and one row of controls per gem plus an empty row to add one.

use std::collections::HashMap;
use std::rc::Rc;

use eframe::egui::{self, Color32, Ui};
use pob_build::skills::CORRUPT_OPTIONS;
use pob_calc::model::{GroupRef, Override, SocketGroup};
use pob_core::lua_fmt::num_to_string;

use super::context::{compare_context, tooltip_context};
use super::edit::{GemChange, GemEdit, GroupEdit, corrupt_index, corruption_shown, has_active_effect, is_generated_source_gem};
use super::gem_select::{GemSelect, SelectEvent};
use super::gem_tooltip::quality_tooltip;
use super::group_tooltip::explode_source_names;
use super::tooltip::{TipLine, hover_lines};
use pob_engine::weapon_sets::is_locked;
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::settings::Settings;
use crate::stats::compare_lines;
use crate::widgets::tab_group::TabGroup;

pub enum DetailAction {
    Group(GroupEdit),
    Gem(usize, GemEdit),
    GemChange(usize, GemChange),
    EditNote(usize),
}

#[derive(Default, Clone)]
struct SlotText {
    level: String,
    quality: String,
    count: String,
}

#[derive(Default)]
pub struct DetailState {
    label: String,
    count: String,
    slots: Vec<SlotText>,
    loaded: Option<*const std::cell::RefCell<SocketGroup>>,
    /// The gem select changed a gem; its fields reload without closing the dropdown.
    texts_stale: bool,
    pub gem_select: GemSelect,
    /// Stat comparison tooltips by control, for one calculation revision.
    tips: HashMap<String, (u64, Vec<TipLine>)>,
}

impl DetailState {
    /// `SetDisplayGroup`: reloads the edit fields from the group.
    pub fn load(&mut self, group: Option<&GroupRef>) {
        self.loaded = group.map(Rc::as_ptr);
        self.gem_select.close();
        let Some(group) = group else { return };
        let g = group.borrow();
        self.label = g.label.clone().unwrap_or_default();
        self.count = num_to_string(g.group_count.unwrap_or(1.0));
        drop(g);
        self.load_slots(group);
    }

    /// The level field of a gem slot (`gemSlots[i].level.buf`).
    #[cfg(test)]
    pub(super) fn level_text(&self, index: usize) -> Option<&str> {
        self.slots.get(index).map(|s| s.level.as_str())
    }

    fn load_slots(&mut self, group: &GroupRef) {
        self.texts_stale = false;
        self.slots = group.borrow().gem_list.iter().map(|gem| slot_text(&gem.borrow())).collect();
    }

    pub fn ui(&mut self, ui: &mut Ui, build: &mut BuildState, settings: &Settings, group: &GroupRef) -> Option<DetailAction> {
        if self.loaded != Some(Rc::as_ptr(group)) {
            self.load(Some(group));
        } else if self.texts_stale {
            self.load_slots(group);
        }
        // `AddToTabGroup(groupLabel)`: Tab cycles the label and each gem's name, level and quality.
        let mut tabs = TabGroup::new();
        let valid = weapon_set_validity(build, group);
        let mut action = self.group_controls(ui, build, settings, group, valid, &mut tabs);
        ui.add_space(8.0);
        if let Some(a) = self.gem_rows(ui, build, settings, group, &mut tabs) {
            action = Some(a);
        }
        tabs.finish(ui);
        action
    }

    fn group_controls(&mut self, ui: &mut Ui, build: &BuildState, settings: &Settings, group: &GroupRef, valid: [bool; 2], tabs: &mut TabGroup) -> Option<DetailAction> {
        let mut action = None;
        let g = group.borrow().clone();
        let label = ui.add(crate::widgets::edit::Edit::singleline(&mut self.label).hint("Label").width(380.0).limit(50));
        tabs.add(&label);
        if label.changed() {
            action = Some(DetailAction::Group(GroupEdit::Label(self.label.clone())));
        }
        ui.horizontal(|ui| {
            for set in [1u8, 2] {
                if let Some(a) = weapon_set_checkbox(ui, build, &g, set, valid[usize::from(set) - 1]) {
                    action = Some(a);
                }
            }
            let mut enabled = g.enabled;
            let response = ui.checkbox(&mut enabled, "Enabled");
            if response.hovered() {
                let header = if g.enabled { "^7Disabling this group will give you:" } else { "^7Enabling this group will give you:" };
                let lines = self.compare_tip(build, settings, "group_enabled", header, || {
                    let mut gm = group.borrow_mut();
                    gm.enabled = !gm.enabled;
                });
                hover_lines(&response, &lines);
            }
            if response.changed() {
                action = Some(DetailAction::Group(GroupEdit::Enabled(enabled)));
            }
            let mut full_dps = g.include_in_full_dps && g.enabled;
            if ui.checkbox(&mut full_dps, "Include in Full DPS").changed() {
                action = Some(DetailAction::Group(GroupEdit::IncludeInFullDps(full_dps)));
            }
            if g.source.is_some() {
                ui.label("Count:");
                if ui.add(crate::widgets::edit::Edit::number(&mut self.count, crate::widgets::edit::Filter::Decimal).width(80.0).limit(6)).changed() {
                    let count = pob_build::lua::lua_tonumber(&self.count);
                    action = Some(DetailAction::Group(GroupEdit::Count(count)));
                }
            }
        });
        if !g.explode_sources.is_empty() {
            let mut text = "^7This is a special group created for the enemy explosion effect,\nwhich comes from the following sources:".to_string();
            for source in explode_source_names(&g) {
                text.push_str(&format!("\n\t{source}"));
            }
            text.push_str("^7\nYou cannot delete this group, but it will disappear if you lose the above sources.");
            ui.label(colored_job(&text, egui::FontId::proportional(14.0), Color32::WHITE));
        }
        action
    }

    fn gem_rows(&mut self, ui: &mut Ui, build: &mut BuildState, settings: &Settings, group: &GroupRef, tabs: &mut TabGroup) -> Option<DetailAction> {
        let mut action = None;
        let (count, explode) = {
            let g = group.borrow();
            (g.gem_list.len(), !g.explode_sources.is_empty())
        };
        self.slots.resize(count + 1, SlotText::default());
        self.slots[count] = SlotText { count: "1".into(), ..Default::default() };
        egui::Grid::new("gem_slots").num_columns(8).spacing([4.0, 4.0]).show(ui, |ui| {
            for header in ["", "Gem name:", "Level:", "Quality:", "Enabled:", "Count:", "Corrupt:", ""] {
                ui.label(header);
            }
            ui.end_row();
            for index in 0..=count {
                if let Some(a) = self.gem_row(ui, build, settings, group, index, explode, tabs) {
                    action = Some(a);
                }
                ui.end_row();
            }
        });
        action
    }

    #[allow(clippy::too_many_arguments)]
    fn gem_row(&mut self, ui: &mut Ui, build: &mut BuildState, settings: &Settings, group: &GroupRef, index: usize, explode: bool, tabs: &mut TabGroup) -> Option<DetailAction> {
        let gem = group.borrow().gem_list.get(index).cloned();
        let generated = is_generated_source_gem(&group.borrow(), index);
        let exists = gem.is_some();
        let mut action = None;
        if explode {
            ui.label("");
        } else if ui.add_enabled(exists && !generated, egui::Button::new("x").min_size(egui::vec2(20.0, 20.0))).on_hover_text("Remove this gem.").clicked() {
            action = Some(DetailAction::Gem(index, GemEdit::Delete));
        }
        match self.gem_select.ui(ui, build, settings, group, index, !generated) {
            Some(SelectEvent::Change(change)) => action = Some(DetailAction::GemChange(index, change)),
            Some(SelectEvent::EditNote) => action = Some(DetailAction::EditNote(index)),
            None => {}
        }
        if let Some(id) = self.gem_select.last_id {
            tabs.add_id(id);
        }
        let editable = exists && !generated;
        let text = &mut self.slots[index];
        let level = number_field_response(ui, &mut text.level, editable, 2, false);
        if let Some(response) = &level.1 {
            tabs.add(response);
        }
        if let Some(level) = level.0 {
            action = Some(DetailAction::Gem(index, GemEdit::Level(level)));
        }
        let quality = number_field_response(ui, &mut text.quality, editable, 2, false);
        if let Some(response) = &quality.1 {
            tabs.add(response);
        }
        if let Some(response) = &quality.1
            && response.hovered()
            && let Some(gem) = &gem
        {
            let lines = self.quality_tip(build, settings, gem);
            hover_lines(response, &lines);
        }
        if let Some(q) = quality.0 {
            action = Some(DetailAction::Gem(index, GemEdit::Quality(q)));
        }
        let mut enabled = gem.as_ref().is_some_and(|g| g.borrow().enabled);
        let response = ui.add_enabled(editable, egui::Checkbox::without_text(&mut enabled));
        if response.hovered()
            && let Some(gem) = &gem
        {
            let header = if gem.borrow().enabled { "^7Disabling this gem will give you:" } else { "^7Enabling this gem will give you:" };
            let lines = self.compare_tip(build, settings, &format!("gem_enabled_{index}"), header, || {
                let mut g = gem.borrow_mut();
                g.enabled = !g.enabled;
            });
            hover_lines(&response, &lines);
        }
        if response.changed() {
            action = Some(DetailAction::Gem(index, GemEdit::Enabled(enabled)));
        }
        let count_shown = !generated && gem.as_ref().is_some_and(|g| has_active_effect(&g.borrow()));
        if count_shown {
            let (count, response) = number_field_response(ui, &mut self.slots[index].count, editable, 5, true);
            if let Some(response) = response {
                response.on_hover_ui(|ui| {
                    for line in [
                        "^8Note: `count` numeric value scales the DPS of associated skill by a scalar.",
                        "^8To be used with totems, minions, shot-gunning of projectiles (e.g., VD, magma-orbs),",
                        "^8multi-hit projectiles (e.g. ball-lightning), traps, mines.",
                    ] {
                        ui.label(colored_job(line, egui::FontId::proportional(14.0), Color32::WHITE));
                    }
                });
            }
            if let Some(c) = count {
                action = Some(DetailAction::Gem(index, GemEdit::Count(c)));
            }
        } else {
            ui.label("");
        }
        match gem.as_ref().filter(|g| corruption_shown(&g.borrow())) {
            Some(g) => {
                let current = corrupt_index(&g.borrow());
                let labels: Vec<&str> = CORRUPT_OPTIONS.iter().map(|(l, _)| *l).collect();
                if let Some(i) = crate::widgets::dropdown::Dropdown::new(("gem_corrupt", index)).width(140.0).show(ui, Some(current), &labels).chosen.filter(|i| *i != current) {
                    action = Some(DetailAction::Gem(index, GemEdit::Corrupt(i)));
                }
            }
            None => {
                ui.label("");
            }
        }
        let err = gem.as_ref().and_then(|g| g.borrow().err_msg.clone()).unwrap_or_default();
        ui.label(egui::RichText::new(err).color(Color32::RED));
        if matches!(action, Some(DetailAction::Gem(_, GemEdit::Delete))) {
            self.loaded = None;
        }
        if matches!(action, Some(DetailAction::GemChange(..))) {
            self.texts_stale = true;
        }
        action
    }

    /// A tooltip comparing the build with `toggle` applied, recomputed once per calculation.
    fn compare_tip(&mut self, build: &BuildState, settings: &Settings, key: &str, header: &str, toggle: impl Fn()) -> Vec<TipLine> {
        if let Some((revision, lines)) = self.tips.get(key)
            && *revision == build.revision
        {
            return lines.clone();
        }
        let lines = compare_toggle(build, settings, header, toggle);
        self.tips.insert(key.to_string(), (build.revision, lines.clone()));
        lines
    }

    /// The quality field tooltip: stats at 20% quality and the change from setting it.
    fn quality_tip(&mut self, build: &BuildState, settings: &Settings, gem: &pob_calc::model::GemRef) -> Vec<TipLine> {
        let key = format!("quality_{:p}", Rc::as_ptr(gem));
        if let Some((revision, lines)) = self.tips.get(&key)
            && *revision == build.revision
        {
            return lines.clone();
        }
        let Some(data) = gem.borrow().gem_data else { return Vec::new() };
        let mut tip = quality_tooltip(&tooltip_context(build, settings), data);
        if !tip.lines.is_empty() {
            let stored = gem.borrow().quality;
            let compare = compare_toggle(build, settings, "^7Setting to 20 quality will give you:", || {
                let mut g = gem.borrow_mut();
                g.quality = if g.quality == stored { 20.0 } else { stored };
            });
            tip.sep(10.0);
            tip.lines.extend(compare);
        }
        self.tips.insert(key, (build.revision, tip.lines.clone()));
        tip.lines
    }
}

fn slot_text(gem: &pob_calc::model::GemInstance) -> SlotText {
    SlotText {
        level: num_to_string(gem.level),
        quality: num_to_string(gem.quality),
        count: pob_core::lua_format::lua_format("%g", &[pob_core::Value::Num(gem.count)]).unwrap_or_default(),
    }
}

/// Runs the comparison calculator with `toggle` applied (and undone afterwards).
fn compare_toggle(build: &BuildState, settings: &Settings, header: &str, toggle: impl Fn()) -> Vec<TipLine> {
    let Some(base) = build.compare_base() else { return Vec::new() };
    toggle();
    let output = build.compare(&Override::default());
    toggle();
    let Some(output) = output else { return Vec::new() };
    compare_lines(&compare_context(build, settings), &base, &output, header, None)
        .into_iter()
        .map(|text| TipLine::text(14.0, text))
        .collect()
}

/// `IsSocketGroupWeaponSetValid` for both sets; every set is valid before the first
/// calculation.
pub(super) fn weapon_set_validity(build: &mut BuildState, group: &GroupRef) -> [bool; 2] {
    let Some(env) = build.env.clone() else { return [true, true] };
    let calc = build.calc.clone();
    let revision = build.revision;
    [1, 2].map(|set| build.weapon_sets.is_valid(&calc, &env, revision, group, set))
}

/// "Set 1:" / "Set 2:", locked for skills granted by a weapon slot and for skills that
/// reserve Spirit in every set, red and disabled in a set the skill cannot be used in.
fn weapon_set_checkbox(ui: &mut Ui, build: &BuildState, group: &SocketGroup, set: u8, valid: bool) -> Option<DetailAction> {
    let locked = is_locked(&build.calc, group);
    let mut state = if set == 1 { group.set1 } else { group.set2 };
    let shown_valid = if locked {
        state
    } else {
        group.forced_both || valid
    };
    let label = format!("{}Set {set}:", if shown_valid { "" } else { ColorCode::Negative.escape() });
    let label = colored_job(&label, egui::FontId::proportional(14.0), ui.visuals().text_color());
    let response = ui.add_enabled(weapon_set_editable(build, group, valid), egui::Checkbox::new(&mut state, label));
    let tip = if group.forced_both {
        Some("This skill reserves Spirit in all weapon sets and must be enabled in both sets.".to_string())
    } else if locked {
        let text = if group.source.as_deref() == Some("Default Attack") {
            "Default attack skills can only be used in the weapon set that grants them."
        } else {
            "Skills granted by items in weapon slots can only be used in that item's weapon set."
        };
        Some(text.to_string())
    } else if !valid {
        Some(format!("{}This skill cannot be used with the weapons equipped in Set {set}.", ColorCode::Negative.escape()))
    } else {
        None
    };
    if let Some(tip) = tip {
        response.clone().on_disabled_hover_ui(|ui| {
            ui.label(colored_job(&tip, egui::FontId::proportional(14.0), Color32::WHITE));
        });
    }
    response.changed().then_some(DetailAction::Group(GroupEdit::Set(set, state)))
}

/// `set1Enabled` / `set2Enabled`'s `enabled` function for a set the skill is `valid` in.
pub(super) fn weapon_set_editable(build: &BuildState, group: &SocketGroup, valid: bool) -> bool {
    !is_locked(&build.calc, group) && !group.forced_both && valid
}

fn number_field_response(ui: &mut Ui, text: &mut String, enabled: bool, max_len: usize, decimal: bool) -> (Option<Option<f64>>, Option<egui::Response>) {
    let response = ui.add_enabled(enabled, crate::widgets::edit::Edit::number(text, if decimal { crate::widgets::edit::Filter::Decimal } else { crate::widgets::edit::Filter::Digits }).width(if decimal { 80.0 } else { 60.0 }).limit(max_len));
    if !response.changed() {
        return (None, Some(response));
    }
    (Some(pob_build::lua::lua_tonumber(text)), Some(response))
}
