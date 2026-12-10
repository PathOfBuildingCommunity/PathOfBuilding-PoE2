//! `spec/System/TestFacebreaker_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestFacebreaker_spec.lua";
    grants_its_base_physical_damage_to_unarmed_attacks: "TestFacebreaker grants its base Physical damage to Unarmed attacks",
    keeps_hollow_palm_added_physical_damage_for_quarterstaff_only_skills: "TestFacebreaker keeps Hollow Palm added Physical damage for quarterstaff-only skills",
    lets_you_attack_as_though_using_a_one_hand_mace_while_unarmed: "TestFacebreaker lets you attack as though using a One Hand Mace while unarmed",
    makes_one_hand_mace_skills_usable_unarmed_and_applies_more_unarmed_damage_per_strength_to: "TestFacebreaker makes One Hand Mace skills usable unarmed and applies 'more Unarmed Damage per Strength' to them",
    matches_the_in_game_resolved_damage_at_60_boss_s_faces_broken_188_252: "TestFacebreaker matches the in-game resolved damage at 60 Boss's Faces Broken (188-252)",
    scales_its_base_damage_per_boss_s_face_broken: "TestFacebreaker scales its base damage per Boss's Face Broken",
    supports_the_fire_damage_variant: "TestFacebreaker supports the Fire damage variant",
    uses_facebreaker_item_damage_instead_of_hollow_palm_added_physical_damage_for_mace_compati: "TestFacebreaker uses Facebreaker item damage instead of Hollow Palm added Physical damage for mace-compatible staff skills",
}
