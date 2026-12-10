//! Edits the tab's controls request, applied to the build after the frame is drawn.

use std::collections::BTreeSet;

use pob_build::sections::{TreeSection, TreeSpec};
use pob_items::{Item, ItemContext};

use super::model::{EnvFlags, Model, SlotView, set_selection, set_set_slot};
use super::sets;
use super::slots::{is_item_valid_for_slot, set_slot_item};
use super::slots_ui::DragItem;
use crate::build::state::BuildState;

pub enum Action {
    /// Select an item (0 for none) in a slot; tree sockets go to the spec.
    SelectSlot { slot: String, id: i64 },
    SetSlotActive { slot: String, active: bool },
    SetSlotNote { slot: String, note: Option<String> },
    SetRune { slot: String, rune: String },
    UseSecondWeaponSet(bool),
    SetActiveSet(u32),
    NewSet(String),
    CopySet(u32, String),
    RenameSet(u32, String),
    DeleteSet(u32),
    MoveSet(usize, usize),
    /// A shared item set copied into the build at that position of the set order.
    AddSharedSet { title: String, slots: Vec<(String, String)>, index: usize },
    /// Add an item (a copy from a database, a paste or the display item); `equip` puts it
    /// in that slot, `auto_equip` in the first free slot that takes it.
    AddItem { item: Box<Item>, index: Option<usize>, equip: Option<String>, auto_equip: bool },
    /// `AddDisplayItem`: saves over the stored item with the same id, or adds and
    /// auto-equips a new one.
    SaveDisplayItem(Box<Item>),
    /// Ctrl+click: toggle the item in its primary slot (the second with Shift).
    QuickEquip { id: i64, second: bool },
    /// Ctrl+click in a database: add a copy and equip it.
    AddAndEquip { item: Box<Item>, second: bool },
    /// `EquipItemInSet`: equip a stored or database item in another item set.
    EquipInSet { item: DragItem, set_id: u32, second: bool },
    /// `DeleteItem` for each: unequipped from every set and tree, then removed.
    DeleteItems(Vec<i64>),
    SortItems,
    MoveItem { from: usize, to: usize },
    ToggleStatDifferences,
    /// Make another passive tree (1-based) active.
    SwitchSpec(usize),
    /// "Trade for these items" (`tradeQuery:PriceItem`).
    OpenTrader,
    /// The display item's "Buy similar" (`buySimilar.openPopup`).
    BuySimilar,
    /// The passive tree selector's "Manage..." (`treeTab:OpenSpecManagePopup`).
    ManageSpecs,
    Undo,
    Redo,
}

/// What an edit needs besides the action itself.
pub struct Edit<'a> {
    pub build: &'a mut BuildState,
    pub model: &'a mut Model,
    pub ctx: &'a ItemContext<'a>,
    pub flags: EnvFlags,
    pub views: &'a [SlotView],
}

/// Applies an action. Returns whether the document changed.
pub fn apply(edit: &mut Edit, action: Action) -> bool {
    let doc_flags = edit.flags;
    match action {
        Action::SelectSlot { slot, id } => select_slot(edit, &slot, id),
        Action::SetSlotActive { slot, active } => sets::set_flask_active(&mut edit.build.doc.items, &slot, active),
        Action::SetSlotNote { slot, note } => sets::set_slot_note(&mut edit.build.doc.items, &slot, note),
        Action::SetRune { slot, rune } => sets::set_rune(&mut edit.build.doc.items, &slot, &rune),
        Action::UseSecondWeaponSet(second) => {
            let doc = &mut edit.build.doc.items;
            let Some(set) = doc.item_sets.get_mut(&doc.active_item_set_id) else { return false };
            if set.use_second_weapon_set == second {
                return false;
            }
            set.use_second_weapon_set = second;
        }
        Action::SetActiveSet(id) => sets::set_active(&mut edit.build.doc.items, id),
        Action::NewSet(title) => {
            let id = sets::new_set(&mut edit.build.doc.items, &title);
            sets::set_active(&mut edit.build.doc.items, id);
        }
        Action::CopySet(source, title) => {
            if let Some(id) = sets::copy_set(&mut edit.build.doc.items, source, &title) {
                sets::set_active(&mut edit.build.doc.items, id);
            }
        }
        Action::RenameSet(id, title) => {
            if !edit.build.doc.items.item_sets.contains_key(&id) {
                return false;
            }
            sets::rename_set(&mut edit.build.doc.items, id, &title);
        }
        Action::DeleteSet(id) => sets::delete_set(&mut edit.build.doc.items, id),
        Action::MoveSet(from, to) => sets::move_set(&mut edit.build.doc.items, from, to),
        Action::AddSharedSet { title, slots, index } => add_shared_set(edit, &title, slots, index),
        Action::AddItem { item, index, equip, auto_equip } => {
            let spec = edit.build.calc.spec.clone();
            let spec = spec.borrow();
            let auto = auto_equip.then_some((&doc_flags, Some(&*spec)));
            let id = edit.model.add_item(&mut edit.build.doc.items, edit.ctx, *item, index, auto);
            drop(spec);
            if let Some(slot) = equip {
                select_slot(edit, &slot, id);
            }
        }
        // `AddItem` keeps a stale id: the item goes into `items` but not `itemOrderList`, so
        // it holds the id until the items are reloaded and the save drops it.
        Action::SaveDisplayItem(item) => match item.id {
            Some(id) if edit.model.items.contains_key(&id) => edit.model.replace_item(&mut edit.build.doc.items, edit.ctx, id, *item),
            Some(id) => {
                edit.model.items.insert(id, *item);
                return false;
            }
            None => return apply(edit, Action::AddItem { item, index: None, equip: None, auto_equip: true }),
        },
        Action::QuickEquip { id, second } => {
            let Some(item) = edit.model.items.get(&id) else { return false };
            let Some(slot) = target_slot(edit, item, edit.build.doc.items.active_item_set_id, second) else { return false };
            let current = edit.views.iter().find(|v| v.def.name == slot).map_or(0, |v| v.sel_item_id);
            select_slot(edit, &slot, if current == id { 0 } else { id });
        }
        Action::AddAndEquip { item, second } => {
            let id = edit.model.add_item(&mut edit.build.doc.items, edit.ctx, *item, None, None);
            let Some(stored) = edit.model.items.get(&id) else { return true };
            if let Some(slot) = target_slot(edit, stored, edit.build.doc.items.active_item_set_id, second) {
                select_slot(edit, &slot, id);
            }
        }
        Action::EquipInSet { item, set_id, second } => return equip_in_set(edit, item, set_id, second),
        Action::DeleteItems(ids) => {
            let spec = edit.build.calc.spec.clone();
            let active = (edit.build.doc.tree.active_spec.max(1.0) as usize) - 1;
            for id in ids {
                edit.model.delete_item(&mut edit.build.doc.items, Some(&mut spec.borrow_mut()), id);
                unsocket_in_trees(&mut edit.build.doc.tree, active, id);
            }
        }
        Action::SortItems => edit.model.sort(&mut edit.build.doc.items, edit.views),
        Action::MoveItem { from, to } => {
            let items = &mut edit.build.doc.items.items;
            if from >= items.len() || to >= items.len() || from == to {
                return false;
            }
            let entry = items.remove(from);
            items.insert(to, entry);
        }
        Action::ToggleStatDifferences => {
            let doc = &mut edit.build.doc.items;
            doc.show_stat_differences = !doc.show_stat_differences;
            return false;
        }
        Action::SwitchSpec(index) => {
            edit.build.switch_spec(index);
            return false;
        }
        Action::OpenTrader | Action::BuySimilar | Action::ManageSpecs | Action::Undo | Action::Redo => return false,
    }
    let spec = edit.build.calc.spec.clone();
    edit.model.populate(&mut edit.build.doc.items, &doc_flags, Some(&mut spec.borrow_mut()));
    true
}

/// `ItemSetListControl:ReceiveDrag` of a shared set: a new set holding copies of its items.
fn add_shared_set(edit: &mut Edit, title: &str, slots: Vec<(String, String)>, index: usize) {
    let doc = &mut edit.build.doc.items;
    let id = sets::new_set(doc, title);
    doc.item_set_order.pop();
    doc.item_set_order.insert(index.min(doc.item_set_order.len()), id);
    for (slot, raw) in slots {
        let mut item = Item::new(edit.ctx, &raw, None, false);
        item.normalise_quality(edit.ctx);
        let item_id = edit.model.add_item(&mut edit.build.doc.items, edit.ctx, item, None, None);
        if let Some(set) = edit.build.doc.items.item_sets.get_mut(&id) {
            set_set_slot(set, &slot, item_id);
        }
    }
}

/// The primary slot of an item in a set, redirected to the weapon swap set and to the
/// second slot (`gsub("1", "2")`) when asked and valid.
fn target_slot(edit: &Edit, item: &Item, set_id: u32, second: bool) -> Option<String> {
    item.base?;
    let mut slot = item.get_primary_slot();
    let view = edit.views.iter().find(|v| v.def.name == slot)?;
    let set = edit.build.doc.items.item_sets.get(&set_id)?;
    if view.def.weapon_set == Some(1) && set.use_second_weapon_set {
        slot = format!("{slot} Swap");
    }
    if second {
        let alt = slot.replace('1', "2");
        let spec = edit.build.spec();
        if is_item_valid_for_slot(item, &alt, &edit.model.check(set, &edit.flags, Some(&spec))) {
            slot = alt;
        }
    }
    Some(slot)
}

/// `EquipItemInSet`: the item (added first when it comes from a database) goes into its
/// primary slot, redirected to the swap set when the set uses it; in an inactive set the
/// other slot of the pair is cleared when the item makes it invalid.
fn equip_in_set(edit: &mut Edit, item: DragItem, set_id: u32, second: bool) -> bool {
    if !edit.build.doc.items.item_sets.contains_key(&set_id) {
        return false;
    }
    let id = match item {
        DragItem::Stored(id) => id,
        DragItem::Raw(raw) => {
            let mut item = Item::new(edit.ctx, &raw, None, false);
            item.normalise_quality(edit.ctx);
            edit.model.add_item(&mut edit.build.doc.items, edit.ctx, item, None, None)
        }
    };
    let Some(slot) = edit.model.items.get(&id).and_then(|item| target_slot(edit, item, set_id, second)) else { return false };
    if set_id == edit.build.doc.items.active_item_set_id {
        select_slot(edit, &slot, id);
        return true;
    }
    let alt = slot.replace('1', "2");
    let sets = &mut edit.build.doc.items.item_sets;
    let Some(set) = sets.get_mut(&set_id) else { return false };
    set_set_slot(set, &slot, id);
    let alt_id = set_slot_item(set, &alt);
    let spec = edit.build.calc.spec.borrow();
    let alt_invalid = alt_id != 0 && edit.model.items.get(&alt_id).is_none_or(|i| !is_item_valid_for_slot(i, &alt, &edit.model.check(set, &edit.flags, Some(&spec))));
    if alt_invalid {
        set_set_slot(set, &alt, 0);
    }
    true
}

fn select_slot(edit: &mut Edit, slot: &str, id: i64) {
    if let Some(node) = slot.strip_prefix("Jewel ").and_then(|n| n.parse::<u32>().ok()) {
        let spec = edit.build.calc.spec.clone();
        let mut spec = spec.borrow_mut();
        spec.jewels.insert(node, id.max(0) as u32);
        spec.build_cluster_jewel_graphs();
        return;
    }
    set_selection(&mut edit.build.doc.items, slot, id);
}

/// `DeleteItem` for the saved trees: the jewel leaves every socket holding it, and in the
/// trees other than the active one (whose live spec `Model::delete_item` edits) an
/// allocated socket is unallocated with the nodes that depend on it.
fn unsocket_in_trees(tree: &mut TreeSection, active: usize, id: i64) {
    let id = id.to_string();
    for (index, spec) in tree.specs.iter_mut().enumerate() {
        let sockets: Vec<String> = spec.sockets.iter().filter(|(_, item)| *item == id).map(|(node, _)| node.clone()).collect();
        if sockets.is_empty() {
            continue;
        }
        spec.sockets.retain(|(_, item)| *item != id);
        if index != active {
            unallocate_sockets(spec, &sockets);
        }
    }
}

fn unallocate_sockets(spec: &mut TreeSpec, sockets: &[String]) {
    let Ok(loaded) = pob_engine::load_saved_spec(spec) else { return };
    let mut removed: BTreeSet<String> = BTreeSet::new();
    for socket in sockets {
        let Some(node) = socket.parse().ok().and_then(|id| loaded.node(id)).filter(|n| n.alloc) else { continue };
        removed.extend(node.depends.iter().map(u32::to_string));
        removed.insert(socket.clone());
    }
    if removed.is_empty() {
        return;
    }
    let keep = |list: &mut String| *list = list.split(',').filter(|n| !n.is_empty() && !removed.contains(*n)).collect::<Vec<_>>().join(",");
    spec.nodes.iter_mut().for_each(keep);
    spec.weapon_sets.iter_mut().for_each(|(_, list)| keep(list));
    spec.attribute_override.iter_mut().flatten().for_each(keep);
}
