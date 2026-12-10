//! Socket group and gem edits (the change callbacks of `SkillsTab.lua` and
//! `SkillListControl.lua`). Each edit changes the live groups, writes them into the
//! document and recalculates, as `build.buildFlag` does.

use std::cell::RefCell;
use std::rc::Rc;

use pob_build::skills::CORRUPT_OPTIONS;
use pob_calc::model::{GemInstance, GemRef, GroupRef, SocketGroup};
use pob_calc::setup::process_socket_group;
use pob_core::Value;

use crate::build::state::BuildState;

/// A field of a gem slot.
#[derive(Clone, Debug, PartialEq)]
pub enum GemEdit {
    Level(Option<f64>),
    Quality(Option<f64>),
    Count(Option<f64>),
    Enabled(bool),
    /// Index into [`CORRUPT_OPTIONS`].
    Corrupt(usize),
    Delete,
}

/// The gem name field's report as its text changes (`GemSelectControl:UpdateGem`).
#[derive(Clone, Debug, PartialEq)]
pub struct GemChange {
    /// The selected or top listed gem, while the field isn't blank.
    pub gem_id: Option<String>,
    pub add_undo: bool,
    pub focus_lost: bool,
    /// The field's text is the gem's name.
    pub buf_matches: bool,
}

/// A field of the displayed group.
#[derive(Clone, Debug, PartialEq)]
pub enum GroupEdit {
    Label(String),
    Set(u8, bool),
    Enabled(bool),
    IncludeInFullDps(bool),
    Count(Option<f64>),
}

/// The live group at a 0-based position.
pub fn group_at(build: &BuildState, index: usize) -> Option<GroupRef> {
    build.calc.socket_groups().get(index).cloned()
}

/// Writes the live groups into the document and recalculates.
pub fn commit(build: &mut BuildState) {
    build.skills_link.write_to_doc(&build.calc, &mut build.doc);
    build.modified();
}

pub fn process(build: &BuildState, group: &GroupRef) {
    process_socket_group(&build.calc, &mut group.borrow_mut());
}

/// The "New" button: an empty, enabled group at the end. Returns its position.
pub fn new_group(build: &mut BuildState) -> usize {
    let group = SocketGroup::new_ref(SocketGroup { label: Some(String::new()), enabled: true, ..Default::default() });
    process(build, &group);
    let index = {
        let mut tab = build.calc.skills_tab.borrow_mut();
        tab.socket_group_list.push(group);
        tab.socket_group_list.len() - 1
    };
    commit(build);
    index
}

/// `SkillListControl:OnSelDelete` after confirmation. Groups made by an item can't be
/// deleted.
pub fn delete_group(build: &mut BuildState, index: usize) -> bool {
    let Some(group) = group_at(build, index) else { return false };
    if group.borrow().source.is_some() {
        return false;
    }
    build.calc.skills_tab.borrow_mut().socket_group_list.remove(index);
    shift_selected_groups(build, |i| if i > index + 1 { i - 1 } else { i });
    commit(build);
    true
}

/// The "Delete All" button.
pub fn delete_all_groups(build: &mut BuildState) {
    build.calc.skills_tab.borrow_mut().socket_group_list.clear();
    commit(build);
}

/// `SkillListControl:OnOrderChange`: moves a group, keeping the main and calcs tab groups.
pub fn move_group(build: &mut BuildState, from: usize, to: usize) {
    {
        let mut tab = build.calc.skills_tab.borrow_mut();
        if from >= tab.socket_group_list.len() || to >= tab.socket_group_list.len() || from == to {
            return;
        }
        let group = tab.socket_group_list.remove(from);
        tab.socket_group_list.insert(to, group);
    }
    let (sel, drag) = (from + 1, to + 1);
    shift_selected_groups(build, |i| {
        if i == sel {
            drag
        } else if i > sel && i <= drag {
            i - 1
        } else if i < sel && i >= drag {
            i + 1
        } else {
            i
        }
    });
    commit(build);
}

/// Re-points `build.mainSocketGroup` and the calcs tab's `skill_number` (both 1-based).
fn shift_selected_groups(build: &mut BuildState, shift: impl Fn(usize) -> usize) {
    let main = build.calc.main_socket_group.get();
    build.calc.main_socket_group.set(shift(main));
    let number = build.calc.calcs_input.borrow().get("skill_number").and_then(Value::as_num);
    if let Some(number) = number {
        let shifted = shift(number as usize) as f64;
        build.calc.calcs_input.borrow_mut().set("skill_number", shifted);
        if let Some(input) = build.doc.calcs.input.get_mut("skill_number") {
            *input = pob_build::config::ConfigValue::Num(shifted);
        }
    }
}

/// Ctrl+click in the group list.
pub fn toggle_group_enabled(build: &mut BuildState, index: usize) {
    let Some(group) = group_at(build, index) else { return };
    let enabled = !group.borrow().enabled;
    group.borrow_mut().enabled = enabled;
    commit(build);
}

/// Ctrl+right click in the group list.
pub fn toggle_full_dps(build: &mut BuildState, index: usize) {
    let Some(group) = group_at(build, index) else { return };
    let include = !group.borrow().include_in_full_dps;
    group.borrow_mut().include_in_full_dps = include;
    commit(build);
}

/// Right click in the group list (1-based like `build.mainSocketGroup`).
pub fn set_main_group(build: &mut BuildState, index: usize) {
    build.calc.main_socket_group.set(index + 1);
    commit(build);
}

pub fn edit_group(build: &mut BuildState, group: &GroupRef, edit: GroupEdit) {
    {
        let mut g = group.borrow_mut();
        match edit {
            GroupEdit::Label(label) => g.label = Some(label),
            GroupEdit::Set(set, state) => {
                // A group must stay enabled in at least one weapon set.
                let other = if set == 1 { g.set2 } else { g.set1 };
                if !state && !other {
                    return;
                }
                if set == 1 {
                    g.set1 = state;
                } else {
                    g.set2 = state;
                }
            }
            GroupEdit::Enabled(state) => g.enabled = state,
            GroupEdit::IncludeInFullDps(state) => g.include_in_full_dps = state,
            GroupEdit::Count(count) => g.group_count = Some(count.unwrap_or(1.0)),
        }
    }
    process(build, group);
    commit(build);
}

/// A field change of the slot's gem.
pub fn edit_gem(build: &mut BuildState, group: &GroupRef, index: usize, edit: GemEdit) {
    let Some(gem) = group.borrow().gem_list.get(index).cloned() else { return };
    match edit {
        GemEdit::Level(level) => {
            let (natural, data) = {
                let g = gem.borrow();
                (g.natural_max_level, g.gem_data)
            };
            let character_level = build.doc.build.character_level;
            let level = level.or(natural).unwrap_or_else(|| build.doc.skills.process_gem_level(data, character_level));
            gem.borrow_mut().level = level;
        }
        GemEdit::Quality(quality) => gem.borrow_mut().quality = quality.unwrap_or(build.doc.skills.default_gem_quality),
        GemEdit::Count(count) => gem.borrow_mut().count = count.unwrap_or(1.0),
        GemEdit::Enabled(state) => {
            let mut g = gem.borrow_mut();
            g.enable_global1 = true;
            g.enable_global2 = true;
            g.enabled = state;
        }
        GemEdit::Corrupt(option) => {
            let Some((label, level)) = CORRUPT_OPTIONS.get(option) else { return };
            let mut g = gem.borrow_mut();
            g.corrupt_level = f64::from(*level);
            g.corrupted = *label != "Not Corrupted";
        }
        GemEdit::Delete => {
            group.borrow_mut().gem_list.remove(index);
        }
    }
    process(build, group);
    commit(build);
}

/// The gem slot's change callback (`gemChangeFunc` of `SkillsTab:CreateGemSlot`): the slot
/// takes the gem as it is typed or navigated to, and the build recalculates only once the
/// text names the gem. Losing focus without naming a gem removes the slot's gem. Returns
/// whether to record an undo state.
pub fn change_gem(build: &mut BuildState, group: &GroupRef, index: usize, change: GemChange) -> bool {
    let existing = group.borrow().gem_list.get(index).cloned();
    let gem = match existing {
        None if change.gem_id.is_none() => return false,
        None => {
            let gem = new_gem(build.doc.skills.default_gem_quality);
            group.borrow_mut().gem_list.push(gem.clone());
            gem
        }
        Some(_) if change.focus_lost && !change.buf_matches => {
            edit_gem(build, group, index, GemEdit::Delete);
            return true;
        }
        Some(gem) if gem.borrow().gem_id == change.gem_id => {
            if change.buf_matches {
                commit(build);
            }
            return change.add_undo;
        }
        Some(gem) => gem,
    };
    set_gem(build, group, &gem, change.gem_id);
    if change.buf_matches {
        commit(build);
    } else if change.add_undo {
        build.skills_link.write_to_doc(&build.calc, &mut build.doc);
    }
    change.add_undo
}

/// A new or changed gem: it takes the default level and, with the "Corrupted Maximum"
/// default, a +1 corruption.
fn set_gem(build: &mut BuildState, group: &GroupRef, gem: &GemRef, gem_id: Option<String>) {
    {
        let mut g = gem.borrow_mut();
        g.gem_id = gem_id;
        g.skill_id = None;
    }
    process(build, group);
    let character_level = build.doc.build.character_level;
    let data = gem.borrow().gem_data;
    let level = build.doc.skills.process_gem_level(data, character_level);
    let mut g = gem.borrow_mut();
    g.level = level;
    g.natural_max_level = Some(level);
    if build.doc.skills.default_corruption_level == 1.0 {
        g.corrupted = true;
        g.corrupt_level = 1.0;
    }
}

/// The gem a slot creates before its first gem is picked.
fn new_gem(quality: f64) -> GemRef {
    Rc::new(RefCell::new(GemInstance {
        level: 1.0,
        quality,
        enabled: true,
        enable_global1: true,
        enable_global2: true,
        count: 1.0,
        ..Default::default()
    }))
}

/// `slot.corruptLevel.selIndex` for a gem (`GetCorruptIndex`), 0-based.
pub fn corrupt_index(gem: &GemInstance) -> usize {
    if gem.corrupt_level == 1.0 {
        1
    } else if gem.corrupt_level == -1.0 {
        3
    } else if gem.corrupted {
        2
    } else {
        0
    }
}

/// `isGeneratedSourceGem`: the first gem of a generated group can't be edited.
pub fn is_generated_source_gem(group: &SocketGroup, index: usize) -> bool {
    index == 0 && (group.source.is_some() || group.source_item.is_some() || group.source_node.is_some())
}

/// Whether the count and corruption controls apply: the gem grants a usable active skill.
pub fn has_active_effect(gem: &GemInstance) -> bool {
    let data = pob_data::global();
    let effects: Vec<&pob_data::GrantedEffect> = match gem.gem_data {
        Some(g) => g.granted_effect_list.iter().filter_map(|id| data.skill(id)).collect(),
        None => gem.granted_effect.into_iter().collect(),
    };
    effects.iter().enumerate().any(|(i, e)| !e.support && !e.hide_from_side_bar && (!e.has_global_effect || gem.enable_global(i + 1)))
}

/// `slot.corruptLevel.shown`.
pub fn corruption_shown(gem: &GemInstance) -> bool {
    let item_or_tree = gem.from_item || gem.from_tree || gem.effect().is_some_and(|e| e.from_item || e.from_tree);
    !item_or_tree && has_active_effect(gem)
}
