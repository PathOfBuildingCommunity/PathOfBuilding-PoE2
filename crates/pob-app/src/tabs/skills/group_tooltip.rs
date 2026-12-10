//! `SkillsTab:AddSocketGroupTooltip`: a group's active skills with the gems applied to
//! each, then the gems that apply to none and why.

use std::rc::Rc;

use pob_calc::model::{GemInstance, GemRef, SkillEffect, SocketGroup};
use pob_core::lua_fmt::num_to_string;

use super::tooltip::Tip;
use crate::build::state::BuildState;
use crate::format::{ColorCode, color_code};

/// Each `explodeSources` entry as `colorCodes[rarity or "NORMAL"] .. (name or dn)`, read
/// from the group's gem for that source.
pub fn explode_source_names(group: &SocketGroup) -> Vec<String> {
    group
        .explode_sources
        .iter()
        .map(|key| {
            let source = group.gem_list.iter().find_map(|gem| gem.borrow().explode_source.clone().filter(|s| &s.key == key));
            let Some(source) = source else { return format!("{}???", ColorCode::Normal.escape()) };
            let rarity = source.rarity.as_deref().map(str::to_uppercase);
            let color = rarity.as_deref().and_then(color_code).unwrap_or(ColorCode::Normal.escape());
            format!("{color}{}", source.name)
        })
        .collect()
}

pub fn group_tooltip(build: &BuildState, group: &SocketGroup) -> Tip {
    let mut t = Tip::default();
    if !group.explode_sources.is_empty() {
        for source in explode_source_names(group) {
            t.line(18.0, format!("^7Source: {source}"));
        }
        return t;
    }
    if let Some(item) = &group.source_item {
        let color = color_code(&item.rarity.to_uppercase()).unwrap_or(ColorCode::Normal.escape());
        t.line(18.0, format!("^7Source: {color}{}", item.name));
        t.sep(10.0);
    } else if let Some(node) = group.source_node.and_then(|id| build.spec().node(id).map(|n| n.dn().to_string())) {
        t.line(18.0, format!("^7Source: {}{node}", ColorCode::Normal.escape()));
        t.sep(10.0);
    }
    let mut shown: Vec<GemRef> = Vec::new();
    let skills: Vec<_> = group.display_skill_list.iter().flatten().filter_map(|w| w.upgrade()).collect();
    for (i, skill) in skills.iter().enumerate() {
        let index = i + 1;
        if index > 1 {
            t.sep(10.0);
        }
        t.line(16.0, format!("^7Active Skill #{index}:"));
        for effect in skill.effect_list.borrow().iter() {
            t.line(20.0, effect_line(effect));
            if let Some(src) = &effect.src_instance {
                shown.push(src.clone());
            }
        }
        let minion_skill = skill.minion.borrow().as_ref().and_then(|m| m.main_skill());
        if let Some(minion_skill) = minion_skill {
            t.sep(10.0);
            t.line(16.0, format!("^7Active Skill #{index}'s Main Minion Skill:"));
            let effect = minion_skill.effect_list.borrow().first().cloned();
            if let Some(effect) = effect {
                let color = skill_color(effect.granted_effect.color).unwrap_or(ColorCode::Normal.escape());
                t.line(20.0, format!("{color}{} ^7{}/{}", effect.granted_effect.name, int(effect.level()), int(effect.quality())));
                if let Some(src) = &effect.src_instance {
                    shown.push(src.clone());
                }
            }
        }
    }
    let gems = group.display_gem_list.as_ref().unwrap_or(&group.gem_list);
    let mut header = true;
    for gem in gems {
        if shown.iter().any(|s| Rc::ptr_eq(s, gem)) {
            continue;
        }
        if header {
            header = false;
            t.sep(10.0);
            t.line(16.0, "^7Inactive Gems:");
        }
        t.line(20.0, inactive_line(group, &gem.borrow(), !skills.is_empty()));
    }
    t
}

/// `"%s%s ^7%d%s/%d%s%s"`: name, level and quality with their bonuses, and corruption.
fn effect_line(effect: &SkillEffect) -> String {
    let color = skill_color(effect.granted_effect.color.or_else(|| effect.gem_data.and_then(|g| gem_color(g)))).unwrap_or(ColorCode::Normal.escape());
    let src = effect.src_instance.as_ref().map(|s| s.borrow().clone());
    let name = src.as_ref().map_or_else(|| effect.granted_effect.name.clone(), |s| s.name_spec.clone());
    let base_level = src.as_ref().map_or(effect.level(), |s| s.level);
    let base_quality = src.as_ref().map_or(effect.quality(), |s| s.quality);
    let magic = ColorCode::Magic.escape();
    let level_bonus = if src.is_some() && effect.level() > base_level {
        format!("{magic}+{}^7", num_to_string(effect.level() - base_level))
    } else {
        String::new()
    };
    let quality_bonus = if src.is_some() && effect.quality() > base_quality {
        format!("{magic}+{}^7", num_to_string(effect.quality() - base_quality))
    } else {
        String::new()
    };
    let corrupt = src.as_ref().filter(|s| s.corrupted).map_or_else(String::new, |s| {
        let level = if s.corrupt_level == 0.0 {
            String::new()
        } else {
            format!("{}{}", if s.corrupt_level > 0.0 { "+" } else { "" }, num_to_string(s.corrupt_level))
        };
        format!("{} C{level}", ColorCode::Negative.escape())
    });
    format!("{color}{name} ^7{}{level_bonus}/{}{quality_bonus}{corrupt}", int(base_level), int(base_quality))
}

/// An inactive gem and the reason it applies to nothing.
fn inactive_line(group: &SocketGroup, gem: &GemInstance, has_skills: bool) -> String {
    let display = gem.display_effect();
    let effect = gem.effect();
    let reason = match effect {
        None => "(Unsupported)",
        Some(_) if !gem.enabled => "(Disabled)",
        Some(_) if !group.enabled => "",
        Some(e) if e.support => match &display {
            Some(d) if d.superseded.get() => "(Superseded)",
            _ if has_skills && display.as_ref().is_none_or(|d| d.is_supporting.as_ref().is_none_or(|s| s.borrow().is_empty())) => {
                "(Cannot apply to any of the active skills)"
            }
            _ => "",
        },
        Some(_) => "",
    };
    let name = gem
        .granted_effect
        .map(|e| e.name.clone())
        .or_else(|| gem.gem_data.map(|g| pob_build::skills::gem_name(g).into_owned()))
        .unwrap_or_else(|| gem.name_spec.clone());
    let (level, quality) = display.as_ref().map_or((gem.level, gem.quality), |d| (d.level(), d.quality()));
    let magic = ColorCode::Magic.escape();
    let level_bonus = if level > gem.level { format!("{magic}+{}^7", num_to_string(level - gem.level)) } else { String::new() };
    let quality_bonus =
        if quality > gem.quality { format!("{magic}+{}^7", num_to_string(quality - gem.quality)) } else { String::new() };
    let shown_level = display.as_ref().and_then(|d| d.src_instance.as_ref().map(|s| s.borrow().level)).unwrap_or(level);
    let shown_quality = display.as_ref().and_then(|d| d.src_instance.as_ref().map(|s| s.borrow().quality)).unwrap_or(quality);
    format!("{}{name} ^7{}{level_bonus}/{}{quality_bonus} {reason}", gem.color, int(shown_level), int(shown_quality))
}

/// `data.skillColorMap`.
fn skill_color(color: Option<u8>) -> Option<&'static str> {
    Some(match color? {
        1 => ColorCode::Strength.escape(),
        2 => ColorCode::Dexterity.escape(),
        3 => ColorCode::Intelligence.escape(),
        4 => ColorCode::Normal.escape(),
        _ => return None,
    })
}

fn gem_color(gem: &pob_data::Gem) -> Option<u8> {
    pob_data::global().gem_effect(gem).and_then(|e| e.color)
}

fn int(v: f64) -> String {
    num_to_string(v.trunc())
}
