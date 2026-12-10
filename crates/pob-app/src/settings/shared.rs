//! The `SharedItems` element: items and item sets shared between every build
//! (`main.sharedItemList`, `main.sharedItemSetList`).

use pob_build::xml::XmlNode;

pub(super) const ELEM: &str = "SharedItems";

/// A shared item set: its title and the raw item of each equipment slot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SharedItemSet {
    pub title: Option<String>,
    /// (slot name, item text), in the order they were added.
    pub slots: Vec<(String, String)>,
}

/// The shared items and item sets as `main:LoadSettings` reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SharedItems {
    pub items: Vec<String>,
    pub sets: Vec<SharedItemSet>,
}

impl SharedItems {
    pub(super) fn load(node: &XmlNode) -> Self {
        let mut shared = Self::default();
        for child in node.nodes() {
            match child.elem.as_str() {
                "Item" => shared.items.push(text(child)),
                "ItemSet" => {
                    let slots = child.nodes().filter(|n| n.elem == "Item").filter_map(|n| Some((n.attr("slotName")?.to_string(), text(n)))).collect();
                    shared.sets.push(SharedItemSet { title: child.attr("title").map(str::to_string), slots });
                }
                _ => {}
            }
        }
        shared
    }

    pub(super) fn save(&self) -> XmlNode {
        let mut node = XmlNode::new(ELEM);
        for raw in &self.items {
            node.push(item_node(raw));
        }
        for set in &self.sets {
            let mut set_node = XmlNode::new("ItemSet");
            set_node.set_attr("title", set.title.clone());
            for (slot, raw) in &set.slots {
                set_node.push(item_node(raw).with_attr("slotName", slot));
            }
            node.push(set_node);
        }
        node
    }
}

fn item_node(raw: &str) -> XmlNode {
    let mut node = XmlNode::new("Item");
    node.push_text(raw);
    node
}

/// The last text child, as the Lua loader keeps.
fn text(node: &XmlNode) -> String {
    node.texts().last().unwrap_or_default().to_string()
}
