//! `spec/System/TestAttacks_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestAttacks_spec.lua";
    herald_of_blood_explosion_is_affected_by_increased_area_of_effect_for_attacks_issue_2573: "TestAttacks Herald of Blood explosion is affected by increased Area of Effect for Attacks (issue #2573)",
    adds_attack_damage_of_any_type_equal_to_a_percentage_of_maximum_life: "TestAttacks adds attack damage of any type equal to a percentage of maximum life",
    builds_the_accuracy_breakdown_for_long_enemy_distances: "TestAttacks builds the accuracy breakdown for long enemy distances",
    correctly_adds_damage_with_oracle_forced_outcome: "TestAttacks correctly adds damage with oracle forced outcome",
    correctly_calculates_garukhan_s_resolve_bifurcated_critical_hit_damage: "TestAttacks correctly calculates Garukhan's Resolve bifurcated critical hit damage",
    correctly_calculates_crit_chance_with_gemling_integrated_efficiency: "TestAttacks correctly calculates crit chance with gemling integrated efficiency",
    correctly_calculates_critical_hit_damage: "TestAttacks correctly calculates critical hit damage",
    correctly_calculates_critical_hit_damage_with_static_values: "TestAttacks correctly calculates critical hit damage with static values",
    correctly_calculates_dual_wield_dps_for_alternating_hits: "TestAttacks correctly calculates dual wield DPS for alternating hits",
    correctly_calculates_dual_wield_dps_for_double_hits: "TestAttacks correctly calculates dual wield DPS for double hits",
    correctly_calculates_dual_wield_crit_chance_for_alternating_hits: "TestAttacks correctly calculates dual wield crit chance for alternating hits",
    correctly_calculates_dual_wield_crit_chance_for_double_hits: "TestAttacks correctly calculates dual wield crit chance for double hits",
    correctly_calculates_forced_outcome_with_bifurcated_critical_hits: "TestAttacks correctly calculates forced outcome with bifurcated critical hits",
    correctly_calculates_increased_damage_with_gemling_integrated_efficiency: "TestAttacks correctly calculates increased damage with gemling integrated efficiency",
    correctly_calculates_increased_skill_speed_with_gemling_integrated_efficiency: "TestAttacks correctly calculates increased skill speed with gemling integrated efficiency",
    correctly_converts_spell_damage_per_stat_to_attack_damage: "TestAttacks correctly converts spell damage per stat to attack damage",
    creates_an_item_and_has_the_correct_crit_chance: "TestAttacks creates an item and has the correct crit chance",
    creates_an_item_and_has_the_correct_crit_multi: "TestAttacks creates an item and has the correct crit multi",
    does_not_force_critical_hits_when_critical_hit_chance_is_zero: "TestAttacks does not force critical hits when critical hit chance is zero",
    local_critical_damage_bonus_on_a_weapon_does_not_apply_to_spells_issue_2199: "TestAttacks local Critical Damage Bonus on a weapon does not apply to spells (issue #2199)",
    matches_in_game_tooltip_dps_for_low_level_spear_skills: "TestAttacks matches in-game tooltip DPS for low-level spear skills",
    scales_drillneck_per_pierce_damage_and_crit_chance_with_times_pierced: "TestAttacks scales Drillneck per-pierce damage and crit chance with times pierced",
}
