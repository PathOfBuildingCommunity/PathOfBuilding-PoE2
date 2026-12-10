//! Weapon compatibility, totem base stats and empowerment helpers of `buildActiveSkillModList`.

use std::collections::BTreeSet;
use std::rc::Rc;

use pob_core::{ModFlag, ModFlags, ModTag, SkillType, TagType, Table, match_keyword_flags};

use crate::model::{ActiveSkill, TableExt, TotemBase};

/// `data.weaponTypeInfo[type]`.
#[derive(Clone, Copy, Debug)]
pub struct WeaponTypeInfo {
    pub flag: ModFlags,
    pub melee: bool,
    pub one_hand: bool,
}

pub fn weapon_type_info(ty: &str) -> Option<WeaponTypeInfo> {
    let info = pob_data::global().constant("weaponTypeInfo").get(ty);
    if info.is_nil() {
        return None;
    }
    let flag_name = info.get("flag").as_str().unwrap_or("");
    Some(WeaponTypeInfo {
        flag: ModFlag::from_name(flag_name).unwrap_or(0),
        melee: info.get("melee").truthy(),
        one_hand: info.get("oneHand").truthy(),
    })
}

/// `getWeaponFlags(env, weaponData, weaponTypes, gemTags)`: the weapon's mod flags if the
/// skill can use it, and the weapon's type info.
pub fn get_weapon_flags(
    weapon_data: &Table,
    weapon_types: &[&BTreeSet<String>],
    gem_tags: Option<&BTreeSet<String>>,
) -> (Option<ModFlags>, Option<WeaponTypeInfo>) {
    let ty = weapon_data.opt_str("type").unwrap_or("");
    let Some(info) = weapon_type_info(ty) else { return (None, None) };
    if let (Some(tag), Some(tags)) = (weapon_data.opt_str("cannotUseGemTag"), gem_tags) {
        if tags.contains(tag) {
            return (None, Some(info));
        }
    }
    let counts_as_all_1h = weapon_data.flag("countsAsAll1H");
    for types in weapon_types {
        let one_handed = ["Claw", "Dagger", "One Hand Axe", "One Hand Mace", "One Hand Sword", "Spear"].iter().any(|t| types.contains(*t));
        if !types.contains(ty)
            && (!counts_as_all_1h || !one_handed)
            && !(weapon_data.has("asThoughUsing") && as_though_weapon_types(weapon_data, weapon_types))
        {
            return (None, Some(info));
        }
    }
    let mut flags = info.flag;
    if counts_as_all_1h {
        flags = ModFlag::Axe | ModFlag::Claw | ModFlag::Dagger | ModFlag::Mace | ModFlag::Sword | ModFlag::Spear;
    }
    if ty != "None" {
        flags |= ModFlag::Weapon;
        flags |= if info.one_hand { ModFlag::Weapon1H } else { ModFlag::Weapon2H };
        flags |= if info.melee { ModFlag::WeaponMelee } else { ModFlag::WeaponRanged };
    }
    (Some(flags), Some(info))
}

/// `checkAsThoughWeaponTypes`: whether an "as though using" weapon type is allowed.
fn as_though_weapon_types(weapon_data: &Table, weapon_types: &[&BTreeSet<String>]) -> bool {
    let Some(using) = weapon_data.value("asThoughUsing").as_table() else { return false };
    using.map.iter().any(|(key, value)| value.truthy() && weapon_types.iter().any(|types| types.contains(key)))
}

/// `getTotemBaseStats(activeSkill)`.
pub fn totem_base_stats(skill: &ActiveSkill) -> TotemBaseStats {
    let effect = &skill.active_effect;
    let data = pob_data::global();
    let mut base = TotemBaseStats::default();
    if skill.has_type(SkillType::SummonsTotem) {
        base.granted_effect = Some(effect.granted_effect);
        base.gem_data = effect.gem_data;
        base.skill_level = Some(effect.level());
        return base;
    }
    if !skill.has_type(SkillType::UsedByTotem) {
        return base;
    }
    if effect.granted_effect.skill_types.contains(&SkillType::UsedByTotem) {
        base.granted_effect = effect.gem_data.and_then(|g| data.gem_effect(g));
        base.gem_data = effect.gem_data;
        base.skill_level = Some(effect.level());
        return base;
    }
    for support in &skill.support_list {
        let supporting = effect.src_instance.as_ref().is_some_and(|src| support.is_supporting(src));
        if !support.superseded.get() && supporting && support.granted_effect.add_skill_types.contains(&SkillType::UsedByTotem) {
            base.granted_effect = support.gem_data.and_then(|g| data.gem_effect(g));
            base.gem_data = support.gem_data;
        }
        if base.gem_data.is_some() || base.granted_effect.is_some() {
            base.skill_level = Some(support.level());
            break;
        }
    }
    base
}

/// The table `getTotemBaseStats` returns; complete only when both effect and gem are known.
#[derive(Clone, Copy, Debug, Default)]
pub struct TotemBaseStats {
    pub granted_effect: Option<&'static pob_data::GrantedEffect>,
    pub gem_data: Option<&'static pob_data::Gem>,
    pub skill_level: Option<f64>,
}

impl TotemBaseStats {
    pub fn complete(&self) -> Option<TotemBase> {
        Some(TotemBase { granted_effect: self.granted_effect?, gem_data: self.gem_data?, skill_level: self.skill_level })
    }
}

/// `applyExtraEmpowerMods(activeSkill)`: copies `ExtraEmpowerMod` mods matching the
/// `Empowered` mod's flags, with the empowering mod's tags appended.
pub fn apply_extra_empower_mods(skill: &ActiveSkill) {
    let mod_list = skill.skill_mod_list();
    let Some(empowered) = mod_list.mods().into_iter().find(|m| m.name == "Empowered") else { return };
    let cfg = skill.skill_cfg().clone();
    for value in mod_list.list(Some(&cfg), &["ExtraEmpowerMod"]) {
        let Some(m) = value.get("mod").as_mod() else { continue };
        if m.flags & empowered.flags != m.flags || !match_keyword_flags(empowered.flags, m.keyword_flags) {
            continue;
        }
        let mut new_mod = m.clone();
        for tag in &empowered.tags {
            let mut tag: ModTag = tag.clone();
            if tag.ty == TagType::GlobalEffect {
                tag.set("unscalable", value.get("unscalable").clone());
            }
            new_mod.tags.push(tag);
        }
        mod_list.add_mod(Rc::new(new_mod));
    }
}
