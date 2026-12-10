//! What the trader window needs from the items tab: slot validity, the augment and anoint
//! handling of fetched items and their tooltips (`ItemsTab:IsItemValidForSlot`,
//! `CopyAnointsAndAugments`, `GetValidRunesForItem`, `AddItemTooltip`).

use std::rc::Rc;

use pob_items::Item;

use crate::build::state::BuildState;
use crate::tabs::items::tooltip::Tooltip;

pub trait TraderHost {
    /// Whether a fetched item fits the slot it was searched for (`FilterToSafeItems`).
    fn is_item_valid_for_slot(&self, build: &BuildState, item: &Item, slot_name: &str) -> bool;

    /// Augment or anoint behaviour "Copy Current": the slot's current augments and anoint.
    fn copy_anoints_and_augments(&self, build: &BuildState, item: &mut Item, slot_name: &str);

    /// Augment behaviour "Remove": every augment that is not bound to its socket.
    fn remove_augments(&self, build: &BuildState, item: &mut Item);

    /// `AddItemTooltip(tooltip, item, slot, dbMode)` for a listing's item text, compared with
    /// the item in the slot it was searched for.
    fn item_tooltip(&self, build: &BuildState, raw: &str, slot_name: Option<&str>, db_mode: bool) -> Option<Rc<Tooltip>>;
}
