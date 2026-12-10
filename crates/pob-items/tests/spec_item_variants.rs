//! Port of `spec/System/TestItemVariants_spec.lua`: versions, independent and grouped
//! variants, base variants and the unique database's runeforging bases.
//!
//! The "item editor" cases drive Items tab controls, tooltips and build XML, which live
//! in `pob-app`, and are not ported here.

#![recursion_limit = "256"]

#[allow(dead_code)]
mod common;
mod spec_support;

use std::collections::BTreeMap;

use pob_core::{ModType, Value};
use pob_items::tools::add_runeforging_base_variants;
use pob_items::{Item, ItemContext};
use spec_support::{assert_matches_lua, ctx, item, sum};

const GROUPED_RAW: &str = "
    Rarity: Unique
    Grouped Test Item
    Gold Ring
    Version: Pre 0.4.0
    Version: Current
    Variant: Life
    Variant: Energy Shield
    Variant: Mana
    Variant: Armour
    Implicits: 0
    {version:1}{variant:1}{group:1,2}{tags:life}+10 to maximum Life
    {version:2}{variant:2}{group:1,2}{tags:defences}+20 to maximum Energy Shield
    {variant:3}{group:1,2}{tags:mana}+30 to maximum Mana
    {variant:4}{group:1,2}{tags:defences}+40 to Armour
";

const UNGROUPED_RAW: &str = "
    Rarity: Unique
    Ungrouped Variant Test Item
    Gold Ring
    Version: Legacy
    Version: Current
    Selected Variant: 2
    Variant: Life
    Variant: Mana
    Variant: Unreferenced
    Implicits: 0
    {variant:1}{tags:life}+10 to maximum Life
    {variant:2}{tags:mana}+20 to maximum Mana
";

// Versioned item variants

#[test]
fn defaults_to_the_current_version_with_distinct_options_from_a_shared_pool() {
    let item = item(GROUPED_RAW);
    assert_eq!(item.version_list, Some(strings(&["Pre 0.4.0", "Current"])));
    assert_eq!(item.selected_version, Some(2));
    assert_eq!(item.variant_group_selections, selections(&[(1, 2), (2, 3)]));
    assert_eq!(item.get_variant_group_options(1, false), [2, 3, 4]);
    assert_eq!(item.get_variant_group_options(1, true), [2, 4]);
    assert_eq!(base(&item, "Life"), 0.0);
    assert_eq!(base(&item, "EnergyShield"), 20.0);
    assert_eq!(base(&item, "Mana"), 30.0);
    assert!(!item.find_modifier_substring("life", "Ring 1"));
    assert!(item.find_modifier_substring("mana", "Ring 1"));
    assert_matches_lua(GROUPED_RAW);
}

#[test]
fn ignores_disabled_modifiers_in_the_selected_variant_groups() {
    let mut item = item(GROUPED_RAW);
    let mana_line = item
        .explicit_mod_lines
        .iter_mut()
        .find(|l| l.line.contains("maximum Mana"))
        .expect("mana line");
    mana_line.disabled = true;
    let mana_line = mana_line.clone();
    assert!(item.check_mod_line_variant(&mana_line));
    assert!(!item.find_modifier_substring("mana", "Ring 1"));
}

#[test]
fn keeps_an_independent_variant_selection_when_versions_and_variants_exist() {
    let ctx = ctx();
    let mut item = item(UNGROUPED_RAW);
    assert!(item.has_independent_variants());
    assert!(!item.has_variant_groups());
    assert_eq!(item.selected_version, Some(2));
    assert_eq!(item.variant, Some(2));
    assert!(item.variant_group_selections.is_empty());
    assert!(item.variant_groups.is_empty());
    assert_eq!(base(&item, "Life"), 0.0);
    assert_eq!(base(&item, "Mana"), 20.0);
    item.build_and_parse_raw(&ctx);
    assert!(!item.raw.contains("{group:"));
    assert!(item.raw.contains("Selected Variant: 2"));
    assert_eq!(item.variant, Some(2));
    assert_matches_lua(UNGROUPED_RAW);
    assert_matches_lua(&item.raw);
}

#[test]
fn normalises_an_invalid_independent_variant_selection() {
    let raw = UNGROUPED_RAW.replace("Selected Variant: 2", "Selected Variant: 99");
    let mut item = item(&raw);
    assert_eq!(item.variant, Some(3));
    assert!(item.build_raw(&ctx()).contains("Selected Variant: 3"));
    assert_matches_lua(&raw);
}

#[test]
fn keeps_ungrouped_variants_available_independently_of_version() {
    let raw = "
        Rarity: Unique
        Implicit Availability Test
        Gold Ring
        Version: Legacy
        Version: Current
        Variant: Life
        Variant: Mana
        Variant: Always Available
        Implicits: 0
        {version:1}{variant:1}+10 to maximum Life
        {version:2}{variant:2}+20 to maximum Mana
    ";
    let mut item = item(raw);
    assert_eq!(item.variant, Some(3));
    item.selected_version = Some(1);
    item.normalise_variant_selections();
    assert_eq!(item.variant, Some(3));
    item.variant = Some(1);
    item.build_and_parse_raw(&ctx());
    assert_eq!(base(&item, "Life"), 10.0);
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

#[test]
fn preserves_eligible_selections_and_replaces_unavailable_selections_when_changing_version() {
    let mut item = item(GROUPED_RAW);
    item.variant_group_selections = selections(&[(1, 3), (2, 2)]);
    item.selected_version = Some(1);
    item.normalise_variant_selections();
    assert_eq!(item.variant_group_selections, selections(&[(1, 3), (2, 1)]));
    item.build_and_parse_raw(&ctx());
    assert_eq!(base(&item, "Life"), 10.0);
    assert_eq!(base(&item, "EnergyShield"), 0.0);
    assert_eq!(base(&item, "Mana"), 30.0);
    assert_matches_lua(&item.raw);
}

#[test]
fn round_trips_selected_versions_groups_catalyst_tags_and_ranges() {
    let mut item = item(GROUPED_RAW);
    item.selected_version = Some(1);
    item.variant_group_selections = selections(&[(1, 1), (2, 4)]);
    item.explicit_mod_lines[0].line = "+(10-20) to maximum Life".into();
    item.explicit_mod_lines[0].range = Some(0.25);
    item.build_and_parse_raw(&ctx());
    assert!(item.raw.contains("Selected Version: 1"));
    assert!(item.raw.contains("Selected Variant Group: 1=1"));
    assert!(item.raw.contains("{version:1}{variant:1}{group:1,2}{tags:life}"));
    let restored = spec_support::item(&item.raw);
    assert_eq!(restored.variant_group_selections, selections(&[(1, 1), (2, 4)]));
    assert_eq!(restored.explicit_mod_lines[0].mod_tags, ["life"]);
    assert_eq!(restored.explicit_mod_lines[0].range, Some(0.25));
    assert_eq!(base(&item, "Life"), base(&restored, "Life"));
    assert_matches_lua(&item.raw);
}

#[test]
fn preserves_selection_tags_on_each_line_of_a_multiline_modifier() {
    let raw = "
        Rarity: Unique
        Multiline Test
        Diamond
        Version: Legacy
        Version: Current
        Variant: Effect
        Implicits: 0
        {version:2}{variant:1}{group:1}100% increased Effect of Jewel Socket Passive Skills
        {version:2}{variant:1}{group:1}containing Corrupted Magic Jewels
    ";
    let mut item = item(raw);
    assert_eq!(item.explicit_mod_lines.len(), 1);
    item.build_and_parse_raw(&ctx());
    assert!(
        item.raw
            .contains("\n{version:2}{variant:1}{group:1}containing Corrupted Magic Jewels")
    );
    assert_eq!(item.explicit_mod_lines[0].extra, None);
    assert_matches_lua(raw);
}

#[test]
fn supports_groups_without_versions_and_sparse_group_ids() {
    let raw = "
        Rarity: Unique
        Sparse Test
        Gold Ring
        Variant: Life
        Variant: Mana
        Implicits: 0
        {variant:1}{group:2}+10 to maximum Life
        {variant:2}{group:4}+20 to maximum Mana
    ";
    let mut item = item(raw);
    assert_eq!(item.selected_version, None);
    assert_eq!(item.variant_group_selections, selections(&[(2, 1), (4, 2)]));
    assert_eq!(base(&item, "Life"), 10.0);
    assert_eq!(base(&item, "Mana"), 20.0);
    item.build_and_parse_raw(&ctx());
    assert_eq!(
        spec_support::item(&item.raw).variant_group_selections,
        selections(&[(2, 1), (4, 2)])
    );
    assert_matches_lua(raw);
}

#[test]
fn supports_version_only_items_and_clamps_invalid_saved_versions() {
    let raw = "
        Rarity: Unique
        Version Test
        Gold Ring
        Version: Legacy
        Version: Current
        Selected Version: 99
        Implicits: 0
        {version:1}+10 to maximum Life
        {version:2}+20 to maximum Life
    ";
    let mut item = item(raw);
    assert_eq!(item.selected_version, Some(2));
    assert_eq!(base(&item, "Life"), 20.0);
    item.build_and_parse_raw(&ctx());
    assert_eq!(base(&spec_support::item(&item.raw), "Life"), 20.0);
    assert_matches_lua(raw);
}

#[test]
fn applies_the_selected_versions_modifier_magnitude_on_the_first_parse() {
    let raw = "
        Rarity: Unique
        Magnitude Test
        Gold Ring
        Version: Legacy
        Version: Current
        Implicits: 0
        {version:1}{range:0.5}100% increased explicit modifier magnitudes
        {version:2}{range:0.5}200% increased explicit modifier magnitudes
        {tags:life}+(10-10) to maximum Life
    ";
    let mut item = item(raw);
    assert_eq!(base(&item, "Life"), 30.0);
    item.selected_version = Some(1);
    item.build_and_parse_raw(&ctx());
    assert_eq!(base(&item, "Life"), 20.0);
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

#[test]
fn selects_versioned_bases_and_preserves_their_tags_without_variants() {
    let raw = "
        Rarity: Unique
        Base Test
        Version: Legacy
        Version: Current
        Selected Version: 99
        {version:1}Gold Ring
        {version:2}Iron Ring
        Implicits: 0
        +10 to maximum Life
    ";
    let mut item = item(raw);
    assert_eq!(item.base_name.as_deref(), Some("Iron Ring"));
    item.selected_version = Some(1);
    item.build_and_parse_raw(&ctx());
    assert_eq!(item.base_name.as_deref(), Some("Gold Ring"));
    assert!(item.raw.contains("{version:2}Iron Ring"));
    assert_eq!(
        spec_support::item(&item.raw).base_name.as_deref(),
        Some("Gold Ring")
    );
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

#[test]
fn selects_grouped_bases_on_the_first_parse() {
    let raw = "
        Rarity: Unique
        Base Test
        {variant:1}{group:1}Gold Ring
        {variant:2}{group:1}Iron Ring
        Variant: Gold
        Variant: Iron
        Selected Variant Group: 1=99
        Implicits: 0
        +10 to maximum Life
    ";
    let mut item = item(raw);
    assert_eq!(item.base_name.as_deref(), Some("Gold Ring"));
    assert_eq!(base(&item, "Life"), 10.0);
    item.variant_group_selections.insert(1, 2);
    item.build_and_parse_raw(&ctx());
    assert_eq!(item.base_name.as_deref(), Some("Iron Ring"));
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

#[test]
fn selects_a_base_from_independent_version_and_variant_dimensions() {
    let raw = "
        Rarity: Unique
        Independent Base Test
        {version:1}{variant:1}Gold Ring
        {version:2}{variant:2}Iron Ring
        Version: Legacy
        Version: Current
        Selected Version: 2
        Variant: Gold
        Variant: Iron
        Selected Variant: 2
        Implicits: 0
        +10 to maximum Life
    ";
    let mut item = item(raw);
    assert_eq!(item.base_name.as_deref(), Some("Iron Ring"));
    item.selected_version = Some(1);
    item.variant = Some(1);
    item.build_and_parse_raw(&ctx());
    assert_eq!(item.base_name.as_deref(), Some("Gold Ring"));
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

#[test]
fn applies_grouped_rune_socket_overrides_on_the_first_parse() {
    let raw = "
        Rarity: Unique
        Rune Test
        Grand Regalia
        Variant: Weapon
        Variant: Armour
        Implicits: 0
        {variant:1}{group:1}This item gains bonuses from Socketed Items as though it was a Weapon
        {variant:2}{group:1}This item gains bonuses from Socketed Items as though it was Body Armour
    ";
    let mut item = item(raw);
    assert_eq!(item.socketed_augment_type_override.as_deref(), Some("weapon"));
    item.variant_group_selections.insert(1, 2);
    item.build_and_parse_raw(&ctx());
    assert_eq!(
        item.socketed_augment_type_override.as_deref(),
        Some("body armour")
    );
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

#[test]
fn keeps_controlled_metamorphosis_radius_independent_of_its_version() {
    let ctx = ctx();
    let raw = pob_data::global().uniques["jewel"]
        .iter()
        .find(|raw| raw.starts_with("Controlled Metamorphosis\n"))
        .expect("Controlled Metamorphosis");
    assert!(!raw.contains("{group:"));
    let mut item = item(raw);
    assert_eq!(item.selected_version, Some(2));
    assert_eq!(item.variant, Some(4));
    assert!(item.variant_group_selections.is_empty());
    assert_eq!(base(&item, "ChaosResist"), 0.0);
    for radius in 1..=8 {
        item.variant = Some(radius);
        item.selected_version = Some(2);
        item.build_and_parse_raw(&ctx);
        let index = radius_index(&item).expect("radius index");
        item.selected_version = Some(1);
        item.build_and_parse_raw(&ctx);
        assert_eq!(radius_index(&item), Some(index.clone()));
        assert_eq!(item.jewel_radius_index, Some(index));
        assert!(base(&item, "ChaosResist") < 0.0);
        assert_eq!(spec_support::item(&item.raw).variant, Some(radius));
    }
    assert_matches_lua(raw);
}

// Base Variant selection (separate from mod variants)

#[test]
fn requires_both_base_and_ordinary_mod_variant_selections_to_match() {
    let ctx = ctx();
    let raw = "
        Rarity: Unique
        Combined Tag Test
        {base:1}Gold Ring
        {base:2}Iron Ring
        Base Variant: Gold
        Base Variant: Iron
        Selected Base Variant: 1
        Variant: Life
        Variant: Mana
        Selected Variant: 2
        Implicits: 0
        {base:1}{variant:1}+10 to maximum Life
        {base:1}{variant:2}+20 to maximum Mana
    ";
    let mut item = item(raw);
    assert_eq!(base(&item, "Life"), 0.0);
    assert_eq!(base(&item, "Mana"), 20.0);

    item.variant = Some(1);
    item.build_and_parse_raw(&ctx);
    assert_eq!(base(&item, "Life"), 10.0);
    assert_eq!(base(&item, "Mana"), 0.0);

    item.selected_base = Some(2);
    item.build_and_parse_raw(&ctx);
    assert_eq!(base(&item, "Life"), 0.0);
    assert_eq!(base(&item, "Mana"), 0.0);
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

#[test]
fn selects_a_base_independently_from_an_independent_variant() {
    let ctx = ctx();
    let raw = "
        Rarity: Unique
        Base Variant Independent Test
        {base:1}Gold Ring
        {base:2}Iron Ring
        Base Variant: Gold
        Base Variant: Iron
        Selected Base Variant: 2
        Variant: Life
        Variant: Mana
        Selected Variant: 2
        Implicits: 0
        {variant:1}+10 to maximum Life
        {variant:2}+20 to maximum Mana
    ";
    let mut item = item(raw);
    assert_eq!(item.base_name.as_deref(), Some("Iron Ring"));
    assert_eq!(base(&item, "Life"), 0.0);
    assert_eq!(base(&item, "Mana"), 20.0);

    item.variant = Some(1);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.base_name.as_deref(), Some("Iron Ring"));
    assert_eq!(base(&item, "Life"), 10.0);

    item.selected_base = Some(1);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.base_name.as_deref(), Some("Gold Ring"));
    assert_eq!(base(&item, "Life"), 10.0);

    for expected in [
        "Base Variant: Gold",
        "Base Variant: Iron",
        "Selected Base Variant: 1",
        "{base:1}Gold Ring",
        "{base:2}Iron Ring",
    ] {
        assert!(item.raw.contains(expected), "{expected:?} in {}", item.raw);
    }

    let restored = spec_support::item(&item.raw);
    assert_eq!(restored.base_name.as_deref(), Some("Gold Ring"));
    assert_eq!(restored.variant, Some(1));
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

#[test]
fn selects_a_base_independently_from_the_selected_version() {
    let ctx = ctx();
    let raw = "
        Rarity: Unique
        Versioned Base Variant Test
        {version:1}{base:1}Gold Ring
        {version:1}{base:2}Iron Ring
        {version:2}Ruby Ring
        Version: Legacy
        Version: Current
        Selected Version: 1
        Base Variant: Gold
        Base Variant: Iron
        Selected Base Variant: 2
        Implicits: 0
        {version:1}+10 to maximum Life
        {version:2}+20 to maximum Life
    ";
    let mut item = item(raw);
    assert_eq!(item.base_name.as_deref(), Some("Iron Ring"));
    assert_eq!(base(&item, "Life"), 10.0);

    item.selected_base = Some(1);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.base_name.as_deref(), Some("Gold Ring"));
    assert_eq!(base(&item, "Life"), 10.0);

    // A version without per-base lines falls back to its one base regardless of the base variant.
    item.selected_version = Some(2);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.base_name.as_deref(), Some("Ruby Ring"));
    assert_eq!(base(&item, "Life"), 20.0);

    item.selected_version = Some(1);
    item.build_and_parse_raw(&ctx);
    assert!(item.raw.contains("{base:1}{version:1}Gold Ring"), "{}", item.raw);
    assert!(item.raw.contains("Selected Base Variant: 1"));

    let restored = spec_support::item(&item.raw);
    assert_eq!(restored.base_name.as_deref(), Some("Gold Ring"));
    assert_eq!(restored.selected_version, Some(1));
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

#[test]
fn selects_a_base_independently_from_grouped_variants() {
    let ctx = ctx();
    let raw = "
        Rarity: Unique
        Grouped Base Variant Test
        {base:1}Gold Ring
        {base:2}Iron Ring
        Base Variant: Gold
        Base Variant: Iron
        Selected Base Variant: 2
        Variant: Life
        Variant: Mana
        Implicits: 0
        {variant:1}{group:1}+10 to maximum Life
        {variant:2}{group:1}+20 to maximum Mana
    ";
    let mut item = item(raw);
    assert_eq!(item.base_name.as_deref(), Some("Iron Ring"));
    assert_eq!(item.variant_group_selections, selections(&[(1, 1)]));
    assert_eq!(base(&item, "Life"), 10.0);

    item.variant_group_selections.insert(1, 2);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.base_name.as_deref(), Some("Iron Ring"));
    assert_eq!(base(&item, "Mana"), 20.0);

    item.selected_base = Some(1);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.base_name.as_deref(), Some("Gold Ring"));
    assert_eq!(base(&item, "Mana"), 20.0);

    assert!(item.raw.contains("{base:1}Gold Ring"));
    assert!(item.raw.contains("Selected Base Variant: 1"));

    let restored = spec_support::item(&item.raw);
    assert_eq!(restored.base_name.as_deref(), Some("Gold Ring"));
    assert_eq!(restored.variant_group_selections, selections(&[(1, 2)]));
    assert_matches_lua(raw);
    assert_matches_lua(&item.raw);
}

// unique database runeforging bases

#[test]
fn adds_a_base_variant_for_each_runeforging_craft_of_the_items_base() {
    let ctx = ctx();
    let mut item = db_item(&ctx, "Apron of Emiran, Hermit Garb");
    assert_eq!(
        item.base_list,
        Some(strings(&["Regular Base", "Runeforged", "Runemastered"]))
    );
    assert_eq!(item.selected_base, Some(1));
    assert_eq!(item.base_name.as_deref(), Some("Hermit Garb"));

    item.selected_base = Some(2);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.base_name.as_deref(), Some("Runeforged Hermit Garb"));

    item.selected_base = Some(3);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.base_name.as_deref(), Some("Runemastered Hermit Garb"));
    assert_matches_lua(&item.raw);
}

#[test]
fn takes_the_craft_base_names_from_the_craft_data_instead_of_prefixing_the_original_base() {
    let ctx = ctx();
    let mut item = db_item(&ctx, "Voll's Protector, Plated Vestments");
    assert_eq!(
        item.base_list,
        Some(strings(&["Regular Base", "Runeforged", "Runemastered"]))
    );

    item.selected_base = Some(3);
    item.build_and_parse_raw(&ctx);
    assert_eq!(
        item.base_name.as_deref(),
        Some("Runemastered Ironclad Vestments")
    );
    assert_matches_lua(&item.raw);
}

#[test]
fn offers_each_same_named_craft_base_and_resolves_the_selected_one() {
    let ctx = ctx();
    let data = pob_data::global();
    // Serle's Grit, Duality and Twisted Empyrean have crafts that share implicits and only differ in weapon stats.
    for key in [
        "Headhunter, Heavy Belt",
        "Serle's Grit, Kalguuran Forgehammer",
        "Duality, Warding Quarterstaff",
        "Twisted Empyrean, Aberrant Sledge",
    ] {
        let mut item = db_item(&ctx, key);
        let mut seen = vec![item.base.expect("base").id.clone()];
        let mut expected_ids = Vec::new();
        let base_name = item.base_name.clone().unwrap_or_default();
        for craft in data.runeforging_crafts.get(&base_name).into_iter().flatten() {
            if data.item_bases.contains_key(&craft.base_type_id) && !seen.contains(&craft.base_type_id) {
                seen.push(craft.base_type_id.clone());
                expected_ids.push(craft.base_type_id.clone());
            }
        }
        assert_eq!(
            item.base_list.as_ref().map(Vec::len),
            Some(expected_ids.len() + 1),
            "{key}"
        );
        for (index, expected_id) in expected_ids.iter().enumerate() {
            item.selected_base = Some(index as i64 + 2);
            item.build_and_parse_raw(&ctx);
            assert_eq!(item.base.map(|b| &b.id), Some(expected_id), "{key}");
            let restored = spec_support::item(&item.raw);
            assert_eq!(restored.base.map(|b| &b.id), Some(expected_id), "{key}");
        }
    }
}

#[test]
fn leaves_bases_without_runeforging_crafts_alone() {
    let ctx = ctx();
    assert!(!pob_data::global().runeforging_crafts.contains_key("Gold Ring"));
    let item = db_item(&ctx, "Andvarius, Gold Ring");
    assert_eq!(item.base_list, None);
    assert_eq!(item.selected_base, None);
    assert_eq!(item.base_name.as_deref(), Some("Gold Ring"));
}

#[test]
fn preserves_legacy_bases_when_switching_versions_and_crafting_choices() {
    let ctx = ctx();
    for (key, legacy, current) in [
        (
            "The Surrender, Vaal Tower Shield",
            "Stone Tower Shield",
            "Vaal Tower Shield",
        ),
        (
            "Voll's Protector, Plated Vestments",
            "Ironclad Vestments",
            "Plated Vestments",
        ),
    ] {
        let mut item = db_item(&ctx, key);
        item.variant = Some(1);
        item.build_and_parse_raw(&ctx);
        assert_eq!(item.base_name.as_deref(), Some(legacy), "{key}");
        item.selected_base = Some(3);
        item.build_and_parse_raw(&ctx);
        assert!(
            item.base_name.as_deref().unwrap_or("").contains("Runemastered"),
            "{key}"
        );
        item.selected_base = Some(1);
        item.build_and_parse_raw(&ctx);
        assert_eq!(item.base_name.as_deref(), Some(legacy), "{key}");
        item.variant = item.variant_list.as_ref().map(|l| l.len() as i64);
        item.build_and_parse_raw(&ctx);
        assert_eq!(item.base_name.as_deref(), Some(current), "{key}");
        item.selected_base = Some(3);
        item.build_and_parse_raw(&ctx);
        item.selected_base = Some(1);
        item.build_and_parse_raw(&ctx);
        assert_eq!(item.base_name.as_deref(), Some(current), "{key}");
        assert_eq!(
            spec_support::item(&item.raw).base_name.as_deref(),
            Some(current),
            "{key}"
        );
        assert_matches_lua(&item.raw);
    }
}

#[test]
fn adds_and_removes_crafted_implicits_when_changing_base_choices() {
    let ctx = ctx();
    let mut item = db_item(&ctx, "Wanderlust, Wrapped Sandals");
    for base_id in [1, 3, 2, 3, 1] {
        item.selected_base = Some(base_id);
        item.build_and_parse_raw(&ctx);
        let expected_speed = if base_id == 3 { 25.0 } else { 20.0 };
        assert_eq!(inc(&item, "MovementSpeed"), expected_speed, "base {base_id}");
        let restored = spec_support::item(&item.raw);
        assert_eq!(inc(&restored, "MovementSpeed"), expected_speed, "base {base_id}");
    }
}

#[test]
fn replaces_changed_base_implicits_while_preserving_unique_implicits() {
    let ctx = ctx();
    let mut item = item(
        "
        Rarity: Unique
        Craft Implicit Test
        Warpick
        Implicits: 2
        +(5-10)% to Critical Damage Bonus
        +17 to maximum Life
    ",
    );
    item.implicit_mod_lines[0].range = Some(0.2);
    add_runeforging_base_variants(&ctx, &mut item);
    for base_id in [1, 2, 1] {
        item.selected_base = Some(base_id);
        item.build_and_parse_raw(&ctx);
        assert_eq!(base(&item, "Life"), 17.0);
        let mut active = Vec::new();
        for mod_line in &item.implicit_mod_lines {
            if item.check_mod_line_variant(mod_line) {
                active.push(mod_line.line.as_str());
            }
            if mod_line.line == "+(5-10)% to Critical Damage Bonus" {
                assert_eq!(mod_line.range, Some(0.2));
            }
        }
        assert_eq!(
            active.contains(&"+(5-10)% to Critical Damage Bonus"),
            base_id == 1,
            "base {base_id}"
        );
        assert_eq!(
            active.contains(&"(30-40)% increased effect of Fully Broken Armour"),
            base_id == 2,
            "base {base_id}"
        );
    }
}

#[test]
fn does_not_duplicate_shared_implicits_or_augment_an_item_twice() {
    let ctx = ctx();
    let mut item = db_item(&ctx, "The Surrender, Vaal Tower Shield");
    for base_id in [1, 2, 3] {
        item.selected_base = Some(base_id);
        item.build_and_parse_raw(&ctx);
        let count = item
            .implicit_mod_lines
            .iter()
            .filter(|l| l.line == "Grants Skill: Raise Shield" && item.check_mod_line_variant(l))
            .count();
        assert_eq!(count, 1, "base {base_id}");
    }
    let raw = item.raw.clone();
    add_runeforging_base_variants(&ctx, &mut item);
    assert_eq!(item.raw, raw);
}

/// The spec's `dbItem(key)`: a fresh item from the unique database entry's text.
fn db_item(ctx: &ItemContext, key: &str) -> Item {
    let db = ctx.unique_db.expect("unique DB");
    let entry = db
        .list
        .get(key)
        .unwrap_or_else(|| panic!("{key} not in the unique DB"));
    Item::new(ctx, &entry.raw, None, false)
}

fn base(item: &Item, name: &str) -> f64 {
    sum(&item.base_mod_list, ModType::Base, None, name)
}

fn inc(item: &Item, name: &str) -> f64 {
    sum(&item.base_mod_list, ModType::Inc, None, name)
}

fn radius_index(item: &Item) -> Option<Value> {
    item.jewel_data
        .as_ref()?
        .get("radiusIndex")
        .filter(|v| !v.is_nil())
        .cloned()
}

fn selections(pairs: &[(i64, i64)]) -> BTreeMap<i64, i64> {
    pairs.iter().copied().collect()
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}
