//! `skillsTab:ProcessSocketGroup` for the calculation model, and the granted skill
//! level helpers of `CalcSetup.lua`.

use pob_data::{Gem, GrantedEffect};

use crate::calc_tools::{self, gem_stat_requirement, validate_gem_level};
use crate::model::{CalcBuild, GemInstance, SocketGroup};
use crate::mod_store::StoreRef;

/// `skillsTab:ProcessSocketGroup(group)`: resolves each gem by gem id or skill id and
/// normalises the weapon sets the group applies to. Gems known only by name must be
/// resolved before they reach the calculations.
pub fn process_socket_group(build: &CalcBuild, group: &mut SocketGroup) {
    for gem in &group.gem_list {
        process_gem(&mut gem.borrow_mut());
    }
    let locked = group.source_item.is_some() || group.source.as_deref() == Some("Default Attack");
    let locked_set = locked
        .then(|| group.slot.as_deref().and_then(|slot| build.items_tab.slot(slot)).and_then(|slot| slot.weapon_set))
        .flatten();
    match locked_set {
        Some(set) => {
            group.set1 = set != 2;
            group.set2 = set != 1;
        }
        None => {
            group.set1 = group.forced_both || group.set1;
            group.set2 = group.forced_both || group.set2;
        }
    }
    if !group.set1 && !group.set2 {
        group.set1 = true;
        group.set2 = true;
    }
}

fn process_gem(gem: &mut GemInstance) {
    let data = pob_data::global();
    let prev_default_level = gem.gem_data.map(|g| g.natural_max_level);
    gem.gem_data = None;
    gem.granted_effect = None;
    if let Some(gem_id) = gem.gem_id.clone() {
        gem.err_msg = None;
        if let Some(gem_data) = data.gems.get(&gem_id) {
            gem.gem_data = Some(gem_data);
            if !gem.name_spec.starts_with("Companion:") && !gem.name_spec.starts_with("Spectre:") {
                gem.name_spec = gem_data.name.clone();
            }
            gem.skill_id = Some(gem_data.granted_effect_id.clone());
        }
    } else if let Some(skill_id) = gem.skill_id.clone() {
        gem.err_msg = None;
        match data.gem_for_skill.get(&skill_id).filter(|_| data.skills.contains_key(&skill_id)) {
            Some(gem_id) => {
                gem.gem_data = data.gems.get(gem_id);
                gem.name_spec = data.gems[gem_id].name.clone();
            }
            None => gem.granted_effect = data.skills.get(&skill_id),
        }
    }
    if gem.gem_data.and_then(|g| data.gem_effect(g)).is_some_and(|e| e.hide_from_side_bar) {
        gem.err_msg = Some(format!("{} cannot be used as an active skill", gem.name_spec));
        gem.gem_data = None;
    }
    let Some(effect) = gem.effect() else { return };
    if let (Some(prev), Some(g)) = (prev_default_level, gem.gem_data) {
        if g.natural_max_level != prev {
            gem.level = g.natural_max_level;
            gem.natural_max_level = Some(gem.level);
        }
    }
    gem.level = validate_gem_level(effect, gem.level, gem.gem_data);
    let Some(g) = gem.gem_data else { return };
    let req_level = effect.levels.get(&(gem.level as u32)).map_or(0.0, |l| l.level_requirement);
    gem.req_level = Some(req_level);
    gem.req_str = Some(gem_stat_requirement(req_level, g.req_str, effect.support));
    gem.req_dex = Some(gem_stat_requirement(req_level, g.req_dex, effect.support));
    gem.req_int = Some(gem_stat_requirement(req_level, g.req_int, effect.support));
}

/// `getGrantedSkillLevel(gemData, maxLevel, characterLevel, modDB)`: the highest level
/// the character meets the level (and, with a mod database, attribute) requirements for.
pub fn granted_skill_level(gem: &Gem, max_level: f64, character_level: f64, mod_db: Option<&StoreRef>) -> f64 {
    let Some(effect) = pob_data::global().gem_effect(gem) else { return 1.0 };
    let attributes = mod_db.map(|db| {
        let attr = |name: &str| pob_core::common::round(calc_tools::val(db, name, None)).max(0.0);
        (attr("Str"), attr("Dex"), attr("Int"))
    });
    let mut level = max_level;
    while level >= 1.0 {
        let requirement = calc_tools::level_key(level).and_then(|l| effect.levels.get(&l)).map(|l| l.level_requirement);
        if let Some(req) = requirement.filter(|r| *r <= character_level) {
            let meets = attributes.is_none_or(|(s, d, i)| {
                gem_stat_requirement(req, gem.req_str, false) <= s
                    && gem_stat_requirement(req, gem.req_dex, false) <= d
                    && gem_stat_requirement(req, gem.req_int, false) <= i
            });
            if meets {
                return level;
            }
        }
        level -= 1.0;
    }
    effect.levels.keys().next().map_or(1.0, |l| f64::from(*l))
}

/// `getNormalizedSkillLevel(grantedSkill)`.
pub fn normalized_skill_level(effect: &GrantedEffect, level: f64) -> f64 {
    validate_gem_level(effect, level, None)
}
