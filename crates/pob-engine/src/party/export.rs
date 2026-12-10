//! `PartyTabClass:exportBuffs`: the `ExportedBuffs` texts of a build with "Export Support"
//! on, which other builds' party tabs import.

use std::collections::BTreeMap;

use pob_calc::model::{BuffExports, ExportedBuff};
use pob_calc::mod_store::ModRef;
use pob_core::lua_fmt::num_to_string;
use pob_core::modifier::format_source_mod;

/// The `(name, text)` of every non-empty `ExportedBuffs` element, in save order.
pub fn exported_buffs(exports: &BuffExports) -> Vec<(String, String)> {
    let sections = [
        ("PartyMemberStats", names(exports.player_mods.iter())),
        ("Aura", auras(exports)),
        ("Curse", curses(exports)),
        ("Warcry Skills", buffs(&exports.warcry)),
        ("Link Skills", buffs(&exports.link)),
        ("EnemyConditions", names(exports.enemy_conditions.iter())),
        ("EnemyMods", enemy_mods(&exports.enemy_mods)),
    ];
    sections.into_iter().filter(|(_, text)| !text.is_empty()).map(|(name, text)| (name.to_string(), text)).collect()
}

/// One `Aura` entry: the named buffs sort among `otherEffects` and `extraAura`.
enum AuraEntry<'a> {
    Buff(&'a ExportedBuff),
    OtherEffects(&'a BTreeMap<String, ExportedBuff>),
    ExtraAura(&'a [ModRef]),
}

fn auras(exports: &BuffExports) -> String {
    let mut entries: BTreeMap<&str, AuraEntry> = exports.aura.iter().map(|(name, buff)| (name.as_str(), AuraEntry::Buff(buff))).collect();
    if let Some(other) = &exports.other_effects {
        entries.insert("otherEffects", AuraEntry::OtherEffects(other));
    }
    if !exports.extra_aura.is_empty() {
        entries.insert("extraAura", AuraEntry::ExtraAura(&exports.extra_aura));
    }
    let mut lines = Vec::new();
    for (name, entry) in entries {
        lines.push(name.to_string());
        match entry {
            AuraEntry::Buff(buff) => {
                lines.push(percent(buff.effect_mult));
                lines.extend(mod_lines(&buff.mod_list));
            }
            AuraEntry::OtherEffects(other) => {
                for (inner, buff) in other {
                    let prefix = format!("{inner}|{}|", percent(buff.effect_mult));
                    lines.extend(mod_lines(&buff.mod_list).map(|line| format!("{prefix}{line}")));
                }
            }
            AuraEntry::ExtraAura(mods) => lines.extend(mod_lines(mods)),
        }
        lines.push("---".into());
    }
    lines.join("\n")
}

/// The curse limit, then each curse with its effect and whether it is a mark.
fn curses(exports: &BuffExports) -> String {
    let limit = exports.curse_limit.map_or("nil".into(), num_to_string);
    let mut lines = vec!["--- Curse Limit ---".to_string(), limit];
    for (name, curse) in &exports.curse {
        lines.extend([name.clone(), percent(curse.effect_mult), curse.is_mark.to_string()]);
        lines.extend(mod_lines(&curse.mod_list));
        lines.push("---".into());
    }
    lines.join("\n")
}

fn buffs(list: &BTreeMap<String, ExportedBuff>) -> String {
    let mut lines = Vec::new();
    for (name, buff) in list {
        lines.extend([name.clone(), percent(buff.effect_mult)]);
        lines.extend(mod_lines(&buff.mod_list));
        lines.push("---".into());
    }
    lines.join("\n")
}

fn enemy_mods(list: &BTreeMap<String, Vec<ModRef>>) -> String {
    let mut lines = Vec::new();
    for (name, mods) in list {
        lines.push(name.clone());
        lines.extend(mod_lines(mods));
    }
    lines.join("\n")
}

fn names<'a>(names: impl Iterator<Item = &'a String>) -> String {
    names.cloned().collect::<Vec<_>>().join("\n")
}

fn mod_lines(mods: &[ModRef]) -> impl Iterator<Item = String> + '_ {
    mods.iter().map(|m| format_source_mod(m))
}

fn percent(effect_mult: f64) -> String {
    num_to_string(effect_mult * 100.0)
}
