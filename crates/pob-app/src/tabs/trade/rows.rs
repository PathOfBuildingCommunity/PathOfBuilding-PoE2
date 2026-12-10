//! The window's rows (`TradeQuery:PriceItem` `slotTables`): the shown equipment slots each
//! followed by its active jewel sockets, the allocated tree sockets, then the unique jewels
//! of "Other trades".

use pob_tree::{NodeId, NodeType};
use pob_trade::SpecialItem;
use pob_trade::requests::TradeItem;
use pob_trade::results::Evaluation;

use super::replies::Behaviours;
use crate::build::state::BuildState;

/// `baseSlots`.
const BASE_SLOTS: [&str; 18] = [
    "Weapon 1", "Weapon 2", "Weapon 1 Swap", "Weapon 2 Swap", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1", "Ring 2", "Ring 3", "Belt",
    "Charm 1", "Charm 2", "Charm 3", "Flask 1", "Flask 2",
];

/// What a row searches for.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotRow {
    pub label: String,
    /// The calculator's slot name: `"Ring 1"`, `"Belt Jewel Socket 1"`, `"Jewel 26725"`.
    /// `None` for the unique jewel rows, which use the selected jewel socket.
    pub slot_name: Option<String>,
    pub special: Option<SpecialItem>,
    /// The tree socket of a socket row, or the socket a unique jewel row searches for.
    pub jewel_node: Option<NodeId>,
}

impl SlotRow {
    /// The slot the search and the evaluation use.
    pub fn target_slot(&self) -> Option<String> {
        match (&self.slot_name, self.jewel_node) {
            (Some(name), _) => Some(name.clone()),
            (None, Some(node)) => Some(format!("Jewel {node}")),
            (None, None) => None,
        }
    }
}

/// A fetched listing with what the window shows of it.
pub struct Listing {
    pub trade: TradeItem,
    pub name: String,
    pub rarity: String,
    pub evaluation: Option<Evaluation>,
}

/// A row's search state.
#[derive(Default)]
pub struct RowState {
    pub url: String,
    pub results: Option<Vec<Listing>>,
    /// Indices into `results` in display order.
    pub order: Vec<usize>,
    /// The chosen entry of `order`.
    pub selected: usize,
    pub searching: bool,
    pub generating: bool,
    /// The search that produced the results, for the purchase link.
    pub last_query: Option<String>,
    pub behaviours: Behaviours,
}

impl RowState {
    pub fn selected_listing(&self) -> Option<&Listing> {
        let index = *self.order.get(self.selected)?;
        self.results.as_ref()?.get(index)
    }

    /// `ResetResultRow`.
    pub fn reset(&mut self) {
        self.results = None;
        self.order.clear();
        self.selected = 0;
    }
}

pub fn slot_rows(build: &BuildState) -> Vec<SlotRow> {
    let tab = &build.calc.items_tab;
    let second_set = build.doc.items.active_item_set().is_some_and(|s| s.use_second_weapon_set);
    let additional_ring = build.env.as_ref().is_some_and(|env| env.mod_db.flag(None, &["AdditionalRingSlot"]));
    let mut rows = Vec::new();
    for base in BASE_SLOTS {
        let shown = match base {
            _ if base.ends_with("Swap") => second_set,
            _ if base.starts_with("Weapon") => !second_set,
            "Ring 3" => additional_ring,
            _ => true,
        };
        if !shown {
            continue;
        }
        rows.push(SlotRow { label: base.into(), slot_name: Some(base.into()), special: None, jewel_node: None });
        let sockets = tab.item(tab.slot(base).map_or(0, |s| s.sel_item_id)).map_or(0, |item| item.jewel_socket_count);
        for i in 1..=sockets.min(6) {
            rows.push(SlotRow { label: format!("Jewel #{i}"), slot_name: Some(format!("{base} Jewel Socket {i}")), special: None, jewel_node: None });
        }
    }
    let spec = build.spec();
    let mut sockets: Vec<(NodeId, bool)> = spec
        .tree
        .nodes
        .values()
        .filter(|n| (n.node_type == NodeType::Socket || n.contain_jewel_socket) && spec.alloc_nodes.contains(&n.id))
        .map(|n| (n.id, n.contain_jewel_socket))
        .collect();
    sockets.sort_unstable();
    let unique_socket = sockets.iter().find(|(_, contained)| !contained).map(|(id, _)| *id);
    for (index, (node_id, _)) in sockets.iter().enumerate() {
        rows.push(SlotRow { label: format!("Socket #{}", index + 1), slot_name: Some(format!("Jewel {node_id}")), special: None, jewel_node: Some(*node_id) });
    }
    for special in SpecialItem::ALL {
        rows.push(SlotRow { label: special.name().into(), slot_name: None, special: Some(special), jewel_node: unique_socket });
    }
    rows
}

/// The sockets a unique jewel can go in: allocated tree sockets that are not inside
/// another node, by label.
pub fn unique_jewel_sockets(rows: &[SlotRow], build: &BuildState) -> Vec<(NodeId, String)> {
    let spec = build.spec();
    rows.iter()
        .filter(|r| r.special.is_none())
        .filter_map(|r| Some((r.jewel_node?, r.label.clone())))
        .filter(|(id, _)| spec.tree.nodes.get(id).is_some_and(|n| !n.contain_jewel_socket))
        .collect()
}
