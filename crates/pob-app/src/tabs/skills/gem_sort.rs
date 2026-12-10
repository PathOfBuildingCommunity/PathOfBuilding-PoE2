//! `GemSelectControl:UpdateSortCache` and `DPSBuilder`: which supports apply to the
//! group's active skills, and the DPS of the build with each candidate gem in the slot.
//! The DPS pass runs a calculation per gem, so it is spread over frames.

use std::rc::Rc;
use std::time::{Duration, Instant};

use pob_calc::calc_tools::can_granted_effect_support_active_skill;
use pob_calc::calcs::MiscCalculator;
use pob_calc::model::{GemInstance, GroupRef, Output, OutputRef, Override};
use pob_core::Table;
use pob_data::Gem;

use super::gem_search::SortKeys;
use crate::build::state::{BuildState, guarded, snapshot};

const BETTER: &str = "^x228866";
const WORSE: &str = "^xFF4422";
const SAME: &str = "^xFFFF66";

/// The settings a sort was made for; any change rebuilds it.
#[derive(Clone, Debug, PartialEq)]
pub struct SortSettings {
    pub revision: u64,
    pub group: *const std::cell::RefCell<pob_calc::model::SocketGroup>,
    pub slot: usize,
    pub gem: Option<*const std::cell::RefCell<GemInstance>>,
    pub default_level: String,
    pub character_level: f64,
    pub default_quality: f64,
    pub field: String,
    pub support_types: String,
    pub legacy: bool,
    pub only_tag: Option<String>,
}

pub struct SortCache {
    pub settings: SortSettings,
    pub gems: Vec<&'static Gem>,
    pub keys: SortKeys,
    /// `dpsColor`: how a computed gem compares with the current build.
    pub colors: std::collections::HashMap<String, &'static str>,
    pending: Vec<&'static Gem>,
    done: usize,
    base_dps: f64,
    misc: Option<MiscCalculator>,
    /// Bumped whenever DPS values arrive, so the shown list can be re-sorted.
    pub version: u64,
}

impl SortCache {
    pub fn new(build: &BuildState, settings: SortSettings, gems: Vec<&'static Gem>, group: &GroupRef) -> Self {
        let can_support = can_support(build, group, &gems);
        let pending = gems
            .iter()
            .filter(|g| {
                can_support.contains(&g.id)
                    || pob_data::global().gem_effect(g).is_some_and(|e| e.has_global_effect && !e.support)
            })
            .copied()
            .collect();
        let sort_by_dps = build.doc.skills.sort_gems_by_dps;
        Self {
            settings,
            gems,
            keys: SortKeys { can_support, dps: Default::default(), sort_by_dps },
            colors: Default::default(),
            pending,
            done: 0,
            base_dps: 0.0,
            misc: None,
            version: 0,
        }
    }

    pub fn is_done(&self) -> bool {
        self.done >= self.pending.len()
    }

    #[cfg(test)]
    pub(super) fn pending(&self) -> &[&'static Gem] {
        &self.pending
    }

    #[cfg(test)]
    pub(super) fn base_dps(&self) -> f64 {
        self.base_dps
    }

    /// The share of gems computed, for the "Sorting n%" note.
    pub fn progress(&self) -> usize {
        if self.pending.is_empty() { 100 } else { self.done * 100 / self.pending.len() }
    }

    /// Computes DPS values until `budget` runs out. Returns whether any value changed.
    pub fn step(&mut self, build: &mut BuildState, group: &GroupRef, budget: Duration) -> bool {
        if self.is_done() {
            return false;
        }
        let start = Instant::now();
        if self.misc.is_none() {
            let calc = build.calc.clone();
            let Ok(misc) = guarded(|| MiscCalculator::new(&calc)) else {
                self.done = self.pending.len();
                return false;
            };
            self.base_dps = dps_of(&misc.base_output.borrow(), &self.settings.field);
            for gem in &self.gems {
                self.keys.dps.insert(gem.id.clone(), self.base_dps);
            }
            self.misc = Some(misc);
        }
        let use_full_dps = self.settings.field == "FullDPS";
        while !self.is_done() && start.elapsed() < budget {
            let gem = self.pending[self.done];
            self.done += 1;
            let Some(misc) = &self.misc else { break };
            let Some(output) = calc_with_gem(build, misc, group, self.settings.slot, gem, use_full_dps) else { continue };
            let dps = dps_of(&output.borrow(), &self.settings.field);
            self.keys.dps.insert(gem.id.clone(), dps);
            let color = if dps > self.base_dps {
                BETTER
            } else if dps < self.base_dps {
                WORSE
            } else {
                SAME
            };
            self.colors.insert(gem.id.clone(), color);
        }
        self.version += 1;
        true
    }

    /// The hover comparison of the gem select: the base output and the output with `gem`
    /// in the slot.
    pub fn compare(&self, build: &mut BuildState, group: &GroupRef, gem: &'static Gem) -> Option<(Table, Table)> {
        let misc = self.misc.as_ref()?;
        let output = calc_with_gem(build, misc, group, self.settings.slot, gem, self.settings.field == "FullDPS")?;
        let compare = snapshot(&output.borrow());
        Some((snapshot(&misc.base_output.borrow()), compare))
    }
}

/// `calcLib.canGrantedEffectSupportActiveSkill` against the group's active skills, or,
/// for a group without any, the item skills granted in the same slot.
fn can_support(build: &BuildState, group: &GroupRef, gems: &[&'static Gem]) -> std::collections::HashSet<String> {
    let data = pob_data::global();
    let display_skills = |g: &GroupRef| -> Vec<Rc<pob_calc::model::ActiveSkill>> {
        g.borrow().display_skill_list.iter().flatten().filter_map(|w| w.upgrade()).collect()
    };
    let mut skills = display_skills(group);
    if skills.is_empty() {
        let slot = group.borrow().slot.clone();
        if let Some(slot) = slot {
            let cross_linked: Vec<String> = build
                .env
                .as_ref()
                .and_then(|env| env.cross_linked_support_groups.borrow().get(&slot.replace(" Swap", "")).cloned())
                .unwrap_or_default();
            for other in build.calc.socket_groups() {
                let other_skills = display_skills(&other);
                let (matching, cross) = {
                    let o = other.borrow();
                    let other_slot = o.slot.as_deref().map(|s| s.replace(" Swap", ""));
                    let matching = o.source.is_some() && o.slot.as_deref() == Some(slot.as_str());
                    (matching, other_slot.is_some_and(|s| cross_linked.contains(&s)))
                };
                if matching {
                    skills.extend(other_skills.iter().cloned());
                }
                // `crossLinkedSupportGroups`: supports in this slot also apply to skills of the linked slots' items.
                if cross {
                    skills.extend(other_skills);
                }
            }
        }
    }
    gems.iter()
        .filter(|gem| {
            data.gem_effect(gem)
                .is_some_and(|effect| effect.support && skills.iter().any(|s| can_granted_effect_support_active_skill(effect, s)))
        })
        .map(|gem| gem.id.clone())
        .collect()
}

/// `CalcOutputWithThisGem`: the sort value with `gem` in the slot, put back afterwards.
fn calc_with_gem(
    build: &mut BuildState,
    misc: &MiscCalculator,
    group: &GroupRef,
    slot: usize,
    gem: &'static Gem,
    use_full_dps: bool,
) -> Option<OutputRef> {
    let existing = group.borrow().gem_list.get(slot).cloned();
    let (corrupted, corrupt_level) = (build.doc.skills.default_corruption_state, build.doc.skills.default_corruption_level);
    let character_level = build.doc.build.character_level;
    let level = build.doc.skills.process_gem_level(Some(gem), character_level);
    let restore = match &existing {
        Some(instance) => {
            let mut g = instance.borrow_mut();
            let old = (g.gem_data, g.level, g.display_effect.take());
            g.gem_data = Some(gem);
            g.level = level;
            Some(old)
        }
        None => {
            let instance = GemInstance {
                level,
                quality: build.doc.skills.default_gem_quality,
                count: 1.0,
                enabled: true,
                enable_global1: true,
                enable_global2: true,
                gem_id: Some(gem.id.clone()),
                name_spec: gem.name.clone(),
                skill_id: Some(gem.granted_effect_id.clone()),
                corrupted,
                corrupt_level,
                gem_data: Some(gem),
                ..Default::default()
            };
            group.borrow_mut().gem_list.push(Rc::new(std::cell::RefCell::new(instance)));
            None
        }
    };
    let output = guarded(|| misc.calc(&Override::default(), Some(use_full_dps)));
    match (existing, restore) {
        (Some(instance), Some((data, level, display))) => {
            let mut g = instance.borrow_mut();
            g.gem_data = data;
            g.level = level;
            g.display_effect = display;
        }
        _ => {
            group.borrow_mut().gem_list.pop();
        }
    }
    output.ok()
}

/// The sort value of an output: Full DPS when sorting by it, else a minion's combined DPS,
/// else the chosen field.
pub fn dps_of(output: &Output, field: &str) -> f64 {
    if field == "FullDPS"
        && let Some(v) = output.get(field)
    {
        return v;
    }
    if let Some(v) = output.child("Minion").and_then(|m| m.borrow().get("CombinedDPS")) {
        return v;
    }
    output.get(field).unwrap_or(0.0)
}
