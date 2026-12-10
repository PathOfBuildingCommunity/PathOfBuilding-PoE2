//! The view of an equipped item the calculations read (`build.itemsTab.items[id]`).
//!
//! Items are parsed by `pob-items`, which depends on this crate, so the calculations
//! hold a snapshot of the fields they use; `pob-engine` fills it in.

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_core::{ModType, Table};
use pob_data::ItemBase;

use super::actor::TableRef;
use crate::mod_store::{ItemView, ModRef, ModStore};

pub type ItemRef = Rc<CalcItem>;

/// `item.modList` / `item.slotModList` as `GetActiveModListForSlotNum` would return them.
#[derive(Clone, Debug, Default)]
pub struct ItemModLists {
    /// Mods of items that occupy a single slot.
    pub mod_list: Option<Vec<ModRef>>,
    /// Mods per slot number (index 0 is slot 1) for weapons and rings.
    pub slot_mod_list: Option<Vec<Vec<ModRef>>>,
}

impl ItemModLists {
    /// `self.modList or self.slotModList[slotNum]`.
    pub fn for_slot(&self, slot_num: Option<usize>) -> &[ModRef] {
        if let Some(list) = &self.mod_list {
            return list;
        }
        let Some(slots) = &self.slot_mod_list else { return &[] };
        slot_num.and_then(|n| n.checked_sub(1)).and_then(|i| slots.get(i)).map_or(&[], Vec::as_slice)
    }
}

/// A skill granted by an `ExtraSkill` item mod (`item.grantedSkills`).
#[derive(Clone, Debug, Default)]
pub struct ItemGrantedSkill {
    pub skill_id: String,
    pub level: f64,
    pub no_supports: bool,
    pub no_reservation: bool,
    pub source: Option<String>,
    pub triggered: bool,
    pub trigger_chance: Option<f64>,
}

/// `item.requirements` (only the attribute requirements the calculations read).
#[derive(Clone, Debug, Default)]
pub struct ItemRequirements {
    pub str_mod: Option<f64>,
    pub dex_mod: Option<f64>,
    pub int_mod: Option<f64>,
}

pub struct CalcItem {
    pub id: i64,
    pub name: String,
    pub title: Option<String>,
    pub base_name: Option<String>,
    pub base: Option<&'static ItemBase>,
    /// `item.type`.
    pub item_type: String,
    pub rarity: String,
    pub corrupted: bool,
    pub raw: String,
    pub mod_source: String,
    pub requirements: Option<ItemRequirements>,
    /// `item.runes`: socketed augment names by socket.
    pub runes: Vec<String>,
    pub item_socket_count: usize,
    /// `#item.sockets`.
    pub socket_count: usize,
    pub jewel_socket_count: usize,
    pub socketed_jewel_effect_modifier: f64,
    /// `item.weaponData[1]` / `[2]`, shared with the actors that wield the item.
    pub weapon_data: Option<BTreeMap<usize, TableRef>>,
    pub armour_data: Option<Table>,
    pub flask_data: Option<Table>,
    pub charm_data: Option<Table>,
    pub jewel_data: Option<Table>,
    pub jewel_radius_index: Option<usize>,
    pub limit: Option<f64>,
    pub class_restriction: Option<String>,
    pub charm_limit: Option<f64>,
    pub spirit_value: Option<f64>,
    /// `item.clusterJewel.sizeIndex`.
    pub cluster_jewel_size_index: Option<u32>,
    pub granted_skills: Vec<ItemGrantedSkill>,
    pub buff_mod_list: Vec<ModRef>,
    pub base_mod_list: Vec<ModRef>,
    /// Active mod lists without and with the bonded unlock (`canUseBonded`).
    pub mod_lists: [ItemModLists; 2],
    /// Mods of the implicit and explicit lines active for the selected variant.
    pub affix_line_mods: Vec<ModRef>,
    /// The parsed item, for `ItemCondition` substring searches.
    pub view: Option<Rc<dyn ItemView>>,
}

impl CalcItem {
    pub fn new(id: i64, name: impl Into<String>, item_type: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            title: None,
            base_name: None,
            base: None,
            item_type: item_type.into(),
            rarity: "NORMAL".into(),
            corrupted: false,
            raw: String::new(),
            mod_source: String::new(),
            requirements: None,
            runes: Vec::new(),
            item_socket_count: 0,
            socket_count: 0,
            jewel_socket_count: 0,
            socketed_jewel_effect_modifier: 1.0,
            weapon_data: None,
            armour_data: None,
            flask_data: None,
            charm_data: None,
            jewel_data: None,
            jewel_radius_index: None,
            limit: None,
            class_restriction: None,
            charm_limit: None,
            spirit_value: None,
            cluster_jewel_size_index: None,
            granted_skills: Vec::new(),
            buff_mod_list: Vec::new(),
            base_mod_list: Vec::new(),
            mod_lists: Default::default(),
            affix_line_mods: Vec::new(),
            view: None,
        }
    }

    /// `item:GetActiveModListForSlotNum(slotNum, canUseBonded)`.
    pub fn active_mod_list(&self, slot_num: Option<usize>, can_use_bonded: bool) -> &[ModRef] {
        self.mod_lists[usize::from(can_use_bonded)].for_slot(slot_num)
    }

    /// `item.modList or item.slotModList[slotNum]` as last built (without the bonded unlock).
    pub fn mod_list_for_slot(&self, slot_num: Option<usize>) -> &[ModRef] {
        self.mod_lists[0].for_slot(slot_num)
    }

    /// `item.weaponData[index]`.
    pub fn weapon(&self, index: usize) -> Option<TableRef> {
        self.weapon_data.as_ref().and_then(|w| w.get(&index)).cloned()
    }

    pub fn base_sub_type(&self) -> Option<&str> {
        self.base.and_then(|b| b.sub_type.as_deref())
    }

    pub fn base_type(&self) -> Option<&str> {
        self.base.map(|b| b.item_type.as_str())
    }

    pub fn title_or_name(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.name)
    }

    /// `item:GetArmourDataValue(name, level)`: the base defence plus its per-level growth.
    pub fn armour_data_value(&self, name: &str, level: f64) -> f64 {
        use super::table::TableExt;
        let Some(armour_data) = &self.armour_data else { return 0.0 };
        armour_data.num(name) + pob_core::common::round(armour_data.num(&format!("{name}PerLevel")) * level)
    }

    pub fn is_unique_or_relic(&self) -> bool {
        self.rarity == "UNIQUE" || self.rarity == "RELIC"
    }

    /// `item.baseModList:Flag(nil, name)`.
    pub fn base_mod_flag(&self, name: &str) -> bool {
        if !self.base_mod_list.iter().any(|m| m.name == name && m.ty == ModType::Flag) {
            return false;
        }
        let list = ModStore::new_list(None);
        list.add_list(&self.base_mod_list);
        list.flag(None, &[name])
    }
}

impl ItemView for CalcItem {
    fn name(&self) -> &str {
        &self.name
    }

    fn rarity(&self) -> &str {
        &self.rarity
    }

    fn corrupted(&self) -> bool {
        self.corrupted
    }

    fn item_type(&self) -> &str {
        &self.item_type
    }

    fn find_modifier_substring(&self, substring: &str, slot_name: &str) -> bool {
        self.view.as_ref().is_some_and(|v| v.find_modifier_substring(substring, slot_name))
    }
}

impl std::fmt::Debug for CalcItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CalcItem").field("id", &self.id).field("name", &self.name).field("type", &self.item_type).finish()
    }
}
