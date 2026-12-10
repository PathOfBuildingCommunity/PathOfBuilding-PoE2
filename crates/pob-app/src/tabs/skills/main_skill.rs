//! The side bar controls below the main skill selector (`buildMode:RefreshSkillSelectControls`
//! and the callbacks of `controls.statSet`, `mainSkillStageCount`, `mainSkillMineCount`,
//! `mainSkillMinion`, `mainSkillMinionSkill` and `mainSkillMinionSkillStatSet`). PoE2
//! skills have no parts, so the part selector never shows.

use std::rc::Rc;

use eframe::egui::{self, Ui};
use pob_calc::active_skill::get_active_skill_display_name;
use pob_calc::model::{ActiveSkill, GemRef};
use pob_core::Value;

use super::clipboard::group_weapon_set_label;
use super::edit::commit;
use super::tooltip::{Tip, hover_tip};
use crate::build::spectre_library::lists::Library;
use crate::build::spectre_library::request_open;
use crate::build::state::BuildState;
use crate::format::{ColorCode, color_code};
use crate::tabs::items::DragItem;
use crate::widgets::dropdown::Dropdown;

/// A change to the main skill's source gem.
enum Change {
    StatSet(String, f64),
    StageCount(Option<f64>),
    MineCount(Option<f64>),
    Minion { id: String, label: String },
    MinionItemSet { id: f64, label: String },
    MinionSkill(f64),
    MinionSkillStatSet(String, f64),
}

/// An item dropped on the minion item-set dropdown (`mainSkillMinion.ReceiveDrag`).
pub struct MinionDrop {
    pub item: DragItem,
    pub set_id: u32,
    pub second: bool,
}

/// Edit buffers of the count fields, kept while the main skill stays the same.
#[derive(Default)]
pub struct MainSkillState {
    for_gem: Option<*const std::cell::RefCell<pob_calc::model::GemInstance>>,
    stages: String,
    mines: String,
}

impl MainSkillState {
    /// Returns an item dropped on the minion item-set dropdown, for the Items tab to equip.
    pub fn ui(&mut self, ui: &mut Ui, build: &mut BuildState) -> Option<MinionDrop> {
        let skill = main_display_skill(build)?;
        let src = skill.active_effect.src_instance.clone()?;
        if self.for_gem != Some(Rc::as_ptr(&src)) {
            self.for_gem = Some(Rc::as_ptr(&src));
            let g = src.borrow();
            let stages_min = skill.skill_data.borrow().get("stagesMin").and_then(Value::as_num);
            self.stages = num(g.skill_stage_count.or(stages_min).unwrap_or(1.0));
            self.mines = g.skill_mine_count.map(num).unwrap_or_default();
        }
        let width = ui.available_width();
        let mut dropped = None;
        let change = self.controls(ui, build, &skill, &src, width, &mut dropped);
        if let Some(change) = change {
            apply(&src, change);
            commit(build);
        }
        dropped
    }

    fn controls(&mut self, ui: &mut Ui, build: &BuildState, skill: &ActiveSkill, src: &GemRef, width: f32, dropped: &mut Option<MinionDrop>) -> Option<Change> {
        let mut change = None;
        let effect = skill.active_effect.granted_effect;
        let labels: Vec<String> = effect.stat_sets.iter().map(|s| s.label.clone().unwrap_or_default()).collect();
        let current = src.borrow().stat_set.as_ref().and_then(|s| s.get(&effect.id).copied()).unwrap_or(1.0) as usize;
        if let Some(i) = skill_dropdown(ui, "main_skill_stat_set", &labels, current, width) {
            change = Some(Change::StatSet(effect.id.clone(), i as f64));
        }
        let flags = skill.skill_flags(false);
        if flags.has("multiStage") && count_field(ui, "Stages:", &mut self.stages) {
            change = Some(Change::StageCount(pob_build::lua::lua_tonumber(&self.stages)));
        }
        if flags.has("mine") && count_field(ui, "Active Mines:", &mut self.mines) {
            change = Some(Change::MineCount(pob_build::lua::lua_tonumber(&self.mines)));
        }
        if let Some(choices) = minion_choices(build, skill, src)
            && let Some(c) = minion_selector(ui, build, skill.active_effect.granted_effect, choices, width, dropped)
        {
            change = Some(c);
        }
        if let Some(c) = minion_skill_selectors(ui, skill, src, width) {
            change = Some(c);
        }
        change
    }
}

/// A `controls.mainSkill` entry: "From <source>" in the source's rarity colour for a monster
/// explosion, otherwise the skill's display name.
pub fn main_skill_label(skill: &ActiveSkill) -> String {
    let source = skill.active_effect.src_instance.as_ref().and_then(|g| g.borrow().explode_source.clone());
    match source {
        Some(source) => format!("From {}{}", color_code(source.rarity.as_deref().unwrap_or("NORMAL")).unwrap_or("^7"), source.name),
        None => get_active_skill_display_name(skill),
    }
}

/// `controls.mainSkillLabel`: the main socket group's weapon set.
pub fn main_skill_heading(build: &BuildState) -> String {
    format!("Main Skill: {}", group_weapon_set_label(build.calc.socket_group(build.main_socket_group()).as_ref()))
}

/// `displaySkillList[mainActiveSkill]` of the main socket group.
pub(super) fn main_display_skill(build: &BuildState) -> Option<Rc<ActiveSkill>> {
    let group = build.calc.socket_group(build.main_socket_group())?;
    let g = group.borrow();
    let index = g.main_active_skill.unwrap_or(1.0).max(1.0) as usize;
    g.display_skill_list.as_ref()?.get(index - 1)?.upgrade()
}

/// The entries of `controls.mainSkillMinion`: the item sets for skills that summon from one,
/// otherwise the skill's minions, with "<No spectres in build>" added while the skill has no
/// minion. `None` when the selector is hidden.
pub struct MinionChoices {
    entries: Vec<Change>,
    pub labels: Vec<String>,
    /// 1-based.
    current: usize,
}

impl MinionChoices {
    /// The minion id of an entry (`list[i].minionId`), 0-based.
    #[cfg(test)]
    pub(super) fn minion_id(&self, index: usize) -> Option<&str> {
        match self.entries.get(index)? {
            Change::Minion { id, .. } => Some(id),
            _ => None,
        }
    }
}

pub fn minion_choices(build: &BuildState, skill: &ActiveSkill, src: &GemRef) -> Option<MinionChoices> {
    if skill.skill_flags(false).has("disable") {
        return None;
    }
    let effect = skill.active_effect.granted_effect;
    let minion_list = {
        let own = skill.minion_list.borrow();
        if own.is_empty() { effect.minion_list.clone() } else { own.clone() }
    };
    // `grantedEffect.minionList` is set (empty) only on the spectre and companion skills.
    let effect_has_list = !effect.minion_list.is_empty() || library_of(effect).is_some();
    if !effect_has_list && minion_list.is_empty() {
        return None;
    }
    let (entries, current) = if effect.minion_has_item_set { item_set_entries(build, src) } else { minion_entries(src, &minion_list) };
    let mut labels: Vec<String> = entries.iter().map(|change| change_label(change).to_string()).collect();
    if skill.minion.borrow().is_none() {
        labels.push("<No spectres in build>".to_string());
    }
    Some(MinionChoices { entries, labels, current })
}

/// The minion dropdown. With an item set selected it takes items whose primary slot the
/// minion uses (`mainSkillMinion.CanReceiveDrag`).
fn minion_selector(ui: &mut Ui, build: &BuildState, effect: &pob_data::GrantedEffect, choices: MinionChoices, width: f32, dropped: &mut Option<MinionDrop>) -> Option<Change> {
    let set_id = match choices.entries.get(choices.current.wrapping_sub(1)) {
        Some(Change::MinionItemSet { id, .. }) => Some(*id as u32),
        _ => None,
    };
    let can_receive = set_id.is_some() && egui::DragAndDrop::payload::<DragItem>(ui.ctx()).is_some_and(|item| minion_uses_item(build, effect, &item));
    let chosen = ui
        .horizontal(|ui| {
            let output = ui
                .add_enabled_ui(choices.labels.len() > 1, |ui| {
                    let selected = choices.current.checked_sub(1);
                    let tip = |response: &egui::Response, index: usize| {
                        if let Some(Change::MinionItemSet { id, .. }) = choices.entries.get(index) {
                            hover_tip(response, &item_set_tip(build, *id as u32));
                        }
                    };
                    let output = Dropdown::new("main_skill_minion").width(width * 0.6).drop_target(can_receive).show_with(ui, selected, &choices.labels, tip);
                    if let Some(selected) = selected.filter(|_| output.response.hovered()) {
                        tip(&output.response, selected);
                    }
                    output
                })
                .inner;
            if let Some(set_id) = set_id.filter(|_| can_receive)
                && let Some(item) = output.response.dnd_release_payload::<DragItem>()
            {
                *dropped = Some(MinionDrop { item: (*item).clone(), set_id, second: ui.input(|i| i.modifiers.shift) });
            }
            if !effect.minion_has_item_set {
                library_button(ui, effect);
            }
            output.chosen.map(|i| i + 1).filter(|i| *i != choices.current)
        })
        .inner?;
    choices.entries.into_iter().nth(chosen - 1)
}

/// `mainSkillMinion.tooltipFunc`: `AddItemSetTooltip` for an item set entry, and the tip
/// that items can be dragged onto it.
fn item_set_tip(build: &BuildState, set_id: u32) -> Tip {
    let mut tip = Tip::default();
    let Some(set) = build.doc.items.item_sets.get(&set_id) else { return tip };
    let items = &build.calc.items_tab;
    for slot in items.ordered_slots.iter().filter(|s| s.node_id.is_none()) {
        let id = set.slot(&slot.slot_name).and_then(|s| s.item_id).map_or(0, |id| id as i64);
        let Some(item) = items.item(id) else { continue };
        let colour = color_code(&item.rarity.to_uppercase()).unwrap_or(ColorCode::Normal.escape());
        tip.line(16.0, format!("^7{}: {colour}{}", slot.slot_name, item.name));
    }
    tip.sep(14.0);
    tip.line(14.0, format!("{}Tip: You can drag items from the Items tab onto this dropdown to equip them onto the minion.", ColorCode::Tip.escape()));
    tip
}

/// `minionUses[item:GetPrimarySlot()]`.
fn minion_uses_item(build: &BuildState, effect: &pob_data::GrantedEffect, item: &DragItem) -> bool {
    let raw = match item {
        DragItem::Stored(id) => build.doc.items.items.iter().find(|e| e.id == Some(*id as f64)).map(|e| e.raw.as_str()),
        DragItem::Raw(raw) => Some(raw.as_str()),
    };
    let Some(raw) = raw else { return false };
    let ctx = pob_items::ItemContext::new(&pob_engine::parse_item_line);
    let item = pob_items::Item::new(&ctx, raw, None, false);
    item.base.is_some() && effect.minion_uses.contains(&item.get_primary_slot())
}

fn item_set_entries(build: &BuildState, src: &GemRef) -> (Vec<Change>, usize) {
    let items = &build.doc.items;
    let entries: Vec<Change> = items
        .item_set_order
        .iter()
        .filter_map(|id| items.item_sets.get(id).map(|s| Change::MinionItemSet { id: f64::from(*id), label: if s.title.is_empty() { "Default Item Set".to_string() } else { s.title.clone() } }))
        .collect();
    let chosen = src.borrow().skill_minion_item_set.unwrap_or(1.0);
    let current = entries.iter().position(|e| matches!(e, Change::MinionItemSet { id, .. } if *id == chosen)).map_or(1, |i| i + 1);
    (entries, current)
}

fn minion_entries(src: &GemRef, minion_list: &[String]) -> (Vec<Change>, usize) {
    let data = pob_data::global();
    let entries: Vec<Change> = minion_list.iter().filter_map(|id| data.minions.get(id).map(|m| Change::Minion { id: id.clone(), label: m.name.clone() })).collect();
    let chosen = src.borrow().skill_minion.clone();
    let current = chosen.and_then(|c| entries.iter().position(|e| matches!(e, Change::Minion { id, .. } if *id == c))).map_or(1, |i| i + 1);
    (entries, current)
}

fn change_label(change: &Change) -> &str {
    match change {
        Change::Minion { label, .. } | Change::MinionItemSet { label, .. } => label,
        _ => "",
    }
}

/// `mainSkillMinionLibrary` / `mainSkillBeastLibrary`: shown for the skills whose minions
/// come from the build's library.
fn library_button(ui: &mut Ui, effect: &pob_data::GrantedEffect) {
    let Some(library) = library_of(effect) else { return };
    let text = if library == Library::Spectre { "Manage Spectres..." } else { "Manage Beasts..." };
    if ui.add(egui::Button::new(text).wrap_mode(egui::TextWrapMode::Extend)).clicked() {
        request_open(ui.ctx(), library);
    }
}

/// The library a skill's minions come from: an empty `minionList` on a spectre or companion.
fn library_of(effect: &pob_data::GrantedEffect) -> Option<Library> {
    if !effect.minion_list.is_empty() {
        return None;
    }
    if effect.name.starts_with("Spectre:") {
        return Some(Library::Spectre);
    }
    effect.name.starts_with("Companion:").then_some(Library::Beast)
}

fn minion_skill_selectors(ui: &mut Ui, skill: &ActiveSkill, src: &GemRef, width: f32) -> Option<Change> {
    let lists = minion_skill_lists(skill, src)?;
    let mut change = None;
    if let Some(i) = skill_dropdown(ui, "main_skill_minion_skill", &lists.skills, lists.selected, width * 0.66) {
        change = Some(Change::MinionSkill(i as f64));
    }
    let (labels, current) = lists.stat_sets?;
    if let Some(i) = skill_dropdown(ui, "main_skill_minion_stat_set", &labels, current, width * 0.66) {
        change = Some(Change::MinionSkillStatSet(skill.active_effect.granted_effect.id.clone(), i as f64));
    }
    change
}

/// The entries of `mainSkillMinionSkill` and `mainSkillMinionSkillStatSet` (1-based
/// selections); `None` while they are hidden.
pub(super) struct MinionSkillLists {
    pub skills: Vec<String>,
    pub selected: usize,
    /// Hidden when the selected minion skill doesn't exist.
    pub stat_sets: Option<(Vec<String>, usize)>,
}

pub(super) fn minion_skill_lists(skill: &ActiveSkill, src: &GemRef) -> Option<MinionSkillLists> {
    let minion = skill.minion.borrow().clone()?;
    let skills = minion.active_skills();
    if skills.is_empty() {
        return None;
    }
    let names: Vec<String> = skills.iter().map(|s| s.active_effect.granted_effect.name.clone()).collect();
    let selected = src.borrow().skill_minion_skill.unwrap_or(1.0).max(1.0) as usize;
    let stat_sets = skills.get(selected - 1).map(|minion_skill| {
        let effect_id = &skill.active_effect.granted_effect.id;
        let labels: Vec<String> = minion_skill.active_effect.granted_effect.stat_sets.iter().map(|s| s.label.clone().unwrap_or_default()).collect();
        let current = src
            .borrow()
            .skill_minion_skill_stat_set_index_lookup
            .as_ref()
            .and_then(|l| l.get(effect_id))
            .and_then(|m| m.get(&selected).copied())
            .unwrap_or(1.0) as usize;
        (labels, current)
    });
    Some(MinionSkillLists { skills: names, selected, stat_sets })
}

fn apply(src: &GemRef, change: Change) {
    let mut g = src.borrow_mut();
    let rename = |g: &mut pob_calc::model::GemInstance, label: &str| {
        if g.name_spec.starts_with("Spectre:") {
            g.name_spec = format!("Spectre: {label}");
        } else if g.name_spec.starts_with("Companion:") {
            g.name_spec = format!("Companion: {label}");
        }
    };
    match change {
        Change::StatSet(effect, index) => {
            g.stat_set.get_or_insert_with(Default::default).insert(effect, index);
        }
        Change::StageCount(count) => g.skill_stage_count = count,
        Change::MineCount(count) => g.skill_mine_count = count,
        Change::Minion { id, label } => {
            g.skill_minion = Some(id.clone());
            g.skill_minion_calcs = Some(id);
            rename(&mut g, &label);
        }
        Change::MinionItemSet { id, label } => {
            g.skill_minion_item_set = Some(id);
            g.skill_minion_item_set_calcs = Some(id);
            rename(&mut g, &label);
        }
        Change::MinionSkill(index) => g.skill_minion_skill = Some(index),
        Change::MinionSkillStatSet(effect, index) => {
            let minion_skill = g.skill_minion_skill.unwrap_or(1.0) as usize;
            let lookup = g.skill_minion_skill_stat_set_index_lookup.get_or_insert_with(Default::default);
            lookup.entry(effect).or_default().insert(minion_skill, index);
        }
    }
}

/// A dropdown over `labels` with `current` (1-based) selected; disabled with one entry.
/// Returns the chosen 1-based index when it changed.
pub(crate) fn skill_dropdown(ui: &mut Ui, id: &str, labels: &[String], current: usize, width: f32) -> Option<usize> {
    let enabled = labels.len() > 1;
    ui.add_enabled_ui(enabled, |ui| Dropdown::new(id).width(width).show(ui, current.checked_sub(1), labels).chosen).inner.map(|i| i + 1).filter(|i| *i != current)
}

fn count_field(ui: &mut Ui, label: &str, text: &mut String) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(crate::widgets::edit::Edit::number(text, crate::widgets::edit::Filter::Digits).width(60.0)).changed()
    })
    .inner
}

fn num(v: f64) -> String {
    pob_core::lua_fmt::num_to_string(v)
}
