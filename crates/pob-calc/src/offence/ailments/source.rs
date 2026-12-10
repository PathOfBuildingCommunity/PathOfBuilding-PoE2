//! The local functions of the ailment pass loop: `checkWeapon1HFlags`, `canDoAilment`,
//! the source damage functions and `calcAilmentDamage`.

use pob_core::{ModFlag, Value};

use super::{Scope, ailment_data};
use crate::breakdown::fmt;
use crate::mod_store::ModCfg;
use crate::offence::{DMG_TYPES, push_line};

/// The results of `calcMinMaxUnmitigatedAilmentSourceDamage`.
pub(super) struct SourceDamage {
    pub hit_min: f64,
    pub hit_max: f64,
    pub crit_min: f64,
    pub crit_max: f64,
}

/// The results of `calcMinMaxPoiseSourceDamage`.
pub(super) struct PoiseSourceDamage {
    pub hit_min: f64,
    pub hit_max: f64,
    pub hit_avg: f64,
    pub crit_min: f64,
    pub crit_max: f64,
    pub crit_avg: f64,
    /// `poseDamageAvg`: the average weighted by crit chance.
    pub avg: f64,
}

impl Scope<'_, '_> {
    /// `checkWeapon1HFlags(targetCfg)`: copies the pass's `Weapon1H` flag onto `target`.
    pub(super) fn check_weapon1h_flags(&self, target: &mut ModCfg) {
        target.flags |= self.cfg().flags & ModFlag::Weapon1H;
    }

    /// `canDoAilment(ailmentType, damageType, defaultDamageTypes)`.
    pub(super) fn can_do_ailment(&self, ailment: &str, damage_type: &str, default_types: Option<&Value>) -> bool {
        if !self.ctx.can_deal(damage_type) {
            return false;
        }
        let sml = &self.ctx.skill_mod_list;
        let cfg = Some(self.cfg());
        let is_default = default_types.is_some_and(|t| t.get(damage_type).truthy());
        let is_associated = ailment_data(ailment).get("associatedType").as_str() == Some(damage_type);
        if is_default || is_associated {
            return !sml.flag(cfg, &[&format!("{damage_type}Cannot{ailment}")]) && !sml.flag(cfg, &[&format!("Cannot{ailment}")]);
        }
        sml.flag(cfg, &[&format!("{damage_type}Can{ailment}")]) || sml.flag(cfg, &[&format!("Can{ailment}")])
    }

    /// `calcAverageUnmitigatedSourceDamage(ailment, defaultDamageTypes)`: the average hit
    /// and crit damage of the types that can inflict the ailment.
    pub(super) fn calc_average_unmitigated_source_damage(&self, ailment: &str, default_types: Option<&Value>) -> (f64, f64) {
        let can_crit = !self.ctx.skill_mod_list.flag(Some(self.cfg()), &["AilmentsAreNeverFromCrit"]);
        let (mut hit, mut crit) = (0.0, 0.0);
        for damage_type in DMG_TYPES {
            if !self.can_do_ailment(ailment, damage_type, default_types) {
                continue;
            }
            hit += self.out_num(&format!("{damage_type}HitAverage"));
            if can_crit {
                crit += self.out_num(&format!("{damage_type}CritAverage"));
            }
        }
        (hit, crit)
    }

    /// `calcMinMaxUnmitigatedAilmentSourceDamage(ailment, defaultDamageTypes, afterMitigation)`.
    /// Writes `output[ailment..damageType.."Min"/"Max"]`.
    pub(super) fn calc_min_max_unmitigated_ailment_source_damage(
        &self,
        ailment: &str,
        default_types: Option<&Value>,
        after_mitigation: bool,
    ) -> SourceDamage {
        let sml = &self.ctx.skill_mod_list;
        let cfg = Some(self.cfg());
        let can_crit = !sml.flag(cfg, &["AilmentsAreNeverFromCrit"]);
        let mut total = SourceDamage { hit_min: 0.0, hit_max: 0.0, crit_min: 0.0, crit_max: 0.0 };
        for damage_type in DMG_TYPES {
            if !self.can_do_ailment(ailment, damage_type, default_types) {
                continue;
            }
            let hit_override = sml.override_num(cfg, &[&format!("{ailment}{damage_type}HitDamage")]);
            let eff_mult = if after_mitigation { self.output().borrow().get(&format!("{damage_type}EffMult")).unwrap_or(1.0) } else { 1.0 };
            let more = sml.more(cfg, &[&format!("{damage_type}{ailment}Buildup")]) * eff_mult;
            let stored = |key: &str| self.output().borrow().get(&format!("{damage_type}{key}")).unwrap_or(0.0);
            let hit_min = hit_override.unwrap_or_else(|| stored("StoredHitMin"));
            let hit_max = hit_override.unwrap_or_else(|| stored("StoredHitMax"));
            total.hit_min += hit_min * more;
            total.hit_max += hit_max * more;
            self.set_out(format!("{ailment}{damage_type}Min"), hit_min * more);
            self.set_out(format!("{ailment}{damage_type}Max"), hit_max * more);
            if can_crit {
                let crit_override = sml.override_num(cfg, &[&format!("{ailment}{damage_type}CritDamage")]);
                total.crit_min += crit_override.unwrap_or_else(|| stored("StoredCritMin")) * more;
                total.crit_max += crit_override.unwrap_or_else(|| stored("StoredCritMax")) * more;
            }
        }
        total
    }

    /// `calcMinMaxPoiseSourceDamage(ailment, defaultDamageTypes)`. Writes
    /// `output[ailment..damageType.."Min"/"Max"]`.
    pub(super) fn calc_min_max_poise_source_damage(&self, ailment: &str, default_types: Option<&Value>) -> PoiseSourceDamage {
        let sml = &self.ctx.skill_mod_list;
        let cfg = Some(self.cfg());
        let can_crit = !sml.flag(cfg, &["AilmentsAreNeverFromCrit"]);
        let mut total = PoiseSourceDamage { hit_min: 0.0, hit_max: 0.0, hit_avg: 0.0, crit_min: 0.0, crit_max: 0.0, crit_avg: 0.0, avg: 0.0 };
        let crit_chance = self.out_num("CritChance");
        for damage_type in DMG_TYPES {
            if !self.can_do_ailment(ailment, damage_type, default_types) {
                continue;
            }
            let hit_override = sml.override_num(cfg, &[&format!("{ailment}{damage_type}HitDamage")]);
            let more = sml.more(cfg, &[&format!("{damage_type}{ailment}Buildup")]);
            let out_or = |key: &str, default: f64| self.output().borrow().get(&format!("{damage_type}{key}")).unwrap_or(default);
            let hit_min = hit_override.unwrap_or_else(|| out_or("StoredHitMin", 0.0));
            let hit_max = hit_override.unwrap_or_else(|| out_or("StoredHitMax", 0.0));
            let average = hit_override.unwrap_or_else(|| out_or("HitAverage", 0.0));
            let eff_multi = out_or("EffMult", 1.0);
            total.hit_min += hit_min * more * eff_multi;
            total.hit_max += hit_max * more * eff_multi;
            total.hit_avg += average * more;
            self.set_out(format!("{ailment}{damage_type}Min"), hit_min * more);
            self.set_out(format!("{ailment}{damage_type}Max"), hit_max * more);
            // The Lua overwrites the max with the average.
            self.set_out(format!("{ailment}{damage_type}Max"), average * more);
            if can_crit {
                let crit_override = sml.override_num(cfg, &[&format!("{ailment}{damage_type}CritDamage")]);
                total.crit_min += crit_override.unwrap_or_else(|| out_or("StoredCritMin", 0.0)) * more * eff_multi;
                total.crit_max += crit_override.unwrap_or_else(|| out_or("StoredCritMax", 0.0)) * more * eff_multi;
                total.crit_avg += crit_override.unwrap_or_else(|| out_or("CritAverage", 0.0)) * more;
            }
        }
        total.avg = if can_crit {
            total.hit_avg * (1.0 - crit_chance / 100.0) + total.crit_avg * crit_chance / 100.0
        } else {
            total.hit_avg
        };
        total
    }

    /// `calcAilmentDamage(ailment, sourceCritChance, sourceHitDmg, sourceCritDmg,
    /// hideFromBreakdown)`: sets `output[ailment.."Chance"]` and returns the base damage,
    /// weighted by the share of applications from hits and crits.
    pub(super) fn calc_ailment_damage(&self, ailment: &str, source_crit_chance: f64, source_hit_dmg: f64, source_crit_dmg: f64, hide_from_breakdown: bool) -> f64 {
        let chance_on_hit = self.out_num(&format!("{ailment}ChanceOnHit"));
        let chance_on_crit = self.out_num(&format!("{ailment}ChanceOnCrit"));
        let chance_from_hit = chance_on_hit * (1.0 - source_crit_chance / 100.0);
        let chance_from_crit = chance_on_crit * source_crit_chance / 100.0;
        let chance = chance_from_hit + chance_from_crit;
        self.set_out(format!("{ailment}Chance"), chance);
        let base_from_hit = source_hit_dmg * chance_from_hit / (chance_from_hit + chance_from_crit);
        let base_from_crit = source_crit_dmg * chance_from_crit / (chance_from_hit + chance_from_crit);
        let base_val = base_from_hit + base_from_crit;
        let source_mult = self.ctx.skill_mod_list.more(Some(self.cfg()), &[&format!("{ailment}AsThoughDealing")]);
        let Some(b) = self.breakdown().filter(|_| !hide_from_breakdown) else { return base_val };
        let start_section = |key: &str| {
            if !b.borrow_mut().entry(key).seq.is_empty() {
                push_line(b, key, "");
            }
            if self.ctx.is_attack {
                push_line(b, key, format!("{}:", self.pass.label));
            }
        };
        if chance != 0.0 {
            let key = format!("{ailment}Chance");
            let push = |line: String| push_line(b, &key, line);
            start_section(&key);
            push(fmt("Chance on Non-crit: %d%%", &[chance_on_hit.into()]));
            push(fmt("Chance on Crit: %d%%", &[chance_on_crit.into()]));
            if chance_on_hit != chance_on_crit {
                push("Combined chance:".to_string());
                push(fmt("%d x (1 - %.4f) ^8(chance from non-crits)", &[chance_on_hit.into(), (source_crit_chance / 100.0).into()]));
                push(fmt("+ %d x %.4f ^8(chance from crits)", &[chance_on_crit.into(), (source_crit_chance / 100.0).into()]));
                let chance_per_hit = chance_on_hit * (1.0 - source_crit_chance / 100.0) + chance_on_crit * source_crit_chance / 100.0;
                push(fmt("= %.2f", &[chance_per_hit.into()]));
            }
        }
        if base_val > 0.0 {
            let key = format!("{ailment}DPS");
            let push = |line: String| push_line(b, &key, line);
            start_section(&key);
            let as_though_lines = || {
                push(fmt("x %.2f ^8(inflicting as though dealing more damage)", &[source_mult.into()]));
                push(fmt("= %.1f", &[(base_val * source_mult).into()]));
            };
            if source_hit_dmg == source_crit_dmg || self.out_num("CritChance") == 0.0 {
                push(format!("Total base DPS per {ailment}:"));
                push(fmt("%.1f ^8(source damage)", &[source_hit_dmg.into()]));
                if source_mult > 1.0 {
                    as_though_lines();
                }
                return base_val;
            }
            let total_chance = chance_from_hit + chance_from_crit;
            if base_from_hit > 0.0 {
                push("Damage from Non-crits:".to_string());
                push(fmt("%.1f ^8(source damage from non-crits)", &[source_hit_dmg.into()]));
                push(fmt("x %.3f ^8(portion of instances created by non-crits)", &[(chance_from_hit / total_chance).into()]));
                if source_mult == 1.0 || base_from_crit != 0.0 {
                    push(fmt("= %.1f", &[base_from_hit.into()]));
                }
            }
            if base_from_crit > 0.0 {
                push("Damage from Crits:".to_string());
                push(fmt("%.1f ^8(source damage from crits)", &[source_crit_dmg.into()]));
                push(fmt("x %.3f ^8(portion of instances created by crits)", &[(chance_from_crit / total_chance).into()]));
                if source_mult == 1.0 || base_from_hit != 0.0 {
                    push(fmt("= %.1f", &[base_from_crit.into()]));
                }
            }
            if base_from_hit > 0.0 && base_from_crit > 0.0 {
                push(format!("Total base DPS per {ailment}:"));
                push(fmt("%.1f + %.1f", &[base_from_hit.into(), base_from_crit.into()]));
                if source_mult == 1.0 {
                    push(fmt("= %.1f", &[base_val.into()]));
                }
            }
            if source_mult > 1.0 {
                as_though_lines();
            }
        }
        base_val
    }
}
