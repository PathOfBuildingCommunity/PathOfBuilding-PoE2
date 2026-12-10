//! Busted spec ports: `TestCopyAnointsAndAugments` of `spec/System/TestItemsTab_spec.lua`
//! (anoint and augment copying, valid augments per item and the display item's rune and
//! socket controls).

use std::collections::BTreeMap;

use pob_build::BuildDocument;
use pob_build::sections::ItemSet;
use pob_items::{Item, ItemContext};
use pob_oracle::Oracle;

use super::db::item_context;
use super::display::{can_have_sockets, from_raw};
use super::display_craft::affix_entries;
use super::migrate::copy_anoints_and_augments;
use super::model::{Model, set_set_slot};
use super::runes::{is_socket_bound_rune, rune_mod_lines, valid_runes_for_item};
use crate::settings::Settings;

const EQUIPPED_AMULET: &str = "Rarity: RARE\nEquipped\nCrimson Amulet\nAllocates Serrated Edges (enchant)";
const RUNE: &str = "Greater Robust Rune";
const EQUIPPED_GLOVES: &str = "Rarity: RARE\nEquipped\nStocky Mitts\nSockets: S\nRune: Greater Robust Rune";
const NEW_GLOVES: &str = "Rarity: RARE\nNew\nStocky Mitts";
const HELMET_SOUL_CORE: &str = "Quipolatl's Soul Core of Flow";

#[test]
fn anoints_does_not_overwrite_an_existing_anoint_when_overwrite_is_false() {
    let ctx = ctx();
    let equipped = equip(&ctx, EQUIPPED_AMULET);
    let mut new_item = Item::new(&ctx, "Rarity: RARE\nNew\nAzure Amulet\nAllocates Unbound Forces (enchant)", None, false);
    copy(&ctx, &mut new_item, &equipped, false, false);
    assert_eq!(new_item.enchant_mod_lines.len(), 1);
    assert!(new_item.enchant_mod_lines[0].line.contains("Unbound Forces"), "{:?}", new_item.enchant_mod_lines[0].line);
}

#[test]
fn anoints_overwrites_an_existing_anoint_when_overwrite_is_true() {
    let ctx = ctx();
    let equipped = equip(&ctx, EQUIPPED_AMULET);
    let mut new_item = Item::new(&ctx, "Rarity: RARE\nNew\nAzure Amulet\nAllocates Unbound Forces (enchant)", None, false);
    copy(&ctx, &mut new_item, &equipped, false, true);
    assert_eq!(new_item.enchant_mod_lines.len(), 1);
    assert!(new_item.enchant_mod_lines[0].line.contains("Serrated Edges"), "{:?}", new_item.enchant_mod_lines[0].line);
}

#[test]
fn anoints_does_not_modify_a_corrupted_item() {
    let ctx = ctx();
    let equipped = equip(&ctx, EQUIPPED_AMULET);
    for status in ["Corrupted", "Mirrored", "Sanctified"] {
        let mut new_item = Item::new(&ctx, &format!("Rarity: RARE\nNew\nAzure Amulet\n{status}"), None, false);
        copy(&ctx, &mut new_item, &equipped, false, false);
        assert!(new_item.enchant_mod_lines.is_empty(), "{status}");
    }
}

#[test]
fn augments_copies_runes_from_the_equipped_item_when_copy_augments_is_true() {
    let ctx = ctx();
    let equipped = equip(&ctx, EQUIPPED_GLOVES);
    let mut new_item = Item::new(&ctx, NEW_GLOVES, None, false);
    copy(&ctx, &mut new_item, &equipped, true, false);
    assert_eq!(new_item.runes.first().map(String::as_str), Some(RUNE));
}

#[test]
fn augments_adds_sockets_to_the_new_item_to_fit_the_copied_runes() {
    let ctx = ctx();
    let equipped = equip(&ctx, EQUIPPED_GLOVES);
    let mut new_item = Item::new(&ctx, NEW_GLOVES, None, false);
    assert!(new_item.sockets.is_empty());
    copy(&ctx, &mut new_item, &equipped, true, false);
    assert_eq!(new_item.sockets.len(), 1);
}

#[test]
fn augments_does_not_copy_runes_when_copy_augments_is_false() {
    let ctx = ctx();
    let equipped = equip(&ctx, EQUIPPED_GLOVES);
    let mut new_item = Item::new(&ctx, NEW_GLOVES, None, false);
    copy(&ctx, &mut new_item, &equipped, false, false);
    assert!(new_item.sockets.is_empty());
}

#[test]
fn augments_does_not_replace_socket_bound_runes() {
    let ctx = ctx();
    let equipped = equip(&ctx, EQUIPPED_GLOVES);
    let mut one = Item::new(&ctx, "Rarity: RARE\nEquipped\nStocky Mitts\nSockets: S\nRune: Kolr's Hunt", None, false);
    copy(&ctx, &mut one, &equipped, true, true);
    assert_eq!(one.runes[0], "Kolr's Hunt");
    let mut two = Item::new(&ctx, "Rarity: RARE\nEquipped\nStocky Mitts\nSockets: S S\nRune: Kolr's Hunt", None, false);
    copy(&ctx, &mut two, &equipped, true, true);
    assert_eq!(two.runes[..2], ["Kolr's Hunt", RUNE]);
}

#[test]
fn augments_replaces_runes_when_overwrite_is_true() {
    let ctx = ctx();
    let equipped = equip(&ctx, EQUIPPED_GLOVES);
    let mut new_item = Item::new(&ctx, "Rarity: RARE\nEquipped\nStocky Mitts\nSockets: S S\nRune: Lesser Robust Rune", None, false);
    copy(&ctx, &mut new_item, &equipped, true, true);
    assert_eq!(new_item.runes[..2], [RUNE, "None"]);
}

#[test]
fn augments_identifies_socket_bound_runes() {
    let ctx = ctx();
    let item = Item::new(&ctx, "Rarity: RARE\nEquipped\nStocky Mitts\nSockets: S S\nRune: Kolr's Hunt\nRune: Lesser Robust Rune", None, false);
    let valid = valid_runes_for_item(&item);
    assert!(is_socket_bound_rune(&item.runes[0], &valid));
    assert!(!is_socket_bound_rune(&item.runes[1], &valid));
}

#[test]
fn augments_uses_variant_socket_types_for_valid_augments() {
    let ctx = ctx();
    for raw in unique_raws(&[("belt", 6), ("body", 1)]) {
        let mut item = Item::new(&ctx, &raw, None, false);
        select_variant(&ctx, &mut item, 1);
        assert!(rune_names(&item).contains(&HELMET_SOUL_CORE.to_string()), "{}", item.name);
        if item.runes.is_empty() {
            item.runes.push("None".into());
        }
        item.runes[0] = HELMET_SOUL_CORE.into();
        item.update_runes(&ctx);
        let lines: Vec<&str> = item.rune_mod_lines.iter().map(|l| l.line.as_str()).collect();
        assert_eq!(lines, ["8% increased Skill Effect Duration", "8% increased Cooldown Recovery Rate"], "{}", item.name);
    }
}

#[test]
fn augments_restricts_augments_that_cannot_be_socketed_in_unique_items() {
    let ctx = ctx();
    let item = Item::new(&ctx, "Rarity: UNIQUE\nTest Unique\nSlayer Armour\nSockets: S", None, false);
    let names = rune_names(&item);
    assert!(!names.contains(&"Serle's Triumph".to_string()));
    assert!(names.contains(&"Aldur's Legacy".to_string()));
}

#[test]
fn augments_restricts_augments_that_cannot_be_socketed_in_jewellery() {
    let ctx = ctx();
    let raw = &unique_raws(&[("belt", 6)])[0];
    let mut item = Item::new(&ctx, raw, None, false);
    assert!(item.name.contains("Darkness Enthroned"), "{}", item.name);
    item.variant = Some(2);
    item.build_mod_list(&ctx);
    let names = rune_names(&item);
    assert!(!names.contains(&"Aldur's Legacy".to_string()));
    assert!(names.contains(&"Desert Rune".to_string()));
}

#[test]
fn augments_refreshes_valid_augments_when_the_item_variant_changes() {
    let ctx = ctx();
    let raw = &unique_raws(&[("body", 1)])[0];
    let mut item = Item::new(&ctx, raw, None, false);
    item.variant_group_selections.insert(1, 3);
    item.build_mod_list(&ctx);
    assert!(item.socketed_soul_core_types.contains("boots"));
    assert!(!item.socketed_soul_core_types.contains("helmet"));
    select_variant(&ctx, &mut item, 1);
    assert!(item.socketed_soul_core_types.contains("helmet"));
    assert!(!item.socketed_soul_core_types.contains("boots"));
    assert!(rune_names(&item).contains(&"Tzamoto's Soul Core of Ferocity".to_string()));
}

#[test]
fn augments_refreshes_affix_controls_when_an_augment_changes_affix_limits() {
    let ctx = ctx();
    let mut item = display_item(&ctx, "Rarity: RARE\nNew\nStocky Mitts\nCrafted: true\nSockets: S");
    assert!(rune_names(&item).contains(&"Serle's Triumph".to_string()));
    select_rune(&ctx, &mut item, 0, "Serle's Triumph");
    assert_eq!(item.affix_limit, 7.0);
    let prefix_limit = item.prefixes.limit.unwrap_or(item.affix_limit / 2.0) as usize;
    assert!(prefix_limit <= 6, "the seventh affix control is a suffix");
    let affixes = item.affixes.expect("a crafted item has affixes");
    assert!(!affix_entries(&item, affixes, false, 6 - prefix_limit).is_empty());
}

#[test]
fn augments_keeps_darkness_enthroneds_socket_editor_available_at_zero_sockets() {
    let ctx = ctx();
    let raw = "Item Class: Belts\nRarity: Unique\nDarkness Enthroned\nFine Belt\n--------\nSockets: S S\n--------\nThis item gains bonuses from Socketed Items as though it was a Helmet\n81% increased effect of Socketed Augment Items";
    let mut item = display_item(&ctx, raw);
    assert_eq!(item.item_socket_count, 2);
    item.item_socket_count = 0;
    item.update_runes(&ctx);
    assert!(can_have_sockets(&item));
    item.item_socket_count = 2;
    item.update_runes(&ctx);
    assert_eq!(item.item_socket_count, 2);
}

#[test]
fn augments_selects_inferred_augments_from_an_advanced_copy_of_darkness_enthroned() {
    let ctx = ctx();
    let raw = "Item Class: Belts
Rarity: Unique
Darkness Enthroned
Fine Belt
--------
Requires: Level 62
--------
Sockets: S S
--------
Item Level: 86
--------
+83 to Spirit (rune)
Idols socketed in this item gain the benefits of their Bonded modifiers (rune)
-1 to Spirit per 2 Levels (rune)
Bonded: +8% to Quality of all Skills (rune)
--------
{ Implicit Modifier }
Flasks gain 0.17 charges per Second
{ Implicit Modifier \u{2014} Charm }
Has 1(1-3) Charm Slot
--------
{ Unique Modifier }
This item gains bonuses from Socketed Items as though it was a Body Armour \u{2014} Unscalable Value
{ Unique Modifier }
66(50-100)% increased effect of Socketed Augment Items \u{2014} Unscalable Value";
    let item = display_item(&ctx, raw);
    assert_eq!(item.runes, ["Rune of the Blossom", "Fox Idol"]);
    let names = rune_names(&item);
    for rune in &item.runes {
        assert!(names.contains(rune), "{rune} is in the rune dropdown");
    }
}

#[test]
fn augments_deduplicates_valid_augments_by_socketed_item_name() {
    let ctx = ctx();
    let raw = &unique_raws(&[("body", 1)])[0];
    let mut item = Item::new(&ctx, raw, None, false);
    item.variant_group_selections.insert(1, 4);
    item.build_mod_list(&ctx);
    let valid = valid_runes_for_item(&item);
    let ticaba: Vec<_> = valid.iter().filter(|r| r.name == "Soul Core of Ticaba").collect();
    assert_eq!(ticaba.len(), 1);
    let line = "Hits against you have 50% reduced Critical Damage Bonus";
    assert_eq!(ticaba[0].lines, [line, line]);
    assert_eq!(ticaba[0].mod_lines, [(line.to_string(), false), (line.to_string(), false)]);
}

#[test]
fn augments_keeps_pure_bonded_slot_entries_and_uses_the_regular_rune_mod_as_the_dropdown_label() {
    let bonded = |slot: &str| -> Vec<String> {
        let entry = rune_mod_lines().iter().find(|r| r.name == "Perfect Resolve Rune" && r.slot == slot).expect("rune entry");
        entry.mod_lines.iter().filter(|(_, bonded)| *bonded).map(|(line, _)| line.clone()).collect()
    };
    assert_eq!(bonded("weapon"), ["Adds 6 to 10 Physical Damage to Attacks", "Adds 5 to 8 Cold damage to Attacks"]);
    assert_eq!(bonded("wand"), ["+50 to maximum Energy Shield"]);

    let ctx = ctx();
    let item = Item::new(&ctx, "Test Wand\nRunic Fork", None, false);
    let valid = valid_runes_for_item(&item);
    let rune = valid.iter().find(|r| r.name == "Perfect Resolve Rune").expect("Perfect Resolve Rune is valid for a wand");
    assert_eq!(rune.label, "+15 to Intelligence");
    assert_eq!(rune.lines.len(), rune.mod_lines.len());
    let mut bonded_lines = Vec::new();
    for ((line, is_bonded), shown) in rune.mod_lines.iter().zip(&rune.lines) {
        assert_eq!(*shown, format!("{}{line}", if *is_bonded { "Bonded: " } else { "" }));
        if *is_bonded {
            bonded_lines.push(line.as_str());
        } else {
            assert_eq!(line, "+15 to Intelligence");
        }
    }
    assert_eq!(bonded_lines, ["+50 to maximum Energy Shield"]);
}

#[test]
fn does_nothing_when_no_matching_item_is_equipped() {
    let ctx = ctx();
    let nothing = (BTreeMap::new(), ItemSet::new(1, "Default"));
    let mut new_item = Item::new(&ctx, "Rarity: RARE\nNew\nAzure Amulet\n+8 to Strength (enchant)", None, false);
    copy(&ctx, &mut new_item, &nothing, true, false);
    assert_eq!(new_item.enchant_mod_lines.len(), 1);
}

fn ctx() -> ItemContext<'static> {
    item_context(&Settings::default())
}

/// The spec's `equip`: the item stored as id 1 and equipped in its primary slot of the
/// active set.
fn equip(ctx: &ItemContext, raw: &str) -> (BTreeMap<i64, Item>, ItemSet) {
    let mut item = Item::new(ctx, raw, None, false);
    item.id = Some(1);
    let mut set = ItemSet::new(1, "Default");
    set_set_slot(&mut set, &item.get_primary_slot(), 1);
    (BTreeMap::from([(1, item)]), set)
}

fn copy(ctx: &ItemContext, new_item: &mut Item, (items, set): &(BTreeMap<i64, Item>, ItemSet), copy_augments: bool, overwrite: bool) {
    copy_anoints_and_augments(ctx, new_item, items, set, copy_augments, overwrite, None);
}

/// `data.uniques[kind][index]` for each (kind, 1-based index).
fn unique_raws(wanted: &[(&str, usize)]) -> Vec<String> {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    wanted
        .iter()
        .map(|(kind, index)| {
            let raw = oracle.eval_json(&format!("return data.uniques.{kind}[{index}]")).expect("unique raw");
            raw.as_str().expect("a raw string").to_string()
        })
        .collect()
}

/// `CreateDisplayItemFromRaw(raw, true)` with no equipped items.
fn display_item(ctx: &ItemContext, raw: &str) -> Item {
    let doc = BuildDocument::new();
    let model = Model::load(ctx, &doc.items);
    from_raw(ctx, raw, true, &model, &doc.items, false).expect("item parses")
}

/// The display item's first variant dropdown choosing `variant`.
fn select_variant(ctx: &ItemContext, item: &mut Item, variant: i64) {
    let group = item.variant_groups.keys().copied().find(|g| !item.get_variant_group_options(*g, false).is_empty());
    match group.filter(|_| item.has_variant_groups()) {
        Some(group) => {
            item.variant_group_selections.insert(group, variant);
            item.normalise_variant_selections();
        }
        None => item.variant = Some(variant),
    }
    item.build_and_parse_raw(ctx);
    item.build_mod_list(ctx);
}

/// A display item rune dropdown choosing `rune`.
fn select_rune(ctx: &ItemContext, item: &mut Item, socket: usize, rune: &str) {
    while item.runes.len() <= socket {
        item.runes.push("None".into());
    }
    item.runes[socket] = rune.to_string();
    item.update_runes(ctx);
    if item.crafted {
        item.craft(ctx);
    }
    item.build_and_parse_raw(ctx);
    item.build_mod_list(ctx);
}

fn rune_names(item: &Item) -> Vec<String> {
    valid_runes_for_item(item).into_iter().map(|r| r.name).collect()
}
