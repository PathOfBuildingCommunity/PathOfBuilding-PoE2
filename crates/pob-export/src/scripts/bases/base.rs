//! The `#base` directive: one `itemBases["Id"] = { ... }` entry.

use std::collections::HashSet;
use std::fmt::Write;

use anyhow::Result;
use pob_lua_pattern as pat;

use super::it_file::{self, Quality};
use super::{Bases, State};
use crate::context::Ctx;
use crate::dat::{Row, Value};
use crate::lua_util::{num, round};
use crate::scripts::lua_error;
use crate::scripts::utils::lua_sort;
use crate::statdesc::{StatRange, StatSet};

const DAMAGE_TYPES: [&str; 5] = ["Physical", "Fire", "Cold", "Lightning", "Chaos"];

struct Entry<'a> {
    item: Row<'a>,
    item_type: &'a str,
    base_id: &'a str,
    name: &'a str,
    inherited_tags: Option<Vec<String>>,
    quality: Option<Quality>,
    hidden: bool,
}

pub(super) fn write(ctx: &Ctx, bases: &mut Bases, state: &State, args: &str, out: &mut String) -> Result<()> {
    let (base_id, display_name) = match pat::matches(args, "([%w/_]+) (.+)") {
        Some(c) => (c.str(0).into_owned(), Some(c.str(1).into_owned())),
        None => (args.to_string(), None),
    };
    let Some(item) = ctx.dat("BaseItemTypes").get_row_str("Id", &base_id) else {
        eprintln!("Invalid Id {base_id}");
        return Ok(());
    };
    let base_type = item.str("BaseType");
    let inherited_tags = it_file::tags(ctx, &base_type);
    let quality = it_file::max_quality(ctx, &base_type);
    let Some(item_type) = state.item_type.as_deref() else {
        return lua_error("attempt to concatenate field 'type' (a nil value)");
    };
    let name = display_name.unwrap_or_else(|| item.str("Name")).replace('\u{f6}', "o");
    let mut name = pat::replace(&name, "^%s*(.-)%s*$", "%1");
    if name == "Energy Blade" {
        let hands = if item_type == "One Hand Sword" { "One Handed" } else { "Two Handed" };
        name = format!("Energy Blade {hands}");
    }
    if name.contains("DNT") {
        return Ok(());
    }
    if !bases.emitted.insert(base_id.clone()) {
        eprintln!("Duplicate base Id {base_id}");
        return Ok(());
    }
    let hidden = (state.force_hide && !base_id.contains("Talisman") && !state.force_show)
        || base_id.contains("Unique")
        || name.contains("Runemastered");
    let entry = Entry { item, item_type, base_id: &base_id, name: &name, inherited_tags, quality, hidden };
    let item_value = write_entry(ctx, state, entry, out)?;
    if hidden {
        return Ok(());
    }
    let sub_type = state.sub_type.clone().unwrap_or_default();
    let best = bases.best.entry(item_type.to_string()).or_default();
    if best.get(&sub_type).is_none_or(|(_, value)| item_value > *value) {
        best.insert(sub_type, (name.clone(), item_value));
    }
    bases.all.insert(name, (item_type.to_string(), state.sub_type.clone()));
    Ok(())
}

/// (skill name, `Grants Skill: ...` implicit line) for a skill gem granted by an item.
pub(in crate::scripts) fn granted_skill(ctx: &Ctx, gem: Row<'_>) -> (String, String) {
    let effect = gem.raw_list("GemEffects").first().and_then(Value::as_row).expect("skill gem effect");
    let name = effect.row("GrantedEffect").and_then(|e| e.row("ActiveSkill")).expect("granted active skill").str("DisplayName");
    let levels = if gem.bool("IsSupport") {
        1
    } else {
        ctx.dat("ItemExperiencePerLevel").get_row_list("ItemExperienceType", &gem.get("GemLevelProgression")).len()
    };
    let line = match levels {
        0 | 1 => format!("Grants Skill: {name}"),
        n => format!("Grants Skill: Level (1-{n}) {name}"),
    };
    (name, line)
}

/// Writes the entry and returns the item's damage/defence sum.
fn write_entry(ctx: &Ctx, state: &State, entry: Entry<'_>, out: &mut String) -> Result<f64> {
    let Entry { item, item_type, base_id, name, inherited_tags, quality, hidden } = entry;
    let item_value = Value::Row(item);
    writeln!(out, "itemBases[\"{base_id}\"] = {{")?;
    writeln!(out, "\tname = \"{name}\",")?;
    writeln!(out, "\ttype = \"{item_type}\",")?;
    if let Some(sub_type) = state.sub_type.as_deref().filter(|s| !s.is_empty()) {
        writeln!(out, "\tsubType = \"{sub_type}\",")?;
    }
    match quality {
        Some(Quality::Zero) => {}
        Some(Quality::Text(q)) => writeln!(out, "\tquality = {q},")?,
        None => return lua_error("bad argument #2 to 'write' (string expected, got nil)"),
    }
    if item_type == "Belt" {
        out.push_str("\tcharmLimit = 0,\n");
    }
    if let Some(spirit) = ctx.dat("ItemSpirit").get_row("BaseItemType", &item_value) {
        writeln!(out, "\tspirit = {},", num(spirit.num("Value")))?;
    }
    if hidden {
        out.push_str("\thidden = true,\n");
    }
    if let Some(limit) = state.socket_limit {
        writeln!(out, "\tsocketLimit = {},", num(limit))?;
    }
    write_tags(item, inherited_tags.unwrap_or_default(), out);
    let inherent = write_implicits(ctx, item, item_type, out)?;
    let mut sum = 0.0;
    let weapon = ctx.dat("WeaponTypes").get_row("BaseItemType", &item_value);
    if let Some(weapon) = weapon {
        write_weapon(item, weapon, out)?;
        sum = weapon.num("DamageMin") + weapon.num("DamageMax");
    }
    let armour = ctx.dat("ArmourTypes").get_row("BaseItemType", &item_value);
    if let Some(armour) = armour {
        sum += write_armour(ctx, &item_value, armour, out)?;
    }
    let flask_like = item_type == "Flask" || item_type == "Charm";
    if flask_like {
        write_flask(ctx, item, item_type, out)?;
    }
    out.push_str("\treq = { ");
    let attributes = ctx.dat("AttributeRequirements").get_row("BaseType", &item_value);
    let drop_level = item.num("DropLevel");
    let mut level = 1.0;
    if (weapon.is_some() || armour.is_some() || inherent || attributes.is_some()) && drop_level > 4.0 {
        level = drop_level;
    }
    if flask_like && drop_level > 2.0 {
        level = drop_level;
    }
    for m in item.rows("ImplicitMods") {
        level = f64::max(level, (m.num("Level") * 0.8).floor());
    }
    if level > 1.0 {
        write!(out, "level = {}, ", num(level))?;
    }
    if let Some(att) = attributes {
        for (col, key) in [("ReqStr", "str"), ("ReqDex", "dex"), ("ReqInt", "int")] {
            let v = att.num(col);
            if v > 0.0 {
                write!(out, "{key} = {}, ", num(v))?;
            }
        }
    }
    out.push_str("},\n}\n");
    Ok(sum)
}

fn write_tags(item: Row<'_>, inherited: Vec<String>, out: &mut String) {
    let mut tags: HashSet<String> = inherited.into_iter().collect();
    tags.extend(item.rows("Tags").iter().map(|t| t.str("Id")));
    // Implicit mods can add tags to the item, such as Grasping Mail's "Can roll Ring Modifiers"
    for m in item.rows("ImplicitMods") {
        tags.extend(m.rows("Tags").iter().map(|t| t.str("Id")));
    }
    // Genesis Tree tags are granted at runtime and missing from BaseItemTypes;
    // each genesis_tree_* mod's own belt/ring exclusion routes it to the right slot.
    if tags.contains("belt") || tags.contains("ring") {
        tags.insert("genesis_tree_minion".into());
        tags.insert("genesis_tree_caster".into());
    }
    let mut tags: Vec<String> = tags.into_iter().collect();
    tags.sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    out.push_str("\ttags = { ");
    for tag in tags {
        out.push_str(&tag);
        out.push_str(" = true, ");
    }
    out.push_str("},\n");
}

/// Implicit lines, granted skills and their mod tags; returns whether the base has inherent skills.
fn write_implicits(ctx: &Ctx, item: Row<'_>, item_type: &str, out: &mut String) -> Result<bool> {
    let stats = ctx.stats.borrow();
    let mut mods = item.rows("ImplicitMods");
    let has_charm_slots = mods.iter().any(|m| m.row("Type").is_some_and(|t| t.str("Id") == "CharmSlots"));
    if item_type == "Belt" && !has_charm_slots {
        mods.extend(ctx.dat("Mods").get_row_str("Id", "BeltImplicitCharmSlots3"));
    }
    let described: Vec<_> = mods.iter().map(|m| stats.describe_mod(&ctx.store, *m)).collect();
    let mut order: Vec<(f64, usize)> = described.iter().enumerate().map(|(i, d)| (d.orders.first().copied().unwrap_or(0.0), i)).collect();
    lua_sort(&mut order, &mut |a, b| a.0 < b.0);

    let mut lines = Vec::new();
    let mut mod_types = Vec::new();
    for (_, i) in order {
        let (m, desc) = (mods[i], &described[i]);
        let prefix = if m.bool("IsUnscalable") { "{unscalable}" } else { "" };
        for line in &desc.lines {
            lines.push(format!("{prefix}{line}"));
            mod_types.push(desc.mod_tags.clone());
        }
        if m.str("Id") == "SpearImplicitDisplaySpearThrow1" {
            lines.push("Grants Skill: Spear Throw".into());
        }
    }
    let mut variants = Vec::new();
    let inherent = ctx.dat("ItemInherentSkills").get_row("BaseItemType", &Value::Row(item));
    if let Some(inherent) = inherent {
        if inherent.bool("NoReservation") {
            out.push_str("\tgrantedSkillsHaveNoReservation = true,\n");
        }
        let has_variants = inherent.get("Skill").lua_len() > 1;
        for (index, skill) in inherent.rows("Skill").into_iter().enumerate() {
            let Some(gem) = ctx.dat("SkillGems").get_row("BaseItemType", &skill.get("BaseItemType")) else {
                return lua_error("attempt to index local 'skillGem' (a nil value)");
            };
            let (skill_name, line) = granted_skill(ctx, gem);
            if has_variants {
                variants.push(skill_name);
                lines.push(format!("{{variant:{}}}{line}", index + 1));
            } else {
                lines.push(line);
            }
        }
    }
    if !variants.is_empty() {
        out.push_str("\tvariantList = { ");
        for v in &variants {
            write!(out, "\"{}\", ", v.replace('"', "\\\""))?;
        }
        out.push_str("},\n");
    }
    if !lines.is_empty() {
        writeln!(out, "\timplicit = \"{}\",", lines.join("\\n"))?;
    }
    out.push_str("\timplicitModTypes = { ");
    for tags in &mod_types {
        write!(out, "{{ {tags} }}, ")?;
    }
    out.push_str("},\n");
    Ok(inherent.is_some())
}

fn write_weapon(item: Row<'_>, weapon: Row<'_>, out: &mut String) -> Result<()> {
    let mut conversion = [100.0, 0.0, 0.0, 0.0, 0.0];
    let mut added_min = [0.0; 5];
    let mut added_max = [0.0; 5];
    let mut total = 0.0;
    for m in item.rows("ImplicitMods") {
        for i in 1..=6 {
            let Some(stat) = m.row(&format!("Stat{i}")) else { continue };
            let id = stat.str("Id");
            let value = || m.nums(&format!("Stat{i}Value"))[0];
            if let Some(t) = element(&id, "local_weapon_implicit_hidden_%_base_damage_is_", "") {
                conversion[t] += value();
                total += value();
            }
            if let Some(t) = element(&id, "local_weapon_implicit_hidden_added_minimum_", "_damage") {
                added_min[t] += value();
            }
            if let Some(t) = element(&id, "local_weapon_implicit_hidden_added_maximum_", "_damage") {
                added_max[t] += value();
            }
        }
    }
    out.push_str("\tweapon = { ");
    let factor = if total > 100.0 { 100.0 / total } else { 1.0 };
    let (min, max) = (weapon.num("DamageMin"), weapon.num("DamageMax"));
    for (t, name) in DAMAGE_TYPES.iter().enumerate() {
        conversion[t] = if t == 0 { 1.0 - f64::min(total / 100.0, 1.0) } else { conversion[t] * factor / 100.0 };
        if conversion[t] != 0.0 {
            write!(out, "{name}Min = {}, {name}Max = {}, ", num((min * conversion[t]).floor()), num((max * conversion[t]).floor()))?;
        }
        if added_min[t] != 0.0 {
            write!(out, "{name}Min = {}, ", num(added_min[t]))?;
        }
        if added_max[t] != 0.0 {
            write!(out, "{name}Max = {}, ", num(added_max[t]))?;
        }
    }
    write!(out, "CritChanceBase = {}, ", num(weapon.num("CritChance") / 100.0))?;
    write!(out, "AttackRateBase = {}, ", num(round(1000.0 / weapon.num("Speed"), Some(2))))?;
    write!(out, "Range = {}, ", num(weapon.num("Range")))?;
    let reload = weapon.num("ReloadTime");
    if reload > 0.0 {
        write!(out, "ReloadTimeBase = {}, ", num(round(reload / 1000.0, Some(2))))?;
    }
    out.push_str("},\n");
    Ok(())
}

/// Index into [`DAMAGE_TYPES`] of the element named between `prefix` and `suffix` in a stat id.
fn element(id: &str, prefix: &str, suffix: &str) -> Option<usize> {
    let name = id.strip_prefix(prefix)?.strip_suffix(suffix)?;
    ["fire", "cold", "lightning", "chaos"].iter().position(|e| *e == name).map(|i| i + 1)
}

/// Writes the armour block and returns the summed defences.
fn write_armour(ctx: &Ctx, item: &Value<'_>, armour: Row<'_>, out: &mut String) -> Result<f64> {
    out.push_str("\tarmour = { ");
    if let Some(shield) = ctx.dat("ShieldTypes").get_row("BaseItemType", item) {
        write!(out, "BlockChance = {}, ", num(shield.num("Block")))?;
    }
    let mut sum = 0.0;
    for col in ["Armour", "Evasion", "EnergyShield", "Ward"] {
        let v = armour.num(col);
        if v > 0.0 {
            write!(out, "{col} = {}, ", num(v))?;
            sum += v;
        }
    }
    let penalty = armour.num("MovementPenalty");
    if penalty != 0.0 {
        write!(out, "MovementPenalty = {}, ", num(-penalty / 10000.0))?;
    }
    out.push_str("},\n");
    Ok(sum)
}

fn write_flask(ctx: &Ctx, item: Row<'_>, item_type: &str, out: &mut String) -> Result<()> {
    let Some(flask) = ctx.dat("Flasks").get_row("BaseItemType", &Value::Row(item)) else { return Ok(()) };
    let Some(charges) = ctx.dat("ComponentCharges").get_row_str("BaseItemType", &item.str("Id")) else {
        return lua_error("attempt to index local 'compCharges' (a nil value)");
    };
    out.push_str(if item_type == "Charm" { "\tcharm = { " } else { "\tflask = { " });
    for (col, key) in [("LifePerUse", "life"), ("ManaPerUse", "mana")] {
        let v = flask.num(col);
        if v > 0.0 {
            write!(out, "{key} = {}, ", num(v))?;
        }
    }
    write!(out, "duration = {}, ", num(flask.num("RecoveryTime") / 10.0))?;
    write!(out, "chargesUsed = {}, ", num(charges.num("PerUse")))?;
    write!(out, "chargesMax = {}, ", num(charges.num("Max")))?;
    if flask.raw_list("UtilityBuffs").iter().any(|b| !b.is_nil()) {
        let mut stats = StatSet::new();
        for buff in flask.rows("UtilityBuffs") {
            let def = buff.row("BuffDefinitionsKey").expect("utility buff definition");
            let values = buff.nums("StatValues");
            for (i, stat) in def.rows("GrantedStats").iter().enumerate() {
                stats.insert(stat.str("Id"), StatRange::new(values[i], values[i]));
            }
            for stat in def.rows("GrantedFlags") {
                stats.insert(stat.str("Id"), StatRange::new(1.0, 1.0));
            }
        }
        let lines = ctx.stats.borrow().describe_stats(&mut stats).lines;
        write!(out, "buff = {{ \"{}\" }}, ", lines.join("\", \""))?;
    }
    out.push_str("},\n");
    Ok(())
}
