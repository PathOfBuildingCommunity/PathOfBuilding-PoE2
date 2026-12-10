//! Keeps the build document's skill sets in step with the live calculation groups.
//!
//! The calculation model's socket groups are the live state, as the Lua `socketGroupList`
//! is: the Skills tab edits them in place and MAIN-mode calculations add, update and remove
//! the generated groups. They are written back into the document before every save and
//! reload, the way the passive spec is.
//!
//! A few saved values have no slot in the calculation model (gem notes, an unset
//! `includeInFullDPS`, an unset level or quality). [`DocLink`] remembers them per live
//! group and gem, by identity, from the moment the groups are built from the document.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use pob_build::BuildDocument;
use pob_build::skills::{GemInstance as DocGem, RemovedKey, SocketGroup as DocGroup, gem_name};
use pob_calc::model::{CalcBuild, GemInstance, GemRef, GroupRef, SocketGroup};

type GroupKey = *const RefCell<SocketGroup>;
type GemKey = *const RefCell<GemInstance>;

/// Document values of the live groups and gems the calculation model drops. The weak
/// references keep each allocation, and so each key, from being reused.
#[derive(Default)]
pub struct DocLink {
    groups: HashMap<GroupKey, (Weak<RefCell<SocketGroup>>, Option<bool>)>,
    gems: HashMap<GemKey, (Weak<RefCell<GemInstance>>, GemCarry)>,
}

#[derive(Clone, Default)]
struct GemCarry {
    note: Option<String>,
    level_unset: bool,
    quality_unset: bool,
}

impl DocLink {
    /// Pairs the live groups of the active skill set with the document's, position by
    /// position. Valid right after one was built from the other. The saved file has no
    /// `sourceItem`, so a reload gives the live groups their granting items back here.
    pub fn relink(&mut self, calc: &CalcBuild, doc: &BuildDocument) {
        self.groups.clear();
        self.gems.clear();
        let tab = calc.skills_tab.borrow();
        let set = doc.skills.active();
        for (live, saved) in tab.socket_group_list.iter().zip(&set.socket_groups) {
            self.link_group(calc, live, saved);
        }
        for (key, live) in &tab.removed_socket_group_list {
            if let Some(saved) = set.removed_socket_groups.get(&removed_key(key)) {
                self.link_group(calc, live, saved);
            }
        }
    }

    fn link_group(&mut self, calc: &CalcBuild, live: &GroupRef, saved: &DocGroup) {
        if let Some(id) = saved.source_item {
            live.borrow_mut().source_item = calc.items_tab.item(id);
        }
        self.groups.insert(Rc::as_ptr(live), (Rc::downgrade(live), saved.include_in_full_dps));
        for (gem, saved_gem) in live.borrow().gem_list.iter().zip(&saved.gem_list) {
            let carry = GemCarry {
                note: saved_gem.note.clone(),
                level_unset: saved_gem.level.is_none(),
                quality_unset: saved_gem.quality.is_none(),
            };
            self.gems.insert(Rc::as_ptr(gem), (Rc::downgrade(gem), carry));
        }
    }

    /// Writes the live groups into the document's active skill set and its main socket
    /// group, then re-pairs them.
    pub fn write_to_doc(&mut self, calc: &CalcBuild, doc: &mut BuildDocument) {
        self.write_groups(calc, doc);
        self.relink(calc, doc);
    }

    /// Writes the live groups and main socket group without re-pairing, for a copy of the
    /// linked document.
    pub fn write_groups(&self, calc: &CalcBuild, doc: &mut BuildDocument) {
        let tab = calc.skills_tab.borrow();
        let groups = tab.socket_group_list.iter().map(|g| self.doc_group(g)).collect();
        let removed = tab.removed_socket_group_list.iter().map(|(k, g)| (removed_key(k), self.doc_group(g))).collect();
        let set = doc.skills.active_mut();
        set.socket_groups = groups;
        set.removed_socket_groups = removed;
        doc.build.main_socket_group = calc.main_socket_group.get() as f64;
    }

    pub fn note(&self, gem: &GemRef) -> Option<&str> {
        self.gems.get(&Rc::as_ptr(gem)).and_then(|(_, c)| c.note.as_deref())
    }

    pub fn set_note(&mut self, gem: &GemRef, note: Option<String>) {
        let entry = self.gems.entry(Rc::as_ptr(gem)).or_insert_with(|| (Rc::downgrade(gem), GemCarry::default()));
        entry.1.note = note;
    }

    fn doc_group(&self, group: &GroupRef) -> DocGroup {
        let g = group.borrow();
        let saved_full_dps = self.groups.get(&Rc::as_ptr(group)).and_then(|(_, v)| *v);
        DocGroup {
            enabled: g.enabled,
            // Lua leaves `includeInFullDPS` nil until it is set, and saves it as "nil".
            include_in_full_dps: (g.include_in_full_dps || saved_full_dps.is_some()).then_some(g.include_in_full_dps),
            group_count: g.group_count,
            label: g.label.clone(),
            source: g.source.clone(),
            slot: g.slot.clone(),
            set1: g.set1,
            set2: g.set2,
            main_active_skill: g.main_active_skill,
            main_active_skill_calcs: g.main_active_skill_calcs,
            gem_list: g.gem_list.iter().map(|gem| self.doc_gem(gem)).collect(),
            source_item: g.source_item.as_ref().map(|item| item.id),
            forced_both: g.forced_both,
            display_label: g.display_label.clone(),
        }
    }

    fn doc_gem(&self, gem: &GemRef) -> DocGem {
        let carry = self.gems.get(&Rc::as_ptr(gem)).map(|(_, c)| c.clone()).unwrap_or_default();
        let g = gem.borrow();
        let lookup = |l: &Option<std::collections::BTreeMap<String, std::collections::BTreeMap<usize, f64>>>| {
            l.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.iter().map(|(i, s)| (*i as f64, *s)).collect())).collect())
        };
        DocGem {
            name_spec: display_name_spec(&g),
            gem_id: g.gem_id.clone(),
            skill_id: g.skill_id.clone(),
            level: (!(carry.level_unset && g.level == 1.0)).then_some(g.level),
            quality: (!(carry.quality_unset && g.quality == 0.0)).then_some(g.quality),
            note: carry.note,
            enabled: g.enabled,
            enable_global1: g.enable_global1,
            enable_global2: g.enable_global2,
            count: g.count,
            stat_set: g.stat_set.clone(),
            stat_set_calcs: g.stat_set_calcs.clone(),
            skill_part: g.skill_part,
            skill_part_calcs: g.skill_part_calcs,
            skill_stage_count: g.skill_stage_count,
            skill_stage_count_calcs: g.skill_stage_count_calcs,
            skill_mine_count: g.skill_mine_count,
            skill_mine_count_calcs: g.skill_mine_count_calcs,
            skill_minion: g.skill_minion.clone(),
            skill_minion_calcs: g.skill_minion_calcs.clone(),
            skill_minion_item_set: g.skill_minion_item_set,
            skill_minion_item_set_calcs: g.skill_minion_item_set_calcs,
            skill_minion_skill: g.skill_minion_skill,
            skill_minion_skill_calcs: g.skill_minion_skill_calcs,
            skill_minion_skill_stat_set_index_lookup: lookup(&g.skill_minion_skill_stat_set_index_lookup),
            skill_minion_skill_stat_set_index_lookup_calcs: lookup(&g.skill_minion_skill_stat_set_index_lookup_calcs),
            corrupted: g.corrupted,
            corrupt_level: g.corrupt_level,
            new: false,
            gem_data: g.gem_data.map(|d| d.id.clone()),
            granted_effect: g.granted_effect.map(|e| e.id.clone()),
            color: g.color.clone(),
            err_msg: g.err_msg.clone(),
            natural_max_level: g.natural_max_level,
            req_level: g.req_level,
            req_str: g.req_str,
            req_dex: g.req_dex,
            req_int: g.req_int,
        }
    }
}

/// Replaces the live groups with the document's active skill set (after switching sets or
/// restoring an undo state) and processes them as `SkillsTab:Load` does.
pub fn load_active_set(link: &mut DocLink, calc: &CalcBuild, doc: &BuildDocument) {
    *calc.skills_tab.borrow_mut() = crate::skills_tab(&doc.skills);
    crate::process_groups(calc);
    link.relink(calc, doc);
}

/// The calculation model resolves names from the raw gem data, where the spectre and
/// companion gems still carry their `{0}` template; the Lua data is renamed on load.
fn display_name_spec(gem: &GemInstance) -> String {
    match gem.gem_data {
        Some(data) if gem.name_spec.contains("{0}") => gem_name(data).into_owned(),
        _ => gem.name_spec.clone(),
    }
}

/// `source\0slot\0skillId` as the document's key.
fn removed_key(key: &str) -> RemovedKey {
    let mut parts = key.splitn(3, '\0');
    let mut next = || parts.next().unwrap_or_default().to_string();
    RemovedKey { source: next(), slot: next(), skill_id: next() }
}
