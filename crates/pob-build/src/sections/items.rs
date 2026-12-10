//! The `<Items>` section (`ItemsTab:Load` / `ItemsTab:Save`). Items are kept as
//! their raw text; parsing them belongs to the items crate.

use std::collections::BTreeMap;

use pob_core::lua_fmt::num_to_string;

use crate::lua::tostring_opt;
use crate::xml::XmlNode;

const VARIANT_ALT_ATTRS: [&str; 5] = ["variantAlt", "variantAlt2", "variantAlt3", "variantAlt4", "variantAlt5"];

#[derive(Clone, Debug, PartialEq)]
pub struct ItemsSection {
    /// Items in display order (`itemOrderList`).
    pub items: Vec<ItemEntry>,
    pub item_sets: BTreeMap<u32, ItemSet>,
    pub item_set_order: Vec<u32>,
    pub active_item_set_id: u32,
    pub show_stat_differences: bool,
    pub trade_search_weights: Vec<TradeSearchWeight>,
}

impl Default for ItemsSection {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            item_sets: BTreeMap::from([(1, ItemSet::new(1, "Default"))]),
            item_set_order: vec![1],
            active_item_set_id: 1,
            show_stat_differences: true,
            trade_search_weights: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemEntry {
    pub id: Option<f64>,
    pub variant: Option<f64>,
    /// `variantAlt` .. `variantAlt5`.
    pub variant_alt: [Option<f64>; 5],
    pub raw: String,
    /// Legacy `ModRange` children: (mod line index, roll range).
    pub mod_ranges: Vec<(f64, f64)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemSet {
    pub id: u32,
    pub title: String,
    pub use_second_weapon_set: bool,
    /// Equipment slots and tree jewel socket URLs, in file order.
    pub entries: Vec<ItemSetEntry>,
    /// (slot name, rune name).
    pub rune_slots: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemSetEntry {
    Slot(ItemSlot),
    SocketUrl(SocketUrl),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemSlot {
    pub name: String,
    pub item_id: Option<f64>,
    pub pb_url: String,
    pub active: bool,
    pub note: Option<String>,
}

/// A tree jewel socket's planner URL.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SocketUrl {
    pub name: Option<String>,
    pub node_id: Option<f64>,
    pub pb_url: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TradeSearchWeight {
    pub label: Option<String>,
    pub stat: String,
    pub weight_mult: Option<f64>,
}

impl ItemSet {
    pub fn new(id: u32, title: &str) -> Self {
        Self { id, title: title.to_string(), ..Default::default() }
    }

    pub fn slots(&self) -> impl Iterator<Item = &ItemSlot> {
        self.entries.iter().filter_map(|e| match e {
            ItemSetEntry::Slot(s) => Some(s),
            ItemSetEntry::SocketUrl(_) => None,
        })
    }

    pub fn slot(&self, name: &str) -> Option<&ItemSlot> {
        self.slots().find(|s| s.name == name)
    }
}

impl ItemsSection {
    pub fn active_item_set(&self) -> Option<&ItemSet> {
        self.item_sets.get(&self.active_item_set_id)
    }

    pub fn load(xml: &XmlNode) -> Self {
        let mut section = Self { item_sets: BTreeMap::new(), item_set_order: Vec::new(), ..Self::default() };
        let mut legacy_slots = Vec::new();
        for node in xml.nodes() {
            match node.elem.as_str() {
                "Item" => section.items.push(load_item(node)),
                "Slot" => legacy_slots.push(load_slot(node)),
                "ItemSet" => {
                    let set = load_item_set(node);
                    section.item_set_order.push(set.id);
                    section.item_sets.insert(set.id, set);
                }
                "TradeSearchWeights" => section.trade_search_weights.extend(node.nodes().filter_map(load_trade_weight)),
                _ => {}
            }
        }
        if section.item_set_order.is_empty() {
            let mut set = ItemSet::new(1, "Default");
            set.use_second_weapon_set = xml.attr("useSecondWeaponSet") == Some("true");
            // Files from before item sets keep their slots at the top level.
            set.entries = legacy_slots.into_iter().map(ItemSetEntry::Slot).collect();
            section.item_sets.insert(1, set);
            section.item_set_order.push(1);
        }
        let active = xml.attr_num("activeItemSet").map(|n| n as u32).unwrap_or(1);
        section.active_item_set_id =
            if section.item_sets.contains_key(&active) { active } else { section.item_set_order[0] };
        if let Some(v) = xml.attr("showStatDifferences") {
            section.show_stat_differences = v == "true";
        }
        section
    }

    pub fn save(&self) -> XmlNode {
        let active = self.active_item_set();
        let mut xml = XmlNode::new("Items")
            .with_attr("activeItemSet", self.active_item_set_id.to_string())
            .with_attr("showStatDifferences", self.show_stat_differences.to_string());
        xml.set_attr("useSecondWeaponSet", active.map(|s| s.use_second_weapon_set.to_string()));
        for item in &self.items {
            xml.push(save_item(item));
        }
        for id in &self.item_set_order {
            if let Some(set) = self.item_sets.get(id) {
                xml.push(save_item_set(set));
            }
        }
        let mut weights = XmlNode::new("TradeSearchWeights");
        for w in self.trade_search_weights.iter().filter(|w| w.weight_mult.is_some_and(|m| m > 0.0)) {
            let mut stat = XmlNode::new("Stat").with_attr("stat", &w.stat);
            stat.set_attr("label", w.label.clone());
            stat.set_attr("weightMult", w.weight_mult.map(|m| format!("{m:.2}")));
            weights.push(stat);
        }
        xml.push(weights);
        xml
    }
}

fn load_item(node: &XmlNode) -> ItemEntry {
    let mut item = ItemEntry { id: node.attr_num("id"), variant: node.attr_num("variant"), ..Default::default() };
    for (slot, key) in item.variant_alt.iter_mut().zip(VARIANT_ALT_ATTRS) {
        *slot = node.attr_num(key);
    }
    // Every text child is parsed in turn in Lua, so the last one wins.
    if let Some(raw) = node.texts().last() {
        item.raw = raw.to_string();
    }
    for range in node.nodes().filter(|c| c.elem == "ModRange") {
        item.mod_ranges.push((range.attr_num("id").unwrap_or(0.0), range.attr_num("range").unwrap_or(1.0)));
    }
    item
}

fn save_item(item: &ItemEntry) -> XmlNode {
    let mut xml = XmlNode::new("Item");
    xml.set_attr("id", item.id.map(num_to_string));
    xml.set_attr("variant", item.variant.map(num_to_string));
    for (value, key) in item.variant_alt.iter().zip(VARIANT_ALT_ATTRS) {
        xml.set_attr(key, value.map(num_to_string));
    }
    xml.push_text(&item.raw);
    for (id, range) in &item.mod_ranges {
        xml.push(
            XmlNode::new("ModRange").with_attr("id", num_to_string(*id)).with_attr("range", num_to_string(*range)),
        );
    }
    xml
}

fn load_item_set(node: &XmlNode) -> ItemSet {
    let id = node.attr_num("id").map(|n| n as u32).unwrap_or(1);
    let mut set = ItemSet::new(id, node.attr("title").unwrap_or("Default"));
    set.use_second_weapon_set = node.attr("useSecondWeaponSet") == Some("true");
    for child in node.nodes() {
        match child.elem.as_str() {
            "Slot" => set.entries.push(ItemSetEntry::Slot(load_slot(child))),
            "RuneSlot" => set.rune_slots.push((
                child.attr("slotName").unwrap_or_default().to_string(),
                child.attr("runeName").unwrap_or("None").to_string(),
            )),
            "SocketIdURL" => set.entries.push(ItemSetEntry::SocketUrl(SocketUrl {
                name: child.attr("name").map(str::to_string),
                node_id: child.attr_num("nodeId"),
                pb_url: child.attr("itemPbURL").unwrap_or_default().to_string(),
            })),
            _ => {}
        }
    }
    set
}

fn load_slot(node: &XmlNode) -> ItemSlot {
    ItemSlot {
        name: node.attr("name").unwrap_or_default().to_string(),
        item_id: node.attr_num("itemId"),
        pb_url: node.attr("itemPbURL").unwrap_or_default().to_string(),
        active: node.attr("active") == Some("true"),
        note: node.attr("note").map(str::to_string),
    }
}

fn save_item_set(set: &ItemSet) -> XmlNode {
    let mut xml = XmlNode::new("ItemSet")
        .with_attr("id", set.id.to_string())
        .with_attr("title", &set.title)
        .with_attr("useSecondWeaponSet", set.use_second_weapon_set.to_string());
    for entry in &set.entries {
        xml.push(match entry {
            ItemSetEntry::Slot(slot) => {
                let mut node = XmlNode::new("Slot")
                    .with_attr("name", &slot.name)
                    .with_attr("itemId", tostring_opt(slot.item_id))
                    .with_attr("itemPbURL", &slot.pb_url);
                node.set_attr("active", slot.active.then_some("true"));
                node.set_attr("note", slot.note.clone());
                node
            }
            ItemSetEntry::SocketUrl(url) => {
                let mut node = XmlNode::new("SocketIdURL").with_attr("itemPbURL", &url.pb_url);
                node.set_attr("name", url.name.clone());
                node.set_attr("nodeId", url.node_id.map(num_to_string));
                node
            }
        });
    }
    for (slot_name, rune_name) in &set.rune_slots {
        xml.push(XmlNode::new("RuneSlot").with_attr("slotName", slot_name).with_attr("runeName", rune_name));
    }
    xml
}

/// Weights for stats no longer in `data.powerStatList` are dropped, and labels are
/// refreshed from it.
fn load_trade_weight(node: &XmlNode) -> Option<TradeSearchWeight> {
    let stat = node.attr("stat")?;
    let power_stats = pob_data::global().constant("powerStatList");
    let entry = power_stats.as_table()?.seq.iter().find(|e| e.get("stat").as_str() == Some(stat))?;
    Some(TradeSearchWeight {
        label: entry.get("label").as_str().map(str::to_string),
        stat: stat.to_string(),
        weight_mult: node.attr_num("weightMult"),
    })
}
