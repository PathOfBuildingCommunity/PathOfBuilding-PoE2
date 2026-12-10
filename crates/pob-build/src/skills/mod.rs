//! The skills tab (`Classes/SkillsTab.lua`) without its controls: skill sets,
//! socket groups and gem instances, plus the gem settings the UI offers.

mod io;
mod process;

use std::collections::BTreeMap;

pub use process::{find_skill_gem, gem_name, gem_stat_requirement, slot_weapon_set};

/// `defaultGemLevelList`: (value, label).
pub const DEFAULT_GEM_LEVEL_LIST: [(&str, &str); 3] = [
    ("normalMaximum", "Normal Maximum"),
    ("corruptedMaximum", "Corrupted Maximum"),
    ("characterLevel", "Match Character Level"),
];

/// `showSupportGemTypeList`: (value, label).
pub const SHOW_SUPPORT_GEM_TYPE_LIST: [(&str, &str); 3] =
    [("ALL", "All"), ("LINEAGE", "Lineage"), ("NORMAL", "Non-Lineage")];

/// `sortGemTypeList`: the output stat gems are sorted by, and its label.
pub const SORT_GEM_TYPE_LIST: [(&str, &str); 9] = [
    ("FullDPS", "Full DPS"),
    ("CombinedDPS", "Combined DPS"),
    ("TotalDPS", "Hit DPS"),
    ("AverageDamage", "Average Hit"),
    ("TotalDot", "DoT DPS"),
    ("BleedDPS", "Bleed DPS"),
    ("IgniteDPS", "Ignite DPS"),
    ("TotalPoisonDPS", "Poison DPS"),
    ("TotalEHP", "Effective Hit Pool"),
];

/// `corruptOption`: (label, level change).
pub const CORRUPT_OPTIONS: [(&str, i32); 4] =
    [("Not Corrupted", 0), ("+1 to Gem Level", 1), ("Corrupted", 0), ("-1 to Gem Level", -1)];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GemInstance {
    pub name_spec: String,
    /// Key into `data.gems`.
    pub gem_id: Option<String>,
    /// Granted effect id (`data.skills` key).
    pub skill_id: Option<String>,
    pub level: Option<f64>,
    pub quality: Option<f64>,
    pub note: Option<String>,
    pub enabled: bool,
    pub enable_global1: bool,
    pub enable_global2: bool,
    pub count: f64,
    /// Stat set index per granted effect. `None` for gems that never went through
    /// a build file (the Lua table is then nil, which changes what `Save` writes).
    pub stat_set: Option<BTreeMap<String, f64>>,
    pub stat_set_calcs: Option<BTreeMap<String, f64>>,
    pub skill_part: Option<f64>,
    pub skill_part_calcs: Option<f64>,
    pub skill_stage_count: Option<f64>,
    pub skill_stage_count_calcs: Option<f64>,
    pub skill_mine_count: Option<f64>,
    pub skill_mine_count_calcs: Option<f64>,
    pub skill_minion: Option<String>,
    pub skill_minion_calcs: Option<String>,
    pub skill_minion_item_set: Option<f64>,
    pub skill_minion_item_set_calcs: Option<f64>,
    pub skill_minion_skill: Option<f64>,
    pub skill_minion_skill_calcs: Option<f64>,
    /// Granted effect -> (minion skill index -> stat set index), keys as Lua numbers.
    pub skill_minion_skill_stat_set_index_lookup: Option<BTreeMap<String, Vec<(f64, f64)>>>,
    pub skill_minion_skill_stat_set_index_lookup_calcs: Option<BTreeMap<String, Vec<(f64, f64)>>>,
    pub corrupted: bool,
    pub corrupt_level: f64,
    /// Freshly added through the UI; takes the gem's natural maximum level.
    pub new: bool,

    // Filled in by `process_socket_group`.
    /// Resolved `gemData` (a `data.gems` key).
    pub gem_data: Option<String>,
    /// Resolved granted effect for skills that have no gem (item and tree skills).
    pub granted_effect: Option<String>,
    pub color: String,
    pub err_msg: Option<String>,
    pub natural_max_level: Option<f64>,
    pub req_level: Option<f64>,
    pub req_str: Option<f64>,
    pub req_dex: Option<f64>,
    pub req_int: Option<f64>,
}

impl GemInstance {
    /// A gem as the gem list UI adds it (`enableGlobal2` starts unset, so off).
    pub fn new(name_spec: &str, level: f64, quality: f64) -> Self {
        Self {
            name_spec: name_spec.to_string(),
            level: Some(level),
            quality: Some(quality),
            enabled: true,
            enable_global1: true,
            count: 1.0,
            ..Default::default()
        }
    }

    /// The granted effect used for display and calculations.
    pub fn effect(&self) -> Option<&'static pob_data::GrantedEffect> {
        let data = pob_data::global();
        match &self.gem_data {
            Some(gem) => data.gem(gem).and_then(|g| data.gem_effect(g)),
            None => self.granted_effect.as_deref().and_then(|id| data.skill(id)),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SocketGroup {
    pub enabled: bool,
    /// Lua keeps `nil` when the attribute is absent, and saves it as `"nil"`.
    pub include_in_full_dps: Option<bool>,
    pub group_count: Option<f64>,
    pub label: Option<String>,
    pub source: Option<String>,
    pub slot: Option<String>,
    pub set1: bool,
    pub set2: bool,
    /// Unset on groups created in the session (Lua saves `"nil"`); loading sets both.
    pub main_active_skill: Option<f64>,
    pub main_active_skill_calcs: Option<f64>,
    pub gem_list: Vec<GemInstance>,
    /// The id of the item that granted the group (`sourceItem`, set by the calculation
    /// setup). Not saved; it keeps a live group's item across reloads within a session.
    pub source_item: Option<i64>,
    pub forced_both: bool,
    /// `displayLabel` (computed by `CalcSetup` in Lua; see [`SocketGroup::update_display_label`]).
    pub display_label: Option<String>,
}

/// Where a socket group removed from a generated source was saved from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RemovedKey {
    pub source: String,
    pub slot: String,
    pub skill_id: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkillSet {
    pub id: u32,
    pub title: Option<String>,
    pub socket_groups: Vec<SocketGroup>,
    pub removed_socket_groups: BTreeMap<RemovedKey, SocketGroup>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SkillsTab {
    pub skill_sets: BTreeMap<u32, SkillSet>,
    pub skill_set_order: Vec<u32>,
    pub active_skill_set_id: u32,
    pub default_gem_level: String,
    pub default_gem_quality: f64,
    pub sort_gems_by_dps: bool,
    pub sort_gems_by_dps_field: String,
    pub show_support_gem_types: String,
    pub show_legacy_gems: bool,
    /// Corruption defaults implied by the default gem level (set by `process_gem_level`).
    pub default_corruption_level: f64,
    pub default_corruption_state: bool,
}

impl Default for SkillsTab {
    fn default() -> Self {
        Self::new()
    }
}

impl SkillsTab {
    pub fn new() -> Self {
        let mut tab = Self {
            skill_sets: BTreeMap::new(),
            skill_set_order: Vec::new(),
            active_skill_set_id: 0,
            default_gem_level: "normalMaximum".into(),
            default_gem_quality: 0.0,
            sort_gems_by_dps: true,
            sort_gems_by_dps_field: "CombinedDPS".into(),
            show_support_gem_types: "ALL".into(),
            show_legacy_gems: false,
            default_corruption_level: 0.0,
            default_corruption_state: false,
        };
        tab.set_active_skill_set(Some(1));
        tab
    }

    pub fn active(&self) -> &SkillSet {
        &self.skill_sets[&self.active_skill_set_id]
    }

    pub fn active_mut(&mut self) -> &mut SkillSet {
        self.skill_sets.get_mut(&self.active_skill_set_id).expect("active skill set")
    }

    /// The socket groups of the active set (`skillsTab.socketGroupList`).
    pub fn socket_groups(&self) -> &[SocketGroup] {
        &self.active().socket_groups
    }

    /// `CreateSkillSet`: adds a set without listing it in the order.
    pub fn create_skill_set(&mut self, id: Option<u32>, title: Option<&str>) -> u32 {
        let id = id.unwrap_or_else(|| lua_border(&self.skill_sets) + 1);
        self.skill_sets.insert(id, SkillSet { id, title: title.map(str::to_string), ..Default::default() });
        id
    }

    /// `NewSkillSet`.
    pub fn new_skill_set(&mut self, id: Option<u32>, title: Option<&str>) -> u32 {
        let id = self.create_skill_set(id, title);
        self.skill_set_order.push(id);
        id
    }

    /// `CopySkillSet`.
    pub fn copy_skill_set(&mut self, source_id: u32, title: Option<&str>) -> Option<u32> {
        let mut copy = self.skill_sets.get(&source_id)?.clone();
        copy.title = Some(match title {
            Some(t) => t.to_string(),
            None => format!("{} (Copy)", copy.title.as_deref().unwrap_or_default()),
        });
        copy.id = lua_border(&self.skill_sets) + 1;
        let id = copy.id;
        self.skill_sets.insert(id, copy);
        self.skill_set_order.push(id);
        Some(id)
    }

    pub fn rename_skill_set(&mut self, id: u32, title: &str) {
        if let Some(set) = self.skill_sets.get_mut(&id) {
            set.title = Some(title.to_string());
        }
    }

    /// `DeleteSkillSet`; `order_index` is 0-based.
    pub fn delete_skill_set(&mut self, id: u32, order_index: usize) {
        if order_index < self.skill_set_order.len() {
            self.skill_set_order.remove(order_index);
        }
        self.skill_sets.remove(&id);
    }

    /// `SetActiveSkillSet`, without the UI refresh and loadout sync.
    pub fn set_active_skill_set(&mut self, id: Option<u32>) {
        if self.skill_set_order.is_empty() {
            self.skill_set_order.push(1);
            self.create_skill_set(Some(1), None);
        }
        let mut id = id.unwrap_or(self.active_skill_set_id);
        if !self.skill_sets.contains_key(&id) {
            id = self.skill_set_order[0];
        }
        self.active_skill_set_id = id;
    }
}

/// Lua's `#t` for a table keyed by consecutive integers from 1.
fn lua_border<V>(map: &BTreeMap<u32, V>) -> u32 {
    let mut n = 0;
    while map.contains_key(&(n + 1)) {
        n += 1;
    }
    n
}
