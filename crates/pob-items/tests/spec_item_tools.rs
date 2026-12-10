//! Port of `spec/System/TestItemTools_spec.lua`: `itemLib.applyRange`, range sliders of
//! zero-value lines, and the slot anoint comparisons use.

#![recursion_limit = "256"]

#[allow(dead_code)]
mod common;
mod spec_support;

use pob_core::ModType;
use pob_items::ItemContext;
use pob_items::tools::apply_range;
use spec_support::{assert_matches_lua, item, oracle, parse_line, sum};

macro_rules! apply_range_cases {
    ($($name:ident: ($line:literal, $range:literal, $scalar:literal) => $expected:literal;)*) => {
        $(
            #[test]
            fn $name() {
                check_apply_range($line, $range, $scalar, $expected);
            }
        )*
    };
}

apply_range_cases! {
    // Number without range
    number_without_range_1_00_1_00: ("+10 to maximum Life", 1.0, 1.0) => "+10 to maximum Life";
    number_without_range_1_00_1_50: ("+10 to maximum Life", 1.0, 1.5) => "+15 to maximum Life";
    number_without_range_0_50_1_00: ("+10 to maximum Life", 0.5, 1.0) => "+10 to maximum Life";
    number_without_range_0_50_1_50: ("+10 to maximum Life", 0.5, 1.5) => "+15 to maximum Life";
    // One range
    one_range_1_00_1_00: ("+(10-20) to maximum Life", 1.0, 1.0) => "+20 to maximum Life";
    one_range_1_00_1_50: ("+(10-20) to maximum Life", 1.0, 1.5) => "+30 to maximum Life";
    one_range_0_50_1_00: ("+(10-20) to maximum Life", 0.5, 1.0) => "+15 to maximum Life";
    one_range_0_50_1_50: ("+(10-20) to maximum Life", 0.5, 1.5) => "+22 to maximum Life";
    // Two ranges
    two_ranges_1_00_1_00: ("Adds (60-80) to (270-300) Physical Damage", 1.0, 1.0) => "Adds 80 to 300 Physical Damage";
    two_ranges_1_00_1_50: ("Adds (60-80) to (270-300) Physical Damage", 1.0, 1.5) => "Adds 120 to 450 Physical Damage";
    two_ranges_0_50_1_00: ("Adds (60-80) to (270-300) Physical Damage", 0.5, 1.0) => "Adds 70 to 285 Physical Damage";
    two_ranges_0_50_1_50: ("Adds (60-80) to (270-300) Physical Damage", 0.5, 1.5) => "Adds 105 to 427 Physical Damage";
    // Range with increased/reduced
    increased_reduced_1_00_1_00: ("(10--10)% increased Charges per use", 1.0, 1.0) => "10% reduced Charges per use";
    increased_reduced_1_00_1_50: ("(10--10)% increased Charges per use", 1.0, 1.5) => "15% reduced Charges per use";
    increased_reduced_0_50_1_00: ("(10--10)% increased Charges per use", 0.5, 1.0) => "0% increased Charges per use";
    increased_reduced_0_50_1_50: ("(10--10)% increased Charges per use", 0.5, 1.5) => "0% increased Charges per use";
    increased_reduced_0_00_1_00: ("(10--10)% increased Charges per use", 0.0, 1.0) => "10% increased Charges per use";
    increased_reduced_0_00_1_50: ("(10--10)% increased Charges per use", 0.0, 1.5) => "15% increased Charges per use";
    // Range with constant numbers after
    constant_numbers_after_1_00_1_00: ("(15-20)% increased Cold Damage per 1% Cold Resistance above 75%", 1.0, 1.0) => "20% increased Cold Damage per 1% Cold Resistance above 75%";
    constant_numbers_after_1_00_1_50: ("(15-20)% increased Cold Damage per 1% Cold Resistance above 75%", 1.0, 1.5) => "30% increased Cold Damage per 1% Cold Resistance above 75%";
    constant_numbers_after_0_50_1_00: ("(15-20)% increased Cold Damage per 1% Cold Resistance above 75%", 0.5, 1.0) => "18% increased Cold Damage per 1% Cold Resistance above 75%";
    constant_numbers_after_0_50_1_50: ("(15-20)% increased Cold Damage per 1% Cold Resistance above 75%", 0.5, 1.5) => "27% increased Cold Damage per 1% Cold Resistance above 75%";
    // High precision range
    high_precision_1_00_1_00: ("Regenerate (66.7-75) Life per second", 1.0, 1.0) => "Regenerate 75 Life per second";
    high_precision_1_00_1_50: ("Regenerate (66.7-75) Life per second", 1.0, 1.5) => "Regenerate 112.5 Life per second";
    high_precision_0_50_1_00: ("Regenerate (66.7-75) Life per second", 0.5, 1.0) => "Regenerate 70.9 Life per second";
    high_precision_0_50_1_50: ("Regenerate (66.7-75) Life per second", 0.5, 1.5) => "Regenerate 106.3 Life per second";
    // Range with plus sign that is removed when negative
    plus_sign_removed_when_negative_1_00_1_00: ("+(-25-50)% to Fire Resistance", 1.0, 1.0) => "+50% to Fire Resistance";
    plus_sign_removed_when_negative_1_00_1_50: ("+(-25-50)% to Fire Resistance", 1.0, 1.5) => "+75% to Fire Resistance";
    plus_sign_removed_when_negative_0_00_1_00: ("+(-25-50)% to Fire Resistance", 0.0, 1.0) => "-25% to Fire Resistance";
    plus_sign_removed_when_negative_0_00_1_50: ("+(-25-50)% to Fire Resistance", 0.0, 1.5) => "-37% to Fire Resistance";
}

#[test]
fn keeps_range_sliders_for_lines_that_resolve_to_zero() {
    let raw = "Rarity: Rare\nName\nArcane Raiment\n{range:0.5}+(-1-1) to Maximum Power Charges";
    let item = item(raw);
    assert_eq!(item.range_line_list.len(), 1);
    let (section, index) = item.range_line_list[0];
    assert_eq!(item.section(section)[index].range, Some(0.5));
    assert_eq!(
        sum(&item.base_mod_list, ModType::Base, None, "PowerChargesMax"),
        0.0
    );
    assert_matches_lua(raw);
}

/// The item half of "uses the displayed item slot for anoint comparison tooltips":
/// `AppendAnointTooltip` passes `displayItem:GetPrimarySlot()` as `repSlotName`.
#[test]
fn uses_the_displayed_item_slot_for_anoint_comparison_tooltips() {
    for (raw, expected_slot) in [
        ("Rarity: Rare\nDire Thread\nPlate Belt\nCan be Anointed", "Belt"),
        ("Rarity: Rare\nSpark Loop\nRuby Ring\nCan be Anointed", "Ring 1"),
    ] {
        assert_eq!(item(raw).get_primary_slot(), expected_slot);
    }
}

/// `itemLib.applyRange(line, range, valueScalar)` in Rust and in the Lua oracle.
fn check_apply_range(line: &str, range: f64, value_scalar: f64, expected: &str) {
    let ctx = ItemContext::new(&parse_line);
    assert_eq!(apply_range(&ctx, line, range, Some(value_scalar), None), expected);
    let oracle = oracle().lock().unwrap_or_else(|e| e.into_inner());
    let lua_apply_range: pob_oracle::mlua::Function =
        oracle.lua().load("return itemLib.applyRange").eval().unwrap();
    let lua: String = lua_apply_range.call((line, range, value_scalar)).unwrap();
    assert_eq!(lua, expected, "Lua");
}
