//! The compared build's main skill row (`CompareEntry:RefreshSkillSelectControls` and the
//! `cmp*` control callbacks of `CompareTab:InitControls`): socket group, active skill, stat
//! set, stage count and the minion selectors. Unlike the side bar's, the callbacks set only
//! the main fields, rename nothing and offer no minion library. PoE2 skills have no parts
//! and the mine count is disabled in the Lua, so neither shows.

use std::rc::Rc;

use eframe::egui::Ui;
use pob_calc::model::{ActiveSkill, GemInstance, GemRef};
use pob_core::Value;

use crate::build::state::BuildState;
use crate::tabs::skills::{main_skill_label, skill_dropdown};
use crate::widgets::dropdown::Dropdown;

/// A change to the main skill's source gem.
enum Change {
    StatSet(String, f64),
    StageCount(Option<f64>),
    Minion(String),
    MinionItemSet(f64),
    MinionSkill(f64),
    MinionSkillStatSet(String, f64),
}

/// The stage count's edit buffer, kept while the main skill's gem stays the same.
#[derive(Default)]
pub struct SkillSelect {
    for_gem: Option<*const std::cell::RefCell<GemInstance>>,
    stages: String,
}

impl SkillSelect {
    pub fn ui(&mut self, ui: &mut Ui, build: &mut BuildState) {
        ui.horizontal(|ui| {
            ui.label("Skill:");
            socket_group_selectors(ui, build);
            let Some(skill) = main_display_skill(build) else { return };
            let Some(src) = skill.active_effect.src_instance.clone() else { return };
            if let Some(change) = self.skill_controls(ui, &skill, &src, build) {
                apply(&src, change);
                build.skills_link.write_to_doc(&build.calc, &mut build.doc);
                build.modified();
            }
        });
    }

    fn skill_controls(&mut self, ui: &mut Ui, skill: &ActiveSkill, src: &GemRef, build: &BuildState) -> Option<Change> {
        let mut change = None;
        let effect = skill.active_effect.granted_effect;
        let labels: Vec<String> = effect.stat_sets.iter().map(|s| s.label.clone().unwrap_or_default()).collect();
        let current = src.borrow().stat_set.as_ref().and_then(|s| s.get(&effect.id).copied()).unwrap_or(1.0) as usize;
        if let Some(i) = skill_dropdown(ui, "compare_stat_set", &labels, current, 150.0) {
            change = Some(Change::StatSet(effect.id.clone(), i as f64));
        }
        if skill.skill_flags(false).has("multiStage") && self.stage_field(ui, skill, src) {
            change = Some(Change::StageCount(pob_build::lua::lua_tonumber(&self.stages)));
        }
        if let Some(c) = minion_controls(ui, skill, src, build) {
            change = Some(c);
        }
        change
    }

    fn stage_field(&mut self, ui: &mut Ui, skill: &ActiveSkill, src: &GemRef) -> bool {
        if self.for_gem != Some(Rc::as_ptr(src)) {
            self.for_gem = Some(Rc::as_ptr(src));
            let stages_min = skill.skill_data.borrow().get("stagesMin").and_then(Value::as_num);
            self.stages = pob_core::lua_fmt::num_to_string(src.borrow().skill_stage_count.or(stages_min).unwrap_or(1.0));
        }
        ui.label("Stages:");
        ui.add(crate::widgets::edit::Edit::number(&mut self.stages, crate::widgets::edit::Filter::Digits).width(52.0).limit(5)).changed()
    }
}

/// The socket group and active skill dropdowns.
fn socket_group_selectors(ui: &mut Ui, build: &mut BuildState) {
    let groups = build.calc.socket_groups();
    let main = build.main_socket_group();
    let labels: Vec<String> = groups.iter().map(|g| g.borrow().display_label.clone().unwrap_or_else(|| "?".into())).collect();
    let mut group_dropdown = Dropdown::new("compare_socket_group").width(200.0).fit_entries_up_to(500.0);
    if groups.is_empty() {
        group_dropdown = group_dropdown.selected_text("<No skills added yet>");
    }
    let chosen_group = group_dropdown.show(ui, main.checked_sub(1), &labels).chosen.map(|i| i + 1).filter(|i| *i != main);
    let skills = main_skill_labels(build);
    let current = groups.get(main.saturating_sub(1)).and_then(|g| g.borrow().main_active_skill).unwrap_or(1.0) as usize;
    let chosen_skill = if skills.is_empty() { None } else { skill_dropdown(ui, "compare_main_skill", &skills, current, 225.0) };
    drop(groups);
    if let Some(i) = chosen_group {
        build.set_main_socket_group(i);
    }
    if let Some(i) = chosen_skill {
        build.set_main_active_skill(main, i);
    }
}

/// The `cmpMainSkill` entries: the main socket group's display skills.
fn main_skill_labels(build: &BuildState) -> Vec<String> {
    let Some(group) = build.calc.socket_group(build.main_socket_group()) else { return Vec::new() };
    let g = group.borrow();
    g.display_skill_list.iter().flatten().filter_map(|w| w.upgrade()).map(|s| main_skill_label(&s)).collect()
}

/// `displaySkillList[mainActiveSkill]` of the main socket group.
fn main_display_skill(build: &BuildState) -> Option<Rc<ActiveSkill>> {
    let group = build.calc.socket_group(build.main_socket_group())?;
    let g = group.borrow();
    let index = g.main_active_skill.unwrap_or(1.0).max(1.0) as usize;
    let list = g.display_skill_list.as_ref()?;
    list.get(index - 1).or_else(|| list.first())?.upgrade()
}

/// `RefreshMinionControls`, shown for enabled skills with a minion whose effect lists
/// minions (or whose own minion list is not empty).
fn minion_controls(ui: &mut Ui, skill: &ActiveSkill, src: &GemRef, build: &BuildState) -> Option<Change> {
    let minion = skill.minion.borrow().clone()?;
    if skill.skill_flags(false).has("disable") {
        return None;
    }
    let effect = skill.active_effect.granted_effect;
    let minion_list = {
        let own = skill.minion_list.borrow();
        if own.is_empty() { effect.minion_list.clone() } else { own.clone() }
    };
    let effect_has_list = !effect.minion_list.is_empty() || effect.name.starts_with("Spectre:") || effect.name.starts_with("Companion:");
    if !effect_has_list && minion_list.is_empty() {
        return None;
    }
    let mut change = minion_select(ui, effect, src, build, &minion_list);
    let skills = minion.active_skills();
    let names: Vec<String> = skills.iter().map(|s| s.active_effect.granted_effect.name.clone()).collect();
    let selected = src.borrow().skill_minion_skill.unwrap_or(1.0).max(1.0) as usize;
    if let Some(i) = skill_dropdown(ui, "compare_minion_skill", &names, selected, 140.0) {
        change = Some(Change::MinionSkill(i as f64));
    }
    let minion_skill = skills.get(selected - 1)?;
    let labels: Vec<String> = minion_skill.active_effect.granted_effect.stat_sets.iter().map(|s| s.label.clone().unwrap_or_default()).collect();
    let current = src
        .borrow()
        .skill_minion_skill_stat_set_index_lookup
        .as_ref()
        .and_then(|l| l.get(&effect.id))
        .and_then(|m| m.get(&selected).copied())
        .unwrap_or(1.0) as usize;
    if let Some(i) = skill_dropdown(ui, "compare_minion_stat_set", &labels, current, 140.0) {
        change = Some(Change::MinionSkillStatSet(effect.id.clone(), i as f64));
    }
    change
}

/// The item sets for skills that summon from one, otherwise the minions.
fn minion_select(ui: &mut Ui, effect: &pob_data::GrantedEffect, src: &GemRef, build: &BuildState, minion_list: &[String]) -> Option<Change> {
    if effect.minion_has_item_set {
        let items = &build.doc.items;
        let sets: Vec<(f64, String)> = items
            .item_set_order
            .iter()
            .filter_map(|id| items.item_sets.get(id).map(|s| (f64::from(*id), if s.title.is_empty() { "Default Item Set".to_string() } else { s.title.clone() })))
            .collect();
        let chosen = src.borrow().skill_minion_item_set.unwrap_or(1.0);
        let current = sets.iter().position(|(id, _)| *id == chosen).map_or(1, |i| i + 1);
        let labels: Vec<String> = sets.iter().map(|(_, l)| l.clone()).collect();
        return skill_dropdown(ui, "compare_minion", &labels, current, 140.0).map(|i| Change::MinionItemSet(sets[i - 1].0));
    }
    let data = pob_data::global();
    let minions: Vec<(String, String)> = minion_list.iter().filter_map(|id| data.minions.get(id).map(|m| (id.clone(), m.name.clone()))).collect();
    let chosen = src.borrow().skill_minion.clone();
    let current = chosen.and_then(|c| minions.iter().position(|(id, _)| *id == c)).map_or(1, |i| i + 1);
    let labels: Vec<String> = minions.iter().map(|(_, l)| l.clone()).collect();
    skill_dropdown(ui, "compare_minion", &labels, current, 140.0).map(|i| Change::Minion(minions[i - 1].0.clone()))
}

fn apply(src: &GemRef, change: Change) {
    let mut g = src.borrow_mut();
    match change {
        Change::StatSet(effect, index) => {
            g.stat_set.get_or_insert_with(Default::default).insert(effect, index);
        }
        Change::StageCount(count) => g.skill_stage_count = count,
        Change::Minion(id) => g.skill_minion = Some(id),
        Change::MinionItemSet(id) => g.skill_minion_item_set = Some(id),
        Change::MinionSkill(index) => g.skill_minion_skill = Some(index),
        Change::MinionSkillStatSet(effect, index) => {
            let minion_skill = g.skill_minion_skill.unwrap_or(1.0) as usize;
            let lookup = g.skill_minion_skill_stat_set_index_lookup.get_or_insert_with(Default::default);
            lookup.entry(effect).or_default().insert(minion_skill, index);
        }
    }
}

#[cfg(test)]
mod tests;
