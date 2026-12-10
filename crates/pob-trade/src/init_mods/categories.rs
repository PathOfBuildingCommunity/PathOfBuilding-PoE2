//! `tradeCategoryNames` and `tradeCategoryTags` of `TradeQueryGenerator.lua`: the item
//! categories mods are weighed for, and the base tag sets that decide whether a mod spawns.

use std::collections::{BTreeMap, BTreeSet};

use pob_data::GameData;

/// A category and the base types (`type` or `type: subType`) it covers.
pub const TRADE_CATEGORY_NAMES: &[(&str, &[&str])] = &[
    ("Ring", &["Ring"]),
    ("Amulet", &["Amulet"]),
    ("Belt", &["Belt"]),
    (
        "Chest",
        &[
            "Body Armour",
            "Body Armour: Armour",
            "Body Armour: Armour/Energy Shield",
            "Body Armour: Armour/Evasion",
            "Body Armour: Armour/Evasion/Energy Shield",
            "Body Armour: Energy Shield",
            "Body Armour: Evasion",
            "Body Armour: Evasion/Energy Shield",
        ],
    ),
    (
        "Helmet",
        &[
            "Helmet",
            "Helmet: Armour",
            "Helmet: Armour/Energy Shield",
            "Helmet: Armour/Evasion",
            "Helmet: Armour/Evasion/Energy Shield",
            "Helmet: Energy Shield",
            "Helmet: Evasion",
            "Helmet: Evasion/Energy Shield",
        ],
    ),
    (
        "Gloves",
        &[
            "Gloves: Armour",
            "Gloves: Armour/Energy Shield",
            "Gloves: Armour/Evasion",
            "Gloves: Armour/Evasion/Energy Shield",
            "Gloves: Energy Shield",
            "Gloves: Evasion",
            "Gloves: Evasion/Energy Shield",
        ],
    ),
    (
        "Boots",
        &[
            "Boots",
            "Boots: Armour",
            "Boots: Armour/Energy Shield",
            "Boots: Armour/Evasion",
            "Boots: Armour/Evasion/Energy Shield",
            "Boots: Energy Shield",
            "Boots: Evasion",
            "Boots: Evasion/Energy Shield",
        ],
    ),
    ("Quiver", &["Quiver"]),
    ("Shield", &["Shield", "Shield: Armour", "Shield: Armour/Energy Shield", "Shield: Armour/Evasion", "Shield: Evasion"]),
    ("Focus", &["Focus"]),
    ("1HWeapon", &["One Hand Mace", "Wand", "Sceptre", "Flail", "Spear"]),
    ("2HWeapon", &["Staff", "Staff: Warstaff", "Two Hand Mace", "Crossbow", "Bow", "Talisman"]),
    ("1HMace", &["One Hand Mace"]),
    ("Sceptre", &["Sceptre"]),
    ("Wand", &["Wand"]),
    ("Talisman", &["Talisman"]),
    ("Staff", &["Staff"]),
    ("Quarterstaff", &["Staff: Warstaff"]),
    ("Bow", &["Bow"]),
    ("Crossbow", &["Crossbow"]),
    ("2HMace", &["Two Hand Mace"]),
    ("BaseJewel", &["Jewel"]),
    ("RadiusJewel", &["Jewel: Radius"]),
    ("AnyJewel", &["Jewel", "Jewel: Radius"]),
    ("LifeFlask", &["Flask: Life"]),
    ("ManaFlask", &["Flask: Mana"]),
    ("Charm", &["Charm"]),
    ("Flail", &["Flail"]),
    ("Spear", &["Spear"]),
];

/// The categories weapon runes and the Weapon rune influence apply to.
pub const WEAPON_CATEGORIES: [&str; 11] = ["1HWeapon", "2HWeapon", "1HMace", "Claw", "Quarterstaff", "Bow", "2HMace", "Crossbow", "Spear", "Flail", "Talisman"];
/// The categories armour runes apply to.
pub const ARMOUR_CATEGORIES: [&str; 6] = ["Shield", "Chest", "Helmet", "Gloves", "Boots", "Focus"];
/// The categories caster runes apply to.
pub const CASTER_CATEGORIES: [&str; 2] = ["Wand", "Staff"];

/// The category names (`tradeCategoryNames` keys).
pub fn names() -> impl Iterator<Item = &'static str> {
    TRADE_CATEGORY_NAMES.iter().map(|(name, _)| *name)
}

/// The base types of a category.
pub fn base_types(category: &str) -> &'static [&'static str] {
    TRADE_CATEGORY_NAMES.iter().find(|(name, _)| *name == category).map_or(&[], |(_, types)| types)
}

/// `tradeCategoryTags`: per base type, the distinct tag sets of its bases, without the
/// tags no mod spawns on.
pub fn category_tags(data: &GameData) -> BTreeMap<String, Vec<BTreeSet<String>>> {
    let mut out: BTreeMap<String, Vec<BTreeSet<String>>> = BTreeMap::new();
    for (base_type, bases) in &data.item_base_lists {
        let sets = out.entry(base_type.clone()).or_default();
        for entry in bases {
            let Some(base) = data.item_bases.get(&entry.id) else { continue };
            let tags: BTreeSet<String> = base
                .tags
                .iter()
                .filter(|tag| !matches!(tag.as_str(), "default" | "demigods" | "not_for_sale") && !tag.contains("_basetype"))
                .cloned()
                .collect();
            if !sets.contains(&tags) {
                sets.push(tags);
            }
        }
    }
    out
}
