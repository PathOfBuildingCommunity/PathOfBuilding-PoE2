//! Port of `spec/System/TestSocketables_spec.lua`: the runes and soul cores the Items tab
//! offers for an item's sockets are exactly those `Data/ModRunes` defines for the
//! item's socketed augment types.
//!
//! The Items tab list is `Item::valid_socketable_names`, the filter of
//! `ItemsTab:GetValidRunesForItem`; it is also checked against that Lua function.

#![recursion_limit = "256"]

#[allow(dead_code)]
mod common;
mod spec_support;

use std::collections::BTreeSet;

use pob_core::Value;
use pob_items::Item;
use spec_support::{assert_matches_lua, item, oracle};

macro_rules! slot_type_cases {
    ($($name:ident: ($slot_type:literal, $item_base:literal);)*) => {
        $(
            #[test]
            fn $name() {
                slot_type_test($slot_type, $item_base);
            }
        )*
    };
}

// Except for weapon/armour/caster, the slot type is the dat file ItemClasses.Id value,
// which SoulCoresPerClass.ItemClass refers to.
slot_type_cases! {
    weapon_runes_appear_in_items_tab: ("weapon", "Massive Greathammer");
    armour_runes_appear_in_items_tab: ("armour", "Slayer Armour");
    caster_runes_appear_in_items_tab: ("caster", "Bone Wand");
    body_armour_runes_appear_in_items_tab: ("body armour", "Slayer Armour");
    helmets_runes_appear_in_items_tab: ("helmet", "Kamasan Tiara");
    gloves_runes_appear_in_items_tab: ("gloves", "Vaal Gloves");
    boots_runes_appear_in_items_tab: ("boots", "Vaal Greaves");
    shield_runes_appear_in_items_tab: ("shield", "Vaal Tower Shield");
    focus_runes_appear_in_items_tab: ("focus", "Hallowed Focus");
    bow_runes_appear_in_items_tab: ("bow", "Gemini Bow");
    crossbow_runes_appear_in_items_tab: ("crossbow", "Siege Crossbow");
    wand_runes_appear_in_items_tab: ("wand", "Bone Wand");
    sceptre_runes_appear_in_items_tab: ("sceptre", "Omen Sceptre");
    caster_staff_runes_appear_in_items_tab: ("staff", "Voltaic Staff");
    quarterstaff_runes_appear_in_items_tab: ("quarterstaff", "Striking Quarterstaff");
    spear_runes_appear_in_items_tab: ("spear", "Flying Spear");
    one_hand_mace_runes_appear_in_items_tab: ("one hand mace", "Marauding Mace");
    two_hand_mace_runes_appear_in_items_tab: ("two hand mace", "Massive Greathammer");
}

fn slot_type_test(slot_type: &str, item_base: &str) {
    let raw = format!("Rarity: RARE\nTest\n{item_base}\nSockets: S");
    let item = item(&raw);
    let expected = names_from_mod_runes(&item);
    let offered = item.valid_socketable_names();
    assert!(!offered.is_empty(), "no runes for slot type: {slot_type}");
    assert_eq!(
        expected, offered,
        "Rune list mismatch for slot type: {slot_type}"
    );
    assert_eq!(
        lua_valid_rune_names(&raw),
        offered,
        "Lua rune list mismatch for slot type: {slot_type}"
    );
    assert_matches_lua(&raw);
}

/// The spec's `extractNamesFromModRunes(item)`.
fn names_from_mod_runes(item: &Item) -> BTreeSet<String> {
    let runes = pob_data::global()
        .item_mods
        .get("Runes")
        .and_then(Value::as_table)
        .expect("rune mods");
    let (broad, specific) = item.get_socketed_augment_types();
    let has = |rune: &Value, ty: &str| !rune.get(ty).is_nil();
    runes
        .map
        .iter()
        .filter(|(_, rune)| {
            broad.as_deref().is_some_and(|b| has(rune, b))
                || has(rune, &specific)
                || item
                    .socketed_soul_core_types
                    .iter()
                    .any(|t| rune.get(t).get("type").as_str() == Some("SoulCore"))
        })
        .map(|(name, _)| name.clone())
        .collect()
}

/// `build.itemsTab:GetValidRunesForItem(new("Item"):Item(raw))` names, "None" excluded.
fn lua_valid_rune_names(raw: &str) -> BTreeSet<String> {
    let oracle = oracle().lock().unwrap_or_else(|e| e.into_inner());
    oracle.lua().globals().set("__raw", raw).unwrap();
    let names = oracle
        .eval_json(
            r#"if not build or not build.itemsTab then newBuild() end
            local names = { }
            for _, rune in ipairs(build.itemsTab:GetValidRunesForItem(new("Item"):Item(__raw))) do
                if rune.name ~= "None" then
                    names[#names + 1] = rune.name
                end
            end
            return names"#,
        )
        .expect("Lua rune list");
    serde_json::from_value(names).unwrap_or_default()
}
