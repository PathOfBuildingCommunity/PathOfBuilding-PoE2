//! Busted spec port: `describe("Crafted affix limits")` in `spec/System/TestItemsTab_spec.lua`.
//! The display item controls are driven through the item calls their callbacks make: a rune
//! dropdown sets the rune and calls `UpdateRunes` + `BuildAndParseRaw`, an affix dropdown
//! sets the affix and calls `Craft`, and a tooltip click toggles the line.

use pob_core::ModType;
use pob_items::{Affix, Item, ItemContext, Range, Section};

use super::db::item_context;
use super::display::toggle_mod_line;
use super::display_craft::affix_entries;
use crate::settings::Settings;

const CANNON: &str = "Rarity: RARE\nTest Cannon\nTrarthan Cannon\nCrafted: true\nSockets: S S\n";
const SERLE: &str = "Serle's Triumph";
const DEX_ID: &str = "Dexterity4";
const DEX_LINE: &str = "+20 to Dexterity";

fn ctx() -> ItemContext<'static> {
    item_context(&Settings::default())
}

/// `CreateDisplayItemFromRaw(cannon .. extra, true)`.
fn preview(extra: &str) -> Item {
    let ctx = ctx();
    let mut item = Item::new(&ctx, &format!("{CANNON}{extra}"), None, false);
    item.normalise_quality(&ctx);
    item.build_mod_list(&ctx);
    item
}

/// The second rune dropdown's selection callback.
fn select_rune(item: &mut Item, name: &str) {
    let ctx = ctx();
    while item.runes.len() < 2 {
        item.runes.push("None".into());
    }
    item.runes[1] = name.to_string();
    item.update_runes(&ctx);
    item.build_and_parse_raw(&ctx);
}

/// The socket count edit's callback.
fn set_socket_count(item: &mut Item, count: usize) {
    let ctx = ctx();
    item.item_socket_count = count;
    item.update_runes(&ctx);
    item.build_and_parse_raw(&ctx);
}

/// The crafted affix rows as `UpdateAffixControls` lays them out: prefixes first.
fn affix_row(item: &Item, row: usize) -> (bool, usize) {
    let prefix_limit = item.prefixes.limit.unwrap_or(item.affix_limit / 2.0) as usize;
    if row <= prefix_limit { (true, row - 1) } else { (false, row - 1 - prefix_limit) }
}

fn row_offers(item: &Item, row: usize, mod_id: &str) -> bool {
    let (is_prefix, index) = affix_row(item, row);
    let affixes = item.affixes.expect("crafted item");
    affix_entries(item, affixes, is_prefix, index).iter().any(|e| e.mod_list.iter().any(|m| m == mod_id))
}

/// An affix dropdown's selection callback.
fn select_affix(item: &mut Item, row: usize, mod_id: &str) {
    assert!(row_offers(item, row, mod_id), "row {row} doesn't offer {mod_id}");
    let (is_prefix, index) = affix_row(item, row);
    let list = if is_prefix { &mut item.prefixes.list } else { &mut item.suffixes.list };
    while list.len() <= index {
        list.push(Affix::none());
    }
    list[index] = Affix { mod_id: mod_id.to_string(), range: Some(Range::Single(1.0)), fractured: list[index].fractured };
    item.craft(&ctx());
}

fn explicit_line<'a>(item: &'a Item, text: &str) -> Option<&'a pob_items::ModLine> {
    item.explicit_mod_lines.iter().find(|l| l.line == text)
}

/// `dexterityFrom`: the item's own Dexterity, from its rebuilt mod list rather than a misc
/// calculator comparison.
fn dexterity(item: &mut Item) -> f64 {
    item.build_mod_list(&ctx());
    item.base_mod_list.iter().filter(|m| m.name == "Dex" && m.ty == ModType::Base).filter_map(|m| m.value.as_num()).sum()
}

fn cannon_with_fourth_suffix() -> Item {
    let mut item = preview("");
    select_rune(&mut item, SERLE);
    assert_eq!(item.affix_limit, 7.0);
    assert_eq!(item.suffixes.limit, Some(4.0));
    select_affix(&mut item, 7, DEX_ID);
    assert_eq!(item.suffixes.list[3].mod_id, DEX_ID);
    assert!(explicit_line(&item, DEX_LINE).is_some());
    item
}

fn trims_the_fourth_suffix_after(shrink: fn(&mut Item), restore: fn(&mut Item)) {
    let mut item = cannon_with_fourth_suffix();
    assert_eq!(dexterity(&mut item), 20.0);
    for row in 4..=6 {
        assert!(!row_offers(&item, row, DEX_ID), "row {row}");
    }

    shrink(&mut item);
    assert_eq!(item.affix_limit, 6.0);
    assert!(item.suffixes.list.get(3).is_none());
    assert!(explicit_line(&item, DEX_LINE).is_none());
    assert_eq!(dexterity(&mut item), 0.0);
    for row in 4..=6 {
        assert!(row_offers(&item, row, DEX_ID), "row {row}");
    }

    select_affix(&mut item, 4, DEX_ID);
    restore(&mut item);
    assert_eq!(item.affix_limit, 7.0);
    assert_eq!(item.suffixes.list[0].mod_id, DEX_ID);
    assert_eq!(item.suffixes.list[3].mod_id, "None");
    item.craft(&ctx());
    assert_eq!(dexterity(&mut item), 20.0);
}

fn restore_serle(item: &mut Item) {
    select_rune(item, SERLE);
}

#[test]
fn trims_the_fourth_suffix_after_removing_the_rune() {
    trims_the_fourth_suffix_after(|item| select_rune(item, "None"), restore_serle);
}

#[test]
fn trims_the_fourth_suffix_after_replacing_the_rune() {
    trims_the_fourth_suffix_after(|item| select_rune(item, "Perfect Iron Rune"), restore_serle);
}

#[test]
fn trims_the_fourth_suffix_after_disabling_the_rune_modifier() {
    let toggle = |item: &mut Item| toggle_mod_line(&ctx(), item, (Section::Rune, 0));
    trims_the_fourth_suffix_after(toggle, toggle);
}

#[test]
fn trims_the_fourth_suffix_after_reducing_the_socket_count() {
    trims_the_fourth_suffix_after(
        |item| set_socket_count(item, 1),
        |item| {
            set_socket_count(item, 2);
            select_rune(item, SERLE);
        },
    );
}

#[test]
fn round_trips_the_fourth_suffix_in_build_xml_only_while_it_fits() {
    let ctx = ctx();
    let reload = |item: &mut Item| {
        let raw = item.build_raw(&ctx);
        (Item::new(&ctx, &raw, None, false), raw)
    };
    let mut item = cannon_with_fourth_suffix();
    let roll = item.suffixes.list[3].range.clone();
    let (mut item, _) = reload(&mut item);
    assert_eq!(item.affix_limit, 7.0);
    assert_eq!(item.suffixes.list[3].mod_id, DEX_ID);
    assert_eq!(item.suffixes.list[3].range, roll);
    assert!(explicit_line(&item, DEX_LINE).is_some());

    select_rune(&mut item, "None");
    let (mut saved, raw) = reload(&mut item);
    assert!(!raw.contains(DEX_ID));
    assert!(!raw.contains(DEX_LINE));
    assert_eq!(saved.affix_limit, 6.0);
    assert!(saved.suffixes.list.get(3).is_none());
    assert!(explicit_line(&saved, DEX_LINE).is_none());
    assert_eq!(dexterity(&mut saved), 0.0);
    select_rune(&mut saved, SERLE);
    assert_eq!(saved.suffixes.list[3].mod_id, "None");
    assert_eq!(dexterity(&mut saved), 0.0);
}

#[test]
fn trims_the_fourth_prefix_when_its_capacity_modifier_is_disabled() {
    let ctx = ctx();
    let mut item = preview("Implicits: 1\n+1 Prefix Modifier allowed");
    assert_eq!(item.affix_limit, 7.0);
    assert_eq!(item.prefixes.limit, Some(4.0));
    select_affix(&mut item, 4, "LocalIncreasedPhysicalDamagePercent4");
    let affix = item.prefixes.list[3].clone();
    let text = item.affixes.expect("crafted item").get(&affix.mod_id).expect("affix").idx(1).to_lua_string();
    let text = pob_items::tools::apply_range(&ctx, &text, affix.range.clone().expect("rolled"), None, None);
    assert!(explicit_line(&item, &text).is_some());

    toggle_mod_line(&ctx, &mut item, (Section::Implicit, 0));
    assert_eq!(item.affix_limit, 6.0);
    assert!(item.prefixes.list.get(3).is_none());
    assert!(explicit_line(&item, &text).is_none());
    assert_eq!(affix_row(&item, 4), (false, 0));
    toggle_mod_line(&ctx, &mut item, (Section::Implicit, 0));
    assert_eq!(affix_row(&item, 4), (true, 3));
    assert_eq!(item.prefixes.list[3].mod_id, "None");
}

#[test]
fn preserves_custom_and_surviving_fractured_mods_while_trimming_a_fractured_fourth_suffix() {
    let mut item = preview(
        "Rune: None\nRune: Serle's Triumph\nSuffix: {fractured}{range:1}Strength4\nSuffix: None\nSuffix: None\nSuffix: {fractured}{range:1}Dexterity4\nImplicits: 0\n{custom}+31 to maximum Life\n{custom}{desecrated}+19 to Intelligence",
    );
    item.craft(&ctx());
    assert!(explicit_line(&item, DEX_LINE).expect("dexterity line").fractured);

    select_rune(&mut item, "None");
    assert!(item.suffixes.list.get(3).is_none());
    assert!(explicit_line(&item, DEX_LINE).is_none());
    assert_eq!(item.suffixes.list[0].mod_id, "Strength4");
    assert!(item.suffixes.list[0].fractured);
    assert!(explicit_line(&item, "+20 to Strength").expect("strength line").fractured);
    assert!(explicit_line(&item, "+31 to maximum Life").expect("life line").custom);
    let desecrated = explicit_line(&item, "+19 to Intelligence").expect("intelligence line");
    assert!(desecrated.custom);
    assert!(desecrated.desecrated);
}

#[test]
fn exposes_all_crafted_affix_rows() {
    for extra_suffixes in [1, 3] {
        let total = 9 + extra_suffixes;
        let mut item =
            preview(&format!("Implicits: 2\n+3 Prefix Modifiers allowed\n+{extra_suffixes} Suffix Modifiers allowed"));
        assert_eq!(item.affix_limit, total as f64);
        assert_eq!(affix_row(&item, total), (false, 3 + extra_suffixes - 1));
        select_affix(&mut item, total, DEX_ID);
        assert!(explicit_line(&item, DEX_LINE).is_some(), "{total} rows");
    }
}
