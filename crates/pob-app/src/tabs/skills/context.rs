//! Tooltip inputs taken from the live build: the gem instances and the build values the
//! gem tooltip reads, and the stat comparison context.

use std::rc::Rc;

use pob_calc::calcs::{build_active_skill, cache_skill_uuid, cached_data};
use pob_calc::model::{GemInstance, GroupRef, Mode, SkillEffect};
use pob_core::ModType;

use super::gem_tooltip::{DisplayEffect, GemMinion, TipOptions, TooltipContext, TooltipGem, gem_tooltip};
use super::tooltip::Tip;
use crate::build::state::BuildState;
use crate::settings::Settings;
use crate::stats::CompareContext;

pub fn tooltip_context(build: &BuildState, settings: &Settings) -> TooltipContext {
    let output = &build.stats.player.output;
    let num = |k: &str| output.get(k).and_then(pob_core::Value::as_num).unwrap_or(0.0);
    let db = build.env.as_ref().map(|env| env.player.mod_db());
    let flag = |name: &str| db.as_ref().is_some_and(|db| db.flag(None, &[name]));
    let omni = flag("OmniscienceRequirements")
        .then(|| (db.as_ref().map_or(0.0, |db| db.sum(ModType::Inc, None, &["OmniAttributeRequirements"])), num("Omni")));
    TooltipContext {
        gemling_quality: flag("GemlingQuality"),
        character_level: build.doc.build.character_level,
        attributes: [num("Str"), num("Dex"), num("Int")],
        omni,
        show_flavour_text: settings.show_flavour_text,
        not_supported_mod_tooltips: settings.not_supported_mod_tooltips,
    }
}

/// `EnsureSocketGroupDisplaySkills`: the calculation leaves a default attack group's
/// skills unbuilt until something shows them.
pub fn ensure_display_skills(build: &BuildState, group: &GroupRef) {
    if group.borrow().source.as_deref() != Some("Default Attack") {
        return;
    }
    let Some(env) = &build.env else { return };
    for skill in env.player.active_skills() {
        let ours = skill.socket_group.as_ref().is_some_and(|g| Rc::ptr_eq(g, group));
        if ours && cached_data(Mode::Main, &cache_skill_uuid(&skill, env)).is_none() {
            build_active_skill(env, Mode::Main, &skill, None, &[]);
        }
    }
}

/// The tooltip of a skill an item grants: the skill's gem at the item's level, without
/// quality, with its quality effects as ranges, 450 wide as the item's child tooltips are.
pub fn item_skill_tooltip(build: &BuildState, settings: &Settings, skill_id: &str, level: f64) -> Option<Tip> {
    let data = pob_data::global();
    data.skill(skill_id)?;
    let gem = data.gem(data.gem_for_skill.get(skill_id)?)?;
    let tooltip_gem = TooltipGem { gem, level, quality: 0.0, corrupted: false, corrupt_level: 0.0, note: None, display: None, minion: None };
    let mut tip = gem_tooltip(&tooltip_context(build, settings), &tooltip_gem, TipOptions { quality_range: true, ..Default::default() });
    tip.max_width = Some(450.0);
    Some(tip)
}

/// `PassiveTreeView.skillTooltip`: the gem tooltip of a skill a passive node grants
/// (`ExtraSkill`), with level 1-20 value ranges and the 0-20% quality effects.
pub fn node_skill_tooltip(build: &BuildState, settings: &Settings, skill_id: &str) -> Option<Tip> {
    let data = pob_data::global();
    let gem = data.gem(data.gem_for_skill.get(skill_id)?)?;
    let tooltip_gem = TooltipGem { gem, level: 1.0, quality: 0.0, corrupted: false, corrupt_level: 0.0, note: None, display: None, minion: None };
    Some(gem_tooltip(&tooltip_context(build, settings), &tooltip_gem, TipOptions { quality_range: true, level_range: true, ..Default::default() }))
}

/// A slot's gem for its tooltip, with what the calculation made of it.
pub fn tooltip_gem(gem: &GemInstance, note: Option<String>) -> Option<TooltipGem> {
    Some(TooltipGem {
        gem: gem.gem_data?,
        level: gem.level,
        quality: gem.quality,
        corrupted: gem.corrupted,
        corrupt_level: gem.corrupt_level,
        note,
        display: gem.display_effect().map(|d| display_effect(&d)),
        minion: gem.skill_minion.clone().map(|id| GemMinion { id, name_spec: gem.name_spec.clone() }),
    })
}

fn display_effect(effect: &SkillEffect) -> DisplayEffect {
    let mut levels = 0.0;
    let mut quality = 0.0;
    for prop in effect.gem_property_info.borrow().iter().flatten() {
        let Some(value) = prop.value.get("value").as_num() else { continue };
        match prop.value.get("key").as_str() {
            Some("level") => levels += value,
            Some("quality") => quality += value,
            _ => {}
        }
    }
    DisplayEffect {
        level: effect.level(),
        quality: effect.quality(),
        corrupted: effect.corrupted,
        corrupt_level: effect.corrupt_level,
        actor_level: effect.actor_level.get(),
        global_levels: levels,
        global_quality: quality,
        gem_type: effect.gem_data.map(|g| g.gem_type.clone()),
    }
}

/// The gem a dropdown entry would add (`GemSelectControl:Draw`'s hover instance).
pub fn candidate_gem(build: &mut BuildState, gem: &'static pob_data::Gem) -> TooltipGem {
    let character_level = build.doc.build.character_level;
    let level = build.doc.skills.process_gem_level(Some(gem), character_level);
    let (corrupted, corrupt_level) = (build.doc.skills.default_corruption_state, build.doc.skills.default_corruption_level);
    TooltipGem {
        gem,
        level,
        quality: build.doc.skills.default_gem_quality,
        corrupted,
        corrupt_level,
        note: None,
        display: None,
        minion: None,
    }
}

pub fn compare_context<'a>(build: &'a BuildState, settings: &'a Settings) -> CompareContext<'a> {
    CompareContext {
        player_flags: &build.stats.player.skill_flags,
        minion_flags: build.stats.minion.as_ref().map(|m| &m.skill_flags),
        fmt: &settings.number_format,
    }
}
