//! `spec/System/TestMiscCalculator_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestMiscCalculator_spec.lua";
    misccalculator_repitem_behaviour_applies_arcane_archery_to_wand_bonuses_and_revalidates_th: "MiscCalculator repItem behaviour applies Arcane Archery to wand bonuses and revalidates the off hand",
    misccalculator_repitem_behaviour_calculates_off_hand_without_a_weapon: "MiscCalculator repItem behaviour calculates off-hand without a weapon",
    misccalculator_repitem_behaviour_does_not_count_an_incompatible_wand_in_a_saved_set_or_bow: "MiscCalculator repItem behaviour does not count an incompatible wand in a saved set or bow comparison",
    misccalculator_repitem_behaviour_retains_a_wand_when_comparing_a_bow_with_arcane_archery: "MiscCalculator repItem behaviour retains a wand when comparing a bow with Arcane Archery",
    misccalculator_repitem_behaviour_keeps_off_hand_when_using_one_handed_weapon: "MiscCalculator repItem behaviour keeps off-hand when using one-handed weapon",
    misccalculator_repitem_behaviour_keeps_rare_off_hand_sceptre_when_using_a_talisman_with_lo: "MiscCalculator repItem behaviour keeps rare off-hand sceptre when using a talisman with Lord of the Wilds",
    misccalculator_repitem_behaviour_keeps_the_off_hand_focus_when_using_a_staff_with_instrume: "MiscCalculator repItem behaviour keeps the off-hand focus when using a staff with Instruments of Power",
    misccalculator_repitem_behaviour_keeps_the_off_hand_focus_when_using_a_two_handed_weapon_w: "MiscCalculator repItem behaviour keeps the off-hand focus when using a two-handed weapon with Giant's Blood",
    misccalculator_repitem_behaviour_keeps_the_off_hand_quiver_when_using_bow: "MiscCalculator repItem behaviour keeps the off-hand quiver when using bow",
    misccalculator_repitem_behaviour_removes_the_off_hand_quiver_when_using_a_two_handed_weapo: "MiscCalculator repItem behaviour removes the off-hand quiver when using a two-handed weapon with Giant's Blood",
    misccalculator_repitem_behaviour_unequips_the_off_hand_focus_when_replacing_weapon_1_with: "MiscCalculator repItem behaviour unequips the off-hand focus when replacing weapon 1 with two-handed weapons",
    misccalculator_repitem_behaviour_unequips_unique_off_hand_sceptre_when_using_a_talisman_wi: "MiscCalculator repItem behaviour unequips unique off-hand sceptre when using a talisman with Lord of the Wilds",
}
