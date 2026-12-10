//! `spec/System/TestAilments_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestAilments_spec.lua";
    adds_flammability_from_other_hits_in_the_last_8_seconds_to_the_chance_to_ignite: "TestAilments adds Flammability from other hits in the last 8 seconds to the chance to Ignite",
    applies_magnitude_of_elemental_ailments_with_spells_to_spell_ignite_and_shock: "TestAilments applies magnitude of elemental ailments with spells to spell ignite and shock",
    does_not_double_count_chaos_damage_taken_for_chaos_poison: "TestAilments does not double count chaos damage taken for chaos poison",
    parses_magnitude_of_elemental_ailments_you_inflict: "TestAilments parses magnitude of elemental ailments you inflict",
    parses_minion_magnitude_of_damaging_ailments: "TestAilments parses minion magnitude of damaging ailments",
    uses_damage_after_enemy_resistance_for_the_chance_to_shock: "TestAilments uses damage after enemy resistance for the chance to Shock",
}
