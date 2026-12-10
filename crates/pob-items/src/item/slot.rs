//! `BuildModListForSlotNum`: one slot's mods, with local modifiers turned into
//! weapon, armour, flask, charm and jewel data.

use pob_core::common::{round, round_to};
use pob_core::{KeywordFlag, Mod, ModFlag, ModType, Table, TagType, Value, tag};

use super::Item;
use super::mod_list::{calc_local, calc_local_flag, list_values};
use crate::context::ItemContext;
use crate::lua::gsub;

const DAMAGE_TYPES: &[&str] = &["Physical", "Lightning", "Cold", "Fire", "Chaos"];

fn num(map: &Option<std::collections::BTreeMap<String, Value>>, key: &str) -> f64 {
    map.as_ref()
        .and_then(|m| m.get(key))
        .and_then(Value::as_num)
        .unwrap_or(0.0)
}

fn has(map: &Option<std::collections::BTreeMap<String, Value>>, key: &str) -> bool {
    map.as_ref()
        .and_then(|m| m.get(key))
        .is_some_and(Value::truthy)
}

/// `t[value.key] = value.value` for every `List(nil, name)` entry.
fn apply_data_list(table: &mut Table, mods: &[Mod], name: &str) {
    for value in list_values(mods, name) {
        let key = value.get("key").to_lua_string();
        table.set(key, value.get("value").clone());
    }
}

impl Item {
    pub(crate) fn build_mod_list_for_slot_num(
        &mut self,
        _ctx: &ItemContext,
        base_list: &mut Vec<Mod>,
        slot_num: Option<usize>,
    ) -> Vec<Mod> {
        let base = self.base.expect("item base");
        let mut slot_name = self.get_primary_slot();
        if slot_num == Some(2) {
            slot_name = gsub(&slot_name, "1", "2");
        }
        let hand = if slot_num == Some(1) {
            "MainHand"
        } else {
            "OffHand"
        };
        let other_slot = if slot_num == Some(1) { "2" } else { "1" };
        let source_slot: std::sync::Arc<str> = std::sync::Arc::from(slot_name.as_str());
        let mut mod_list: Vec<Mod> = Vec::new();
        'mods: for base_mod in base_list.iter() {
            let mut m = base_mod.clone();
            for t in m.tags.iter_mut() {
                if matches!(t.ty, TagType::SlotNumber | TagType::InSlot)
                    && t.num("num") != slot_num.map(|n| n as f64)
                {
                    continue 'mods;
                }
                for (_, v) in t.fields.iter_mut() {
                    if let Value::Str(s) = v {
                        let r = gsub(s, "{SlotName}", &slot_name);
                        let r = gsub(&r, "{Hand}", hand);
                        *s = gsub(&r, "{OtherSlotNum}", other_slot);
                    }
                }
            }
            m.source_slot = Some(source_slot.clone());
            mod_list.push(m);
        }
        let crafted_quality = calc_local(&mut mod_list, "Quality", ModType::Base, 0);
        if Some(crafted_quality) != self.crafted_quality {
            if let Some(previous) = self.crafted_quality {
                self.quality = Some(self.quality.unwrap_or(0.0) - previous + crafted_quality);
            }
            self.crafted_quality = Some(crafted_quality);
        }
        if let Some(q) = self.quality {
            mod_list.push(
                Mod::new(format!("Multiplier:QualityOn{slot_name}"), ModType::Base, q)
                    .with_source("Quality"),
            );
        }
        if self.spirit_value.is_some() {
            let spirit_base =
                base.spirit.unwrap_or(0.0) + calc_local(&mut mod_list, "Spirit", ModType::Base, 0);
            let spirit_inc = calc_local(&mut mod_list, "Spirit", ModType::Inc, 0);
            self.spirit_value = Some(round(spirit_base * (1.0 + spirit_inc / 100.0)));
        }
        if self.charm_limit.is_some() {
            self.charm_limit = Some(
                base.charm_limit.unwrap_or(0.0)
                    + calc_local(&mut mod_list, "CharmLimit", ModType::Base, 0),
            );
        }
        let quality = self.quality.unwrap_or(0.0);
        if base.weapon.is_some() {
            let data = self.weapon_data_for_slot(&mut mod_list, slot_num, quality);
            self.weapon_data
                .get_or_insert_with(Default::default)
                .insert(slot_num.unwrap_or(0), data);
        } else if base.armour.is_some() {
            self.build_armour_data(&mut mod_list, quality);
        } else if base.flask.is_some() {
            self.build_flask_data(&mut mod_list, base_list, quality);
        } else if base.charm.is_some() {
            self.build_charm_data(&mut mod_list, quality);
        } else if self.item_type.as_deref() == Some("Jewel") {
            self.build_jewel_data(&mut mod_list);
        }
        mod_list
    }

    fn weapon_data_for_slot(
        &self,
        mods: &mut Vec<Mod>,
        slot_num: Option<usize>,
        quality: f64,
    ) -> Table {
        let base = self.base.expect("item base");
        let weapon = base.weapon.as_ref().expect("weapon base");
        let w = |key: &str| weapon.get(key).copied();
        let mut data = Table::new();
        data.set("type", base.item_type.as_str());
        data.set("name", self.name.as_str());
        let speed_inc = calc_local(mods, "Speed", ModType::Inc, ModFlag::Attack)
            + (quality / 8.0
                * calc_local(
                    mods,
                    "AlternateQualityLocalAttackSpeedPer8Quality",
                    ModType::Inc,
                    0,
                ))
            .floor();
        data.set("AttackSpeedInc", speed_inc);
        let attack_rate = round_to(
            w("AttackRateBase").unwrap_or(0.0) * (1.0 + speed_inc / 100.0),
            2,
        );
        data.set("AttackRate", attack_rate);
        let range_bonus = calc_local(mods, "WeaponRange", ModType::Base, 0)
            + 10.0 * calc_local(mods, "WeaponRangeMetre", ModType::Base, 0)
            + (quality / 10.0
                * calc_local(
                    mods,
                    "AlternateQualityLocalWeaponRangePer10Quality",
                    ModType::Base,
                    0,
                ))
            .floor();
        data.set("rangeBonus", range_bonus);
        data.set("range", w("Range").unwrap_or(0.0) + range_bonus);
        if let Some(reload) = w("ReloadTimeBase") {
            let reload_inc =
                calc_local(mods, "ReloadSpeed", ModType::Inc, ModFlag::Attack) + speed_inc;
            data.set("ReloadSpeedInc", reload_inc);
            data.set(
                "ReloadTime",
                round_to(reload / (1.0 + reload_inc / 100.0), 2),
            );
        }
        let local_inc_ele = calc_local(mods, "LocalElementalDamage", ModType::Inc, 0);
        let mut elemental_dps: Option<f64> = None;
        for dmg in DAMAGE_TYPES {
            let mut min = w(&format!("{dmg}Min")).unwrap_or(0.0)
                + calc_local(mods, &format!("{dmg}Min"), ModType::Base, 0);
            let mut max = w(&format!("{dmg}Max")).unwrap_or(0.0)
                + calc_local(mods, &format!("{dmg}Max"), ModType::Base, 0);
            if *dmg == "Physical" {
                let phys_inc = calc_local(mods, "PhysicalDamage", ModType::Inc, 0);
                let quality_scalar =
                    if calc_local(mods, "AlternateQualityWeapon", ModType::Base, 0) > 0.0 {
                        0.0
                    } else {
                        quality
                    };
                min = round(min * (1.0 + phys_inc / 100.0) * (1.0 + quality_scalar / 100.0));
                max = round(max * (1.0 + phys_inc / 100.0) * (1.0 + quality_scalar / 100.0));
            } else if *dmg != "Chaos" {
                let local_inc =
                    calc_local(mods, &format!("Local{dmg}Damage"), ModType::Inc, 0) + local_inc_ele;
                min = round(min * (1.0 + local_inc / 100.0));
                max = round(max * (1.0 + local_inc / 100.0));
            }
            if min > 0.0 && max > 0.0 {
                data.set(format!("{dmg}Min"), min);
                data.set(format!("{dmg}Max"), max);
                let dps = (min + max) / 2.0 * attack_rate;
                data.set(format!("{dmg}DPS"), dps);
                if *dmg != "Physical" && *dmg != "Chaos" {
                    elemental_dps = Some(elemental_dps.unwrap_or(0.0) + dps);
                    data.set("ElementalDPS", elemental_dps);
                }
            }
        }
        let crit_base =
            w("CritChanceBase").unwrap_or(0.0) + calc_local(mods, "CritChance", ModType::Base, 0);
        let crit_inc = calc_local(mods, "CritChance", ModType::Inc, 0)
            + (quality / 4.0
                * calc_local(
                    mods,
                    "AlternateQualityLocalCritChancePer4Quality",
                    ModType::Inc,
                    0,
                ))
            .floor();
        data.set(
            "CritChance",
            round_to(crit_base * (1.0 + crit_inc / 100.0), 2),
        );
        apply_data_list(&mut data, mods, "WeaponData");
        let var = if slot_num == Some(1) {
            "MainHandAttack"
        } else {
            "OffHandAttack"
        };
        for m in mods.iter_mut() {
            // Accuracy, crit damage bonus, life/mana on hit and leech are local to the weapon.
            let local_to_weapon = ((m.name == "Accuracy" || m.name == "CritMultiplier")
                && m.flags == 0)
                || (m.name == "ImpaleChance" && m.flags != ModFlag::Spell)
                || (matches!(
                    m.name.as_str(),
                    "LifeOnHit"
                        | "ManaOnHit"
                        | "PhysicalDamageLifeLeech"
                        | "PhysicalDamageManaLeech"
                ) && m.flags == ModFlag::Attack);
            let local_ailment = matches!(m.name.as_str(), "PoisonChance" | "BleedChance")
                && m.flags != ModFlag::Spell
                && (m.tags.is_empty()
                    || (m.tags.len() == 1
                        && m.tags[0].ty == TagType::Condition
                        && m.tags[0].str("var") == Some("CriticalStrike")));
            if (local_to_weapon
                && (m.keyword_flags == 0 || m.keyword_flags == KeywordFlag::Attack)
                && m.tags.is_empty())
                || local_ailment
            {
                m.tags.push(tag!(Condition, var = var));
            }
        }
        let total: f64 = DAMAGE_TYPES
            .iter()
            .map(|d| {
                data.get(&format!("{d}DPS"))
                    .and_then(Value::as_num)
                    .unwrap_or(0.0)
            })
            .sum();
        data.set("TotalDPS", total);
        data
    }

    fn build_armour_data(&mut self, mods: &mut Vec<Mod>, quality: f64) {
        let base = self.base.expect("item base");
        let armour = base.armour.as_ref().expect("armour base");
        let b = |key: &str| armour.get(key).copied().unwrap_or(0.0);
        let mut c = |name: &str, ty: ModType| calc_local(mods, name, ty, 0);
        let armour_base = c("Armour", ModType::Base) + b("Armour");
        let armour_evasion_base = c("ArmourAndEvasion", ModType::Base);
        let evasion_base = c("Evasion", ModType::Base) + b("Evasion");
        let evasion_es_base = c("EvasionAndEnergyShield", ModType::Base);
        let es_base = c("EnergyShield", ModType::Base) + b("EnergyShield");
        let armour_es_base = c("ArmourAndEnergyShield", ModType::Base);
        let ward_base = c("Ward", ModType::Base) + b("Ward");
        let evasion_per_level = c("EvasionPerLevel", ModType::Base);
        let es_per_level = c("EnergyShieldPerLevel", ModType::Base);
        let ward_per_level = c("WardPerLevel", ModType::Base);
        let armour_inc = c("Armour", ModType::Inc);
        let armour_evasion_inc = c("ArmourAndEvasion", ModType::Inc);
        let evasion_inc = c("Evasion", ModType::Inc);
        let evasion_es_inc = c("EvasionAndEnergyShield", ModType::Inc);
        let es_inc = c("EnergyShield", ModType::Inc);
        let ward_inc = c("Ward", ModType::Inc);
        let armour_es_inc = c("ArmourAndEnergyShield", ModType::Inc);
        let defences_inc = c("Defences", ModType::Inc);
        let quality_scalar = if c("AlternateQualityArmour", ModType::Base) > 0.0 {
            0.0
        } else {
            quality
        };
        let q = 1.0 + quality_scalar / 100.0;

        let data = self.armour_data.get_or_insert_with(Table::new);
        data.set("ArmourBase", b("Armour"));
        data.set(
            "Armour",
            round(
                (armour_base + armour_evasion_base + armour_es_base)
                    * (1.0
                        + (armour_inc + armour_evasion_inc + armour_es_inc + defences_inc) / 100.0)
                    * q,
            ),
        );
        data.set("EvasionBase", b("Evasion"));
        let evasion_mult =
            1.0 + (evasion_inc + armour_evasion_inc + evasion_es_inc + defences_inc) / 100.0;
        data.set(
            "Evasion",
            round((evasion_base + armour_evasion_base + evasion_es_base) * evasion_mult * q),
        );
        data.set("EnergyShieldBase", b("EnergyShield"));
        let es_mult = 1.0 + (es_inc + armour_es_inc + evasion_es_inc + defences_inc) / 100.0;
        data.set(
            "EnergyShield",
            round((es_base + evasion_es_base + armour_es_base) * es_mult * q),
        );
        data.set("WardBase", b("Ward"));
        let ward_mult = 1.0 + (ward_inc + defences_inc) / 100.0;
        data.set("Ward", round(ward_base * ward_mult * q));
        data.set("EvasionPerLevel", evasion_per_level * evasion_mult * q);
        data.set("EnergyShieldPerLevel", es_per_level * es_mult * q);
        data.set("WardPerLevel", ward_per_level * ward_mult * q);
        if let Some(block) = armour.get("BlockChance") {
            let block_base = block + calc_local(mods, "BlockChance", ModType::Base, 0);
            let block_inc = calc_local(mods, "BlockChance", ModType::Inc, 0);
            data.set(
                "BlockChance",
                (block_base * (1.0 + block_inc / 100.0)).floor(),
            );
        }
        if let Some(penalty) = armour.get("MovementPenalty") {
            let mut m = Mod::new("MovementSpeed", ModType::Base, -penalty).with_tag(tag!(
                Condition,
                var = "IgnoreMovementPenalties",
                neg = true
            ));
            m.source = Some(self.mod_source.clone());
            mods.push(m);
        }
        let data = self.armour_data.as_mut().expect("armour data");
        apply_data_list(data, mods, "ArmourData");
    }

    fn build_flask_data(&mut self, mods: &mut Vec<Mod>, base_list: &mut Vec<Mod>, quality: f64) {
        let flask = &self.base.expect("item base").flask;
        let mut data = Table::new();
        let duration_inc = calc_local(mods, "Duration", ModType::Inc, 0);
        let duration_more = calc_local(mods, "Duration", ModType::More, 0);
        if has(flask, "life") || has(flask, "mana") {
            let instant = calc_local(mods, "FlaskInstantRecovery", ModType::Base, 0);
            data.set("instantPerc", instant);
            let recovery_mod = 1.0 + calc_local(mods, "FlaskRecovery", ModType::Inc, 0) / 100.0;
            let rate_mod = 1.0 + calc_local(mods, "FlaskRecoveryRate", ModType::Inc, 0) / 100.0;
            data.set(
                "duration",
                round_to(
                    num(flask, "duration") * (1.0 + duration_inc / 100.0) / rate_mod
                        * duration_more,
                    1,
                ),
            );
            for (resource, extra) in [("life", true), ("mana", false)] {
                if !has(flask, resource) {
                    continue;
                }
                let total_base = num(flask, resource) * (1.0 + quality / 100.0) * recovery_mod;
                let instant_amount = total_base * instant / 100.0;
                let gradual = total_base * (1.0 - instant / 100.0);
                data.set(format!("{resource}Base"), total_base);
                data.set(format!("{resource}Instant"), instant_amount);
                data.set(format!("{resource}Gradual"), gradual);
                data.set(format!("{resource}Total"), instant_amount + gradual);
                if extra {
                    data.set(
                        "lifeAdditional",
                        calc_local(mods, "FlaskAdditionalLifeRecovery", ModType::Base, 0),
                    );
                    data.set(
                        "lifeEffectNotRemoved",
                        calc_local_flag(base_list, "LifeFlaskEffectNotRemoved", 0),
                    );
                } else {
                    data.set(
                        "manaEffectNotRemoved",
                        calc_local_flag(base_list, "ManaFlaskEffectNotRemoved", 0),
                    );
                }
            }
        }
        self.set_charge_data(
            &mut data,
            mods,
            num(flask, "chargesMax"),
            num(flask, "chargesUsed"),
            "FlaskEffect",
        );
        apply_data_list(&mut data, mods, "FlaskData");
        self.flask_data = Some(data);
    }

    fn build_charm_data(&mut self, mods: &mut Vec<Mod>, quality: f64) {
        let charm = &self.base.expect("item base").charm;
        let mut data = Table::new();
        let duration_inc = calc_local(mods, "Duration", ModType::Inc, 0);
        let duration_more = calc_local(mods, "Duration", ModType::More, 0);
        data.set(
            "duration",
            round_to(
                num(charm, "duration")
                    * (1.0 + duration_inc / 100.0)
                    * (1.0 + quality / 100.0)
                    * duration_more,
                1,
            ),
        );
        self.set_charge_data(
            &mut data,
            mods,
            num(charm, "chargesMax"),
            num(charm, "chargesUsed"),
            "CharmEffect",
        );
        apply_data_list(&mut data, mods, "CharmData");
        self.charm_data = Some(data);
    }

    fn set_charge_data(
        &self,
        data: &mut Table,
        mods: &mut Vec<Mod>,
        charges_max: f64,
        charges_used: f64,
        effect: &str,
    ) {
        let max_base = charges_max + calc_local(mods, "FlaskCharges", ModType::Base, 0);
        data.set(
            "chargesMax",
            max_base * (1.0 + calc_local(mods, "FlaskCharges", ModType::Inc, 0) / 100.0),
        );
        data.set(
            "chargesUsed",
            (charges_used * (1.0 + calc_local(mods, "FlaskChargesUsed", ModType::Inc, 0) / 100.0))
                .floor(),
        );
        data.set(
            "gainBase",
            calc_local(mods, "FlaskChargesGenerated", ModType::Base, 0),
        );
        data.set(
            "gainInc",
            calc_local(mods, "FlaskChargesGained", ModType::Inc, 0),
        );
        data.set(
            "gainMod",
            1.0 + calc_local(mods, "FlaskChargeRecovery", ModType::Inc, 0) / 100.0,
        );
        let effect_inc = calc_local(mods, effect, ModType::Inc, 0);
        data.set(
            "effectInc",
            effect_inc + calc_local(mods, "LocalEffect", ModType::Inc, 0),
        );
    }

    fn build_jewel_data(&mut self, mods: &mut Vec<Mod>) {
        if self.name.contains("Grand Spectrum") {
            let spectrum = Mod::new("Multiplier:GrandSpectrum", ModType::Base, 1.0)
                .with_source(self.name.clone());
            mods.push(spectrum.clone());
            mods.push(
                Mod::new(
                    "MinionModifier",
                    ModType::List,
                    Table::new().with("mod", spectrum),
                )
                .with_source(self.name.clone()),
            );
        }
        let data = self.jewel_data.get_or_insert_with(Table::new);
        // Rebuilt from scratch: this runs again whenever the slot lists are rebuilt, so
        // appending would apply the radius functions repeatedly.
        let funcs = list_values(mods, "JewelFunc");
        data.set(
            "funcList",
            if funcs.is_empty() {
                Value::Nil
            } else {
                Value::list(funcs)
            },
        );
        apply_data_list(data, mods, "JewelData");
        for class_name in list_values(mods, "AlternateClassStart") {
            data.set("alternateClassStart", class_name);
        }
        // `ModList:List` always returns a table, so this is always set.
        let mut keystones = Table::new();
        apply_data_list(&mut keystones, mods, "FromNothingKeystones");
        data.set("fromNothingKeystones", Value::table(keystones));
    }
}
