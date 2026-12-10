//! The mod table `InitMods` builds (`ProcessMod`, `GenerateModData`): every mod the game
//! data rolls, matched to a trade site stat by trade hash, with the value range it rolls in
//! each item category.

use std::collections::{BTreeMap, BTreeSet};

use pob_core::{Table, Value};
use pob_data::GameData;
use pob_lua_pattern as lp;

use super::categories::{ARMOUR_CATEGORIES, CASTER_CATEGORIES, WEAPON_CATEGORIES, base_types, category_tags, names};
use crate::data::{ModRange, QueryMod, QueryMods, SpecialCase, StatCategory, TradeStat, stat_entries_in};
use crate::generator::swap_inverse;

const MOD_TYPES: [&str; 8] = ["Explicit", "Implicit", "Corrupted", "Enchant", "AllocatesXEnchant", "Rune", "HeartOfTheWell", "AgainstTheDarkness"];
/// What the stat comparisons ignore: numbers, signs, `#` and brackets.
const VALUE_CHARS: &str = "[#()0-9%-%+%.]";
/// A value of a mod line: sign, minimum and the maximum of a `(min-max)` range.
const VALUE: &str = "([%+%-]?)%(?(%d+%.?%d*)%-?(%d*%.?%d*)%)?";
/// The weight keys of the Genesis tree's (breach) ring and belt mods.
const GENESIS_TREE_KEYS: [&str; 2] = ["genesis_tree_minion", "genesis_tree_caster"];
/// The rune influence tags each slot can roll, in `pairsSortByKey` order.
const RUNE_INFLUENCES: [(&str, &[&str]); 5] = [
    ("Body Armour", &["soul"]),
    ("Boots", &["chronomancy"]),
    ("Gloves", &["marksman", "decay"]),
    ("Helmets", &["berserking"]),
    ("Weapon", &["destruction"]),
];

/// `InitMods` after the download: the table for `stats`, the trade site's stat list.
pub fn generate(stats: &[StatCategory], data: &GameData) -> QueryMods {
    let mut generator = Generator { stats, tags: category_tags(data), mods: MOD_TYPES.iter().map(|t| (t.to_string(), BTreeMap::new())).collect() };
    let regular: Vec<&str> = names().collect();
    let mods = |kind: &str| data.item_mods.get(kind).and_then(Value::as_table);
    let item = mods("Item");
    let exclusive = mods("Exclusive");
    for kind in ["Item", "Desecrated", "Corruption"] {
        generator.generate_mod_data(sorted_mods(mods(kind)), &regular, None);
    }
    generator.generate_mod_data(sorted_mods(mods("Jewel")), &["BaseJewel", "AnyJewel", "RadiusJewel"], None);
    generator.generate_mod_data(sorted_mods(mods("Flask")), &["LifeFlask", "ManaFlask"], None);
    generator.generate_mod_data(sorted_mods(mods("Charm")), &["Charm"], None);
    generator.genesis_tree_mods(item, &regular);
    generator.essence_mods(item, &data.essences, &regular);
    generator.allocates_enchants();
    let heart = prefixed(mods("Desecrated"), "UniqueHeart", "HeartOfTheWell");
    generator.generate_mod_data(heart, &["BaseJewel", "AnyJewel"], Some(&["AnyJewel"]));
    let darkness = prefixed(exclusive, "UniqueJewelRadius", "AgainstTheDarkness");
    generator.generate_mod_data(darkness, &["RadiusJewel", "AnyJewel"], Some(&["AnyJewel"]));
    generator.implicit_mods(data, exclusive, &regular);
    generator.rune_mods(mods("Runes"), &regular);
    generator.rune_influence_mods(item, &regular);
    generator.mods
}

/// What `ProcessMod` reads of a mod: its type (which the caller may override) and the
/// table holding its `tradeHashes`, `weightKey` and `weightVal`.
#[derive(Clone, Copy)]
struct ModRef<'a> {
    kind: Option<&'a str>,
    table: &'a Table,
}

impl<'a> ModRef<'a> {
    fn of(table: &'a Table) -> Self {
        Self { kind: table.get("type").and_then(Value::as_str), table }
    }

    /// `weightKey[i]`, `weightVal[i]` pairs.
    fn weights(&self) -> impl Iterator<Item = (&'a str, f64)> {
        let seq = |key: &str| self.table.get(key).and_then(Value::as_table).map_or(&[][..], |t| t.seq.as_slice());
        seq("weightKey").iter().zip(seq("weightVal")).map(|(k, v)| (k.as_str().unwrap_or(""), v.as_num().unwrap_or(0.0)))
    }
}

/// The mods of a table whose names start with `prefix`, read as mods of type `kind`.
fn prefixed<'a>(table: Option<&'a Table>, prefix: &str, kind: &'a str) -> Vec<ModRef<'a>> {
    table.into_iter().flat_map(|t| &t.map).filter(|(name, _)| name.starts_with(prefix)).filter_map(|(_, m)| Some(ModRef { kind: Some(kind), table: m.as_table()? })).collect()
}

/// A mod table's mods in `pairsSortByKey` order.
fn sorted_mods(table: Option<&Table>) -> Vec<ModRef<'_>> {
    table.into_iter().flat_map(|t| t.map.values()).filter_map(Value::as_table).map(ModRef::of).collect()
}

struct Generator<'a> {
    stats: &'a [StatCategory],
    tags: BTreeMap<String, Vec<BTreeSet<String>>>,
    mods: QueryMods,
}

impl Generator<'_> {
    fn generate_mod_data(&mut self, mods: Vec<ModRef>, mask: &[&str], categories: Option<&[&str]>) {
        for m in mods {
            self.process_mod(m, mask, categories);
        }
    }

    /// `ProcessMod`: per trade hash, finds the trade stat, notes whether the mod is its
    /// inverse and widens the value range of each category the mod rolls in (every
    /// category of `categories` when given, else those of `mask` it can spawn in).
    fn process_mod(&mut self, m: ModRef, mask: &[&str], categories: Option<&[&str]>) {
        let Some(kind) = m.kind else { return };
        let mod_type = match kind {
            "Prefix" | "Suffix" => "Explicit",
            "SpecialCorrupted" => "Corrupted",
            other => other,
        };
        let Some(hashes) = m.table.get("tradeHashes").and_then(Value::as_table) else { return };
        for (hash, lines) in &hashes.map {
            let lines: Vec<&str> = lines.as_table().map_or(Vec::new(), |t| t.seq.iter().filter_map(Value::as_str).collect());
            let line = lines.join(" ");
            if line.contains("Grants Level") || line.contains("inflict Decay") || !self.mods.contains_key(mod_type) {
                continue;
            }
            self.process_line(m, mod_type, hash, line, mask, categories);
        }
    }

    fn process_line(&mut self, m: ModRef, mod_type: &str, hash: &str, line: String, mask: &[&str], categories: Option<&[&str]>) {
        let (mut line, special) = special_case(line);
        let existing = self.mods[mod_type].get(hash).map(|e| e.trade_mod.text.clone());
        let invert = match existing {
            None => {
                let Some((trade_mod, invert)) = self.trade_mod(mod_type, hash, &line) else { return };
                let entry = QueryMod { trade_mod, special_case_data: SpecialCase::default(), invert_on_negative: false, use_positive_sign: false, ranges: BTreeMap::new() };
                self.mods.get_mut(mod_type).expect("mod type").insert(hash.to_string(), entry);
                invert
            }
            Some(text) => {
                let swapped = swap_inverse(&line);
                strip_values(&text) == strip_values(&swapped) && swapped != line
            }
        };
        let entry = self.mods.get_mut(mod_type).expect("mod type").get_mut(hash).expect("entry");
        if special.override_mod_line_singular.is_some() {
            entry.special_case_data.override_mod_line_singular = special.override_mod_line_singular;
        }
        if special.override_mod_line_plural.is_some() {
            entry.special_case_data.override_mod_line_plural = special.override_mod_line_plural;
        }
        if invert {
            entry.invert_on_negative = true;
            line = swap_inverse(&line);
        }
        let Some(tokens) = tokens(&entry.trade_mod.text, &line, invert, &mut entry.use_positive_sign) else { return };
        if !matches!(tokens.len(), 0 | 2 | 4) {
            return;
        }
        let all = categories.unwrap_or(mask);
        for category in all {
            if categories.is_none() && !can_spawn(&self.tags, m, category) {
                continue;
            }
            let range = self.mods.get_mut(mod_type).expect("mod type").get_mut(hash).expect("entry").ranges.entry(category.to_string()).or_insert(ModRange { min: 999999.0, max: -999999.0 });
            match tokens.as_slice() {
                [] => *range = ModRange { min: 1.0, max: 1.0 },
                [min, max] => {
                    range.min = range.min.min(*min);
                    range.max = range.max.max(*max);
                }
                [min1, max1, min2, max2] => {
                    range.min = range.min.min((min1 + min2) / 2.0);
                    range.max = range.max.max((max1 + max2) / 2.0);
                }
                _ => {}
            }
        }
    }

    /// `getTradeMod`: the first stat of the mod type's category listing the hash, and
    /// whether the line reads as the stat (false) or as its inverse (true).
    fn trade_mod(&self, mod_type: &str, hash: &str, line: &str) -> Option<(TradeStat, bool)> {
        let entries = stat_entries_in(self.stats, mod_type).unwrap_or_default();
        let entry = entries.iter().find(|v| {
            let ids = format!("{}|", lp::replace(&v.id, ".+..stat_", ""));
            lp::gmatch(&ids, "%d+").any(|id| id.str(0) == hash)
        })?;
        let plain = strip_values(line);
        let invert = strip_values(&entry.text) == swap_inverse(&plain) && strip_values(&entry.text) != plain;
        Some((entry.clone(), invert))
    }

    /// The Genesis tree's (breach) ring and belt mods, which have no weights for the slots:
    /// those tagged for the tree roll on the slots they don't weigh at zero, the crafted ones
    /// on the slot their name gives.
    fn genesis_tree_mods(&mut self, item: Option<&Table>, regular: &[&str]) {
        for (name, m) in item.into_iter().flat_map(|t| &t.map) {
            let Some(table) = m.as_table() else { continue };
            let m = ModRef::of(table);
            let mut tree_mod = false;
            let mut slots = vec!["Ring", "Belt"];
            for (key, value) in m.weights() {
                tree_mod |= GENESIS_TREE_KEYS.contains(&key);
                if (key == "belt" || key == "ring") && value == 0.0 {
                    slots.retain(|s| !s.eq_ignore_ascii_case(key));
                }
            }
            if tree_mod {
                self.process_mod(m, regular, Some(&slots));
                continue;
            }
            if name.starts_with("GenesisTreeRing") {
                self.process_mod(m, regular, Some(&["Ring"]));
            }
            if name.starts_with("GenesisTreeBelt") {
                self.process_mod(m, regular, Some(&["Belt"]));
            }
        }
    }

    /// Perfect essence mods, which have no equipment tags: each rolls on its item type.
    fn essence_mods(&mut self, item: Option<&Table>, essences: &Value, regular: &[&str]) {
        let item_mod = |name: &str| item.and_then(|t| t.get(name)).and_then(Value::as_table).map(ModRef::of);
        for (name, essence) in essences.as_table().into_iter().flat_map(|t| &t.map) {
            if !name.contains("Perfect") || name == "Metadata/Items/Currency/CurrencyPerfectEssenceAttribute" {
                continue;
            }
            for (item_type, mod_name) in essence.get("mods").as_table().into_iter().flat_map(|t| &t.map) {
                let category = if item_type == "Warstaff" { "Quarterstaff" } else { item_type.as_str() };
                if let Some(m) = mod_name.as_str().and_then(item_mod) {
                    self.process_mod(m, regular, Some(&[category]));
                }
            }
        }
        // The attribute essence's mod reads "% dex int or str"; its per-attribute mods
        // roll on amulets.
        for name in ["EssencePercentStrength1", "EssencePercentDexterity1", "EssencePercentIntelligence1"] {
            if let Some(m) = item_mod(name) {
                self.process_mod(m, regular, Some(&["Amulet"]));
            }
        }
    }

    /// The enchant stats allocating a passive, keyed by the node id after the `|` of their id.
    fn allocates_enchants(&mut self) {
        let stats = self.stats;
        for entry in stat_entries_in(stats, "AllocatesXEnchant").unwrap_or_default() {
            if !entry.text.starts_with("Allocates ") {
                continue;
            }
            let Some((_, node)) = entry.id.split_once('|') else { continue };
            let query_mod = QueryMod { trade_mod: entry.clone(), special_case_data: SpecialCase::default(), invert_on_negative: false, use_positive_sign: false, ranges: BTreeMap::new() };
            self.mods.get_mut("AllocatesXEnchant").expect("mod type").insert(node.to_string(), query_mod);
        }
    }

    /// Base implicits: the exclusive mod of the last implicit line one starts with, rolled on
    /// the categories listing the base's type. Bases granting a skill are skipped.
    fn implicit_mods(&mut self, data: &GameData, exclusive: Option<&Table>, regular: &[&str]) {
        for base in data.item_bases.values() {
            let Some(implicit) = base.implicit.as_deref().filter(|_| base.item_type != "Transcendent Limb") else { continue };
            let lines: Vec<&str> = implicit.split('\n').filter(|l| !l.is_empty()).collect();
            if lines.iter().any(|l| l.contains("Grants Skill:")) {
                continue;
            }
            let found = lines.iter().filter_map(|line| exclusive_mod(exclusive, line)).last();
            let Some(table) = found else { continue };
            let base_type = match &base.sub_type {
                Some(sub) => format!("{}: {sub}", base.item_type),
                None => base.item_type.clone(),
            };
            let categories: Vec<&str> = names().filter(|c| base_types(c).contains(&base_type.as_str())).collect();
            if !categories.is_empty() {
                self.process_mod(ModRef { kind: Some("Implicit"), table }, regular, Some(&categories));
            }
        }
    }

    /// Rune mods per slot type: weapons, armour and caster weapons, or the categories whose
    /// base type is the slot type.
    fn rune_mods(&mut self, runes: Option<&Table>, regular: &[&str]) {
        for rune in runes.into_iter().flat_map(|t| t.map.values()).filter_map(Value::as_table) {
            for (slot_type, mods) in &rune.map {
                let Some(table) = mods.as_table() else { continue };
                let categories: Vec<&str> = match slot_type.as_str() {
                    "weapon" => WEAPON_CATEGORIES.to_vec(),
                    "armour" => ARMOUR_CATEGORIES.to_vec(),
                    "caster" => CASTER_CATEGORIES.to_vec(),
                    other => names()
                        .filter(|c| base_types(c).iter().any(|opt| opt.to_lowercase() == other || (*opt == "Staff: Warstaff" && other == "warstaff")))
                        .collect(),
                };
                if categories.is_empty() {
                    continue;
                }
                for _ in &table.seq {
                    self.process_mod(ModRef { kind: Some("Rune"), table }, regular, Some(&categories));
                }
            }
        }
    }

    /// Item mods a rune influence lets a slot roll: those spawning with the influence's tag.
    fn rune_influence_mods(&mut self, item: Option<&Table>, regular: &[&str]) {
        for (slot, tags) in RUNE_INFLUENCES {
            let categories: Vec<&str> = if slot == "Weapon" { WEAPON_CATEGORIES.to_vec() } else { vec![slot] };
            for tag in tags {
                let mods: Vec<ModRef> = sorted_mods(item).into_iter().filter(|m| m.weights().any(|(key, value)| key == *tag && value > 0.0)).collect();
                self.generate_mod_data(mods, regular, Some(&categories));
            }
        }
    }
}

/// `canModSpawnForItemCategory`: whether some base of the category has a tag whose first
/// weight in the mod is positive.
fn can_spawn(tags: &BTreeMap<String, Vec<BTreeSet<String>>>, m: ModRef, category: &str) -> bool {
    for base_type in base_types(category) {
        for set in tags.get(*base_type).into_iter().flatten() {
            if let Some((_, value)) = m.weights().find(|(key, _)| set.contains(*key)) {
                if value > 0.0 {
                    return true;
                }
            }
        }
    }
    false
}

/// The mod lines the trade site words differently; returns the line to match and the
/// replacement texts to record.
fn special_case(line: String) -> (String, SpecialCase) {
    let mut special = SpecialCase::default();
    let line = match line.as_str() {
        "You can apply an additional Curse" => {
            special.override_mod_line_singular = Some(line.clone());
            "You can apply 1 additional Curses".to_string()
        }
        "Bow Attacks fire an additional Arrow" => {
            special.override_mod_line_singular = Some(line.clone());
            "Bow Attacks fire 1 additional Arrows".to_string()
        }
        _ if line.contains("Charm Slots") => {
            special.override_mod_line_plural = Some("+# Charm Slots".into());
            line.replace("Slots", "Slot")
        }
        _ => line,
    };
    (line, special)
}

/// The value of each `#` of the trade text, read from the line from the `#`'s position on:
/// `[min, max]` pairs, negated (and swapped) for inverted or negative values. `None` when a
/// value is missing.
fn tokens(trade_text: &str, line: &str, invert: bool, use_positive_sign: &mut bool) -> Option<Vec<f64>> {
    let mut tokens = Vec::new();
    let mut pound_end = 0;
    let mut offset = 0;
    while let Some(pound) = lp::find(trade_text, "[%+%-]?#", pound_end as i64 + 1, false) {
        pound_end = pound.end;
        let found = lp::find(line, VALUE, (pound.start + offset) as i64, false)?;
        let text = |i: usize| found.captures.get(i).map(|c| c.text().into_owned()).unwrap_or_default();
        let (sign, min_text, max_text) = (text(0), text(1), text(2));
        let min: f64 = min_text.parse().unwrap_or(0.0);
        let max = max_text.parse().unwrap_or(min);
        offset += found.end - found.start;
        let (min, max) = if invert != (sign == "-") { (-max, -min) } else { (min, max) };
        if sign == "+" {
            *use_positive_sign = true;
        }
        tokens.extend([min, max]);
    }
    Some(tokens)
}

/// The first exclusive mod by name whose first line is `line`. The Lua takes whichever
/// `pairs` reaches first, which varies between runs when several mods share the line.
fn exclusive_mod<'a>(exclusive: Option<&'a Table>, line: &str) -> Option<&'a Table> {
    exclusive?.map.values().filter_map(Value::as_table).find(|m| m.seq.first().and_then(Value::as_str) == Some(line))
}

fn strip_values(text: &str) -> String {
    lp::replace(text, VALUE_CHARS, "")
}
