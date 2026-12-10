//! `tradeHelpers.getTradeCategory`: the trade site category of a slot and the
//! `QueryMods` item category its mods are looked up in.

/// What the category depends on: the item in the slot, if any.
#[derive(Clone, Copy, Debug, Default)]
pub struct SlotItem<'a> {
    /// `item.type`, or its base's type.
    pub item_type: Option<&'a str>,
    pub sub_type: Option<&'a str>,
}

/// `(queryStr, categoryLabel)`. The label is `None` for unsupported items, and for
/// charms, which have no category of their own.
pub fn trade_category(slot_name: &str, item: SlotItem) -> Option<(&'static str, Option<&'static str>)> {
    if is_weapon_slot(slot_name) {
        let Some(item_type) = item.item_type else { return Some(("weapon.one", Some("1HWeapon"))) };
        return weapon_category(item_type, item.sub_type).map(|(q, c)| (q, Some(c)));
    }
    let pair = match slot_name {
        "Body Armour" => ("armour.chest", "Chest"),
        "Helmet" => ("armour.helmet", "Helmet"),
        "Gloves" => ("armour.gloves", "Gloves"),
        "Boots" => ("armour.boots", "Boots"),
        "Amulet" => ("accessory.amulet", "Amulet"),
        "Ring 1" | "Ring 2" | "Ring 3" => ("accessory.ring", "Ring"),
        "Belt" => ("accessory.belt", "Belt"),
        _ if slot_name.contains("Jewel") => ("jewel", "Jewel"),
        _ if slot_name.contains("Flask 1") => ("flask.life", "Life Flask"),
        _ if slot_name.contains("Flask 2") => ("flask.mana", "Mana Flask"),
        _ if slot_name.contains("Charm") => return Some(("flask", None)),
        _ => return None,
    };
    Some((pair.0, Some(pair.1)))
}

/// `slotName:find("^Weapon %d")`.
fn is_weapon_slot(slot_name: &str) -> bool {
    slot_name.strip_prefix("Weapon ").and_then(|rest| rest.chars().next()).is_some_and(|c| c.is_ascii_digit())
}

fn weapon_category(item_type: &str, sub_type: Option<&str>) -> Option<(&'static str, &'static str)> {
    Some(match item_type {
        "Shield" => ("armour.shield", "Shield"),
        "Focus" => ("armour.focus", "Focus"),
        "Buckler" => ("armour.buckler", "Buckler"),
        "Quiver" => ("armour.quiver", "Quiver"),
        "Bow" => ("weapon.bow", "Bow"),
        "Crossbow" => ("weapon.crossbow", "Crossbow"),
        "Talisman" => ("weapon.talisman", "Talisman"),
        "Staff" if sub_type == Some("Warstaff") => ("weapon.warstaff", "Quarterstaff"),
        "Staff" => ("weapon.staff", "Staff"),
        "Two Hand Sword" => ("weapon.twosword", "2HSword"),
        "Two Hand Axe" => ("weapon.twoaxe", "2HAxe"),
        "Two Hand Mace" => ("weapon.twomace", "2HMace"),
        "Fishing Rod" => ("weapon.rod", "FishingRod"),
        "One Hand Sword" => ("weapon.onesword", "1HSword"),
        "Spear" => ("weapon.spear", "Spear"),
        // The Lua returns the query string as the label too, so flails find no mods.
        "Flail" => ("weapon.flail", "weapon.flail"),
        "One Hand Axe" => ("weapon.oneaxe", "1HAxe"),
        "One Hand Mace" => ("weapon.onemace", "1HMace"),
        "Sceptre" => ("weapon.sceptre", "Sceptre"),
        "Wand" => ("weapon.wand", "Wand"),
        "Dagger" => ("weapon.dagger", "Dagger"),
        "Claw" => ("weapon.claw", "Claw"),
        t if t.contains("Two Hand") => ("weapon.twomelee", "2HWeapon"),
        t if t.contains("One Hand") => ("weapon.one", "1HWeapon"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories() {
        let none = SlotItem::default();
        assert_eq!(trade_category("Weapon 1", none), Some(("weapon.one", Some("1HWeapon"))));
        let staff = SlotItem { item_type: Some("Staff"), sub_type: Some("Warstaff") };
        assert_eq!(trade_category("Weapon 1 Swap", staff), Some(("weapon.warstaff", Some("Quarterstaff"))));
        assert_eq!(trade_category("Ring 3", none), Some(("accessory.ring", Some("Ring"))));
        assert_eq!(trade_category("Jewel 26725", none), Some(("jewel", Some("Jewel"))));
        assert_eq!(trade_category("Charm 2", none), Some(("flask", None)));
        assert_eq!(trade_category("Weapon 2", SlotItem { item_type: Some("Unknown"), sub_type: None }), None);
        assert_eq!(trade_category("Arm 1", none), None);
    }
}
