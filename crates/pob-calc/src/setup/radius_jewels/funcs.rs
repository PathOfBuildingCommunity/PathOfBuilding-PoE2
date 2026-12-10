//! The bodies of the radius jewel closures. `node` is `None` when the jewel is
//! finalised after every node has been processed.

use std::cell::RefCell;
use std::collections::HashMap;

use pob_core::flags::ModFlag;
use pob_core::{Mod, ModTag, ModType, TagType, Table, Value, tag};
use pob_modparser::{AlsoGrant, Conversion, PerStat, RadiusFunc, Threshold};
use pob_tree::NodeType;

use super::JewelNode;
use crate::mod_store::StoreRef;

thread_local! {
    /// The source each threshold closure last wrote into its shared `value.mod`.
    static THRESHOLD_INNER_SOURCES: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// `defaultRadiusJewelFunc`: tallies the attributes of the nodes in radius.
pub fn default_tally(node: Option<JewelNode<'_>>, out: &StoreRef, data: &mut Table) {
    if node.is_none() {
        return;
    }
    for stat in ["Str", "Dex", "Int"] {
        add_to(data, stat, out.sum(ModType::Base, None, &[stat]));
    }
}

pub fn run(func: &RadiusFunc, node: Option<JewelNode<'_>>, out: &StoreRef, data: &mut Table) {
    let source = data.get("modSource").and_then(Value::as_str).map(str::to_string);
    match func {
        RadiusFunc::Convert(conv) => {
            if let Some(node) = node {
                convert(conv, node, out);
            }
        }
        RadiusFunc::ConvertUnconqueredDamage(conv) => {
            if let Some(node) = node.filter(|n| !n.conquered) {
                convert(conv, node, out);
            }
        }
        RadiusFunc::MeleeToBow => {
            if let Some(node) = node {
                melee_to_bow(node, out);
            }
        }
        RadiusFunc::SmallPassiveEffect { num } => {
            if node.is_some_and(|n| n.node_type == NodeType::Normal && !n.is_attribute) {
                out.add_mod(passive_effect("JewelSmallPassiveSkillEffect", num, source));
            }
        }
        RadiusFunc::NotablePassiveEffect { num } => {
            if node.is_some_and(|n| n.node_type == NodeType::Notable) {
                out.add_mod(passive_effect("JewelNotablePassiveSkillEffect", num, source));
            }
        }
        RadiusFunc::AlsoGrant(grant) => {
            if node.is_some_and(|n| also_grant_applies(grant, n)) {
                add_granted_mods(grant, out, source.as_deref());
            }
        }
        RadiusFunc::NonKeystoneEffect(num) => {
            if node.is_some_and(|n| !matches!(n.node_type, NodeType::Keystone | NodeType::ClassStart)) {
                out.add_mod(with_source(Mod::new("PassiveSkillEffect", ModType::Inc, *num), source));
            }
        }
        RadiusFunc::NotablesGrantNothing => {
            if node.is_some_and(|n| n.node_type == NodeType::Notable) {
                out.add_mod(with_source(Mod::flag("PassiveSkillHasNoEffect"), source));
            }
        }
        RadiusFunc::AllocatedSmallGrantNothing => {
            if node.is_some_and(|n| n.node_type == NodeType::Normal) {
                out.add_mod(with_source(Mod::flag("AllocatedPassiveSkillHasNoEffect"), source));
            }
        }
        RadiusFunc::NotablesToManaCostAndSpellDamage(mana_cost, spell_damage) => {
            let mods = [
                with_source(Mod::new("ManaCost", ModType::Inc, *mana_cost), source.clone()),
                with_source(Mod::new("Damage", ModType::Inc, *spell_damage), source.clone()).with_flags(ModFlag::Spell),
            ];
            notables_instead(node, out, source, mods);
        }
        RadiusFunc::NotablesToMinionDamageTaken(num) => {
            let inner = with_source(Mod::new("DamageTaken", ModType::Inc, *num), source.clone());
            notables_instead(node, out, source, [minion_modifier(inner)]);
        }
        RadiusFunc::NotablesToMinionMovementSpeed(num) => {
            let inner = with_source(Mod::new("MovementSpeed", ModType::Inc, -*num), source.clone());
            notables_instead(node, out, source, [minion_modifier(inner)]);
        }
        RadiusFunc::PerStat(per_stat) => run_per_stat(per_stat, node, out, data, source),
        RadiusFunc::GrantUnallocatedSmall => grant_unallocated_small(node, out, data),
        RadiusFunc::Threshold(threshold) => run_threshold(threshold, node, out, data, source),
        RadiusFunc::UnconqueredAttribute { stat, value } => {
            let applies = node.is_some_and(|n| !n.conquered && matches!(n.node_type, NodeType::Notable | NodeType::Normal));
            if applies {
                out.add_mod(with_source(Mod::new(stat.clone(), ModType::Base, *value), source));
            }
        }
    }
}

/// `getSimpleConv`: for each source stat, `MergeNewMod`s the negated value (when
/// removing) and the converted value onto the node's list.
fn convert(conv: &Conversion, node: JewelNode<'_>, out: &StoreRef) {
    for &src in &conv.sources {
        for m in node.mod_list.iter().filter(|m| m.name == src && m.ty == conv.ty) {
            if conv.remove {
                out.merge_mod(copy_of(m, src, Value::Num(-m.num()), m.flags, m.tags.clone()), false);
            }
            let value = match conv.factor {
                Some(factor) => Value::Num((m.num() * factor).floor()),
                None => m.value.clone(),
            };
            out.merge_mod(copy_of(m, &conv.dest, value, m.flags, m.tags.clone()), false);
        }
    }
}

/// `modLib.createMod(name, m.type, value, m.source, flags, m.keywordFlags, unpack(tags))`.
fn copy_of(m: &Mod, name: &str, value: Value, flags: u64, tags: Vec<ModTag>) -> Mod {
    Mod { name: name.to_string(), value, flags, tags, parsed_line: None, ..m.clone() }
}

fn melee_to_bow(node: JewelNode<'_>, out: &StoreRef) {
    let mask1 = ModFlag::Axe | ModFlag::Claw | ModFlag::Dagger | ModFlag::Mace | ModFlag::Staff | ModFlag::Sword | ModFlag::Melee;
    let mask2 = ModFlag::Weapon1H | ModFlag::WeaponMelee;
    let mask3 = ModFlag::Weapon2H | ModFlag::WeaponMelee;
    for m in node.mod_list {
        let negated = || copy_of(m, &m.name, Value::Num(-m.num()), m.flags, m.tags.clone());
        if m.flags & mask1 != 0 || m.flags & mask2 == mask2 || m.flags & mask3 == mask3 {
            let flags = (m.flags & !(mask1 | mask2 | mask3)) | ModFlag::Bow;
            out.merge_mod(negated(), false);
            out.merge_mod(copy_of(m, &m.name, m.value.clone(), flags, m.tags.clone()), false);
            continue;
        }
        if !m.tags.iter().any(is_using_melee_weapon) {
            continue;
        }
        let mut tags = m.tags.clone();
        if let Some(tag) = tags.iter_mut().find(|t| is_using_melee_weapon(t)) {
            tag.set("var", "UsingBow");
        }
        out.merge_mod(negated(), false);
        out.merge_mod(copy_of(m, &m.name, m.value.clone(), m.flags, tags), false);
    }
}

fn is_using_melee_weapon(tag: &ModTag) -> bool {
    const USING: [&str; 7] = ["UsingAxe", "UsingClaw", "UsingDagger", "UsingMace", "UsingStaff", "UsingSword", "UsingMeleeWeapon"];
    tag.ty == TagType::Condition && tag.str("var").is_some_and(|v| USING.contains(&v))
}

/// `Jewel{Small,Notable}PassiveSkillEffect` with `parsedLine = num.."% increased Effect"`.
fn passive_effect(name: &str, num: &str, source: Option<String>) -> Mod {
    let value = num.parse::<f64>().unwrap_or(0.0);
    let mut m = with_source(Mod::new(name, ModType::Inc, value), source)
        .with_tag(tag!(GlobalEffect, effectType = "Global", unscalable = true));
    m.parsed_line = Some(format!("{num}% increased Effect"));
    m
}

fn also_grant_applies(grant: &AlsoGrant, node: JewelNode<'_>) -> bool {
    let ty = grant.passive_type.as_str();
    let normal = node.node_type == NodeType::Normal;
    node.node_type.as_str() == ty
        || (normal && !node.is_attribute && ty == "Small")
        || (grant.conquered && normal && node.is_attribute && ty == "Attribute")
}

fn add_granted_mods(grant: &AlsoGrant, out: &StoreRef, source: Option<&str>) {
    for m in grant.mods.iter().flatten() {
        let mut m = m.clone();
        m.parsed_line = Some(grant.parsed_line.clone());
        match source {
            Some(source) => m.set_source(source),
            None => m.source = None,
        }
        out.add_mod(m);
    }
}

/// Marks a notable as replaced and queues the mods it grants instead (`NodeModifier`).
fn notables_instead<const N: usize>(node: Option<JewelNode<'_>>, out: &StoreRef, source: Option<String>, mods: [Mod; N]) {
    if !node.is_some_and(|n| n.node_type == NodeType::Notable) {
        return;
    }
    out.add_mod(with_source(Mod::flag("PassiveSkillHasOtherEffect"), source.clone()));
    for m in mods {
        let value = Value::table(Table::new().with("mod", m));
        out.add_mod(with_source(Mod::new("NodeModifier", ModType::List, value), source.clone()));
    }
}

/// `mod("MinionModifier", "LIST", { mod = inner })`, which the Lua creates without a source.
fn minion_modifier(inner: Mod) -> Mod {
    Mod::new("MinionModifier", ModType::List, Value::table(Table::new().with("mod", inner)))
}

/// `getPerStat`: tallies `stat` on each node, then grants `floor(total * factor)`. A
/// jewel with no tallied node has a `nil` total, which the Lua compares unequal to 0
/// and so grants a zero-valued mod.
fn run_per_stat(per_stat: &PerStat, node: Option<JewelNode<'_>>, out: &StoreRef, data: &mut Table, source: Option<String>) {
    if node.is_some() {
        add_to(data, per_stat.stat, out.sum(ModType::Base, None, &[per_stat.stat]));
        return;
    }
    let total = data.get(per_stat.stat).and_then(Value::as_num);
    if total == Some(0.0) {
        return;
    }
    let value = (total.unwrap_or(0.0) * per_stat.factor).floor();
    out.add_mod(with_source(Mod::new(per_stat.dest, per_stat.ty, value), source).with_flags(per_stat.flags));
}

/// Collects every mod of the small passives in radius except `Condition:ConnectedTo*`, and
/// grants them all when the jewel is finalised.
fn grant_unallocated_small(node: Option<JewelNode<'_>>, out: &StoreRef, data: &mut Table) {
    let Some(node) = node else {
        if let Some(list) = data.get("modList").and_then(Value::as_table) {
            for m in &list.seq {
                if let Value::Mod(m) = m {
                    out.add_mod((**m).clone());
                }
            }
        }
        return;
    };
    if node.node_type != NodeType::Normal {
        return;
    }
    let mut list = match data.get("modList") {
        Some(Value::Table(t)) => (**t).clone(),
        _ => Table::new(),
    };
    for m in out.mods() {
        if !m.name.starts_with("Condition:ConnectedTo") {
            list.seq.push(Value::Mod(Box::new((*m).clone())));
        }
    }
    data.set("modList", Value::table(list));
}

/// `getThreshold`: tallies the attributes on each node, then grants the mod with at least
/// 40 in total.
fn run_threshold(threshold: &Threshold, node: Option<JewelNode<'_>>, out: &StoreRef, data: &mut Table, source: Option<String>) {
    if node.is_some() {
        for &attribute in &threshold.attributes {
            let value = out.sum(ModType::Base, None, &[attribute]);
            add_to(data, attribute, value);
            add_to(data, "total", value);
        }
        return;
    }
    if data.get("total").and_then(Value::as_num).unwrap_or(0.0) < 40.0 {
        return;
    }
    let mut m = threshold.base_mod.clone();
    m.source = source.clone();
    if let Value::Table(value) = &mut m.value
        && let Some(Value::Mod(inner)) = value.map.get_mut("mod")
    {
        // The closure copies its mod and then writes the source into the shared original,
        // so each copy carries the source of the previous call (none on the first).
        let previous = THRESHOLD_INNER_SOURCES.with(|s| {
            let mut sources = s.borrow_mut();
            match &source {
                Some(src) => sources.insert(threshold.key.clone(), src.clone()),
                None => sources.remove(&threshold.key),
            }
        });
        inner.source = previous;
    }
    out.add_mod(m);
}

fn with_source(m: Mod, source: Option<String>) -> Mod {
    Mod { source, ..m }
}

/// `data[key] = (data[key] or 0) + value`.
fn add_to(data: &mut Table, key: &str, value: f64) {
    let current = data.get(key).and_then(Value::as_num).unwrap_or(0.0);
    data.set(key, current + value);
}
