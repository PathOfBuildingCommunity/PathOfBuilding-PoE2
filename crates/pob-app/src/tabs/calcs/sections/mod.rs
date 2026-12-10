//! The Calcs tab layout as data: the skill selection section of `CalcsTab.lua` followed by
//! every section of `Modules/CalcSections.lua`, in the same order.
//!
//! A section has subsections, a subsection has rows, a row has cells. A cell shows a
//! `formatCalcStr` format and lists the breakdowns and modifier queries of its popup.

mod ailments;
mod damage_taken;
mod defence;
mod offence_hit;
mod offence_stats;

use pob_core::ModType;

/// Visibility conditions checked by `CalcsTab:CheckFlag`.
#[derive(Clone, Copy, Debug)]
pub struct Cond {
    pub flag: Option<&'static str>,
    pub not_flag: Option<&'static str>,
    pub player_flag: Option<&'static str>,
    pub skill_data: Option<&'static str>,
    pub not_skill_data: Option<&'static str>,
    pub flag_list: &'static [&'static str],
    pub not_flag_list: &'static [&'static str],
    /// An output key, or `Namespace.Key` for a nested output.
    pub have_output: Option<&'static str>,
}

impl Cond {
    pub const NONE: Self = Self {
        flag: None,
        not_flag: None,
        player_flag: None,
        skill_data: None,
        not_skill_data: None,
        flag_list: &[],
        not_flag_list: &[],
        have_output: None,
    };
}

/// `modName`: a single stat, or a list of stats (the list form adds a stat column to the
/// popup table and per-stat source totals).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ModName {
    None,
    One(&'static str),
    List(&'static [&'static str]),
}

impl ModName {
    pub fn names(&self) -> &[&'static str] {
        match self {
            ModName::None => &[],
            ModName::One(name) => std::slice::from_ref(name),
            ModName::List(names) => names,
        }
    }
}

/// One popup section of a cell: a calculation breakdown or a modifier table.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub cond: Cond,
    pub breakdown: Option<&'static str>,
    pub mod_name: ModName,
    pub mod_type: Option<ModType>,
    /// The main skill's `<cfg>Cfg` the modifiers are queried with; queries go to the skill
    /// mod list when set.
    pub cfg: Option<&'static str>,
    pub enemy: bool,
    pub actor: Option<&'static str>,
    pub mod_source: Option<&'static str>,
    pub label: Option<&'static str>,
    /// Slot tables list only the items with armour data.
    pub gear_only: bool,
    /// The side bar breakdown index takes a later cell with this breakdown (`skipSideBarIndex`).
    pub skip_sidebar_index: bool,
}

const E: Entry = Entry {
    cond: Cond::NONE,
    breakdown: None,
    mod_name: ModName::None,
    mod_type: None,
    cfg: None,
    enemy: false,
    actor: None,
    mod_source: None,
    label: None,
    gear_only: false,
    skip_sidebar_index: false,
};

/// The selectors of the skill selection section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    MainSocketGroup,
    MainSkill,
    StatSet,
    SkillPart,
    StageCount,
    MineCount,
    ShowMinion,
    Minion,
    SpectreLibrary,
    BeastLibrary,
    MinionSkill,
    MinionSkillStatSet,
    Mode,
}

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub format: Option<&'static str>,
    pub entries: &'static [Entry],
    pub control: Option<Control>,
}

#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub cond: Cond,
    pub label: Option<&'static str>,
    /// Colour escape of the label.
    pub color: Option<&'static str>,
    /// Colour escape of the label and cell background.
    pub bg_col: Option<&'static str>,
    pub text_size: Option<f32>,
    pub cells: &'static [Cell],
}

#[derive(Clone, Copy, Debug)]
pub struct SubSection {
    pub label: &'static str,
    pub default_collapsed: bool,
    /// Summary shown after the label.
    pub extra: Option<&'static str>,
    /// Fixed cell width; cells fill the section otherwise.
    pub col_width: Option<f32>,
    /// Only the first subsection's conditions apply, to the whole section.
    pub cond: Cond,
    pub rows: &'static [Row],
}

#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// Width in columns.
    pub width: u8,
    pub id: &'static str,
    /// Layout group: 1 offence (columns 1-3), 2 main defences (column 4), 3 other defences.
    pub group: u8,
    pub colour: &'static str,
    pub subs: &'static [SubSection],
}

impl Section {
    pub fn cond(&self) -> &Cond {
        &self.subs[0].cond
    }

    pub fn has_controls(&self) -> bool {
        self.subs.iter().flat_map(|s| s.rows).flat_map(|r| r.cells).any(|c| c.control.is_some())
    }
}

/// `subSec.label:gsub("%W", "")`, the id the build file stores collapse state under.
pub fn sub_section_id(label: &str) -> String {
    label.chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

pub static SECTIONS: [Section; 31] = [
    SKILL_SELECT,
    offence_hit::HIT_DAMAGE,
    offence_hit::WARCRIES,
    offence_hit::DOT,
    offence_stats::SPEED,
    offence_stats::CRIT,
    offence_stats::IMPALE,
    offence_stats::SKILL_TYPE_STATS,
    offence_stats::HIT_CHANCE,
    ailments::BLEED,
    ailments::POISON,
    ailments::IGNITE,
    ailments::DECAY,
    ailments::LEECH_GAIN,
    ailments::ELE_AILMENTS,
    ailments::MISC_EFFECTS,
    defence::ATTRIBUTES,
    defence::LIFE,
    defence::MANA,
    defence::SPIRIT,
    defence::ENERGY_SHIELD,
    defence::WARD,
    defence::RESIST,
    defence::ARMOUR,
    defence::EVASION,
    defence::DAMAGE_AVOIDANCE,
    defence::FLASKS,
    defence::RAGE,
    defence::CHARGES,
    defence::MISC_DEFENCES,
    damage_taken::DAMAGE_TAKEN,
];

/// The "View Skill Details" section built in the `CalcsTab` constructor.
const SKILL_SELECT: Section = sec(3, "SkillSelect", 1, colour::NORMAL, &[sub("View Skill Details", &[
    row("Socket Group", &[ctl(Control::MainSocketGroup)]),
    row("Active Skill", &[ctl(Control::MainSkill)]),
    row("Stat Set", &[ctl(Control::StatSet)]),
    row("Skill Part", &[ctl(Control::SkillPart)]).player_flag("multiPart"),
    row("Skill Stages", &[ctl(Control::StageCount)]).player_flag("multiStage"),
    row("Active Mines", &[ctl(Control::MineCount)]).player_flag("mine"),
    row("Show Minion Stats", &[ctl(Control::ShowMinion)]).flag("haveMinion"),
    row("Minion", &[ctl(Control::Minion)]).flag("minion"),
    row("Spectre Library", &[ctl(Control::SpectreLibrary)]).flag("spectre"),
    row("Beast Library", &[ctl(Control::BeastLibrary)]).flag("summonBeast"),
    row("Minion Skill", &[ctl(Control::MinionSkill)]).flag("haveMinion"),
    row("Minion Skill Stat Set", &[ctl(Control::MinionSkillStatSet)]).flag("minion"),
    row("Calculation Mode", &[ctl(Control::Mode)]),
    row("Aura and Buff Skills", &[c("{output:BuffList}", &[bd("SkillBuffs")])]).flag("buffs").text_size(12),
    row("Combat Buffs", &[c("{output:CombatList}", &[])]).flag("combat").text_size(12),
    row("Curses and Debuffs", &[c("{output:CurseList}", &[bd("SkillDebuffs")])]).flag("effective").text_size(12),
])]);

/// The `colorCodes` entries the sections use.
mod colour {
    pub const NORMAL: &str = "^xC8C8C8";
    pub const OFFENCE: &str = "^xE07030";
    pub const DEFENCE: &str = "^x8080E0";
    pub const ENCHANTED: &str = "^xB8DAF1";
    pub const LIFE: &str = "^xE05030";
    pub const MANA: &str = "^x7070FF";
    pub const ES: &str = "^x88FFFF";
    pub const WARD: &str = "^xFFFF77";
    pub const ARMOUR: &str = "^xC8C8C8";
    pub const EVASION: &str = "^x33FF77";
    pub const RAGE: &str = "^xFF9922";
    pub const SPIRIT: &str = "^xF5D076";
    pub const MAINHANDBG: &str = "^x071907";
    pub const OFFHANDBG: &str = "^x070719";
    pub const CHILLBG: &str = "^x151e26";
    pub const FREEZEBG: &str = "^x0c262b";
    pub const SHOCKBG: &str = "^x191732";
    pub const SCORCHBG: &str = "^x270b00";
    pub const BRITTLEBG: &str = "^x00122b";
    pub const SAPBG: &str = "^x261500";
}

/// `fillConvert(damageType)`: the conversion and gain mods of a damage type to every type.
macro_rules! convert_list {
    ($from:literal) => {
        [
            concat!("Skill", $from, "DamageConvertToPhysical"),
            "SkillDamageGainAsPhysical",
            concat!("Skill", $from, "DamageGainAsPhysical"),
            concat!($from, "DamageConvertToPhysical"),
            "DamageGainAsPhysical",
            concat!($from, "DamageGainAsPhysical"),
            "DamageGainIsOnlyPhysical",
            concat!("Skill", $from, "DamageConvertToLightning"),
            "SkillDamageGainAsLightning",
            concat!("Skill", $from, "DamageGainAsLightning"),
            concat!($from, "DamageConvertToLightning"),
            "DamageGainAsLightning",
            concat!($from, "DamageGainAsLightning"),
            "DamageGainIsOnlyLightning",
            "ElementalDamageConvertToLightning",
            "ElementalDamageGainAsLightning",
            concat!("Skill", $from, "DamageConvertToCold"),
            "SkillDamageGainAsCold",
            concat!("Skill", $from, "DamageGainAsCold"),
            concat!($from, "DamageConvertToCold"),
            "DamageGainAsCold",
            concat!($from, "DamageGainAsCold"),
            "DamageGainIsOnlyCold",
            "ElementalDamageConvertToCold",
            "ElementalDamageGainAsCold",
            concat!("Skill", $from, "DamageConvertToFire"),
            "SkillDamageGainAsFire",
            concat!("Skill", $from, "DamageGainAsFire"),
            concat!($from, "DamageConvertToFire"),
            "DamageGainAsFire",
            concat!($from, "DamageGainAsFire"),
            "DamageGainIsOnlyFire",
            "ElementalDamageConvertToFire",
            "ElementalDamageGainAsFire",
            concat!("Skill", $from, "DamageConvertToChaos"),
            "SkillDamageGainAsChaos",
            concat!("Skill", $from, "DamageGainAsChaos"),
            concat!($from, "DamageConvertToChaos"),
            "DamageGainAsChaos",
            concat!($from, "DamageGainAsChaos"),
            "DamageGainIsOnlyChaos",
        ]
    };
}

const PHYSICAL_HIT_TAKEN: &[&str] = &["DamageTaken", "PhysicalDamageTaken", "CurseEffectOnSelf", "Armour", "IgnoreArmour"];
const LIGHTNING_HIT_TAKEN: &[&str] =
    &["DamageTaken", "LightningDamageTaken", "ElementalDamageTaken", "LightningResist", "ElementalResist", "CurseEffectOnSelf"];
const COLD_HIT_TAKEN: &[&str] = &["DamageTaken", "ColdDamageTaken", "ElementalDamageTaken", "ColdResist", "ElementalResist", "CurseEffectOnSelf"];
const FIRE_HIT_TAKEN: &[&str] = &["DamageTaken", "FireDamageTaken", "ElementalDamageTaken", "FireResist", "ElementalResist", "CurseEffectOnSelf"];
const CHAOS_HIT_TAKEN: &[&str] = &["DamageTaken", "ChaosDamageTaken", "ChaosResist", "CurseEffectOnSelf"];
const PHYSICAL_CONVERT: &[&str] = &convert_list!("Physical");
const LIGHTNING_CONVERT: &[&str] = &convert_list!("Lightning");
const COLD_CONVERT: &[&str] = &convert_list!("Cold");
const FIRE_CONVERT: &[&str] = &convert_list!("Fire");
const CHAOS_CONVERT: &[&str] = &convert_list!("Chaos");

/// `fillLeechConvert(res)`.
macro_rules! leech_convert_list {
    ($res:literal) => {
        [
            concat!($res, "LeechBasedOnPhysicalDamage"),
            concat!($res, "LeechBasedOnColdDamage"),
            concat!($res, "LeechBasedOnFireDamage"),
            concat!($res, "LeechBasedOnLightningDamage"),
            concat!($res, "LeechBasedOnElementalDamage"),
            concat!($res, "LeechBasedOnChaosDamage"),
            concat!("Condition:No", $res, "LeechFromPhysicalDamage"),
            concat!("Condition:No", $res, "LeechFromColdDamage"),
            concat!("Condition:No", $res, "LeechFromFireDamage"),
            concat!("Condition:No", $res, "LeechFromLightningDamage"),
            concat!("Condition:No", $res, "LeechFromElementalDamage"),
            concat!("Condition:No", $res, "LeechFromChaosDamage"),
        ]
    };
}

const LIFE_LEECH_MODS: &[&str] = &[
    "DamageLeech",
    "DamageLifeLeech",
    "PhysicalDamageLifeLeech",
    "LightningDamageLifeLeech",
    "ColdDamageLifeLeech",
    "FireDamageLifeLeech",
    "ChaosDamageLifeLeech",
    "ElementalDamageLifeLeech",
];
const ENERGY_SHIELD_LEECH_MODS: &[&str] = &[
    "DamageEnergyShieldLeech",
    "PhysicalDamageEnergyShieldLeech",
    "LightningDamageEnergyShieldLeech",
    "ColdDamageEnergyShieldLeech",
    "FireDamageEnergyShieldLeech",
    "ChaosDamageEnergyShieldLeech",
    "ElementalDamageEnergyShieldLeech",
];
const MANA_LEECH_MODS: &[&str] = &[
    "DamageLeech",
    "DamageManaLeech",
    "PhysicalDamageManaLeech",
    "LightningDamageManaLeech",
    "ColdDamageManaLeech",
    "FireDamageManaLeech",
    "ChaosDamageManaLeech",
    "ElementalDamageManaLeech",
];
const LIFE_LEECH_CONVERT: &[&str] = &leech_convert_list!("Life");
const ENERGY_SHIELD_LEECH_CONVERT: &[&str] = &leech_convert_list!("EnergyShield");
const MANA_LEECH_CONVERT: &[&str] = &leech_convert_list!("Mana");


const fn sec(width: u8, id: &'static str, group: u8, colour: &'static str, subs: &'static [SubSection]) -> Section {
    Section { width, id, group, colour, subs }
}

const fn sub(label: &'static str, rows: &'static [Row]) -> SubSection {
    SubSection { label, default_collapsed: false, extra: None, col_width: None, cond: Cond::NONE, rows }
}

const fn row(label: &'static str, cells: &'static [Cell]) -> Row {
    Row { label: Some(label), ..row0(cells) }
}

const fn row0(cells: &'static [Cell]) -> Row {
    Row { cond: Cond::NONE, label: None, color: None, bg_col: None, text_size: None, cells }
}

/// A cell without a value.
const C0: Cell = Cell { format: None, entries: &[], control: None };

const fn c(format: &'static str, entries: &'static [Entry]) -> Cell {
    Cell { format: Some(format), entries, control: None }
}

const fn ctl(control: Control) -> Cell {
    Cell { format: None, entries: &[], control: Some(control) }
}

const fn bd(breakdown: &'static str) -> Entry {
    Entry { breakdown: Some(breakdown), ..E }
}

const fn m(name: &'static str) -> Entry {
    Entry { mod_name: ModName::One(name), ..E }
}

const fn ml(names: &'static [&'static str]) -> Entry {
    Entry { mod_name: ModName::List(names), ..E }
}

/// Builder methods for the visibility conditions, shared by entries, rows and subsections.
macro_rules! cond_builders {
    ($ty:ty) => {
        impl $ty {
            const fn flag(mut self, flag: &'static str) -> Self {
                self.cond.flag = Some(flag);
                self
            }
            const fn not_flag(mut self, flag: &'static str) -> Self {
                self.cond.not_flag = Some(flag);
                self
            }
            #[allow(dead_code)]
            const fn player_flag(mut self, flag: &'static str) -> Self {
                self.cond.player_flag = Some(flag);
                self
            }
            #[allow(dead_code)]
            const fn skill_data(mut self, key: &'static str) -> Self {
                self.cond.skill_data = Some(key);
                self
            }
            #[allow(dead_code)]
            const fn not_skill_data(mut self, key: &'static str) -> Self {
                self.cond.not_skill_data = Some(key);
                self
            }
            #[allow(dead_code)]
            const fn flag_list(mut self, flags: &'static [&'static str]) -> Self {
                self.cond.flag_list = flags;
                self
            }
            #[allow(dead_code)]
            const fn not_flag_list(mut self, flags: &'static [&'static str]) -> Self {
                self.cond.not_flag_list = flags;
                self
            }
            #[allow(dead_code)]
            const fn have(mut self, output: &'static str) -> Self {
                self.cond.have_output = Some(output);
                self
            }
        }
    };
}
cond_builders!(Entry);
cond_builders!(Row);
cond_builders!(SubSection);

impl Entry {
    /// An entry with no breakdown, modifiers or conditions.
    pub const NONE: Self = E;

    const fn label(mut self, label: &'static str) -> Self {
        self.label = Some(label);
        self
    }
    const fn base(mut self) -> Self {
        self.mod_type = Some(ModType::Base);
        self
    }
    const fn inc(mut self) -> Self {
        self.mod_type = Some(ModType::Inc);
        self
    }
    const fn more(mut self) -> Self {
        self.mod_type = Some(ModType::More);
        self
    }
    const fn overrides(mut self) -> Self {
        self.mod_type = Some(ModType::Override);
        self
    }
    const fn cfg(mut self, cfg: &'static str) -> Self {
        self.cfg = Some(cfg);
        self
    }
    const fn enemy(mut self) -> Self {
        self.enemy = true;
        self
    }
    const fn actor(mut self, actor: &'static str) -> Self {
        self.actor = Some(actor);
        self
    }
    const fn source(mut self, source: &'static str) -> Self {
        self.mod_source = Some(source);
        self
    }
    const fn gear_only(mut self) -> Self {
        self.gear_only = true;
        self
    }
    const fn skip_sidebar_index(mut self) -> Self {
        self.skip_sidebar_index = true;
        self
    }
}

impl Row {
    const fn color(mut self, color: &'static str) -> Self {
        self.color = Some(color);
        self
    }
    const fn bg(mut self, color: &'static str) -> Self {
        self.bg_col = Some(color);
        self
    }
    const fn text_size(mut self, size: u8) -> Self {
        self.text_size = Some(size as f32);
        self
    }
}

impl SubSection {
    const fn collapsed(mut self) -> Self {
        self.default_collapsed = true;
        self
    }
    const fn extra(mut self, extra: &'static str) -> Self {
        self.extra = Some(extra);
        self
    }
    const fn col_width(mut self, width: u16) -> Self {
        self.col_width = Some(width as f32);
        self
    }
}
