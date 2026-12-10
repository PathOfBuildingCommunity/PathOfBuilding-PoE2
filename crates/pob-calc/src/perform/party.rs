//! Lookups on the party members' buffs (`env.partyMembers.Aura/Curse/Warcry/Link`) that
//! the party tab imports into `build.party`.

pub(super) use crate::model::party::{AllyBuff, PartyBuffs};

impl PartyBuffs {
    /// `allyBuffs["Aura"][name]`.
    pub fn aura(&self, name: &str) -> Option<&AllyBuff> {
        self.aura.as_ref().and_then(|a| a.get(name))
    }

    /// `allyBuffs["AuraDebuff"][name]`.
    pub fn aura_debuff(&self, name: &str) -> Option<&AllyBuff> {
        self.aura_debuff.as_ref().and_then(|a| a.get(name))
    }

    /// `not allyBuffs["Aura"] or not allyBuffs["Aura"][name] or allyBuffs["Aura"][name].effectMult / 100 <= mult`.
    pub fn aura_not_stronger(&self, name: &str, mult: f64) -> bool {
        self.aura(name).is_none_or(|a| a.effect_mult.unwrap_or(f64::NAN) / 100.0 <= mult)
    }

    /// `allyBuffs["AuraDebuff"] and allyBuffs["AuraDebuff"][name] and ...effectMult / 100 > mult`.
    pub fn aura_debuff_stronger(&self, name: &str, mult: f64) -> bool {
        self.aura_debuff(name).is_some_and(|a| a.effect_mult.unwrap_or(f64::NAN) / 100.0 > mult)
    }
}
