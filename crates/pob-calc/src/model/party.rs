//! The party members (`build.partyTab.actor`): what the party tab parsed from the buffs,
//! curses and stats other builds exported. `calcs.perform` turns it into `env.partyMembers`.

use std::collections::{BTreeMap, BTreeSet};

use pob_core::Table;

use crate::mod_store::ModRef;

/// A party member's buff: `{ effectMult = n, modList = { ... }, isMark = bool }`.
#[derive(Clone, Debug, Default)]
pub struct AllyBuff {
    pub effect_mult: Option<f64>,
    pub mod_list: Vec<ModRef>,
    pub is_mark: bool,
}

/// `partyMembers.Aura/Curse/Warcry/Link` buff tables, by buff name.
#[derive(Clone, Debug, Default)]
pub struct PartyBuffs {
    /// `partyMembers.Aura.Aura`, without the `Vaal` sub-table.
    pub aura: Option<BTreeMap<String, AllyBuff>>,
    /// `partyMembers.Aura.Aura.Vaal`.
    pub aura_vaal: Option<BTreeMap<String, AllyBuff>>,
    pub aura_debuff: Option<BTreeMap<String, AllyBuff>>,
    pub aura_debuff_vaal: Option<BTreeMap<String, AllyBuff>>,
    pub other_effects: Option<BTreeMap<String, AllyBuff>>,
    pub extra_aura: Option<BTreeMap<String, AllyBuff>>,
    /// `partyMembers.Curse.Curse`.
    pub curse: Option<BTreeMap<String, AllyBuff>>,
    /// `partyMembers.Curse.limit`.
    pub curse_limit: Option<f64>,
    pub warcry: Option<BTreeMap<String, AllyBuff>>,
    pub link: Option<BTreeMap<String, AllyBuff>>,
}

/// `build.partyTab.actor`.
#[derive(Clone, Debug, Default)]
pub struct PartyMembers {
    /// `actor.modDB`: the flags of the "Party Member Stats" box.
    pub mods: Vec<ModRef>,
    /// `actor.output`: the numeric "Party Member Stats"; dotted keys (`MainHand.CritChance`)
    /// are sub-tables.
    pub output: Table,
    pub buffs: PartyBuffs,
}

/// An exported buff: the unscaled mods and the effect multiplier the build applies.
#[derive(Clone, Debug, Default)]
pub struct ExportedBuff {
    pub effect_mult: f64,
    pub mod_list: Vec<ModRef>,
    pub is_mark: bool,
}

/// `buffExports`: what "Export Support" saves for other builds' party tabs.
#[derive(Clone, Debug, Default)]
pub struct BuffExports {
    /// `Aura`, without its `otherEffects` and `extraAura` entries.
    pub aura: BTreeMap<String, ExportedBuff>,
    /// `Aura.otherEffects`: buffs that apply to allies.
    pub other_effects: Option<BTreeMap<String, ExportedBuff>>,
    /// `Aura.extraAura.modList`.
    pub extra_aura: Vec<ModRef>,
    pub curse: BTreeMap<String, ExportedBuff>,
    pub curse_limit: Option<f64>,
    pub warcry: BTreeMap<String, ExportedBuff>,
    pub link: BTreeMap<String, ExportedBuff>,
    /// `EnemyMods`: one mod per name, or several for a `MultiStat` entry.
    pub enemy_mods: BTreeMap<String, Vec<ModRef>>,
    pub enemy_conditions: BTreeSet<String>,
    /// `PlayerMods`: `Name` flags and `Name=value` stats.
    pub player_mods: BTreeSet<String>,
}

impl BuffExports {
    /// `buffExports.Aura[name] = buff`, keeping an earlier buff of that name as `<name>_Debuff`.
    pub fn push_aura(&mut self, name: &str, buff: ExportedBuff) {
        if let Some(earlier) = self.aura.remove(name) {
            self.aura.insert(format!("{name}_Debuff"), earlier);
        }
        self.aura.insert(name.to_string(), buff);
    }

    /// `buffExports.Aura[name .. (buffExports.Aura[name] and "_Debuff" or "")] = buff`.
    pub fn push_aura_debuff(&mut self, name: &str, buff: ExportedBuff) {
        let key = if self.aura.contains_key(name) { format!("{name}_Debuff") } else { name.to_string() };
        self.aura.insert(key, buff);
    }

    pub fn push_other_effect(&mut self, name: &str, effect_mult: f64, mod_list: &[ModRef]) {
        let buff = ExportedBuff { effect_mult, mod_list: mod_list.to_vec(), is_mark: false };
        self.other_effects.get_or_insert_default().insert(name.to_string(), buff);
    }
}
