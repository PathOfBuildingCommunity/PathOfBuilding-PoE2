//! `spec/System/TestMinionRage_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestMinionRage_spec.lua";
    minion_rage_applies_rage_iii_attack_speed_only_below_maximum_rage: "Minion Rage applies Rage III Attack Speed only below Maximum Rage",
    minion_rage_applies_rage_as_more_attack_damage_to_minions: "Minion Rage applies Rage as more Attack Damage to minions",
    minion_rage_applies_skeletal_reaver_quality_to_rage_effect: "Minion Rage applies Skeletal Reaver quality to Rage effect",
    minion_rage_clamps_configured_minion_rage_to_maximum_rage: "Minion Rage clamps configured Minion Rage to Maximum Rage",
    minion_rage_grants_skeletal_reavers_3_increased_attack_speed_per_rage: "Minion Rage grants Skeletal Reavers 3% increased Attack Speed per Rage",
    minion_rage_uses_maximum_rage_from_a_weapon_copied_by_manifest_weapon: "Minion Rage uses Maximum Rage from a weapon copied by Manifest Weapon",
}
