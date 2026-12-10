//! `spec/System/TestDefence_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestDefence_spec.lua";
    geofri_s_sanctuary_mods_work: "TestDefence Geofri's Sanctuary mods work",
    adds_non_bypassed_runic_ward_to_damage_over_time_pool: "TestDefence adds non-bypassed runic ward to damage over time pool",
    applies_energy_shield_modifiers_to_runic_ward_when_redirected: "TestDefence applies energy shield modifiers to runic ward when redirected",
    applies_life_flask_recovery_to_runic_ward_through_warding_rune_of_nourishment: "TestDefence applies life flask recovery to runic ward through Warding Rune of Nourishment",
    applies_mana_regeneration_to_runic_ward_before_mana_degeneration: "TestDefence applies mana regeneration to runic ward before mana degeneration",
    armoured_max_hits: "TestDefence armoured max hits",
    counts_equipped_items_with_a_resistance_modifier: "TestDefence counts equipped items with a resistance modifier",
    damage_conversion_max_hits: "TestDefence damage conversion max hits",
    damage_conversion_to_different_size_pools: "TestDefence damage conversion to different size pools",
    damage_taken_from_companion_s_life_before_you_does_not_count_global_companion_redirect_onc: "TestDefence damage taken from companion's life before you does not count global companion redirect once per companion skill",
    damage_taken_from_companion_s_life_before_you_has_no_effect_with_no_companions_and_no_conf: "TestDefence damage taken from companion's life before you has no effect with no companions and no config override",
    damage_taken_from_companion_s_life_before_you_redirects_damage_to_the_configured_companion: "TestDefence damage taken from companion's life before you redirects damage to the configured companion life pool",
    damage_taken_from_companion_s_life_before_you_scales_the_deflected_hits_redirect_by_deflec: "TestDefence damage taken from companion's life before you scales the deflected-hits redirect by deflect chance",
    damage_taken_from_companion_s_life_before_you_stacks_loyalty_s_redirect_from_multiple_comp: "TestDefence damage taken from companion's life before you stacks Loyalty's redirect from multiple companion skills",
    damage_taken_from_companion_s_life_before_you_stacks_redirect_sources_additively: "TestDefence damage taken from companion's life before you stacks redirect sources additively",
    damage_taken_from_companion_s_life_before_you_sums_companion_life_automatically_and_applie: "TestDefence damage taken from companion's life before you sums companion life automatically and applies Loyalty's redirect and life penalty",
    damage_taken_from_companion_s_life_before_you_sums_companion_life_when_the_companion_is_no: "TestDefence damage taken from companion's life before you sums companion life when the companion is not the main skill",
    damage_taken_from_spectres_life_before_you_sums_spectre_life_automatically: "TestDefence damage taken from spectres' life before you sums spectre life automatically",
    damage_taken_from_spectres_life_before_you_uses_configured_spectre_life_as_an_override: "TestDefence damage taken from spectres' life before you uses configured spectre life as an override",
    does_not_apply_energy_shield_more_modifiers_to_redirected_runic_ward: "TestDefence does not apply energy shield more modifiers to redirected runic ward",
    does_not_count_fully_bypassed_runic_ward_as_a_hit_pool: "TestDefence does not count fully bypassed runic ward as a hit pool",
    energy_shield_bypass_tests_pet: "TestDefence energy shield bypass tests #pet",
    includes_remaining_runic_ward_in_hit_pool_tracking: "TestDefence includes remaining runic ward in hit pool tracking",
    includes_runic_ward_in_comprehensive_net_recovery: "TestDefence includes runic ward in comprehensive net recovery",
    limits_ehp_speedup_when_hit_damage_is_delayed: "TestDefence limits EHP speedup when hit damage is delayed",
    no_armour_max_hits: "TestDefence no armour max hits",
    uses_ordinary_block_chance_against_blockable_spell_hits: "TestDefence uses ordinary block chance against blockable spell hits",
    uses_the_ordinary_block_cap_and_respects_unblockable_spell_hits: "TestDefence uses the ordinary block cap and respects unblockable spell hits",
}
