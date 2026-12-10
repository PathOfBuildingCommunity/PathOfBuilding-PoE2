//! Helpers the table entries call: game-data lookups and the shared mod builders
//! (`explodeFunc`, `grantedExtraSkill`, `triggerExtraSkill`, `triggeredSkillVariant`, `extraSupport`).

use std::collections::HashMap;
use std::sync::OnceLock;

use pob_core::flags::ModFlag;
use pob_core::{SkillType, Value};

use crate::lua::{
    GRepl, arg, cat, combine_to_upper, eq, first_to_upper, fl, gsub, index, list, md, neg, seq,
    st, sub_str, tbl, tonumber, truthy,
};
use crate::tables::{as_value, tables};

/// `data[name]` for the constant tables dumped from Data.lua.
pub fn data_const(name: &str) -> Value {
    pob_data::global()
        .constants
        .get(name)
        .cloned()
        .unwrap_or_default()
}

/// `gemIdLookup[name]`: the granted effect id for a lower-cased gem name.
pub fn gem_id_lookup(name: impl Into<Value>) -> Value {
    let Value::Str(name) = name.into() else {
        return Value::Nil;
    };
    gem_ids()
        .active
        .get(&name)
        .map(|id| Value::from(id.as_str()))
        .unwrap_or_default()
}

/// `gemIdLookup` and `triggeredGemIdLookup`.
struct GemIds {
    active: HashMap<String, String>,
    /// Unique items' own triggered versions of skill gems, by the shared gem name.
    triggered: HashMap<String, String>,
}

/// Gems are visited in sorted id order, so a later id wins a shared name, except that
/// supports and triggered versions don't replace an active skill with the same name.
fn gem_ids() -> &'static GemIds {
    static IDS: OnceLock<GemIds> = OnceLock::new();
    IDS.get_or_init(|| {
        let data = pob_data::global();
        let mut ids = GemIds { active: HashMap::new(), triggered: HashMap::new() };
        for gem in data.gems.values() {
            let Some(effect) = data.gem_effect(gem) else {
                continue;
            };
            let name = match (&effect.base_type_name, effect.from_item) {
                (Some(base), true) => base.to_ascii_lowercase(),
                _ => live_gem_name(gem, effect).to_ascii_lowercase(),
            };
            if gem.unique_triggered {
                ids.triggered.insert(name.clone(), effect.id.clone());
            }
            if !ids.active.contains_key(&name) || !(effect.support || gem.unique_triggered) {
                ids.active.insert(name, effect.id.clone());
            }
        }
        ids
    })
}

/// The gem name as ModParser sees it. Loading `Data/Uniques/Special/Generated.lua`
/// renames the placeholder minion gems in `data.gems` before ModParser is loaded.
fn live_gem_name(gem: &pob_data::Gem, effect: &pob_data::GrantedEffect) -> String {
    const EXCLUDED: &[&str] = &["Detonate Minion", "Rhoa Mount"];
    if gem.tags.contains("support")
        || EXCLUDED.contains(&gem.name.as_str())
        || effect.hidden
        || effect.from_item
        || effect.from_tree
    {
        return gem.name.clone();
    }
    gem.name
        .replace("Spectre: {0}", "Summon Spectre")
        .replace("Companion: {0}", "Tamed Companion")
}

pub fn dmg_types() -> Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| as_value(&tables().dmg_types)).clone()
}

pub fn conqueror_list() -> Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| as_value(&tables().conquerors)).clone()
}

/// `SkillType[name]`.
pub fn skill_type_named(name: impl Into<Value>) -> Value {
    match name.into() {
        Value::Str(s) => SkillType::from_name(&s).map(st).unwrap_or_default(),
        _ => Value::Nil,
    }
}

/// `ModFlag[name]`.
pub fn mod_flag_named(name: impl Into<Value>) -> Value {
    match name.into() {
        Value::Str(s) => ModFlag::from_name(&s).map(Value::from).unwrap_or_default(),
        _ => Value::Nil,
    }
}

/// Stands in for a Lua closure stored inside a mod (radius jewel functions). The
/// closure is identified by the table key that created it and the captures it saw.
pub fn closure_descriptor(key: &str, args: &[Value]) -> Value {
    tbl! { jewelFunc = key, args = seq(args.to_vec()) }
}

/// `explodeFunc(chance, amount, type, ...)`.
pub fn explode_func(args: Vec<Value>) -> Value {
    let (chance, amount, ty) = (arg(&args, 0), arg(&args, 1), arg(&args, 2));
    let mut amount_number = tonumber(amount.clone());
    if !truthy(&amount_number) {
        amount_number = if eq(amount.clone(), "tenth") {
            Value::from(10)
        } else if eq(amount, "quarter") {
            Value::from(25)
        } else {
            Value::Bool(false)
        };
    }
    if !truthy(&amount_number) {
        return Value::Nil;
    }
    let value = tbl! { type = first_to_upper(ty), value = chance, amount = amount_number, keyOfScaledMod = "value" };
    let tags = args.into_iter().skip(3).collect();
    let explode =
        crate::create::create_mod(Value::from("ExplodeMod"), Value::from("LIST"), value, tags);
    list![explode, fl!("CanExplode")]
}

/// `parseLeechRateMod(resStr, numStr, modType, neg)`: the mod of "leech <resource> X%
/// faster/slower/more quickly/less quickly", or nil for any other resource.
pub fn parse_leech_rate_mod(res_str: Value, num_str: Value, mod_type: Value, negative: Value) -> Value {
    let num = tonumber(num_str);
    let known_resource = ["life", "mana", "energy shield"].into_iter().any(|r| eq(res_str.clone(), r));
    if !truthy(&num) || !known_resource {
        return Value::Nil;
    }
    let value = if truthy(&negative) { neg(num) } else { num };
    list![md!(cat!(combine_to_upper(res_str, Value::Nil), "LeechRate"), mod_type, value)]
}

/// `grantedExtraSkill(name, level, noSupports)`.
pub fn granted_extra_skill(name: Value, level: Value, no_supports: Value) -> Value {
    let name = gsub(name, " skill", GRepl::Str(Value::from("")));
    let id = gem_id_lookup(name);
    if !truthy(&id) {
        return Value::Nil;
    }
    list![md!(
        "ExtraSkill",
        "LIST",
        tbl! { skillId = id, level = tonumber(level), noSupports = no_supports }
    )]
}

/// `triggerExtraSkill(name, level, options)`. Without a level the skill comes from a
/// separate "Grants Skill" line and this only marks it as triggered.
pub fn trigger_extra_skill(name: Value, level: Value, options: Value) -> Value {
    let options = if truthy(&options) {
        options
    } else {
        tbl! {}
    };
    let name = gsub(name, " skill", GRepl::Str(Value::from("")));
    let id = gem_id_lookup(name);
    let mut mods = list![];
    if truthy(&id) && truthy(&level) {
        let value = tbl! {
            skillId = id.clone(),
            level = tonumber(level),
            noSupports = index(&options, "noSupports"),
            triggered = true,
            triggerChance = tonumber(index(&options, "triggerChance")),
        };
        crate::lua::push(&mut mods, md!("ExtraSkill", "LIST", value));
    } else if truthy(&id) {
        let skill_data = md!(
            "SkillData",
            "LIST",
            tbl! { key = "triggered", value = true }
        );
        crate::lua::push(
            &mut mods,
            md!(
                "ExtraSkillMod",
                "LIST",
                tbl! { mod = skill_data },
                tbl! { type = "SkillId", skillId = id.clone() }
            ),
        );
    }
    if truthy(&index(&options, "onCrit")) {
        let skill_data = md!(
            "SkillData",
            "LIST",
            tbl! { key = "triggerOnCrit", value = true }
        );
        crate::lua::push(
            &mut mods,
            md!(
                "ExtraSkillMod",
                "LIST",
                tbl! { mod = skill_data },
                tbl! { type = "SkillId", skillId = id }
            ),
        );
    }
    mods
}

/// `triggeredSkillVariant(name)`: the "Grants Skill" line on the same item resolves to the
/// skill gem, so the item swaps it for its triggered version. Without one, the Lua returns
/// `nil, name`, leaving the lower-cased skill name as the unparsed remainder.
pub fn triggered_skill_variant(name: Value) -> (Value, Option<String>) {
    let Value::Str(key) = &name else {
        return (Value::Nil, None);
    };
    let Some(variant_id) = gem_ids().triggered.get(key) else {
        return (Value::Nil, Some(key.to_string()));
    };
    let value = tbl! { skillId = gem_id_lookup(name.clone()), variantId = variant_id.as_str() };
    (list![md!("ExtraSkillVariant", "LIST", value)], None)
}

/// `extraSupport(name, level, slot)`. The Lua reads an undefined global
/// `itemSlotName`, which is always `nil`, so only the `slot` argument matters.
pub fn extra_support(name: Value, level: Value, slot: Value) -> Value {
    let mut skill_id = gem_id_lookup(name.clone());
    if !truthy(&skill_id) {
        skill_id = gem_id_lookup(gsub(
            name.clone(),
            "^increased ",
            GRepl::Str(Value::from("")),
        ));
    }
    if !truthy(&skill_id) {
        skill_id = gem_id_lookup(gsub(name, " support$", GRepl::Str(Value::from(""))));
    }
    let slot = if truthy(&slot) {
        sub_str(gsub(cat!(" ", slot), "%W%l", GRepl::Upper), 2, Value::Nil)
    } else {
        Value::from("{SlotName}")
    };
    let level = tonumber(level);
    let Value::Str(skill_id) = skill_id else {
        return Value::Nil;
    };
    let data = pob_data::global();
    let skill_name = data
        .skill(&skill_id)
        .map(|s| s.name.clone())
        .unwrap_or_default();
    let socketed = || tbl! { type = "SocketedIn", slotName = slot.clone() };
    let Some(gem) = data
        .gem_for_base_name
        .get(&format!("{skill_name} Support").to_ascii_lowercase())
        .and_then(|id| data.gem(id))
    else {
        return list![md!(
            "ExtraSupport",
            "LIST",
            tbl! { skillId = skill_id, level = level },
            socketed()
        )];
    };
    let mut mods = list![md!(
        "ExtraSupport",
        "LIST",
        tbl! { skillId = gem.granted_effect_id.as_str(), level = level.clone() },
        socketed()
    )];
    for additional in &gem.additional_granted_effects {
        let is_support = data.skill(additional).is_some_and(|s| s.support);
        let value = tbl! { skillId = additional.as_str(), level = level.clone() };
        let m = if is_support {
            md!("ExtraSupport", "LIST", value, socketed())
        } else {
            md!("ExtraSkill", "LIST", value)
        };
        crate::lua::push(&mut mods, m);
    }
    mods
}

/// `firstToUpper(name):gsub(" %l", string.upper):gsub(" ", "")`, the condition name
/// for a keystone.
pub fn keystone_condition(name: &str) -> Value {
    let spaced = gsub(first_to_upper(name), " %l", GRepl::Upper);
    cat!(
        "Condition:Have",
        gsub(spaced, " ", GRepl::Str(Value::from("")))
    )
}
