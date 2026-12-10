//! Port of the rune and socket cases of `describe("TestItemParse")` in
//! `spec/System/TestItemParse_spec.lua`.

#![recursion_limit = "256"]

#[allow(dead_code)]
mod common;
mod spec_support;

use std::collections::BTreeSet;

use pob_core::{ModFlag, ModType};
use pob_items::Item;
use spec_support::{ctx, item, lines, slot_total};

#[test]
fn infers_pasted_multi_value_rune_lines_as_whole_runes() {
    let item = item(
        r#"
        Rarity: Rare
        Onslaught Relic
        Warmonger Bow
        --------
        Quality: +20% (augmented)
        Physical Damage: 91-161 (augmented)
        Elemental Damage: 57-98 (fire), 58-98 (cold)
        Critical Hit Chance: 11.00%
        Attacks per Second: 1.50 (augmented)
        --------
        Requires: Level 67, 86 Str, 65 Int
        --------
        Sockets: S S S
        --------
        Item Level: 81
        --------
        Adds 9 to 15 Cold Damage (rune)
        Leeches 3% of Physical Damage as Life (rune)
        Bonded: 5% increased maximum Life (rune)
        Bonded: 30% increased Freeze Buildup (rune)
        --------
        Adds 16 to 35 Physical Damage
        Adds 49 to 83 Cold Damage
        20% increased Attack Speed
        +31 to Strength
        Adds 57 to 98 Fire Damage (desecrated)
        --------
        Corrupted
    "#,
    );
    assert_eq!(item.item_socket_count, 3);
    assert_eq!(item.runes, ["Greater Glacial Rune", "Lesser Body Rune"]);
    let rune_lines: BTreeSet<&str> = lines(&item.rune_mod_lines).into_iter().collect();
    assert_eq!(item.rune_mod_lines.len(), 4);
    for line in [
        "Adds 9 to 15 Cold Damage",
        "Leeches 3% of Physical Damage as Life",
        "Bonded: 5% increased maximum Life",
        "Bonded: 30% increased Freeze Buildup",
    ] {
        assert!(rune_lines.contains(line), "{line}");
    }
    assert!(!item.runes.iter().any(|r| r == "Lesser Glacial Rune"));
}

#[test]
fn keeps_bonded_rune_stats_separate_from_normal_rune_stats() {
    let mut item = item(
        r#"
        Rarity: Rare
        Test Body
        Rusted Cuirass
    "#,
    );
    item.item_socket_count = 1;
    item.runes = vec!["Lesser Body Rune".into()];
    item.update_runes(&ctx());

    assert_eq!(
        lines(&item.rune_mod_lines),
        [
            "+30 to maximum Life",
            "Bonded: +20 to maximum Life",
            "Bonded: +20 to maximum Mana"
        ]
    );
    assert_eq!(item.rune_mod_lines[1].mod_list[0].name, "Life");
    assert_eq!(item.rune_mod_lines[2].mod_list[0].name, "Mana");
}

#[test]
fn applies_increased_effect_of_socketed_runes() {
    let mut item = rebuilt(
        r#"
        Test Wand
        Runic Fork
        Sockets: S
        Rune: Lesser Desert Rune
        Implicits: 1
        {enchant}{rune}Gain 6% of Damage as Extra Fire Damage
        200% increased effect of Socketed Runes
    "#,
    );
    assert_eq!(slot_total(&item, "DamageGainAsFire", ModType::Base), 18.0);
    assert!(
        item.build_raw(&ctx())
            .contains("{enchant}{rune}Gain 18% of Damage as Extra Fire Damage")
    );
}

#[test]
fn applies_increased_effect_of_socketed_augment_items() {
    let mut item = rebuilt(
        r#"
        Test Wand
        Runic Fork
        Sockets: S
        Rune: Lesser Desert Rune
        Implicits: 1
        {enchant}{rune}Gain 6% of Damage as Extra Fire Damage
        100% increased effect of Socketed Augment Items
    "#,
    );
    assert_eq!(slot_total(&item, "DamageGainAsFire", ModType::Base), 12.0);
    assert!(
        item.build_raw(&ctx())
            .contains("{enchant}{rune}Gain 12% of Damage as Extra Fire Damage")
    );
}

#[test]
fn does_not_double_scale_imported_socketed_rune_text() {
    let mut item = rebuilt(
        r#"
        Runeseeker's Call
        Runic Fork
        Unique ID: bbcd083b0a9da5650f3ac0a001364b1c99d6b866c1f52f0568fafab863b44ccb
        Item Level: 86
        Quality: 20
        Sockets: S S S S S S
        Rune: Hedgewitch Assandra's Rune of Wisdom
        Rune: Saqawal's Rune of the Sky
        Rune: Perfect Iron Rune
        Rune: Perfect Iron Rune
        Rune: Perfect Vision Rune
        Rune: Legacy of Lifesprig
        LevelReq: 90
        Implicits: 11
        {enchant}{rune}210% increased Spell Damage
        {enchant}{rune}+9 to Level of all Spell Skills
        {enchant}{rune}84% increased Critical Hit Chance for Spells
        {enchant}{rune}Gain 15% of Damage as Extra Damage of all Elements
        {enchant}{rune}Bonded: 75% increased Critical Damage Bonus
        {enchant}{rune}Bonded: 36% chance when collecting an Elemental Infusion to gain an
        {enchant}{rune}additional Elemental Infusion of the same type
        {enchant}{rune}Bonded: Archon recovery period expires 90% faster
        {enchant}{rune}Bonded: Break Armour on Critical Hit with Spells equal to 72% of Physical Damage dealt
        {enchant}{rune}Bonded: Leeches 3% of maximum Life when you Cast a Spell
        Grants Skill: Level 20 The Stars Answer
        Only Runes can be Socketed in this item
        200% increased effect of Socketed Runes
        Corrupted
    "#,
    );
    let spell_damage: f64 = item.slot_mod_list.as_ref().unwrap()[0]
        .iter()
        .filter(|m| m.name == "Damage" && m.ty == ModType::Inc && m.flags == ModFlag::Spell)
        .filter_map(|m| m.value.as_num())
        .sum();
    assert_eq!(spell_damage, 210.0);
    let raw = item.build_raw(&ctx());
    assert!(raw.contains("{enchant}{rune}210% increased Spell Damage"), "{raw}");
    assert!(raw.contains("{enchant}{rune}+9 to Level of all Spell Skills"), "{raw}");
}

#[test]
fn infers_pasted_game_rune_lines_with_socketed_rune_effect() {
    let ctx = ctx();
    let mut item = item(
        r#"
        Item Class: Wands
        Rarity: Unique
        Runeseeker's Call
        Runic Fork
        --------
        Quality: +20% (augmented)
        --------
        Requires: Level 90 (unmet)
        --------
        Sockets: S S S S S
        --------
        Item Level: 86
        --------
        Gain 120% of Damage as Extra Lightning Damage (rune)
        Remnants you create have 75% reduced effect (rune)
        Remnants can be collected from 150% further away (rune)
        --------
        Grants Skill: Level 20 The Stars Answer
        --------
        { Unique Modifier }
        Only Runes can be Socketed in this item — Unscalable Value
        { Unique Modifier }
        200% increased effect of Socketed Runes — Unscalable Value
        --------
        Smithed from ancient metal
        wrought from the very stars.
        It is a means to call upon them,
        for one capable of wielding it.
        --------
        Corrupted
    "#,
    );
    assert_eq!(item.requirements.level, Some(90.0));
    assert_eq!(slot_total(&item, "DamageGainAsLightning", ModType::Base), 120.0);

    item.build_and_parse_raw(&ctx);
    assert_eq!(item.requirements.level, Some(90.0));
    assert_eq!(item.item_socket_count, 5);
    assert_eq!(item.runes.len(), 5);
    assert!(item.runes.iter().all(|r| r != "None"), "{:?}", item.runes);
    assert_eq!(slot_total(&item, "DamageGainAsLightning", ModType::Base), 120.0);
    let raw = item.build_raw(&ctx);
    for line in [
        "{enchant}{rune}Gain 120% of Damage as Extra Lightning Damage",
        "{enchant}{rune}Remnants you create have 75% reduced effect",
        "{enchant}{rune}Remnants can be collected from 150% further away",
    ] {
        assert!(raw.contains(line), "{line}\n{raw}");
    }

    for rune in &mut item.runes {
        *rune = "None".into();
    }
    item.update_runes(&ctx);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.requirements.level, Some(65.0));
}

#[test]
fn multi_line_rune_mod() {
    // Thruldana is Bow-only as well.
    let item = rebuilt(
        r#"
        Test Item
        Crude Bow
        Quality: 20
        Sockets: S S
        Rune: Talisman of Thruldana
        Rune: Talisman of Thruldana
        Implicits: 2
        {enchant}{rune}50% reduced Poison Duration
        {enchant}{rune}Targets can be affected by +2 of your Poisons at the same time
    "#,
    );
    assert_eq!(item.sockets.len(), 2);
    assert_eq!(item.rune_mod_lines.len(), 2);
}

#[test]
fn loads_darkness_enthroned_with_two_augment_sockets() {
    let mut item = item(&pob_data::global().uniques["belt"][5]);
    assert_eq!(item.name, "Darkness Enthroned, Fine Belt");
    assert_eq!(item.item_socket_count, 2);
    assert_eq!(item.sockets.len(), 2);

    item.variant = Some(1);
    item.build_mod_list(&ctx());
    let (base_type, specific_type) = item.get_socketed_augment_types();
    assert_eq!(base_type.as_deref(), Some("armour"));
    assert_eq!(specific_type, "helmet");
}

#[test]
fn infers_helmet_augments_from_an_advanced_copy_of_darkness_enthroned() {
    let mut item = item(
        r#"
        Item Class: Belts
        Rarity: Unique
        Darkness Enthroned
        Fine Belt
        --------
        Requires: Level 62
        --------
        Sockets: S S
        --------
        Item Level: 83
        --------
        28% increased Armour, Evasion and Energy Shield (rune)
        12% increased Skill Effect Duration (rune)
        12% increased Cooldown Recovery Rate (rune)
        --------
        { Implicit Modifier }
        Flasks gain 0.17 charges per Second
        { Implicit Modifier — Charm }
        Has 1(1-3) Charm Slot
        --------
        { Unique Modifier }
        This item gains bonuses from Socketed Items as though it was a Helmet — Unscalable Value
        { Unique Modifier }
        61(50-100)% increased effect of Socketed Augment Items — Unscalable Value
        --------
        Kulemak sat triumphant, raising the crown.
        Darkness coiled the world in eternal night.
        Victory, a mere moment, came crashing down.
        No conqueror, no conquered, only searing Light.
        --------
        Corrupted
        --------
        Note: ~b/o 40 exalted
    "#,
    );
    let expected_runes = ["Greater Iron Rune", "Quipolatl's Soul Core of Flow"];
    let expected_lines = [
        "28% increased Armour, Evasion and Energy Shield",
        "12% increased Skill Effect Duration",
        "12% increased Cooldown Recovery Rate",
    ];
    assert_augments(&mut item, &expected_runes, &expected_lines);
    item.build_and_parse_raw(&ctx());
    assert_augments(&mut item, &expected_runes, &expected_lines);
}

#[test]
fn infers_body_armour_augments_from_an_advanced_copy_of_darkness_enthroned() {
    let mut item = item(
        r#"
        Item Class: Belts
        Rarity: Unique
        Darkness Enthroned
        Fine Belt
        --------
        Requires: Level 62
        --------
        Sockets: S S
        --------
        Item Level: 86
        --------
        +83 to Spirit (rune)
        Idols socketed in this item gain the benefits of their Bonded modifiers (rune)
        -1 to Spirit per 2 Levels (rune)
        Bonded: +8% to Quality of all Skills (rune)
        --------
        { Implicit Modifier }
        Flasks gain 0.17 charges per Second
        { Implicit Modifier — Charm }
        Has 1(1-3) Charm Slot
        --------
        { Unique Modifier }
        This item gains bonuses from Socketed Items as though it was a Body Armour — Unscalable Value
        { Unique Modifier }
        66(50-100)% increased effect of Socketed Augment Items — Unscalable Value
        --------
        Kulemak sat triumphant, raising the crown.
        Darkness coiled the world in eternal night.
        Victory, a mere moment, came crashing down.
        No conqueror, no conquered, only searing Light.
        --------
        Corrupted
        --------
        Note: ~b/o 1 divine
    "#,
    );
    let expected_runes = ["Rune of the Blossom", "Fox Idol"];
    let expected_lines = [
        "+83 to Spirit",
        "-1 to Spirit per 2 Levels",
        "Bonded: +8% to Quality of all Skills",
    ];
    assert_augments(&mut item, &expected_runes, &expected_lines);
    item.build_and_parse_raw(&ctx());
    assert_augments(&mut item, &expected_runes, &expected_lines);
}

#[test]
fn parses_atziris_splendour_soul_core_socket_types() {
    let mut item = item(&pob_data::global().uniques["body"][0]);
    item.variant_group_selections.insert(1, 1);
    item.build_mod_list(&ctx());

    assert!(item.socketed_soul_core_types.contains("helmet"));
    assert!(!item.socketed_soul_core_types.contains("gloves"));
}

#[test]
fn infers_soul_cores_using_atziris_splendours_variant_type() {
    let ctx = ctx();
    let mut helmet = item(
        r#"
        Item Class: Body Armours
        Rarity: Unique
        Atziri's Splendour
        Sacrificial Regalia
        --------
        Sockets: S S S S S S
        --------
        Item Level: 86
        --------
        8% increased Skill Effect Duration (rune)
        8% increased Cooldown Recovery Rate (rune)
        --------
        Only Soul Cores can be Socketed in this item
        This item gains bonuses from Socketed Soul Cores as though it was also a Helmet
    "#,
    );
    assert_eq!(helmet.runes, ["Quipolatl's Soul Core of Flow"]);
    helmet.build_and_parse_raw(&ctx);
    assert_eq!(
        helmet.runes,
        ["Quipolatl's Soul Core of Flow", "None", "None", "None", "None", "None"]
    );
    assert_eq!(helmet.rune_mod_lines.len(), 2);

    let mut shield = item(
        r#"
        Item Class: Body Armours
        Rarity: Unique
        Atziri's Splendour
        Sacrificial Regalia
        --------
        Sockets: S S S S S S
        --------
        Item Level: 86
        --------
        Hits against you have 100% reduced Critical Damage Bonus (rune)
        --------
        Only Soul Cores can be Socketed in this item
        This item gains bonuses from Socketed Soul Cores as though it was also a Shield
    "#,
    );
    assert_eq!(shield.runes, ["Soul Core of Ticaba"]);
    shield.build_and_parse_raw(&ctx);
    assert_eq!(
        shield.runes,
        ["Soul Core of Ticaba", "None", "None", "None", "None", "None"]
    );
    assert_eq!(
        shield.rune_mod_lines[0].line,
        "Hits against you have 100% reduced Critical Damage Bonus"
    );
}

#[test]
fn infers_pasted_soul_core_lines_with_socketed_soul_core_effect() {
    let ctx = ctx();
    let mut item = item(
        r#"
        Item Class: Shields
        Rarity: Unique
        Mahuxotl's Machination
        Omen Crest Shield
        --------
        Sockets: S
        --------
        Hits against you have 100% reduced Critical Damage Bonus (rune)
        --------
        100% increased effect of Socketed Soul Cores
    "#,
    );
    assert_eq!(item.runes, ["Soul Core of Ticaba"]);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.runes, ["Soul Core of Ticaba"]);
    assert!(
        item.build_raw(&ctx)
            .contains("Hits against you have 100% reduced Critical Damage Bonus")
    );
}

#[test]
fn jewel_sockets() {
    let item = rebuilt(
        r#"
        Six Socket Body
        Garment
        Quality: 20
        Sockets: J J J J J J
    "#,
    );
    assert_eq!(item.jewel_socket_count, 6);
}

/// `new("Item"):Item(raw)` followed by `BuildAndParseRaw()`.
fn rebuilt(raw: &str) -> Item {
    let mut item = item(raw);
    item.build_and_parse_raw(&ctx());
    item
}

fn assert_augments(item: &mut Item, runes: &[&str], rune_lines: &[&str]) {
    assert_eq!(item.runes, runes);
    let raw = item.build_raw(&ctx());
    for line in rune_lines {
        assert!(raw.contains(line), "{line}\n{raw}");
    }
}
