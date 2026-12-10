//! The base type block of the item tooltip: weapon, armour, flask, charm and jewel lines.

use std::collections::BTreeMap;

use pob_core::{ModType, Table, Value};
use pob_items::Item;

use super::{TipContext, Tooltip, fmt, stat_color};
use crate::format::ColorCode;
use crate::tabs::items::model::SlotView;

pub fn add(tt: &mut Tooltip, cx: &TipContext, item: &Item, slot: Option<&SlotView>, slot_num: usize, big: f32) {
    let base = item.base.expect("checked by the caller");
    if let Some(weapon) = &base.weapon {
        let data = item.weapon_data.as_ref().and_then(|d| d.get(&slot_num).or_else(|| d.values().next()));
        if let Some(data) = data {
            weapon_lines(tt, data, weapon, big);
        }
    } else if base.armour.is_some() {
        armour_lines(tt, cx, item, big);
    } else if let Some(flask) = &base.flask {
        flask_lines(tt, cx, item, flask, big);
    } else if let Some(charm) = &base.charm {
        charm_lines(tt, cx, item, charm, big);
    } else if item.item_type.as_deref() == Some("Jewel") {
        jewel_lines(tt, cx, item, slot, big);
    }
}

fn num(t: &Table, key: &str) -> Option<f64> {
    t.get(key).and_then(Value::as_num)
}

fn weapon_lines(tt: &mut Tooltip, data: &Table, weapon: &BTreeMap<String, f64>, big: f32) {
    let magic = ColorCode::Magic.escape();
    let base = |key: &str| weapon.get(key).copied();
    let n = |key: &str| num(data, key).unwrap_or(0.0);
    let mut types = 0;
    if let Some(dps) = num(data, "PhysicalDPS") {
        tt.add_line(big, fmt(&format!("^x7F7F7FPhysical Damage: {magic}%d-%d (%.1f DPS)"), &[n("PhysicalMin").into(), n("PhysicalMax").into(), dps.into()]));
        types += 1;
    }
    if let Some(dps) = num(data, "ElementalDPS") {
        let mut line: Option<String> = None;
        for element in ["Fire", "Cold", "Lightning"] {
            if num(data, &format!("{element}DPS")).is_none() {
                continue;
            }
            let colour = match element {
                "Fire" => ColorCode::Fire.escape(),
                "Cold" => ColorCode::Cold.escape(),
                _ => ColorCode::Lightning.escape(),
            };
            let prefix = line.map_or("^x7F7F7FElemental Damage: ".to_string(), |l| format!("{l}^x7F7F7F, "));
            line = Some(prefix + &fmt(&format!("{colour}%d-%d"), &[n(&format!("{element}Min")).into(), n(&format!("{element}Max")).into()]));
        }
        tt.add_line(big, line.unwrap_or_default());
        tt.add_line(big, fmt(&format!("^x7F7F7FElemental DPS: {magic}%.1f"), &[dps.into()]));
        types += 1;
    }
    if let Some(dps) = num(data, "ChaosDPS") {
        let chaos = ColorCode::Chaos.escape();
        tt.add_line(big, fmt(&format!("^x7F7F7FChaos Damage: {chaos}%d-%d {magic}(%.1f DPS)"), &[n("ChaosMin").into(), n("ChaosMax").into(), dps.into()]));
        types += 1;
    }
    if types > 1 {
        tt.add_line(big, fmt(&format!("^x7F7F7FTotal DPS: {magic}%.1f"), &[n("TotalDPS").into()]));
    }
    let crit = n("CritChance");
    tt.add_line(big, fmt("^x7F7F7FCritical Hit Chance: %s%.2f%%", &[stat_color(crit, base("CritChanceBase"), None).into(), crit.into()]));
    let rate = n("AttackRate");
    tt.add_line(big, fmt("^x7F7F7FAttacks per Second: %s%.2f", &[stat_color(rate, base("AttackRateBase"), None).into(), rate.into()]));
    if let Some(reload) = num(data, "ReloadTime") {
        tt.add_line(big, fmt("^x7F7F7FReload Time: %s%.2f", &[stat_color(reload, base("ReloadTimeBase"), None).into(), reload.into()]));
    }
    let range = n("range");
    if range < 120.0 {
        tt.add_line(big, fmt("^x7F7F7FWeapon Range: %s%.1f ^x7F7F7Fmetres", &[stat_color(range, base("Range"), None).into(), (range / 10.0).into()]));
    }
}

fn armour_lines(tt: &mut Tooltip, cx: &TipContext, item: &Item, big: f32) {
    let base = item.base.expect("checked by the caller");
    let Some(data) = &item.armour_data else { return };
    let level = Some(cx.build.doc.build.character_level);
    let block_base = base.armour.as_ref().and_then(|a| a.get("BlockChance").copied());
    let block = num(data, "BlockChance").unwrap_or(0.0);
    if block_base.is_some() && block > 0.0 {
        tt.add_line(big, fmt("^x7F7F7FChance to Block: %s%d%%", &[stat_color(block, block_base, None).into(), block.into()]));
    }
    for (key, label) in [("Armour", "Armour"), ("Evasion", "Evasion Rating"), ("EnergyShield", "Energy Shield"), ("Ward", "Runic Ward")] {
        let value = item.get_armour_data_value(key, level);
        if value > 0.0 {
            let base_value = num(data, &format!("{key}Base"));
            tt.add_line(big, fmt(&format!("^x7F7F7F{label}: %s%d"), &[stat_color(value, base_value, None).into(), value.into()]));
        }
    }
}

fn flask_lines(tt: &mut Tooltip, cx: &TipContext, item: &Item, flask: &BTreeMap<String, Value>, big: f32) {
    let Some(data) = &item.flask_data else { return };
    let base = |key: &str| flask.get(key).and_then(Value::as_num);
    let n = |key: &str| num(data, key).unwrap_or(0.0);
    let duration = n("duration");
    for (resource, label) in [("life", "Life"), ("mana", "Mana")] {
        let Some(total) = num(data, &format!("{resource}Total")) else { continue };
        let gradual = n(&format!("{resource}Gradual"));
        let instant = n(&format!("{resource}Instant"));
        let total_color = stat_color(total, base(resource), None);
        if gradual != 0.0 {
            tt.add_line(
                big,
                fmt(&format!("^x7F7F7FRecovers %s%d ^x7F7F7F{label} over %s%.1f0 ^x7F7F7FSeconds"), &[
                    total_color.into(),
                    gradual.into(),
                    stat_color(duration, base("duration"), None).into(),
                    duration.into(),
                ]),
            );
        }
        if instant != 0.0 {
            tt.add_line(big, fmt(&format!("^x7F7F7FRecovers %s%d ^x7F7F7F{label} instantly"), &[total_color.into(), instant.into()]));
        }
    }
    charges_line(tt, n("chargesUsed"), base("chargesUsed"), n("chargesMax"), base("chargesMax"), big);
    buff_lines(tt, cx, item, big);
}

fn charm_lines(tt: &mut Tooltip, cx: &TipContext, item: &Item, charm: &BTreeMap<String, Value>, big: f32) {
    let Some(data) = &item.charm_data else { return };
    let base = |key: &str| charm.get(key).and_then(Value::as_num);
    let n = |key: &str| num(data, key).unwrap_or(0.0);
    let duration = n("duration");
    tt.add_line(big, fmt("^x7F7F7FLasts %s%.2f ^x7F7F7FSeconds", &[stat_color(duration, base("duration"), None).into(), duration.into()]));
    charges_line(tt, n("chargesUsed"), base("chargesUsed"), n("chargesMax"), base("chargesMax"), big);
    buff_lines(tt, cx, item, big);
}

fn charges_line(tt: &mut Tooltip, used: f64, used_base: Option<f64>, max: f64, max_base: Option<f64>, big: f32) {
    tt.add_line(
        big,
        fmt("^x7F7F7FConsumes %s%d ^x7F7F7Fof %s%d ^x7F7F7FCharges on use", &[
            stat_color(used, used_base, None).into(),
            used.into(),
            stat_color(max, max_base, None).into(),
            max.into(),
        ]),
    );
}

fn buff_lines(tt: &mut Tooltip, cx: &TipContext, item: &Item, big: f32) {
    let unsupported = if cx.settings.not_supported_mod_tooltips { cx.item_ctx.settings.not_supported_tooltip_text.as_str() } else { "" };
    for line in &item.buff_mod_lines {
        if line.extra.is_some() {
            tt.add_line(big, format!("{}{}{unsupported}", ColorCode::Unsupported.escape(), line.line));
        } else {
            tt.add_line(big, format!("{}{}", ColorCode::Magic.escape(), line.line));
        }
    }
}

fn jewel_lines(tt: &mut Tooltip, cx: &TipContext, item: &Item, slot: Option<&SlotView>, big: f32) {
    if let Some(limit) = item.limit {
        tt.add_line(big, format!("^x7F7F7FLimited to: ^7{}", Value::Num(limit).to_lua_string()));
    }
    if let Some(class) = &item.class_restriction {
        let colour = if cx.build.spec().cur_class_name == *class { ColorCode::Positive.escape() } else { ColorCode::Negative.escape() };
        tt.add_line(big, format!("^x7F7F7FRequires Class {colour}{class}"));
    }
    if let Some(label) = &item.jewel_radius_label {
        let mut line = format!("^x7F7F7FRadius: ^7{label}");
        let radius_base = item.base.and_then(|b| b.sub_type.as_deref()) == Some("Radius");
        if radius_base && !item.is_unique_or_relic() {
            let upgrade = cx.mod_sum(ModType::Inc, "NonUniqueTimeLostJewelRadius");
            if upgrade > 0.0 {
                line.push_str(&format!(" ^x7F7F7F(+{}% from tree)", Value::Num(upgrade).to_lua_string()));
            }
        }
        tt.add_line(big, line);
    }
    let Some(node) = slot.and_then(|s| s.def.node_id) else { return };
    let Some(env) = &cx.build.env else { return };
    let radius = env.jewel_radius_data.borrow();
    let Some(data) = radius.get(&node) else { return };
    let codes = [ColorCode::Strength.escape(), ColorCode::Dexterity.escape(), ColorCode::Intelligence.escape()];
    let parts: Vec<String> = ["Str", "Dex", "Int"]
        .iter()
        .zip(codes)
        .filter_map(|(stat, code)| num(data, stat).filter(|v| *v != 0.0).map(|v| fmt(&format!("{code}%d {stat}^7"), &[v.into()])))
        .collect();
    if !parts.is_empty() {
        tt.add_line(big, format!("^x7F7F7FAttributes in Radius: {}", parts.join(", ")));
    }
}
