//! What modifier evaluation needs to know about the actor that owns a store.

use std::rc::Rc;

use super::{ModCfg, ModStore};

/// An item as seen by `ItemCondition` tags.
pub trait ItemView {
    fn name(&self) -> &str;
    fn rarity(&self) -> &str;
    fn corrupted(&self) -> bool;
    fn item_type(&self) -> &str;
    /// `Item:FindModifierSubstring(substring, itemSlotName)`.
    fn find_modifier_substring(&self, substring: &str, slot_name: &str) -> bool;
}

/// The actor (player, minion, enemy, ...) a mod store belongs to.
pub trait ActorEnv {
    fn mod_db(&self) -> Rc<ModStore>;
    /// A directly linked actor: `actor.player`, `actor.enemy`, `actor.parent`, `actor.minion`, ...
    fn linked(&self, kind: &str) -> Option<Rc<dyn ActorEnv>>;
    /// `actor.output[stat]`, or `None` when the actor has no output table or no such stat.
    fn output(&self, stat: &str) -> Option<f64>;
    /// `ManaReservedPercent` / `LifeReservedPercent` lookups, which scan the actor's
    /// active skills; `None` for any other stat.
    fn reserved_percent(&self, stat: &str, cfg: Option<&ModCfg>) -> Option<f64>;
    /// `Added<var>` on the first equipped weapon that counts as all one-handed weapons
    /// (Varunastra), when that weapon has the field.
    fn all_one_handed_added(&self, var: &str) -> Option<bool>;
    /// `actor.itemList` as (slot, item) pairs, or `None` when the actor has no item list.
    fn item_list(&self) -> Option<Vec<(String, Rc<dyn ItemView>)>>;
    fn item_in_slot(&self, slot: &str) -> Option<Rc<dyn ItemView>>;
    /// `actor.minionData.monsterTags`.
    fn monster_tags(&self) -> Option<Vec<String>>;
}

/// `getActor(self, actorType)` from ModStore.lua.
pub fn get_actor(actor: &Rc<dyn ActorEnv>, kind: &str) -> Option<Rc<dyn ActorEnv>> {
    if kind != "player" {
        return actor.linked(kind);
    }
    actor
        .linked("player")
        .or_else(|| actor.linked("parent").and_then(|p| p.linked("player")))
        .or_else(|| actor.linked("enemy").and_then(|e| e.linked("player")))
}
