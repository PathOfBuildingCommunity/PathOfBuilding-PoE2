//! The skill selection controls at the top of the tab: `buildMode:RefreshSkillSelectControls`
//! with the `Calcs` suffix, and what each control changes.

use std::rc::Rc;

use pob_calc::model::{ActiveSkill, GemRef, GroupRef, TableExt};
use pob_core::{Table, Value};

use crate::build::state::BuildState;
use crate::tabs::skills::main_skill_label;

/// `buffModeDropList`.
pub const BUFF_MODES: [(&str, &str); 4] = [("Unbuffed", "UNBUFFED"), ("Buffed", "BUFFED"), ("In Combat", "COMBAT"), ("Effective DPS", "EFFECTIVE")];

pub const MODE_TOOLTIP: &str = "This controls the calculation of the stats shown in this tab.
The stats in the sidebar are always shown in Effective DPS mode, regardless of this setting.

Unbuffed: No auras, buffs, or other support skills or effects will apply. This is equivalent to standing in town.
Buffed: Aura and buff skills apply. This is equivalent to standing in your hideout with auras and buffs turned on.
In Combat: Charges and combat buffs such as Onslaught will also apply. This will show your character sheet stats in combat.
Effective DPS: Curses and enemy properties (such as resistances and status conditions) will also apply. This estimates your true DPS.";

/// A drop-down: its entries, the selected one (1-based) and whether it can be changed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DropDown {
    pub list: Vec<String>,
    pub sel: usize,
    pub enabled: bool,
}

impl DropDown {
    fn new(list: Vec<String>, sel: usize) -> Self {
        let enabled = list.len() > 1;
        Self { list, sel, enabled }
    }
}

/// A minion drop-down entry.
#[derive(Clone, Debug, PartialEq)]
pub enum MinionChoice {
    ItemSet(u32),
    Minion(String),
}

/// The state of every control, as `RefreshSkillSelectControls` leaves it. `None` is a hidden
/// control.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selectors {
    pub socket_group: DropDown,
    pub main_skill: Option<DropDown>,
    pub stat_set: Option<DropDown>,
    pub stage_count: Option<String>,
    pub mine_count: Option<String>,
    pub minion: Option<DropDown>,
    pub minion_choices: Vec<MinionChoice>,
    pub spectre_library: bool,
    pub beast_library: bool,
    pub minion_skill: Option<DropDown>,
    pub minion_skill_stat_set: Option<DropDown>,
}

/// The CALCS selection: the chosen socket group, its main skill and that skill's gem.
pub struct Selection {
    pub group_index: usize,
    pub group: GroupRef,
    pub skill: Option<Rc<ActiveSkill>>,
    pub gem: Option<GemRef>,
}

/// `calcsTab.input.skill_number`.
pub fn skill_number(build: &BuildState) -> usize {
    build.calc.calcs_input.borrow().opt_num("skill_number").map_or(1, |n| n as usize)
}

pub fn selection(build: &BuildState) -> Option<Selection> {
    let group_index = skill_number(build);
    let group = build.calc.socket_group(group_index)?;
    let (skill, gem) = {
        let g = group.borrow();
        let main = g.main_active_skill_calcs.unwrap_or(1.0) as usize;
        let skills = g.display_skill_list_calcs.as_deref().unwrap_or(&[]);
        let skill = main.checked_sub(1).and_then(|i| skills.get(i)).and_then(|w| w.upgrade());
        let gem = skill.as_ref().and_then(|s| s.active_effect.src_instance.clone());
        (skill, gem)
    };
    Some(Selection { group_index, group, skill, gem })
}

/// `RefreshSkillSelectControls(controls, input.skill_number, "Calcs")`.
pub fn selectors(build: &BuildState, show_minion: bool) -> Selectors {
    let groups = build.calc.socket_groups();
    let labels: Vec<String> = groups.iter().map(|g| g.borrow().display_label.clone().unwrap_or_default()).collect();
    let mut out = Selectors { socket_group: DropDown::new(labels, skill_number(build)), ..Default::default() };
    if groups.is_empty() {
        out.socket_group = DropDown { list: vec!["<No skills added yet>".into()], sel: 1, enabled: false };
        return out;
    }
    let Some(sel) = selection(build) else { return out };
    let group = sel.group.borrow();
    let skills: Vec<Rc<ActiveSkill>> = group.display_skill_list_calcs.iter().flatten().filter_map(|w| w.upgrade()).collect();
    let main = group.main_active_skill_calcs.unwrap_or(1.0) as usize;
    out.main_skill = Some(DropDown::new(skills.iter().map(|s| main_skill_label(s)).collect(), main));
    let (Some(skill), Some(_)) = (&sel.skill, skills.first()) else { return out };
    let effect = &skill.active_effect;
    let gem = sel.gem.as_ref().map(|g| g.borrow());
    let granted = effect.granted_effect;
    let stat_sets: Vec<String> = granted.stat_sets.iter().map(|s| s.label.clone().unwrap_or_default()).collect();
    let stat_set_sel = gem.as_ref().and_then(|g| g.stat_set_calcs.as_ref()?.get(&granted.id).copied()).map_or(1, |n| n as usize);
    out.stat_set = Some(DropDown::new(stat_sets, stat_set_sel));
    // The stage and mine controls read the MAIN stat set's flags, as the Lua does.
    let main_flags = effect.stat_set.borrow().as_ref().map(|s| s.skill_flags.borrow().clone()).unwrap_or_default();
    if main_flags.has("mine") {
        out.mine_count = Some(gem.as_ref().and_then(|g| g.skill_mine_count_calcs).map(num_text).unwrap_or_default());
    }
    if main_flags.has("multiStage") {
        let stages = gem.as_ref().and_then(|g| g.skill_stage_count_calcs).or_else(|| skill.data_num("stagesMin")).unwrap_or(1.0);
        out.stage_count = Some(num_text(stages));
    }
    let minion_list = {
        let own = skill.minion_list.borrow();
        if own.is_empty() { granted.minion_list.clone() } else { own.clone() }
    };
    // Spectre and companion skills define an empty `minionList`, filled from the build's library.
    let defines_list = !granted.minion_list.is_empty() || granted.name.starts_with("Spectre:") || granted.name.starts_with("Companion:");
    if main_flags.has("disable") || !(defines_list || !minion_list.is_empty()) {
        return out;
    }
    let (list, choices, sel) = if granted.minion_has_item_set {
        let items = &build.doc.items;
        let choices: Vec<MinionChoice> = items.item_set_order.iter().map(|id| MinionChoice::ItemSet(*id)).collect();
        let list = items
            .item_set_order
            .iter()
            .map(|id| items.item_sets.get(id).map(|s| s.title.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| "Default Item Set".into()))
            .collect();
        let wanted = gem.as_ref().and_then(|g| g.skill_minion_item_set_calcs).unwrap_or(1.0) as u32;
        let sel = choices.iter().position(|c| *c == MinionChoice::ItemSet(wanted)).map_or(1, |i| i + 1);
        (list, choices, sel)
    } else {
        let name_matches = |prefix: &str| granted.name.starts_with(prefix) && granted.minion_list.is_empty() && !show_minion;
        out.spectre_library = name_matches("Spectre:");
        out.beast_library = name_matches("Companion:");
        let data = pob_data::global();
        let known: Vec<(&String, String)> = minion_list.iter().filter_map(|id| data.minions.get(id).map(|m| (id, m.name.clone()))).collect();
        let choices: Vec<MinionChoice> = known.iter().map(|(id, _)| MinionChoice::Minion((*id).clone())).collect();
        let wanted = gem.as_ref().and_then(|g| g.skill_minion_calcs.clone());
        let sel = wanted.and_then(|w| choices.iter().position(|c| *c == MinionChoice::Minion(w.clone()))).map_or(1, |i| i + 1);
        (known.into_iter().map(|(_, name)| name).collect(), choices, sel)
    };
    out.minion = Some(DropDown::new(list, sel));
    out.minion_choices = choices;
    let Some(minion) = skill.minion() else {
        if let Some(dd) = &mut out.minion {
            dd.list.push("<No spectres in build>".into());
        }
        return out;
    };
    let minion_skills = minion.active_skills();
    if minion_skills.is_empty() {
        return out;
    }
    let names = minion_skills.iter().map(|s| s.active_effect.granted_effect.name.clone()).collect();
    let skill_sel = gem.as_ref().and_then(|g| g.skill_minion_skill_calcs).map_or(1, |n| n as usize);
    out.minion_skill = Some(DropDown::new(names, skill_sel));
    let Some(minion_skill) = skill_sel.checked_sub(1).and_then(|i| minion_skills.get(i)) else { return out };
    let sets = minion_skill.active_effect.granted_effect.stat_sets.iter().map(|s| s.label.clone().unwrap_or_default()).collect();
    let set_sel = gem
        .as_ref()
        .and_then(|g| g.skill_minion_skill_stat_set_index_lookup_calcs.as_ref()?.get(&granted.id)?.get(&skill_sel).copied())
        .map_or(1, |n| n as usize);
    out.minion_skill_stat_set = Some(DropDown::new(sets, set_sel));
    out
}

/// `tostring(n)` for the edit boxes.
fn num_text(n: f64) -> String {
    pob_core::lua_fmt::num_to_string(n)
}

/// A change made through one of the controls.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    SocketGroup(usize),
    MainSkill(usize),
    StatSet(usize),
    StageCount(Option<f64>),
    MineCount(Option<f64>),
    ShowMinion(bool),
    Minion(MinionChoice, String),
    MinionSkill(usize),
    MinionSkillStatSet(usize),
    Mode(&'static str),
}

impl Action {
    /// Whether the change goes on the tab's undo stack (`AddUndoState`).
    pub fn undoable(&self) -> bool {
        !matches!(self, Action::MainSkill(_))
    }
}

/// Applies a control change to the calculation model and the document. Returns whether the
/// build needs recalculating.
pub fn apply(action: &Action, build: &mut BuildState) -> bool {
    match action {
        Action::SocketGroup(index) => {
            set_input(build, "skill_number", Value::Num(*index as f64));
            return true;
        }
        Action::ShowMinion(state) => {
            set_input(build, "showMinion", Value::Bool(*state));
            return false;
        }
        Action::Mode(mode) => {
            set_input(build, "misc_buffMode", Value::Str(mode.to_string()));
            return true;
        }
        _ => {}
    }
    let Some(sel) = selection(build) else { return false };
    let doc_group = sel.group_index - 1;
    if let Action::MainSkill(index) = action {
        sel.group.borrow_mut().main_active_skill_calcs = Some(*index as f64);
        if let Some(g) = build.doc.skills.active_mut().socket_groups.get_mut(doc_group) {
            g.main_active_skill_calcs = Some(*index as f64);
        }
        return true;
    }
    let (Some(skill), Some(gem)) = (&sel.skill, &sel.gem) else { return false };
    let gem_index = sel.group.borrow().gem_list.iter().position(|g| Rc::ptr_eq(g, gem));
    let effect_id = skill.active_effect.granted_effect.id.clone();
    let mut calc_gem = gem.borrow_mut();
    let doc_groups = build.doc.skills.active_mut();
    let mut doc_gem = gem_index.and_then(|i| doc_groups.socket_groups.get_mut(doc_group)?.gem_list.get_mut(i));
    match action {
        Action::StatSet(index) => {
            calc_gem.stat_set_calcs.get_or_insert_default().insert(effect_id.clone(), *index as f64);
            if let Some(g) = doc_gem.as_deref_mut() {
                g.stat_set_calcs.get_or_insert_default().insert(effect_id, *index as f64);
            }
        }
        Action::StageCount(count) => {
            calc_gem.skill_stage_count_calcs = *count;
            if let Some(g) = doc_gem.as_deref_mut() {
                g.skill_stage_count_calcs = *count;
            }
        }
        Action::MineCount(count) => {
            calc_gem.skill_mine_count_calcs = *count;
            if let Some(g) = doc_gem.as_deref_mut() {
                g.skill_mine_count_calcs = *count;
            }
        }
        Action::Minion(choice, label) => {
            let name_spec = renamed_spec(&calc_gem.name_spec, label);
            calc_gem.name_spec = name_spec.clone();
            match choice {
                MinionChoice::ItemSet(id) => {
                    calc_gem.skill_minion_item_set_calcs = Some(*id as f64);
                    calc_gem.skill_minion_item_set = Some(*id as f64);
                }
                MinionChoice::Minion(id) => {
                    calc_gem.skill_minion_calcs = Some(id.clone());
                    calc_gem.skill_minion = Some(id.clone());
                }
            }
            if let Some(g) = doc_gem.as_deref_mut() {
                g.name_spec = name_spec;
                match choice {
                    MinionChoice::ItemSet(id) => {
                        g.skill_minion_item_set_calcs = Some(*id as f64);
                        g.skill_minion_item_set = Some(*id as f64);
                    }
                    MinionChoice::Minion(id) => {
                        g.skill_minion_calcs = Some(id.clone());
                        g.skill_minion = Some(id.clone());
                    }
                }
            }
        }
        Action::MinionSkill(index) => {
            calc_gem.skill_minion_skill_calcs = Some(*index as f64);
            if let Some(g) = doc_gem.as_deref_mut() {
                g.skill_minion_skill_calcs = Some(*index as f64);
            }
        }
        Action::MinionSkillStatSet(index) => {
            let minion_skill = calc_gem.skill_minion_skill_calcs.map_or(1, |n| n as usize);
            let lookup = calc_gem.skill_minion_skill_stat_set_index_lookup_calcs.get_or_insert_default();
            lookup.entry(effect_id.clone()).or_default().insert(minion_skill, *index as f64);
            if let Some(g) = doc_gem.as_deref_mut() {
                let entries = g.skill_minion_skill_stat_set_index_lookup_calcs.get_or_insert_default().entry(effect_id).or_default();
                entries.retain(|(k, _)| *k != minion_skill as f64);
                entries.push((minion_skill as f64, *index as f64));
            }
        }
        _ => {}
    }
    true
}

/// `Spectre: <name>` / `Companion: <name>` gems take the chosen minion's name.
fn renamed_spec(name_spec: &str, label: &str) -> String {
    for prefix in ["Spectre:", "Companion:"] {
        if name_spec.starts_with(prefix) {
            return format!("{prefix} {label}");
        }
    }
    name_spec.to_string()
}

/// `calcsTab.input[key] = value`, kept in the document so it is saved.
pub fn set_input(build: &mut BuildState, key: &str, value: Value) {
    if let Some(v) = config_value(&value) {
        build.doc.calcs.input.insert(key.to_string(), v);
    }
    build.calc.calcs_input.borrow_mut().set(key, value);
}

/// Replaces the whole input table (undo and redo).
pub fn restore_input(build: &mut BuildState, input: &Table) {
    build.doc.calcs.input = input.map.iter().filter_map(|(k, v)| Some((k.clone(), config_value(v)?))).collect();
    *build.calc.calcs_input.borrow_mut() = input.clone();
}

fn config_value(value: &Value) -> Option<pob_build::config::ConfigValue> {
    use pob_build::config::ConfigValue;
    Some(match value {
        Value::Num(n) => ConfigValue::Num(*n),
        Value::Bool(b) => ConfigValue::Bool(*b),
        Value::Str(s) => ConfigValue::Str(s.clone()),
        _ => return None,
    })
}
