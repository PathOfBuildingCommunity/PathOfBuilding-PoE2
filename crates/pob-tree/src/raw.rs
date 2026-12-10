//! Serde view of `data/tree/<version>.json` (`TreeData/<version>/tree.lua` as JSON) and
//! `data/timeless_jewels/LegionPassives.json`.

use std::collections::BTreeMap;

use pob_data::serde_util::{int_map, lua_array};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct RawTree {
    pub classes: Vec<RawClass>,
    #[serde(default)]
    pub alternate_ascendancies: Option<Vec<RawAscendancy>>,
    pub constants: RawConstants,
    #[serde(deserialize_with = "int_map")]
    pub groups: BTreeMap<u32, RawGroup>,
    pub nodes: BTreeMap<String, RawNode>,
    #[serde(default, rename = "jewelSlots")]
    pub jewel_slots: Vec<u32>,
    pub max_x: f64,
    pub max_y: f64,
    pub min_x: f64,
    pub min_y: f64,
    #[serde(default)]
    pub tree: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawClass {
    pub name: String,
    pub integer_id: u32,
    #[serde(default)]
    pub ascendancies: Vec<RawAscendancy>,
    #[serde(default, rename = "base_str")]
    pub base_str: f64,
    #[serde(default, rename = "base_dex")]
    pub base_dex: f64,
    #[serde(default, rename = "base_int")]
    pub base_int: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawAscendancy {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub internal_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawConstants {
    pub skills_per_orbit: Vec<u32>,
    pub orbit_radii: Vec<f64>,
    pub orbit_angles_by_orbit: Vec<Vec<f64>>,
    #[serde(default)]
    pub classes: BTreeMap<String, u32>,
    #[serde(default)]
    pub character_attributes: BTreeMap<String, u32>,
    #[serde(default, rename = "PSSCentreInnerRadius")]
    pub pss_centre_inner_radius: f64,
}

#[derive(Deserialize)]
pub(crate) struct RawGroup {
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub orbits: Vec<u32>,
    #[serde(default)]
    pub nodes: Vec<u32>,
    #[serde(default, rename = "isProxy")]
    pub is_proxy: bool,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct RawNode {
    pub skill: Option<u32>,
    pub string_id: Option<String>,
    pub name: Option<String>,
    pub icon: Option<String>,
    pub stats: Vec<String>,
    pub reminder_text: Vec<String>,
    pub flavour_text: Option<String>,
    pub group: Option<usize>,
    pub orbit: usize,
    pub orbit_index: usize,
    pub connections: Vec<RawConnection>,
    pub ascendancy_name: Option<String>,
    pub classes_start: Vec<String>,
    pub alias_passive_socket: Option<String>,
    pub unlock_constraint: Option<RawUnlockConstraint>,
    pub recipe: Vec<String>,
    pub active_effect_image: Option<String>,
    pub connection_art: Option<String>,
    pub options: Option<serde_json::Value>,
    pub expansion_jewel: Option<RawExpansionJewel>,
    pub mastery_effects: Vec<RawMasteryEffect>,
    pub is_notable: bool,
    pub is_keystone: bool,
    pub is_jewel_socket: bool,
    pub is_mastery: bool,
    pub is_only_image: bool,
    pub is_ascendancy_start: bool,
    pub is_multiple_choice: bool,
    pub is_multiple_choice_option: bool,
    pub is_attribute: bool,
    pub is_switchable: bool,
    pub is_free_allocate: bool,
    pub is_proxy: bool,
    pub is_blighted: bool,
    pub apply_to_armour: bool,
    pub no_radius: bool,
    pub sinister: bool,
    pub contain_jewel_socket: bool,
}

#[derive(Deserialize)]
pub(crate) struct RawConnection {
    pub id: u32,
    #[serde(default)]
    pub orbit: i32,
}

#[derive(Deserialize)]
pub(crate) struct RawUnlockConstraint {
    #[serde(default)]
    pub ascendancy: Option<String>,
    #[serde(default)]
    pub nodes: Vec<u32>,
}

#[derive(Deserialize)]
pub(crate) struct RawExpansionJewel {
    pub size: u32,
    pub index: u32,
    #[serde(default)]
    pub proxy: Option<serde_json::Value>,
    #[serde(default)]
    pub parent: Option<serde_json::Value>,
}

#[derive(Deserialize)]
pub(crate) struct RawMasteryEffect {
    pub effect: u32,
    #[serde(default)]
    pub stats: Vec<String>,
}

/// An entry of a switchable node's `options` map or an attribute node's `options` list.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct RawOption {
    pub id: Option<u32>,
    pub name: Option<String>,
    pub icon: Option<String>,
    pub stats: Option<Vec<String>>,
    pub ascendancy_name: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct RawLegion {
    #[serde(default, deserialize_with = "lua_array")]
    pub nodes: Vec<RawLegionNode>,
    #[serde(default, deserialize_with = "lua_array")]
    pub additions: Vec<RawLegionNode>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct RawLegionNode {
    pub id: String,
    pub dn: String,
    #[serde(deserialize_with = "lua_array")]
    pub sd: Vec<String>,
    pub icon: Option<String>,
    #[serde(rename = "sortedStats", deserialize_with = "lua_array")]
    pub sorted_stats: Vec<String>,
    pub stats: BTreeMap<String, RawLegionStat>,
    pub ks: bool,
    #[serde(rename = "not")]
    pub notable: bool,
    pub m: bool,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub(crate) struct RawLegionStat {
    pub fmt: String,
    pub index: u32,
    pub min: f64,
    pub max: f64,
}
