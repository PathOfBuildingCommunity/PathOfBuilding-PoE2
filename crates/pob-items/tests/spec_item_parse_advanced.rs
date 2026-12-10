//! Port of `describe("TestAdvancedItemParse #item")` in
//! `spec/System/TestItemParse_spec.lua` (items pasted with roll information). Its
//! "mod magnitude scaling" cases that read a calculated build are not ported here.

#![recursion_limit = "256"]

#[allow(dead_code)]
mod common;
mod spec_support;

use pob_core::ModType;
use pob_items::Range;
use pob_items::tools::apply_range;
use spec_support::{DEFAULT_BASE, assert_matches_lua, ctx, item, lines, rare, sum};

#[test]
fn parses_to_craft() {
    let item = item(&rare(
        r#"
            { Prefix Modifier "Azure" (Tier: 7) - Mana }
            +31(25-34) to maximum Mana
        "#,
        "Refined Bracers",
    ));
    assert_eq!(item.prefixes.list[0].mod_id, "IncreasedMana3");
    assert_eq!(item.prefixes.list[0].range, Some(Range::Single(0.667)));
    assert_eq!(item.explicit_mod_lines[0].mod_tags[0], "mana");
}

#[test]
fn parses_correct_range() {
    let item = item(&rare(
        r#"
            { Desecrated Prefix Modifier "Frigid" (Tier: 6) - Damage, Elemental, Cold, Attack }
            Adds 8(7-8) to 13(12-14) Cold damage to Attacks
        "#,
        "Refined Bracers",
    ));
    assert_eq!(item.explicit_mod_lines[0].line, "Adds 8 to 13 Cold damage to Attacks");
}

#[test]
fn parses_multi_line_mod() {
    // GGG scales each line of the mod separately, PoB scales them together.
    let item = item(&rare(
        r#"
            { Prefix Modifier "Bishop's" (Tier: 3) — Life, Defences }
            27(27-32)% increased Energy Shield
            +31(26-32) to maximum Life
        "#,
        "Ancestral Tiara",
    ));
    assert_eq!(item.prefixes.list[0].mod_id, "LocalIncreasedEnergyShieldAndLife4");
    assert_eq!(item.prefixes.list[0].range, Some(Range::Single(0.0)));
    assert_eq!(item.explicit_mod_lines[1].range, Some(0.833333));
}

#[test]
fn resets_line_prefix() {
    let item = item(&rare(
        r#"
            { Prefix Modifier "Warlock's" (Tier: 4) — Mana, Damage, Caster }
            32(30-37)% increased Spell Damage
            +46(42-47) to maximum Mana
            --------
            +15 to maximum life
        "#,
        "Voltaic Staff",
    ));
    assert_ne!(item.explicit_mod_lines[2].mod_tags.first().map(String::as_str), Some("mana"));
}

#[test]
fn resets_line_postfix() {
    let item = item(&rare(
        r#"
            { Corruption Enhancement — Mana }
            24(20-30)% increased Mana Regeneration Rate
            --------
            +15 to maximum life
        "#,
        DEFAULT_BASE,
    ));
    assert!(!item.explicit_mod_lines[0].enchant);
}

#[test]
fn parses_vaaled_catalyst() {
    let raw = rare(
        r#"
            Quality (Attribute Modifiers): +19% (augmented)
            { Unique Modifier — Attribute  — 19% Increased }
            +120(80-100) to all Attributes
            (Attributes are Strength, Dexterity, and Intelligence)
        "#,
        "Stellar Amulet",
    );
    let item = item(&raw);
    assert_eq!(item.base_mod_list[0].value.as_num(), Some(142.0));
    assert_eq!(item.catalyst, Some(12));
    assert_eq!(item.catalyst_quality, Some(19.0));
    assert_matches_lua(&raw);
}

#[test]
fn parses_vaaled_catalyst_within_range() {
    let item = item(&rare(
        r#"
            Quality (Attribute Modifiers): +19% (augmented)
            { Unique Modifier — Attribute  — 19% Increased }
            +95(80-100) to all Attributes
            (Attributes are Strength, Dexterity, and Intelligence)
        "#,
        "Stellar Amulet",
    ));
    assert_eq!(item.base_mod_list[0].value.as_num(), Some(113.0));
    assert_eq!(item.explicit_mod_lines[0].range, Some(0.75));
    assert_eq!(item.catalyst, Some(12));
    assert_eq!(item.catalyst_quality, Some(19.0));
}

#[test]
fn applies_base_and_catalyst_quality_to_grasping_mail_ring_mods() {
    let raw = rare(
        r#"
            Quality: +20%
            Quality (Fire Modifiers): +20% (augmented)
            Implicits: 2
            Can roll Ring Modifiers
            Catalysts can be applied to this item
            --------
            { Prefix Modifier "Incinerating" (Tier: 1) — Damage, Elemental, Fire }
            30(27-30)% increased Fire Damage
        "#,
        "Grasping Mail",
    );
    let item = item(&raw);
    assert!(item.can_have_catalyst);
    assert_eq!(item.quality, Some(20.0));
    assert_eq!(item.catalyst, Some(5));
    assert_eq!(sum(&item.base_mod_list, ModType::Inc, None, "FireDamage"), 36.0);
    let armour = item.armour_data.as_ref().and_then(|a| a.get("Armour")).and_then(|v| v.as_num()).unwrap_or(0.0);
    let base_armour = item.base.and_then(|b| b.armour.as_ref()).and_then(|a| a.get("Armour")).copied().unwrap_or(0.0);
    assert!(armour > base_armour);
    let ring_mod = pob_data::global().item_mods["Item"].get("SpellDamageRing8").clone();
    assert!(item.get_mod_spawn_weight(&ring_mod, None, None) > 0.0);
    assert_matches_lua(&raw);
}

#[test]
fn doesnt_scale_unscalable() {
    let item = item(&rare(
        r#"
            Quality (Life and Mana Modifiers): +20% (augmented)
            { Unique Modifier — Life, Defences, Energy Shield, Minion, Gem }
            Socketed Golem Skills gain 20% of Maximum Life as Extra Maximum Energy Shield — Unscalable Value
        "#,
        DEFAULT_BASE,
    ));
    let inner = item.base_mod_list[0].value.get("mod").as_mod().expect("value.mod");
    assert_eq!(inner.value.as_num(), Some(20.0));
}

#[test]
fn correctly_matches_conqueror_mod() {
    let item = item(&rare(
        r#"
            { Suffix Modifier "of the Conquest" (Tier: 1) — Elemental, Cold }
            10(8-10)% chance to Avoid Cold Damage from Hits
            (No chance to avoid damage can be higher than 75%)
            Warlord Item
        "#,
        DEFAULT_BASE,
    ));
    assert_eq!(item.base_mod_list[0].value.as_num(), Some(10.0));
}

#[test]
fn parses_enchant_correctly() {
    let item = item(&rare(
        r#"
            { Corrupted Enhancement }
            +8(6-10)% to Fire Resistance
        "#,
        DEFAULT_BASE,
    ));
    assert_eq!(item.enchant_mod_lines[0].mod_list[0].value.as_num(), Some(8.0));
}

#[test]
fn parses_enchant_with_tags_correctly() {
    let item = item(&rare(
        r#"
            { Corrupted Enhancement - Energy Shield }
            +8(6-10)% to Fire Resistance
        "#,
        DEFAULT_BASE,
    ));
    assert_eq!(item.enchant_mod_lines[0].mod_list[0].value.as_num(), Some(8.0));
    assert_eq!(item.enchant_mod_lines[0].mod_tags[0], "energyshield");
}

#[test]
fn parses_junk() {
    item(
        r#"
            Item Class: Sceptres
            Rarity: Unique
            Nebulis
            Synthesised Omen Sceptre
            --------
            Sceptre
            Physical Damage: 50-76
            Critical Strike Chance: 7.30%
            Attacks per Second: 1.25
            Weapon Range: 1.1 metres
            Memory Strands: 58
            --------
            Requirements:
            Level: 68
            Str: 104
            Int: 122
            --------
            Sockets: B R
            --------
            Item Level: 87
            --------
            +30% to Fire Resistance (scourge)
            22% reduced Global Defences (scourge)
            (Armour, Evasion Rating and Energy Shield are the standard Defences) (scourge)
            --------
            8% increased Explicit Cold Modifier magnitudes (enchant)
            Has 1 White Socket (enchant)
            --------
            { Searing Exarch Implicit Modifier (Lesser) }
            Tempest Shield has 15(15-17)% increased Buff Effect
            { Implicit Modifier — Damage, Critical  — 106% Increased }
            +15(15-17)% to Global Critical Strike Multiplier
            --------
            { Prefix Modifier "Freezing" (Tier: 5) — Damage, Elemental, Cold, Caster  — 8% Increased }
            Adds 17(16-20) to 35(30-36) Cold Damage to Spells
            { Prefix Modifier "Beetle's" (Tier: 6) — Defences, Armour }
            9(6-13)% increased Armour
            7(6-7)% increased Stun and Block Recovery
            { Master Crafted Prefix Modifier "Upgraded" — Life, Defences, Armour }
            21(18-21)% increased Armour
            +18(17-19) to maximum Life
            { Unique Modifier }
            106(60-120)% increased Implicit Modifier magnitudes — Unscalable Value
            (Implicit Modifiers are those that come from an item's type, rather than its random properties)
            { Master Crafted Suffix Modifier "of Craft" (Rank: 3) — Elemental, Cold, Resistance }
            +35(29-35)% to Cold Resistance
            { Fractured Prefix Modifier "Thorny" (Tier: 2) — Damage, Physical }
            Reflects 3(1-4) Physical Damage to Melee Attackers
            { Prefix Modifier "Veiled" }
            Veiled Prefix
            Searing Exarch Item
            --------
            { Allocated Crucible Passive Skill (Tier: 2) }
            Adds 2 to 6 Physical Damage to Spells
            --------
            Synthesised Item
            --------
            Corrupted
            --------
            Scourged
            --------
            Hinekora's Lock
            --------
            Note: ~b/o 2 chaos
        "#,
    );
}

#[test]
fn preserves_independently_rolled_affix_values_when_crafting() {
    let mut item = item(&rare(
        r#"
            { Fractured Prefix Modifier "Frigid" (Tier: 4) — Damage, Elemental, Cold, Attack }
            Adds 7(7-8) to 14(12-14) Cold damage to Attacks
        "#,
        "Refined Bracers",
    ));
    assert_eq!(item.prefixes.list[0].mod_id, "AddedColdDamage4");
    assert_eq!(item.prefixes.list[0].range, Some(Range::Multi(vec![0.0, 1.0])));
    assert!(item.prefixes.list[0].fractured);
    item.craft(&ctx());
    assert_eq!(item.explicit_mod_lines[0].line, "Adds 7 to 14 Cold damage to Attacks");
    assert!(item.explicit_mod_lines[0].fractured);
}

#[test]
fn parses_fixed_advanced_copy_values_from_a_legacy_prism_guardian() {
    let item = item(
        r#"
            Rarity: Unique
            Prism Guardian
            Sectarian Crest Shield
            { Unique Modifier }
            +1 to Maximum Spirit per 25(50) Maximum Life
        "#,
    );
    assert_eq!(
        item.explicit_mod_lines[0].line,
        "+1 to Maximum Spirit per 25 Maximum Life"
    );
}

#[test]
fn preserves_a_heroic_tragedy_seed_and_selected_commander() {
    let ctx = ctx();
    let mut item = item(
        r#"
            Rarity: Unique
            Heroic Tragedy
            Timeless Jewel
            { Unique Modifier }
            Remembrancing 7321(100-8000) songworthy deeds by the line of Vorana(Vorana-Olroth)
        "#,
    );
    let expected = "Remembrancing 7321 songworthy deeds by the line of Vorana";
    let ranged = |line: &pob_items::ModLine| {
        apply_range(&ctx, &line.line, line.range.expect("range"), None, None)
    };
    assert_eq!(ranged(&item.explicit_mod_lines[0]), expected);
    item.build_and_parse_raw(&ctx);
    assert_eq!(ranged(&item.explicit_mod_lines[0]), expected);
}

#[test]
fn orders_advanced_copy_unique_modifiers_by_database_stat_order() {
    let item = item(
        r#"
            Rarity: Unique
            Evergrasping Ring
            Pearl Ring
            { Implicit Modifier — Caster, Speed }
            8(7-10)% increased Cast Speed
            { Unique Modifier — Chaos }
            Enemies in your Presence Gain 8(6-12)% of Damage as Extra Chaos Damage
            { Unique Modifier — Chaos }
            Allies in your Presence Gain 22(15-25)% of Damage as Extra Chaos Damage
            { Unique Modifier — Mana }
            +91(60-100) to maximum Mana
        "#,
    );
    assert_eq!(
        lines(&item.explicit_mod_lines[..3]),
        [
            "+(60-100) to maximum Mana",
            "Allies in your Presence Gain (15-25)% of Damage as Extra Chaos Damage",
            "Enemies in your Presence Gain (6-12)% of Damage as Extra Chaos Damage",
        ]
    );
}

#[test]
fn filters_flask_state_and_base_property_lines() {
    let item = item(
        r#"
            Rarity: Unique
            Opportunity
            Ultimate Life Flask
            Recovers 2061 (augmented) Life over 4.20 Seconds
            Consumes 4 (augmented) of 75 Charges on use
            Currently has 0 Charges
            { Unique Modifier }
            Cannot be Used manually
        "#,
    );
    assert_eq!(lines(&item.explicit_mod_lines), ["Cannot be Used manually"]);
}

#[test]
fn does_not_apply_disabled_modifier_magnitude() {
    let item = item(
        r#"
            Rarity: UNIQUE
            Magnitude Test
            Arcane Raiment
            Implicits: 1
            {range:0.5}+(10-20) to maximum Life
            {disabled}100% increased Implicit Modifier magnitudes
        "#,
    );
    assert_eq!(item.implicit_mod_lines[0].value_scalar, Some(1.0));
}

#[test]
fn does_not_scale_unscalable_base_implicits() {
    let base = pob_data::global().get_item_base("Fists of Stone").unwrap();
    let item = item(&format!(
        "Rarity: Rare\nTest Subject\nFists of Stone\nCrafted: true\nImplicits: 2\n{}\n100% increased Implicit Modifier magnitudes",
        base.implicit.as_deref().unwrap()
    ));
    for line in &item.implicit_mod_lines {
        assert!(line.unscalable, "{}", line.line);
        assert_eq!(line.value_scalar, Some(1.0), "{}", line.line);
    }
}

#[test]
fn preserves_affix_types_when_crafting_items() {
    let mut item = item(
        r#"
            Rarity: Rare
            Test Subject
            Sapphire
            Crafted: true
            Prefix: JewelChaosDamage
            Suffix: CraftedJewelPrefixEffect
            Implicits: 0
            10% increased Chaos Damage
            50% increased Effect of Prefixes
        "#,
    );
    item.craft(&ctx());
    assert!(item.explicit_mod_lines[0].prefix);
    assert_eq!(sum(&item.base_mod_list, ModType::Inc, None, "ChaosDamage"), 15.0);
}

#[test]
fn preserves_affix_tags_when_crafting_items() {
    let ctx = ctx();
    let mut item = item(
        r#"
            Rarity: Rare
            Test Subject
            Sapphire Ring
            Quality (Chaos Modifiers): +20% (augmented)
            Crafted: true
            Prefix: ChaosDamagePercent6
            Suffix: DestructionInfluenceChaosModifierEffect
            Implicits: 0
            {tags:chaos,damage}{prefix}{range:1}(27-30)% increased Chaos Damage
            {tags:chaos}{suffix}{range:1}(15-20)% increased Explicit Chaos Modifier magnitudes
        "#,
    );
    item.prefixes.list[0].range = Some(Range::Single(1.0));
    item.suffixes.list[0].range = Some(Range::Single(1.0));
    item.craft(&ctx);
    assert_eq!(sum(&item.base_mod_list, ModType::Inc, None, "ChaosDamage"), 42.0);
    item.build_and_parse_raw(&ctx);
    assert_eq!(sum(&item.base_mod_list, ModType::Inc, None, "ChaosDamage"), 42.0);
}
