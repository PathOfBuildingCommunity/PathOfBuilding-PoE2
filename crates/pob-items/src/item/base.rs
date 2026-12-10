//! Base type handling: setting and resolving the base, quality defaults, spawn
//! weights, socket augment types and slots.

use std::collections::BTreeMap;

use pob_core::Value;
use pob_core::common::round;
use pob_data::ItemBase;

use super::Item;
use crate::context::ItemContext;
use crate::lua::{gsub, lower};
use crate::tools::get_runeforged_prefix;

/// `normaliseModLine`: numbers and ranges collapse to `#`, lower case, one line.
pub(crate) fn normalise_mod_line(line: &str) -> String {
    let s = gsub(line, "%d+%.?%d*", "#");
    let s = gsub(&s, "%(%-?#%-#%)", "#");
    gsub(&lower(&s), "\n", " ")
}

/// Base implicits can carry tags, e.g. "{variant:1}Grants Skill: Level (1-20) Arctic Armour".
fn implicit_match_key(line: &str) -> String {
    normalise_mod_line(&gsub(line, "{[^}]*}", ""))
}

impl Item {
    pub fn set_base(&mut self, base: &'static ItemBase) {
        let data = pob_data::global();
        self.item_type = Some(base.item_type.clone());
        self.base = Some(base);
        self.charm_limit = base.charm_limit;
        self.spirit_value = base.spirit;
        let mods = |key: &str| data.item_mods.get(key).and_then(Value::as_table);
        self.affixes = base
            .sub_type
            .as_ref()
            .and_then(|sub| mods(&format!("{}{sub}", base.item_type)))
            .or_else(|| mods(&base.item_type))
            .or_else(|| mods("Item"));
        self.corruptible = !self.sanctified
            && !matches!(
                base.item_type.as_str(),
                "Flask" | "Charm" | "Transcendent Limb"
            );
        self.requirements.str = base.req.str.unwrap_or(0.0);
        self.requirements.dex = base.req.dex.unwrap_or(0.0);
        self.requirements.int = base.req.int.unwrap_or(0.0);
        self.default_socket_color = Some("S".into());
    }

    /// Picks the base among same-named candidates that best fits the parsed implicits,
    /// requirements and (for ties between weapons) the pasted weapon stats.
    pub(crate) fn resolve_base_candidate(
        &self,
        ctx: &ItemContext,
        saved_base_id: Option<&str>,
        reported_level: Option<f64>,
        reported_attribute_req: &BTreeMap<String, f64>,
        reported_weapon_stats: &BTreeMap<&'static str, f64>,
    ) -> &'static ItemBase {
        let candidates = self.base_candidates.as_ref().expect("base candidates");
        if let Some(base) = candidates
            .iter()
            .find(|b| Some(b.id.as_str()) == saved_base_id)
        {
            return base;
        }
        let implicit_keys: Vec<String> = self
            .implicit_mod_lines
            .iter()
            .filter(|l| self.check_mod_line_variant(l))
            .map(|l| implicit_match_key(&l.line))
            .collect();
        let mut best_bases: Vec<&'static ItemBase> = Vec::new();
        let mut best_score = None;
        for &base in candidates {
            let mut score = 0i64;
            for line in &base.implicit_lines {
                score += if implicit_keys.contains(&implicit_match_key(line)) {
                    1
                } else {
                    -1
                };
            }
            if let Some(reported) = reported_level {
                let base_level = base.req.level.unwrap_or(1.0);
                if base_level == reported {
                    score += 1;
                } else if base_level > reported {
                    score -= 1;
                }
            }
            for (attribute, value) in reported_attribute_req {
                let req = match attribute.as_str() {
                    "str" => base.req.str,
                    "dex" => base.req.dex,
                    "int" => base.req.int,
                    _ => None,
                };
                score += if *value == req.unwrap_or(0.0) { 1 } else { -1 };
            }
            if best_score.is_none_or(|b| score > b) {
                best_bases = vec![base];
                best_score = Some(score);
            } else if best_score == Some(score) {
                best_bases.push(base);
            }
        }
        if best_bases.len() == 1
            || best_bases[0].weapon.is_none()
            || reported_weapon_stats.is_empty()
        {
            return best_bases[0];
        }
        // Pasted weapon stats include local mods, so compare a copy of this item on each tied base.
        let mut best: Option<(&'static ItemBase, i64)> = None;
        for base in best_bases {
            let mut copy = Item::default();
            copy.parse_raw(ctx, &self.raw.clone(), None, false, Some(&base.id));
            let weapon_data = copy.weapon_data.as_ref().and_then(|w| w.get(&1));
            let mut score = 0;
            for (stat, value) in reported_weapon_stats {
                let have = weapon_data
                    .and_then(|w| w.get(stat))
                    .and_then(Value::as_num)
                    .unwrap_or(0.0);
                score += if (have - value).abs() < 0.01 { 1 } else { -1 };
            }
            if best.is_none_or(|(_, b)| score > b) {
                best = Some((base, score));
            }
        }
        best.expect("tied bases").0
    }

    pub fn normalise_quality(&mut self, ctx: &ItemContext) {
        let Some(base_quality) = self.base.and_then(|b| b.quality) else {
            return;
        };
        match self.quality {
            None => self.quality = Some(0.0),
            Some(q) => {
                // Charms cannot be modified by quality currency.
                let charm = self.base.is_some_and(|b| b.item_type == "Charm");
                if self.unique_id.is_none()
                    && !self.corrupted
                    && !self.mirrored
                    && !charm
                    && q < base_quality
                {
                    self.quality = Some(ctx.settings.default_item_quality);
                }
            }
        }
    }

    /// `GetModSpawnWeight(mod, includeTags, excludeTags)`.
    pub fn get_mod_spawn_weight(
        &self,
        m: &Value,
        include_tags: Option<&dyn Fn(&str) -> bool>,
        exclude_tags: Option<&dyn Fn(&str) -> bool>,
    ) -> f64 {
        let Some(base) = self.base else { return 0.0 };
        let has_tag = |key: &str| base.tags.contains(key);
        let included = |key: &str| include_tags.is_some_and(|f| f(key));
        let excluded = |key: &str| exclude_tags.is_some_and(|f| f(key));
        let strings = |key: &str| -> Vec<String> {
            m.get(key)
                .as_table()
                .map(|t| t.seq.iter().map(Value::to_lua_string).collect())
                .unwrap_or_default()
        };
        let nums = |key: &str| -> Vec<f64> {
            m.get(key)
                .as_table()
                .map(|t| t.seq.iter().map(|v| v.num_or(0.0)).collect())
                .unwrap_or_default()
        };
        let mut weight = 0.0;
        let weight_val = nums("weightVal");
        for (i, key) in strings("weightKey").iter().enumerate() {
            if has_tag(key) || (included(key) && !excluded(key)) {
                weight = weight_val.get(i).copied().unwrap_or(0.0);
                break;
            }
        }
        let multiplier_val = nums("weightMultiplierVal");
        for (i, key) in strings("weightMultiplierKey").iter().enumerate() {
            if (has_tag(key) || included(key)) && !excluded(key) {
                weight = weight * multiplier_val.get(i).copied().unwrap_or(0.0) / 100.0;
                break;
            }
        }
        weight
    }

    /// The broad ("weapon", "armour", "caster") and specific socket augment types.
    pub fn get_socketed_augment_types(&self) -> (Option<String>, String) {
        let base = self.base.expect("item base");
        let sub_type = base.sub_type.as_deref().map(lower);
        let item_type = lower(&base.item_type);
        let broad = if base.weapon.is_some() {
            Some("weapon")
        } else if base.armour.is_some() {
            Some("armour")
        } else if ["wand", "staff", "sceptre"]
            .iter()
            .any(|t| base.tags.contains(*t))
        {
            Some("caster")
        } else {
            None
        };
        let specific = match (sub_type.as_deref(), item_type.as_str()) {
            (Some("warstaff"), _) => "quarterstaff".to_string(),
            (Some("evasion"), "shield") => "buckler".to_string(),
            _ => item_type.clone(),
        };
        if let Some(over) = &self.socketed_augment_type_override {
            return (Some("armour".into()), over.clone());
        }
        (broad.map(str::to_string), specific)
    }

    /// The name of the slot this item is equipped in.
    pub fn get_primary_slot(&self) -> String {
        let base = self.base.expect("item base");
        let ty = self.item_type.as_deref().unwrap_or("");
        if base.weapon.is_some() || matches!(base.item_type.as_str(), "Wand" | "Sceptre" | "Staff")
        {
            "Weapon 1".into()
        } else if ty == "Quiver" || ty == "Shield" {
            "Weapon 2".into()
        } else if ty == "Ring" {
            "Ring 1".into()
        } else if ty == "Flask" {
            "Flask 1".into()
        } else if base.sub_type.as_deref() == Some("Transcendent Leg") {
            "Leg 1".into()
        } else if base.sub_type.as_deref() == Some("Transcendent Arm") {
            "Arm 1".into()
        } else {
            ty.to_string()
        }
    }

    /// An armour value including its per-level part at `level`.
    pub fn get_armour_data_value(&self, name: &str, level: Option<f64>) -> f64 {
        let Some(armour) = &self.armour_data else {
            return 0.0;
        };
        let num = |key: &str| armour.get(key).and_then(Value::as_num).unwrap_or(0.0);
        num(name) + round(num(&format!("{name}PerLevel")) * level.unwrap_or(0.0))
    }

    /// `GetUniqueDBItem`: this unique's database entry, also matching a runeforged base
    /// to its original.
    pub fn get_unique_db_item<'a>(&self, ctx: &ItemContext<'a>) -> Option<&'a Item> {
        if !self.is_unique_or_relic() {
            return None;
        }
        let db = ctx.unique_db?;
        if let Some(item) = db.list.get(&self.name) {
            return Some(item);
        }
        let (title, base_name) = (self.title.as_ref()?, self.base_name.as_ref()?);
        let prefix = get_runeforged_prefix(base_name)?;
        let original = base_name.get(prefix.len() + 1..).unwrap_or("");
        db.list.get(&format!("{title}, {original}"))
    }
}
