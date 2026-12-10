//! The calculated cases of `spec/System/TestItemParse_spec.lua` run against the Rust
//! calculations (see `spec_harness`); the item-only cases live in `pob-items`.

mod spec_harness;

spec_harness::spec_cases! { "TestItemParse_spec.lua";
    scales_matching_implicit_mods_by_modifier_magnitude: "TestAdvancedItemParse #item mod magnitude scaling scales matching implicit mods by modifier magnitude",
    scales_properly_using_old_eyes_of_the_greatwolf_line: "TestAdvancedItemParse #item mod magnitude scaling scales properly using old Eyes of the Greatwolf line",
    scales_properly_using_new_eyes_of_the_greatwolf_line: "TestAdvancedItemParse #item mod magnitude scaling scales properly using new Eyes of the Greatwolf line",
    does_not_rescale_old_format_baked_copies: "TestAdvancedItemParse #item mod magnitude scaling does not rescale old format (baked) copies",
    only_scales_mods_that_share_the_magnitude_mods_tags: "TestAdvancedItemParse #item mod magnitude scaling only scales mods that share the magnitude mod's tags",
    only_scales_the_modifier_type_named_by_the_magnitude_mod: "TestAdvancedItemParse #item mod magnitude scaling only scales the modifier type named by the magnitude mod",
    handles_explicit_physical_and_chaos_modifier_magnitudes: "TestAdvancedItemParse #item mod magnitude scaling handles explicit physical and chaos modifier magnitudes",
    does_not_scale_unscalable_modifiers: "TestAdvancedItemParse #item mod magnitude scaling does not scale unscalable modifiers",
    reduces_the_modifier_magnitude_correctly: "TestAdvancedItemParse #item mod magnitude scaling reduces the modifier magnitude correctly",
    scales_only_prefixes_for_increased_effect_of_prefixes: "TestAdvancedItemParse #item mod magnitude scaling scales only prefixes for increased effect of prefixes",
    scales_only_prefixes_for_increased_effect_of_prefixes_for_advanced_copy_format: "TestAdvancedItemParse #item mod magnitude scaling scales only prefixes for increased effect of prefixes for advanced copy format",
    does_not_apply_scaling_twice_when_saving_and_loading: "TestAdvancedItemParse #item mod magnitude scaling does not apply scaling twice when saving and loading",
    the_unborn_lich_scales_its_desecrated_mods: "TestAdvancedItemParse #item mod magnitude scaling The Unborn Lich scales its desecrated mods #f",
}
