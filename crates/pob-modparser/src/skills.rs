//! Tables derived from game data: keystone lines and the active-skill name lookups,
//! plus the per-skill special lines (throwing speed, chains, extra arrows, ...).

use pob_core::flags::KeywordFlag;
use pob_core::{SkillType, Value};

use crate::lua::{GRepl, arg, gsub, list, md, tbl};
use crate::scan::{Entry, PatternList};
use crate::support::{data_const, keystone_condition};

/// Skills from older versions of the game that are no longer obtainable.
const DEPRECATED_SKILL_NAMES: &[&str] = &["Flammability"];

pub struct SkillLists {
    pub skill_names: PatternList,
    pub pre_skill_names: PatternList,
}

/// One `specialModList` entry per keystone, added before the keys are anchored.
pub fn add_keystones(special: &mut PatternList) {
    let Value::Table(keystones) = data_const("keystones") else {
        return;
    };
    for name in keystones.seq.iter().filter_map(Value::as_str) {
        let mods = list![
            md!("Keystone", "LIST", name),
            crate::lua::fl!(keystone_condition(name))
        ];
        special.set(name.to_ascii_lowercase(), mods);
    }
}

/// Builds `skillNameList` and `preSkillNameList` from the gems, and adds the
/// per-skill special lines (unanchored, as they are added after anchoring).
pub fn skill_lists(special: &mut PatternList) -> SkillLists {
    let mut skill_names = PatternList::new();
    let mut pre = PatternList::new();
    skill_names.set(" corpse cremation ", tbl! { tag = skill_tag("Cremation") });
    let data = pob_data::global();
    for gem in data.gems.values() {
        let Some(effect) = data.gem_effect(gem) else {
            continue;
        };
        let skill_name = effect
            .base_type_name
            .clone()
            .unwrap_or_else(|| effect.name.clone());
        if effect.hidden
            || effect.support
            || effect.from_item
            || DEPRECATED_SKILL_NAMES.contains(&skill_name.as_str())
        {
            continue;
        }
        let lower = skill_name.to_ascii_lowercase();
        let named = || tbl! { tag = skill_tag(&skill_name) };
        let buff_grant = || tbl! { addToSkill = skill_tag(&skill_name), tag = tbl! { type = "GlobalEffect", effectType = "Buff" } };
        skill_names.set(format!(" {lower} "), named());
        for suffix in [" ", " has ?a? ", " deals ", " damage "] {
            pre.set(format!("^{lower}{suffix}"), named());
        }
        let tags = &gem.tags;
        if tags.contains("totem") {
            pre.set(format!("^{lower} totem deals "), named());
            pre.set(format!("^{lower} totem grants "), buff_grant());
        }
        let has_buff_stat_set = effect
            .stat_sets
            .iter()
            .any(|s| s.base_flags.contains("buff"));
        if effect.has_skill_type(SkillType::Buff) || has_buff_stat_set {
            pre.set(format!("^{lower} grants "), buff_grant());
            pre.set(format!("^{lower} grants a?n? ?additional "), buff_grant());
        }
        let no_spaces = skill_name.replace(' ', "");
        if tags.contains("aura") || tags.contains("herald") {
            let affected = || tbl! { tag = tbl! { type = "Condition", var = format!("AffectedBy{no_spaces}") } };
            skill_names.set(format!("while affected by {lower}"), affected());
            skill_names.set(format!("while using {lower}"), affected());
        }
        if tags.contains("curse") {
            let cond = gsub(gsub(&*skill_name, "^%l", GRepl::Upper), " %l", GRepl::Upper);
            let cond = crate::lua::coerce_str(&cond).replace(' ', "");
            let tag = tbl! { tag = tbl! { type = "Condition", var = format!("SelfCast{cond}") } };
            skill_names.set(
                format!("if you've cast {lower} in the past (%d+) seconds"),
                tag,
            );
        }
        add_skill_specials(special, tags, &skill_name, &lower);
    }
    SkillLists {
        skill_names,
        pre_skill_names: pre,
    }
}

fn skill_tag(name: &str) -> Value {
    tbl! { type = "SkillName", skillName = name, includeTransfigured = true }
}

fn add_skill_specials(
    special: &mut PatternList,
    tags: &std::collections::BTreeSet<String>,
    name: &str,
    lower: &str,
) {
    let skill_mod = |inner: Value| {
        let name = name.to_string();
        md!(
            "ExtraSkillMod",
            "LIST",
            tbl! { mod = inner },
            skill_tag(&name)
        )
    };
    let num_entry = |build: fn(Value) -> Value| {
        let name = name.to_string();
        Entry::func(move |a| {
            list![md!(
                "ExtraSkillMod",
                "LIST",
                tbl! { mod = build(arg(a, 0)) },
                skill_tag(&name)
            )]
        })
    };
    if tags.contains("mine") {
        special.set(
            format!("^{lower} has (%d+)%% increased throwing speed"),
            num_entry(|n| md!("MineLayingSpeed", "INC", n)),
        );
    }
    if tags.contains("trap") {
        special.set(
            format!("(%d+)%% increased {lower} throwing speed"),
            num_entry(|n| md!("TrapThrowingSpeed", "INC", n)),
        );
    }
    if tags.contains("chaining") {
        special.set(
            format!("^{lower} chains an additional time"),
            list![skill_mod(md!("ChainCountMax", "BASE", 1))],
        );
        special.set(
            format!("^{lower} chains an additional (%d+) times"),
            num_entry(|n| md!("ChainCountMax", "BASE", n)),
        );
        special.set(
            format!("^{lower} chains (%d+) additional times"),
            num_entry(|n| md!("ChainCountMax", "BASE", n)),
        );
    }
    if tags.contains("bow") {
        special.set(
            format!("^{lower} fires an additional arrow"),
            num_entry(|_| {
                md!(
                    "ProjectileCount",
                    "BASE",
                    1,
                    Value::Nil,
                    0,
                    KeywordFlag::Arrow
                )
            }),
        );
        special.set(
            format!("^{lower} fires (%d+) additional arrows?"),
            num_entry(|n| {
                md!(
                    "ProjectileCount",
                    "BASE",
                    n,
                    Value::Nil,
                    0,
                    KeywordFlag::Arrow
                )
            }),
        );
    }
    if tags.contains("projectile") {
        let tag = skill_tag(name);
        special.set(
            format!("^{lower} pierces an additional target"),
            list![md!("PierceCount", "BASE", 1, tag)],
        );
        let name = name.to_string();
        special.set(
            format!("^{lower} pierces (%d+) additional targets?"),
            Entry::func(move |a| list![md!("PierceCount", "BASE", arg(a, 0), skill_tag(&name))]),
        );
    }
    if tags.contains("bow") || tags.contains("projectile") {
        special.set(
            format!("^{lower} fires an additional projectile"),
            list![skill_mod(md!("ProjectileCount", "BASE", 1))],
        );
        special.set(
            format!("^{lower} fires (%d+) additional projectiles"),
            num_entry(|n| md!("ProjectileCount", "BASE", n)),
        );
        special.set(
            format!("^{lower} fires (%d+) additional shard projectiles"),
            num_entry(|n| md!("ProjectileCount", "BASE", n)),
        );
    }
}
