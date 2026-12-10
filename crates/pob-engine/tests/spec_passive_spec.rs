//! `spec/System/TestPassiveSpec_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestPassiveSpec_spec.lua";
    builds_opposite_set_skill_contexts_with_radius_jewels: "TestPassiveSpec builds opposite-set skill contexts with radius jewels",
    calculator_replacement_granting_zarokh_s_gift_uses_socket_jewels_without_mutating_the_buil: "TestPassiveSpec calculator replacement granting Zarokh's Gift uses socket jewels without mutating the build spec",
    calculator_replacement_without_zarokh_s_gift_ignores_jewels_in_stale_granted_sockets: "TestPassiveSpec calculator replacement without Zarokh's Gift ignores jewels in stale granted sockets",
    does_not_apply_jewel_socket_passive_skill_effect_to_jewels_in_item_granted_zarokh_s_gift: "TestPassiveSpec does not apply jewel socket passive skill effect to jewels in item-granted Zarokh's Gift",
    does_not_apply_radius_effects_from_jewels_in_item_granted_zarokh_s_gift: "TestPassiveSpec does not apply radius effects from jewels in item-granted Zarokh's Gift",
    does_not_persist_ordinary_anoint_notables_as_granted_tree_allocations: "TestPassiveSpec does not persist ordinary anoint notables as granted tree allocations",
    jewel_socketed_in_a_voices_granted_sinister_socket_contributes_in_the_same_recompute: "TestPassiveSpec jewel socketed in a Voices-granted Sinister socket contributes in the same recompute",
    jewel_socketed_in_item_granted_zarokh_s_gift_contributes_in_the_same_recompute: "TestPassiveSpec jewel socketed in item-granted Zarokh's Gift contributes in the same recompute",
    replaces_zarokh_s_gift_with_an_ordinary_amulet_anoint_and_removes_the_socket_jewel_effect: "TestPassiveSpec replaces Zarokh's Gift with an ordinary amulet anoint and removes the socket jewel effect",
}
