//! `spec/System/TestItemMods_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestItemMods_spec.lua";
    tetsitemmods_blistering_bond_with_avatar_of_fire: "TetsItemMods Blistering Bond with Avatar of Fire",
    tetsitemmods_both_slots_explicit_mod_evasion_and_es_mastery: "TetsItemMods Both slots explicit mod (evasion and es mastery)",
    tetsitemmods_both_slots_explicit_mod_no_rings_evasion_and_es_mastery: "TetsItemMods Both slots explicit mod no rings (evasion and es mastery)",
    tetsitemmods_both_slots_explicit_mod_with_mixed_mod_rings_evasion_and_es_mastery: "TetsItemMods Both slots explicit mod with mixed mod rings (evasion and es mastery)",
    tetsitemmods_both_slots_mod_evasion_and_es_mastery: "TetsItemMods Both slots mod (evasion and es mastery)",
    tetsitemmods_testabyssalwasting_applies_conditions_to_the_wasted_enemy: "TetsItemMods TestAbyssalWasting applies conditions to the wasted enemy",
    tetsitemmods_testabyssalwasting_does_not_scale_player_mods: "TetsItemMods TestAbyssalWasting does not scale player mods",
    tetsitemmods_testabyssalwasting_enables_wither_config: "TetsItemMods TestAbyssalWasting enables wither config",
    tetsitemmods_testabyssalwasting_grants_its_bonuses_once_the_enemy_is_wasted: "TetsItemMods TestAbyssalWasting grants its bonuses once the enemy is wasted",
    tetsitemmods_testabyssalwasting_grants_nothing_unless_the_enemy_is_wasted: "TetsItemMods TestAbyssalWasting grants nothing unless the enemy is wasted",
    tetsitemmods_testabyssalwasting_prevents_the_wasted_enemy_from_inflicting_elemental_ailmen: "TetsItemMods TestAbyssalWasting prevents the wasted enemy from inflicting elemental ailments",
    tetsitemmods_aggregates_matching_ring_item_rarity_lines_before_applying_ring_bonus_effect: "TetsItemMods aggregates matching ring item rarity lines before applying ring bonus effect",
    tetsitemmods_aggregates_matching_ring_resistance_lines_before_applying_ring_bonus_effect: "TetsItemMods aggregates matching ring resistance lines before applying ring bonus effect",
    tetsitemmods_all_damage_can_contribute: "TetsItemMods all damage can contribute",
    tetsitemmods_ancestral_bond: "TetsItemMods ancestral bond",
    tetsitemmods_doubles_the_allocated_ancestral_bond_totem_limit: "TetsItemMods doubles the allocated Ancestral Bond totem limit",
    tetsitemmods_globallimit_mods: "TetsItemMods globalLimit mods",
    tetsitemmods_ironbound: "TetsItemMods ironbound",
    tetsitemmods_liminal_coil: "TetsItemMods liminal coil",
    tetsitemmods_mod_if_no_mod_on_x_slot: "TetsItemMods mod if no mod on x slot",
    tetsitemmods_sacrosanctum_add_life_recoup_to_es_recoup: "TetsItemMods sacrosanctum - add life recoup to es recoup",
    tetsitemmods_twisted_empyrean: "TetsItemMods twisted empyrean",
    tetsitemmods_uses_the_level_14_spell_totem_limit_for_its_supported_spell: "TetsItemMods uses the level 14 Spell Totem limit for its supported spell",
    tetsitemmods_uses_the_level_8_spell_totem_limit_for_its_supported_spell: "TetsItemMods uses the level 8 Spell Totem limit for its supported spell",
}
