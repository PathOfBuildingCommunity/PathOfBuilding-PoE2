//! `ItemsTab:GetValidRunesForItem`'s filter: which socketables (`data.itemMods.Runes`)
//! an item's sockets accept.

use std::collections::BTreeSet;

use pob_core::Value;

use super::Item;
use super::mod_list::has_flag;
use super::runes::runes_data;

/// The item properties that decide which socketables its sockets take.
#[derive(Clone, Debug)]
pub struct SocketableFilter<'a> {
    broad: Option<String>,
    specific: String,
    soul_core_types: &'a BTreeSet<String>,
    only_type: Option<&'static str>,
    unique: bool,
    jewellery: bool,
}

impl SocketableFilter<'_> {
    /// Whether the sockets take a socketable's `slot` entry, the table at
    /// `data.itemMods.Runes[name][slot]`.
    pub fn accepts(&self, slot: &str, entry: &Value) -> bool {
        let ty = entry.get("type").as_str();
        let type_fits = self.broad.as_deref() == Some(slot)
            || slot == self.specific
            || (ty == Some("SoulCore") && self.soul_core_types.contains(slot));
        type_fits
            && self.only_type.is_none_or(|t| ty == Some(t))
            && (!self.unique || entry.get("canSocketInUniqueItems").truthy())
            && (!self.jewellery || entry.get("canSocketInJewellery").truthy())
    }
}

impl Item {
    /// The socketable filter for this item, or `None` without a base.
    pub fn socketable_filter(&self) -> Option<SocketableFilter<'_>> {
        self.base?;
        let only_type = if has_flag(&self.base_mod_list, "SocketedSoulCoresOnly") {
            Some("SoulCore")
        } else if has_flag(&self.base_mod_list, "SocketedRunesOnly") {
            Some("Rune")
        } else {
            None
        };
        let (broad, specific) = self.get_socketed_augment_types();
        Some(SocketableFilter {
            broad,
            specific,
            soul_core_types: &self.socketed_soul_core_types,
            only_type,
            unique: self.is_unique_or_relic(),
            jewellery: matches!(self.item_type.as_deref(), Some("Ring" | "Amulet" | "Belt")),
        })
    }

    /// Names of the socketables the Items tab offers for this item's sockets ("None" excluded).
    pub fn valid_socketable_names(&self) -> BTreeSet<String> {
        let Some(filter) = self.socketable_filter() else {
            return BTreeSet::new();
        };
        runes_data()
            .map
            .iter()
            .filter(|(_, slots)| {
                slots
                    .as_table()
                    .is_some_and(|s| s.map.iter().any(|(slot, entry)| filter.accepts(slot, entry)))
            })
            .map(|(name, _)| name.clone())
            .collect()
    }
}
