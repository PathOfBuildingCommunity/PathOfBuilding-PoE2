//! `Classes/Item.lua`: an equippable item parsed from its text.

mod base;
mod build_raw;
mod craft;
mod mod_list;
pub(crate) mod parse;
mod runes;
mod slot;
mod socketables;
mod substring;
mod variants;

use std::collections::{BTreeMap, BTreeSet};

use pob_core::{Mod, Table, Value};
use pob_data::ItemBase;

use crate::context::ItemContext;
use crate::tools::Range;

pub use mod_list::calc_local;
pub use socketables::SocketableFilter;

/// A Lua `{ [id] = true }` selection list (`{variant:1,2}` and friends).
pub type IdSet = BTreeSet<i64>;

/// A modifier line. One in-game mod can produce several lines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModLine {
    /// The text, possibly with "(min-max)" ranges resolved by `range`.
    pub line: String,
    pub mod_list: Vec<Mod>,
    /// The part of the line the parser did not understand.
    pub extra: Option<String>,
    /// Roll (0-1) for the ranges in `line`.
    pub range: Option<f64>,
    pub value_scalar: Option<f64>,
    pub display_value_scalar: Option<f64>,
    pub corrupted_range: Option<f64>,
    pub mod_tags: Vec<String>,
    pub variant_list: Option<IdSet>,
    pub version_list: Option<IdSet>,
    pub variant_group_list: Option<IdSet>,
    pub base_variant_list: Option<IdSet>,
    pub crafted: bool,
    pub custom: bool,
    pub disabled: bool,
    pub enchant: bool,
    pub fractured: bool,
    pub implicit: bool,
    pub desecrated: bool,
    pub mutated: bool,
    pub rune: bool,
    pub unscalable: bool,
    pub prefix: bool,
    pub suffix: bool,
    /// Stat order, for sorting explicit lines.
    pub order: Option<f64>,
    /// `"Prefix"` / `"Suffix"` for lines built by [`Item::craft`].
    pub affix_type: Option<String>,
    pub socketed_augment_type_override: Option<String>,
    pub socketed_soul_core_type: Option<String>,
    /// `"Rune"`, `"SoulCore"`, `"Idol"`, ... for socketed augment lines.
    pub augment_type: Option<String>,
    pub bonded: bool,
    pub rune_count: Option<usize>,
    pub socketed_rune_effect_already_applied: bool,
    /// Bonded mods, kept apart until a bonded unlock applies them.
    pub bonded_mod_list: Option<Vec<Mod>>,
}

impl ModLine {
    pub fn new(line: impl Into<String>) -> Self {
        Self {
            line: line.into(),
            ..Default::default()
        }
    }

    /// Sets one of the `LineFlags` by name; returns whether `name` is one.
    pub(crate) fn set_flag(&mut self, name: &str) -> bool {
        let flag = match name {
            "crafted" => &mut self.crafted,
            "custom" => &mut self.custom,
            "disabled" => &mut self.disabled,
            "enchant" => &mut self.enchant,
            "fractured" => &mut self.fractured,
            "implicit" => &mut self.implicit,
            "desecrated" => &mut self.desecrated,
            "mutated" => &mut self.mutated,
            "rune" => &mut self.rune,
            "unscalable" => &mut self.unscalable,
            "prefix" => &mut self.prefix,
            "suffix" => &mut self.suffix,
            _ => return false,
        };
        *flag = true;
        true
    }
}

/// Which list of an item a mod line lives in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Enchant,
    Rune,
    ClassRequirement,
    Implicit,
    Explicit,
}

/// A prefix or suffix of a crafted item.
#[derive(Clone, Debug, PartialEq)]
pub struct Affix {
    /// Key into the item's affix table, or `"None"`.
    pub mod_id: String,
    pub range: Option<Range>,
    pub fractured: bool,
}

impl Affix {
    pub fn none() -> Self {
        Self {
            mod_id: "None".into(),
            range: None,
            fractured: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AffixList {
    pub list: Vec<Affix>,
    /// Number of affixes allowed, when something changes the default.
    pub limit: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemRequirements {
    pub level: Option<f64>,
    pub natural_level: Option<f64>,
    pub rune_level: f64,
    pub str: f64,
    pub dex: f64,
    pub int: f64,
    pub str_mod: Option<f64>,
    pub dex_mod: Option<f64>,
    pub int_mod: Option<f64>,
    pub str_base: Option<f64>,
    pub dex_base: Option<f64>,
    pub int_base: Option<f64>,
}

/// A skill granted by an `ExtraSkill` mod.
#[derive(Clone, Debug, PartialEq)]
pub struct GrantedSkill {
    pub skill_id: Value,
    pub level: Value,
    pub no_supports: Value,
    pub no_reservation: Option<bool>,
    pub source: String,
    pub triggered: Value,
    pub trigger_chance: Value,
}

/// A "N% increased X modifier magnitudes" effect found while parsing.
#[derive(Clone, Debug)]
pub(crate) struct ModMagnitudeMod {
    pub tags: Vec<String>,
    pub any_tags: Option<[String; 2]>,
    pub quality: f64,
    pub multiplier: Option<f64>,
    pub mod_type: Option<String>,
    pub source_line: ModLine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BondedState {
    All,
    Idol,
}

#[derive(Clone, Debug, Default)]
pub struct Item {
    /// Build-assigned item id, used in mod sources.
    pub id: Option<i64>,
    pub raw: String,
    pub raw_lines: Vec<String>,
    pub name: String,
    pub name_prefix: String,
    pub name_suffix: String,
    pub title: Option<String>,
    pub base_name: Option<String>,
    pub base: Option<&'static ItemBase>,
    /// Same-named bases still to choose from while parsing.
    pub base_candidates: Option<Vec<&'static ItemBase>>,
    /// `"NORMAL"`, `"MAGIC"`, `"RARE"`, `"UNIQUE"`, `"RELIC"` (or another colour code name).
    pub rarity: String,
    pub item_type: Option<String>,
    pub charm_limit: Option<f64>,
    pub spirit_value: Option<f64>,
    pub runic_item: bool,
    pub quality: Option<f64>,
    pub crafted_quality: Option<f64>,
    pub can_be_anointed: bool,
    /// "Catalysts can be applied to this item", such as Grasping Mail.
    pub can_have_catalyst: bool,
    pub can_have_two_enchants: bool,
    pub can_have_three_enchants: bool,
    pub can_have_four_enchants: bool,
    pub implicits_cannot_be_changed: bool,
    pub check_section: bool,
    pub sockets: Vec<usize>,
    pub runes: Vec<String>,
    pub item_socket_count: usize,
    pub jewel_socket_count: usize,
    pub default_socket_color: Option<String>,

    pub class_requirement_mod_lines: Vec<ModLine>,
    pub buff_mod_lines: Vec<ModLine>,
    pub enchant_mod_lines: Vec<ModLine>,
    pub rune_mod_lines: Vec<ModLine>,
    pub implicit_mod_lines: Vec<ModLine>,
    pub explicit_mod_lines: Vec<ModLine>,
    /// Base type lines, with their selection tags, in insertion order.
    pub base_lines: Vec<(String, ModLine)>,

    pub socketed_augment_type_override: Option<String>,
    pub socketed_soul_core_types: BTreeSet<String>,
    /// Pasted text with roll information ("advanced" copy format).
    pub advanced_copy: bool,
    pub(crate) mod_magnitude_mods: Vec<ModMagnitudeMod>,

    pub variant_list: Option<Vec<String>>,
    pub base_list: Option<Vec<String>>,
    pub base_type_ids: Option<BTreeMap<i64, String>>,
    pub version_list: Option<Vec<String>>,
    /// group id -> variant id -> eligible version ids; version 0 means every version.
    pub variant_groups: BTreeMap<i64, BTreeMap<i64, IdSet>>,
    pub variant_group_selections: BTreeMap<i64, i64>,
    pub selected_version: Option<i64>,
    pub variant: Option<i64>,
    pub selected_base: Option<i64>,
    /// `hasAltVariant`, `hasAltVariant2`, ... `hasAltVariant5`.
    pub has_alt_variant: [bool; 5],
    /// `variantAlt`, `variantAlt2`, ... `variantAlt5`.
    pub variant_alt: [Option<i64>; 5],
    pub allow_duplicate_variants: bool,

    pub prefixes: AffixList,
    pub suffixes: AffixList,
    pub affix_limit: f64,
    /// `data.itemMods` table the affixes come from.
    pub affixes: Option<&'static Table>,
    pub(crate) pending_affix_list: Vec<(String, bool)>,

    pub requirements: ItemRequirements,
    pub unique_id: Option<String>,
    pub league: Option<String>,
    pub unreleased: bool,
    pub upgrade_paths: Vec<String>,
    pub source: Option<String>,
    pub note: Option<String>,
    pub item_level: Option<f64>,
    pub class_restriction: Option<String>,
    pub talisman_tier: Option<f64>,
    pub catalyst: Option<usize>,
    pub catalyst_quality: Option<f64>,
    pub jewel_radius_label: Option<String>,
    pub jewel_radius_index: Option<Value>,
    pub limit: Option<f64>,
    pub hidden_specs: bool,
    pub crafted: bool,
    pub implicit: bool,
    pub sanctified: bool,
    pub corruptible: bool,
    pub mirrored: bool,
    pub corrupted: bool,
    pub double_corrupted: bool,
    pub desecrated: bool,
    pub mutated: bool,
    pub fractured: bool,

    pub weapon_data: Option<BTreeMap<usize, Table>>,
    pub armour_data: Option<Table>,
    pub flask_data: Option<Table>,
    pub charm_data: Option<Table>,
    pub jewel_data: Option<Table>,
    pub buff_mod_list: Vec<Mod>,
    pub base_mod_list: Vec<Mod>,
    /// Lines whose rolls can be adjusted, in processing order.
    pub range_line_list: Vec<(Section, usize)>,
    pub mod_source: String,
    pub has_mod_tags: bool,
    pub socketed_idols_use_bonded_modifiers: bool,
    pub socketed_soul_core_effect_modifier: f64,
    pub socketed_rune_effect_modifier: f64,
    pub socketed_augment_item_effect_modifier: f64,
    pub socketed_jewel_effect_modifier: f64,
    pub granted_skills: Vec<GrantedSkill>,
    pub can_socket_jewel_base: Option<BTreeMap<String, bool>>,
    /// Mods for items that occupy a single slot.
    pub mod_list: Option<Vec<Mod>>,
    /// Mods per slot number (index 0 is slot 1) for weapons and rings.
    pub slot_mod_list: Option<Vec<Vec<Mod>>>,
    pub active_bonded_state: Option<BondedState>,
}

impl Item {
    /// `new("Item", raw[, rarity[, highQuality]])`.
    pub fn new(ctx: &ItemContext, raw: &str, rarity: Option<&str>, high_quality: bool) -> Self {
        let mut item = Item::default();
        item.parse_raw(
            ctx,
            &pob_core::common::sanitise_text(raw),
            rarity,
            high_quality,
            None,
        );
        item
    }

    pub fn section(&self, section: Section) -> &Vec<ModLine> {
        match section {
            Section::Enchant => &self.enchant_mod_lines,
            Section::Rune => &self.rune_mod_lines,
            Section::ClassRequirement => &self.class_requirement_mod_lines,
            Section::Implicit => &self.implicit_mod_lines,
            Section::Explicit => &self.explicit_mod_lines,
        }
    }

    pub fn section_mut(&mut self, section: Section) -> &mut Vec<ModLine> {
        match section {
            Section::Enchant => &mut self.enchant_mod_lines,
            Section::Rune => &mut self.rune_mod_lines,
            Section::ClassRequirement => &mut self.class_requirement_mod_lines,
            Section::Implicit => &mut self.implicit_mod_lines,
            Section::Explicit => &mut self.explicit_mod_lines,
        }
    }

    pub fn is_unique_or_relic(&self) -> bool {
        self.rarity == "UNIQUE" || self.rarity == "RELIC"
    }

    pub(crate) fn is_normal_or_magic(&self) -> bool {
        self.rarity == "NORMAL" || self.rarity == "MAGIC"
    }

    /// `self.baseLines[name]`.
    pub fn base_line(&self, name: &str) -> Option<&ModLine> {
        self.base_lines
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, l)| l)
    }

    pub(crate) fn base_line_mut(&mut self, name: &str) -> Option<&mut ModLine> {
        self.base_lines
            .iter_mut()
            .find(|(n, _)| n == name)
            .map(|(_, l)| l)
    }

    pub(crate) fn set_base_line(&mut self, name: String, line: ModLine) {
        match self.base_lines.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => entry.1 = line,
            None => self.base_lines.push((name, line)),
        }
    }

    /// The `data.itemMods` entry for an affix id.
    pub fn affix(&self, mod_id: &str) -> Option<&'static Value> {
        self.affixes.and_then(|t| t.get(mod_id))
    }

    /// `self[modType .. "ModLines"]` for the mod types mod magnitude effects name.
    pub(crate) fn section_by_mod_type(mod_type: &str) -> Option<Section> {
        match mod_type {
            "implicit" => Some(Section::Implicit),
            "explicit" => Some(Section::Explicit),
            "enchant" => Some(Section::Enchant),
            _ => None,
        }
    }
}
