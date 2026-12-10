//! `spec/System/TestDebuffs_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestDebuffs_spec.lua";
    testailments_applies_chill_to_the_enemy_once_and_slowing_potency_reduces_the_slow: "TestAilments applies Chill to the enemy once, and Slowing Potency reduces the slow",
    testailments_adds_critical_weakness_after_percentage_crit_scaling_and_caps_the_stack_count: "TestAilments adds Critical Weakness after percentage crit scaling and caps the stack count",
    testailments_correctly_applies_effects_dependent_on_condition_slowed: "TestAilments correctly applies effects dependent on 'Condition:Slowed'",
    testailments_increases_damage_over_time_against_withered_enemies_without_scaling_hits: "TestAilments increases damage over time against Withered enemies without scaling hits",
    testailments_increases_the_withered_player_s_damage_taken_over_time_without_scaling_hits: "TestAilments increases the Withered player's damage taken over time without scaling hits",
}
