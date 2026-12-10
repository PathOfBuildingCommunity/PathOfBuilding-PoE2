//! Port of the parsing cases of `describe("TestItemParse")` in
//! `spec/System/TestItemParse_spec.lua`. Rune and socket cases are in
//! `spec_item_parse_runes.rs`.

#![recursion_limit = "256"]

#[allow(dead_code)]
mod common;
mod spec_support;

use pob_calc::ModCfg;
use pob_core::{KeywordFlag, ModFlag, ModType, Value, tag};
use pob_items::{Item, ModLine, Range};
use spec_support::{
    DEFAULT_BASE, armour_value, assert_matches_lua, ctx, item, lines, parse_line, rare, sum,
    unique_raw,
};

#[test]
fn rarity() {
    assert_eq!(item("Rarity: Normal\nRing").rarity, "NORMAL");
    assert_eq!(item("Rarity: Magic\nRing").rarity, "MAGIC");
    assert_eq!(item("Rarity: Rare\nName\nRing").rarity, "RARE");
    assert_eq!(item("Rarity: Unique\nName\nRing").rarity, "UNIQUE");
}

#[test]
fn ignores_display_only_spear_throw_grants_without_affecting_levelled_item_skills() {
    for line in ["Grants Skill: Spear Throw", "grants skill: spear throw"] {
        let (mods, extra) = parse_line(line);
        assert_eq!(mods, Some(Vec::new()), "{line}");
        assert_eq!(extra, None, "{line}");
    }
    let item = item(&rare(
        "Grants Skill: Spear Throw\nGrants Skill: Level 5 Fireball",
        "Hardwood Spear",
    ));
    assert_eq!(item.granted_skills.len(), 1);
    assert_eq!(item.granted_skills[0].skill_id.as_str(), Some("FireballPlayer"));
    assert_eq!(item.granted_skills[0].level.as_num(), Some(5.0));
}

#[test]
fn parses_per_pierce_projectile_mods_worded_with_they_have_pierced() {
    let cases = [
        (
            "Projectiles deal 50% increased Damage with Hits for each time they have Pierced",
            "Damage",
        ),
        (
            "Projectiles have 50% increased Critical Hit chance for each time they have Pierced",
            "CritChance",
        ),
    ];
    for (line, name) in cases {
        let (mods, extra) = parse_line(line);
        assert_eq!(extra, None, "{line}");
        let mods = mods.expect(line);
        assert_eq!(mods.len(), 1, "{line}");
        assert_eq!(mods[0].name, name);
        assert_eq!(mods[0].value.as_num(), Some(50.0));
        assert_eq!(mods[0].tags[0], tag!(PerStat, stat = "PiercedCount"));
    }
}

#[test]
fn ward_defence() {
    let item1 = item(&rare("Ward: 180", "Runic Crown"));
    assert_eq!(armour_value(&item1, "Ward"), Some(180.0));
    let item2 = item(&rare("Runic Ward: 180", "Runic Crown"));
    assert_eq!(armour_value(&item2, "Ward"), Some(180.0));
}

#[test]
fn title() {
    let raw = r#"
        Rarity: Rare
        Phoenix Paw
        Furtive Wraps
    "#;
    let item = item(raw);
    assert_eq!(item.title.as_deref(), Some("Phoenix Paw"));
    assert_eq!(item.base_name.as_deref(), Some("Furtive Wraps"));
    assert_eq!(item.name, "Phoenix Paw, Furtive Wraps");
    assert_matches_lua(raw);
}

#[test]
fn unique_id() {
    let id = "40f9711d5bd7ad2bcbddaf71c705607aef0eecd3dcadaafec6c0192f79b82863";
    let item = item(&rare(&format!("Unique ID: {id}"), DEFAULT_BASE));
    assert_eq!(item.unique_id.as_deref(), Some(id));
}

#[test]
fn unique_id_line_is_not_parsed_as_a_modifier() {
    let item = item(
        r#"
        Rarity: Unique
        Evergrasping Ring
        Pearl Ring
        Unique ID: 5d96bc922c2ae073676c4149a2ecf0ebd0951f213ef894895bd2afe206845539
        Item Level: 66
        LevelReq: 32
        Implicits: 1
        7% increased Cast Speed
        +91 to maximum Mana
        Allies in your Presence Gain 22% of Damage as Extra Chaos Damage
        Enemies in your Presence Gain 8% of Damage as Extra Chaos Damage
    "#,
    );
    assert_eq!(
        item.unique_id.as_deref(),
        Some("5d96bc922c2ae073676c4149a2ecf0ebd0951f213ef894895bd2afe206845539")
    );
    assert_eq!(item.explicit_mod_lines.len(), 3);
}

#[test]
fn item_level() {
    assert_eq!(item(&rare("Item Level: 10", DEFAULT_BASE)).item_level, Some(10.0));
}

#[test]
fn quality() {
    assert_eq!(item(&rare("Quality: 10", DEFAULT_BASE)).quality, Some(10.0));
    assert_eq!(item(&rare("Quality: +12% (augmented)", DEFAULT_BASE)).quality, Some(12.0));
}

#[test]
fn parses_element_spell_as_a_composable_spell_and_element_tag() {
    let item = item(
        r#"
        Rarity: Rare
        Xoph's Test Band
        Amethyst Ring
        Implicits: 0
        +5% to Fire Spell Critical Hit Chance
        +30% to Fire Spell Critical Damage Bonus
        +7% to Cold Spell Critical Hit Chance
    "#,
    );
    let cfg = |flags, keyword_flags| ModCfg {
        flags,
        keyword_flags,
        ..Default::default()
    };
    let base_sum = |cfg: &ModCfg, name| sum(&item.base_mod_list, ModType::Base, Some(cfg), name);
    let fire_spell = cfg(ModFlag::Spell, KeywordFlag::Fire);
    let cold_spell = cfg(ModFlag::Spell, KeywordFlag::Cold);
    assert_eq!(base_sum(&fire_spell, "CritChance"), 5.0);
    assert_eq!(base_sum(&fire_spell, "CritMultiplier"), 30.0);
    assert_eq!(base_sum(&cold_spell, "CritChance"), 7.0);
    assert_eq!(base_sum(&cfg(ModFlag::Attack, KeywordFlag::Fire), "CritChance"), 0.0);
    assert_eq!(base_sum(&cold_spell, "CritMultiplier"), 0.0);
}

#[test]
fn allows_duplicate_selected_variants_when_enabled() {
    let item = item(
        r#"
        Rarity: Unique
        Mageblood
        Utility Belt
        Has Alt Variant: true
        Has Alt Variant Two: true
        Has Alt Variant Three: true
        Selected Variant: 1
        Selected Alt Variant: 1
        Selected Alt Variant Two: 2
        Selected Alt Variant Three: 2
        Allow Duplicate Variants: true
        Variant: Legacy of Amethyst
        Variant: Legacy of Basalt
        Implicits: 0
        {variant:1}Legacy of Amethyst
        {variant:2}Legacy of Basalt
    "#,
    );
    assert_eq!(sum(&item.base_mod_list, ModType::Base, None, "LegacyOfAmethyst"), 2.0);
    assert_eq!(sum(&item.base_mod_list, ModType::Base, None, "LegacyOfBasalt"), 2.0);
}

#[test]
fn does_not_duplicate_selected_variants_by_default() {
    let item = item(
        r#"
        Rarity: Unique
        Mageblood
        Utility Belt
        Has Alt Variant: true
        Selected Variant: 1
        Selected Alt Variant: 1
        Variant: Legacy of Amethyst
        Implicits: 0
        {variant:1}Legacy of Amethyst
    "#,
    );
    assert_eq!(sum(&item.base_mod_list, ModType::Base, None, "LegacyOfAmethyst"), 1.0);
}

#[test]
fn requires_level() {
    for line in ["Requires Level 10", "Level: 10", "LevelReq: 10"] {
        assert_eq!(item(&rare(line, DEFAULT_BASE)).requirements.level, Some(10.0), "{line}");
    }
}

#[test]
fn prefix_suffix() {
    let item = item(&rare(
        r#"
            Prefix: {range:0.1}IncreasedLife1
            Suffix: {range:0.2}ColdResist1
            "#,
        DEFAULT_BASE,
    ));
    assert_eq!(item.prefixes.list[0].mod_id, "IncreasedLife1");
    assert_eq!(item.prefixes.list[0].range, Some(Range::Single(0.1)));
    assert_eq!(item.suffixes.list[0].mod_id, "ColdResist1");
    assert_eq!(item.suffixes.list[0].range, Some(Range::Single(0.2)));
}

#[test]
fn implicits() {
    let raw = rare(
        r#"
            Implicits: 2
            +8 to Strength
            +10 to Intelligence
            +12 to Dexterity
            "#,
        DEFAULT_BASE,
    );
    let item = item(&raw);
    assert_eq!(lines(&item.implicit_mod_lines), ["+8 to Strength", "+10 to Intelligence"]);
    assert_eq!(lines(&item.explicit_mod_lines), ["+12 to Dexterity"]);
    assert_matches_lua(&raw);
}

#[test]
fn keeps_the_first_unsupported_mod_of_a_unique_without_an_implicits_line() {
    // The unique database format, re-parsed without a rarity line when added to a build.
    let item = item(
        r#"
        Opportunity
        Ultimate Life Flask
        League: Runes of Aldur
        Effect is not removed when Unreserved Life is Filled
        Cannot be Used manually
        Used when you release a skill with Perfect Timing
        Skills have (80-120)% longer Perfect Timing window during effect
        (100-150)% increased Amount Recovered
        (25-50)% reduced Recovery rate
        (50-75)% reduced Charges per use
        "#,
    );
    assert_eq!(item.implicit_mod_lines.len(), 0);
    assert_eq!(item.explicit_mod_lines.len(), 7);
    assert_eq!(
        item.explicit_mod_lines[0].line,
        "Effect is not removed when Unreserved Life is Filled"
    );
}

#[test]
fn pasted_separated_base_granted_skills_stay_implicit() {
    let spear_raw = r#"
        Item Class: Spears
        Rarity: Rare
        Brood Edge
        Jagged Spear
        --------
        Physical Damage: 33-61
        Elemental Damage: 39-62 (fire), 9-14 (cold)
        Critical Hit Chance: 8.70% (augmented)
        Attacks per Second: 1.74 (augmented)
        --------
        Requires: Level 59, 33 Str, 81 (unmet) Dex
        --------
        Item Level: 76
        --------
        Bleeding you inflict deals Damage 11% faster (implicit)
        --------
        Grants Skill: Spear Throw
        --------
        Adds 39 to 62 Fire Damage
        Adds 9 to 14 Cold Damage
        +2.7% to Critical Hit Chance
        16% increased Attack Speed
        +22 to Dexterity
    "#;
    let spear = item(spear_raw);
    assert_eq!(
        lines(&spear.implicit_mod_lines),
        ["Bleeding you inflict deals Damage 11% faster", "Grants Skill: Spear Throw"]
    );
    assert_eq!(spear.granted_skills.len(), 0);
    assert_eq!(spear.explicit_mod_lines[0].line, "Adds 39 to 62 Fire Damage");
    assert_matches_lua(spear_raw);

    let wand_base = pob_data::global().get_item_base("Volatile Wand").unwrap();
    assert_eq!(
        wand_base.implicit.as_deref(),
        Some("Grants Skill: Level (1-20) Volatile Dead")
    );

    let wand = item(
        r#"
        Item Class: Wands
        Rarity: Rare
        Temp Wand
        Volatile Wand
        --------
        Physical Damage: 10-18
        Critical Hit Chance: 7.00%
        Attacks per Second: 1.45
        --------
        Requires: Level 45, 104 Int
        --------
        Item Level: 60
        --------
        Grants Skill: Level 11 Volatile Dead
        --------
        10% increased Spell Damage
    "#,
    );
    assert_eq!(lines(&wand.implicit_mod_lines), ["Grants Skill: Level 11 Volatile Dead"]);
    assert_eq!(wand.granted_skills.len(), 1);
    assert_eq!(wand.granted_skills[0].skill_id.as_str(), Some("VolatileDeadPlayer"));
    assert_eq!(wand.explicit_mod_lines[0].line, "10% increased Spell Damage");
}

#[test]
fn crafted_base_granted_skill_ranges_stay_implicit() {
    let ctx = ctx();
    let base = pob_data::global().get_item_base("Volatile Wand").unwrap();
    let mut item = Item::default();
    item.name = "Volatile Wand".into();
    item.base = Some(base);
    item.base_name = Some("Volatile Wand".into());
    item.rarity = "RARE".into();
    item.title = Some("New Item".into());
    item.crafted = true;
    item.implicit_mod_lines = vec![ModLine::new(base.implicit.clone().unwrap())];
    item.normalise_quality(&ctx);
    item.build_and_parse_raw(&ctx);

    assert_eq!(
        lines(&item.implicit_mod_lines),
        ["Grants Skill: Level (1-20) Volatile Dead"]
    );
    assert_eq!(item.granted_skills.len(), 1);
    assert_eq!(item.granted_skills[0].skill_id.as_str(), Some("VolatileDeadPlayer"));
}

#[test]
fn crafted_affixes_matching_base_implicit_ranges_stay_explicit() {
    let ctx = ctx();
    let mut item = item(
        r#"
        Rarity: Rare
        New Item
        Solar Amulet
        Crafted: true
        Prefix: {range:0}IncreasedSpirit4
        Prefix: None
        Prefix: None
        Suffix: None
        Suffix: None
        Suffix: None
        Implicits: 1
        +(10-15) to Spirit
    "#,
    );
    item.craft(&ctx);
    assert_eq!(lines(&item.implicit_mod_lines), ["+(10-15) to Spirit"]);
    assert_eq!(lines(&item.explicit_mod_lines), ["+43 to Spirit"]);

    item.prefixes.list[0].range = Some(Range::Single(0.2));
    item.craft(&ctx);
    assert_eq!(item.implicit_mod_lines.len(), 1);
    assert_eq!(lines(&item.explicit_mod_lines), ["+44 to Spirit"]);
}

#[test]
fn crafted_affixes_matching_base_implicits_stay_explicit() {
    let ctx = ctx();
    let mut item = item(
        r#"
        Rarity: Rare
        New Item
        Gemini Crossbow
        Crafted: true
        Prefix: None
        Prefix: None
        Prefix: None
        Suffix: {range:0}AdditionalAmmo1
        Suffix: None
        Suffix: None
        Implicits: 1
        Loads an additional bolt
    "#,
    );
    item.craft(&ctx);
    assert_eq!(lines(&item.implicit_mod_lines), ["Loads an additional bolt"]);
    assert_eq!(lines(&item.explicit_mod_lines), ["Loads an additional bolt"]);

    item.suffixes.list[0].range = Some(Range::Single(0.2));
    item.craft(&ctx);
    assert_eq!(item.implicit_mod_lines.len(), 1);
    assert_eq!(lines(&item.explicit_mod_lines), ["Loads an additional bolt"]);
}

#[test]
fn pasted_affixes_matching_base_implicits_stay_explicit() {
    let raw = r#"
        Item Class: Crossbows
        Rarity: Rare
        New Item
        Gemini Crossbow
        --------
        Physical Damage: 28-112
        Critical Hit Chance: 5.00%
        Attacks per Second: 1.60
        Reload Time: 1.10
        --------
        Requires: Level 78, 89 Str, 89 Dex
        --------
        Item Level: 82
        --------
        Loads an additional bolt (implicit)
        --------
        Loads an additional bolt
    "#;
    let item = item(raw);
    assert_eq!(lines(&item.implicit_mod_lines), ["Loads an additional bolt"]);
    assert_eq!(lines(&item.explicit_mod_lines), ["Loads an additional bolt"]);
    assert_matches_lua(raw);
}

#[test]
fn source() {
    let item = item(&rare("Source: No longer obtainable", DEFAULT_BASE));
    assert_eq!(item.source.as_deref(), Some("No longer obtainable"));
}

#[test]
fn note() {
    let item = item(&rare("Note: ~price 1 chaos", DEFAULT_BASE));
    assert_eq!(item.note.as_deref(), Some("~price 1 chaos"));
}

#[test]
fn ignores_disabled_modifiers_in_item_conditions() {
    let item = item(&rare("{disabled}+100 to maximum Life", DEFAULT_BASE));
    assert!(!item.find_modifier_substring("life", "body armour"));
}

#[test]
fn rune_level_requirements() {
    let item = item(
        r#"
        Test Wand
        Runic Fork
        Sockets: S
        Rune: Perfect Storm Rune
        LevelReq: 1
        Implicits: 1
        {enchant}{rune}Gain 12% of Damage as Extra Lightning Damage
    "#,
    );
    assert_eq!(item.requirements.level, Some(50.0));
}

#[test]
fn unique_mod_level_requirements() {
    let anvil = unique_raw("amulet", "The Anvil");
    assert_eq!(item(anvil).requirements.level, Some(18.0));
    assert!(!anvil.contains("Requires Level 18"));

    let choir = unique_raw("amulet", "Choir of the Storm");
    assert!(choir.contains("Grants Skill: Level (1-20) Lightning Bolt"));
    assert!(choir.contains("Trigger Lightning Bolt Skill on Critical Hit"));

    let effigy = unique_raw("sceptre", "Sylvan's Effigy");
    assert_eq!(item(effigy).requirements.level, Some(62.0));

    let sight = unique_raw("amulet", "Hinekora's Sight");
    assert_eq!(item(sight).requirements.level, Some(44.0));
    assert!(sight.contains("Grants Skill: Level (1-20) Future-Past"));
}

#[test]
fn keeps_legacy_base_implicit_variants_as_implicits() {
    let goregirdle = unique_raw("belt", "Goregirdle");
    assert!(goregirdle.contains(
        "Implicits: 3\n{variant:2}+(140-180) to Armour\n{variant:1}+(100-140) to Armour\nHas (1-3) Charm Slot"
    ));
}

#[test]
fn uses_upgraded_base_requirements_for_uniques() {
    let ctx = ctx();
    let mut item = item(
        r#"
        Item Class: Spears
        Rarity: Unique
        Tyranny's Grip
        Runemastered Ironhead Spear
        Requires: Level 55, 31 Str, 76 Dex
        Item Level: 30
    "#,
    );
    assert_eq!(item.requirements.level, Some(55.0));

    item.item_socket_count = 1;
    item.runes = vec!["Legacy of Tyranny's Grip".into()];
    item.update_runes(&ctx);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.requirements.level, Some(65.0));

    item.runes[0] = "None".into();
    item.update_runes(&ctx);
    item.build_and_parse_raw(&ctx);
    assert_eq!(item.requirements.level, Some(55.0));
    assert!(item.runic_item);
    assert!(spec_support::item("Rarity: Rare\nTest\nRunefather's Grasping Mail").runic_item);
}

#[test]
fn resolves_same_named_bases_from_implicits_and_requirements() {
    let data = pob_data::global();
    let ring = item(
        r#"
        Item Class: Rings
        Rarity: Rare
        Doom Loop
        Two-Stone Ring
        --------
        Item Level: 60
        --------
        +14% to Cold and Lightning Resistances (implicit)
        --------
        +10 to maximum Life
        --------
        Sanctified
    "#,
    );
    assert_eq!(base_id(&ring), "Metadata/Items/Rings/FourRing13c");
    assert!(!ring.corruptible);

    let sceptre = item(
        r#"
        Item Class: Sceptres
        Rarity: Normal
        Shrine Sceptre
        --------
        Requires: Level 26, 17 Str, 38 Int
        --------
        Item Level: 60
        --------
        Grants Skill: Level 10 Purity of Ice
    "#,
    );
    assert_eq!(
        base_id(&sceptre),
        "Metadata/Items/Weapons/OneHandWeapons/Sceptres/FourSceptre6b"
    );
    // Older builds saved these bases with a suffix.
    let old_sceptre = item(
        r#"
        Rarity: Rare
        Foo Bar
        Shrine Sceptre (Purity of Cold)
        Implicits: 1
        Grants Skill: Level 10 Purity of Ice
    "#,
    );
    assert_eq!(base_id(&old_sceptre), base_id(&sceptre));

    // A level raised by mods leaves only the attributes to tell these apart.
    let ctx = ctx();
    for id in ["FourBodyDexInt1Cruel", "FourBodyDexInt8"] {
        let base = &data.item_bases[&format!("Metadata/Items/Armours/BodyArmours/{id}")];
        let mut garb = item(&format!(
            r#"
            Item Class: Body Armours
            Rarity: Rare
            Grim Shell
            Ascetic Garb
            --------
            Requires: Level 60 (unmet), {} (unmet) Dex, {} (augmented) Int
            --------
            Item Level: 60
            --------
            +80 to maximum Life
            "#,
            lua_int(base.req.dex),
            lua_int(base.req.int),
        ));
        assert_eq!(base_id(&garb), base.id);
        garb.build_and_parse_raw(&ctx);
        assert!(garb.raw.contains(&format!("Base Type Id: {}", base.id)), "{}", garb.raw);
        assert_eq!(base_id(&item(&garb.raw)), base.id);
    }

    // These differ only in weapon stats, which include local mods when pasted.
    for id in &data.item_bases_by_name["Runeforged Kalguuran Forgehammer"] {
        let base = &data.item_bases[id];
        let mut hammer = Item::default();
        hammer.parse_raw(
            &ctx,
            &format!(
                "Rarity: Rare\nGrim Smasher\nRuneforged Kalguuran Forgehammer\n{}\n15% increased Attack Speed\n80% increased Physical Damage",
                base.implicit_lines.join("\n")
            ),
            None,
            false,
            Some(&base.id),
        );
        let weapon = &hammer.weapon_data.as_ref().unwrap()[&1];
        let stat = |name| weapon.get(name).and_then(Value::as_num).unwrap();
        let implicits = if base.implicit_lines.is_empty() {
            String::new()
        } else {
            format!("{} (implicit)", base.implicit_lines.join(" (implicit)\n"))
        };
        let pasted = item(&format!(
            r#"
            Item Class: One Hand Maces
            Rarity: Rare
            Grim Smasher
            Runeforged Kalguuran Forgehammer
            --------
            Physical Damage: {}-{} (augmented)
            Critical Hit Chance: {:.2}%
            Attacks per Second: {:.2} (augmented)
            --------
            Item Level: 80
            --------
            {implicits}
            --------
            15% increased Attack Speed
            80% increased Physical Damage
            "#,
            lua_int(Some(stat("PhysicalMin"))),
            lua_int(Some(stat("PhysicalMax"))),
            stat("CritChance"),
            stat("AttackRate"),
        ));
        assert_eq!(base_id(&pasted), base.id, "{id}");
    }
}

fn base_id(item: &Item) -> &str {
    &item.base.expect("item base").id
}

/// `string.format("%d", n)` in LuaJIT, which truncates.
fn lua_int(n: Option<f64>) -> i64 {
    n.expect("number") as i64
}

#[test]
fn inherits_implicits_from_variant_base_types() {
    let surrender = unique_raw("shield", "The Surrender");
    assert!(surrender.contains("Implicits: 1\nGrants Skill: Raise Shield"));
    assert_eq!(item(surrender).requirements.level, Some(75.0));
}

#[test]
fn requires_class() {
    for line in ["Requires Class Witch", "Class:: Witch"] {
        let item = item(&rare(line, DEFAULT_BASE));
        assert_eq!(item.class_restriction.as_deref(), Some("Witch"), "{line}");
    }
}

#[test]
fn short_flags() {
    let parsed = |line: &str| item(&rare(line, DEFAULT_BASE));
    assert!(parsed("Mirrored").mirrored);
    assert!(parsed("Corrupted").corrupted);
    assert!(parsed("Leech 6.61% of Physical Attack Damage as Mana (fractured)").fractured);
    assert!(parsed("Adds 36 to 48 Fire Damage (desecrated)").desecrated);
    assert!(parsed("Crafted: true").crafted);
    assert!(parsed("Unreleased: true").unreleased);
}

#[test]
fn long_flags() {
    let parsed = |line: &str| item(&rare(line, DEFAULT_BASE));
    assert!(parsed("This item can be anointed by Cassia").can_be_anointed);
    assert!(parsed("Can have 1 additional Instilled Modifier").can_have_two_enchants);
    assert!(parsed("Can have an additional Instilled Modifier").can_have_two_enchants);
    let two = parsed("Can have 2 additional Instilled Modifiers");
    assert!(two.can_have_two_enchants);
    assert!(two.can_have_three_enchants);
    let three = parsed("Can have 3 additional Instilled Modifiers");
    assert!(three.can_have_two_enchants);
    assert!(three.can_have_three_enchants);
    assert!(three.can_have_four_enchants);
}

#[test]
fn tags() {
    let item = item(&rare("{tags:life,physical_damage}+8 to Strength", DEFAULT_BASE));
    assert_eq!(item.explicit_mod_lines[0].mod_tags, ["life", "physical_damage"]);
}

#[test]
fn range() {
    let item = item(&rare("{range:0.8}+(8-12) to Strength", DEFAULT_BASE));
    assert_eq!(item.explicit_mod_lines[0].range, Some(0.8));
    assert_eq!(item.base_mod_list[0].value.as_num(), Some(11.0));
}

#[test]
fn custom() {
    let item = item(&rare("{custom}+8 to Strength", DEFAULT_BASE));
    assert!(item.explicit_mod_lines[0].custom);
}

#[test]
fn crafted() {
    let item = item(&rare("{crafted}+8 to Strength", DEFAULT_BASE));
    assert!(item.explicit_mod_lines[0].crafted);
}

#[test]
fn preserves_crafted_mod_lines_when_rebuilding_raw_text() {
    let mut item = item(&rare("+8 to Strength", DEFAULT_BASE));
    item.explicit_mod_lines[0].crafted = true;
    item.build_and_parse_raw(&ctx());
    assert!(item.explicit_mod_lines[0].crafted);
}

#[test]
fn enchant() {
    let item = item(&rare("+8 to Strength (enchant)", DEFAULT_BASE));
    assert_eq!(item.enchant_mod_lines.len(), 1);
    assert!(item.enchant_mod_lines[0].enchant);
    assert!(item.enchant_mod_lines[0].implicit);
}

#[test]
fn fractured() {
    assert!(item(&rare("{fractured}+8 to Strength", DEFAULT_BASE)).explicit_mod_lines[0].fractured);
    assert!(item(&rare("+8 to Strength (fractured)", DEFAULT_BASE)).explicit_mod_lines[0].fractured);
}

#[test]
fn implicit() {
    assert!(item(&rare("+8 to Strength (implicit)", DEFAULT_BASE)).implicit_mod_lines[0].implicit);
}

#[test]
fn parses_text_without_armour_value_then_changes_quality_and_has_correct_final_armour() {
    let mut item = item(
        r#"
                Armour Gloves
                Rope Cuffs
                Quality: 0
            "#,
    );
    let original = armour_value(&item, "Armour").unwrap();
    item.quality = Some(20.0);
    item.build_and_parse_raw(&ctx());
    assert_eq!(armour_value(&item, "Armour"), Some((original * 1.2 + 0.5).floor()));
}

#[test]
fn magic_item() {
    let raw = r#"
                Rarity: MAGIC
                Name Prefix Rope Cuffs -> +50 ignite chance
                +50% chance to Ignite
            "#;
    let item = item(raw);
    assert_eq!(item.name_prefix, "Name Prefix ");
    assert_eq!(item.name_suffix, " -> +50 ignite chance");
    assert_eq!(item.base_name.as_deref(), Some("Rope Cuffs"));
    assert_eq!(lines(&item.explicit_mod_lines), ["+50% chance to Ignite"]);
    assert_matches_lua(raw);
}

#[test]
fn attribute_converted() {
    let mut item = item(
        r#"
        Test Item
        Aegis Quarterstaff
        Quality: 20
        Sockets: S S S
        Rune: Soul Core of Cholotl
        Rune: Soul Core of Zantipi
        Rune: Soul Core of Atmohua
        LevelReq: 79
        Implicits: 4
        {enchant}{rune}Convert 40% of Requirements to Dexterity
        {enchant}{rune}Convert 40% of Requirements to Intelligence
        {enchant}{rune}Convert 40% of Requirements to Strength
        {tags:block}{range:1}+(10-15)% to Block chance
        Corrupted
        "#,
    );
    item.build_and_parse_raw(&ctx());
    assert_eq!(item.requirements.str_mod, Some(70.0));
    assert_eq!(item.requirements.dex_mod, Some(45.0));
    assert_eq!(item.requirements.int_mod, Some(60.0));
}

#[test]
fn grants_the_skill_gem_over_supports_and_unique_triggered_skills_of_the_same_name() {
    fn granted_skill_ids(item: &Item) -> Vec<String> {
        item.granted_skills.iter().map(|s| s.skill_id.to_lua_string()).collect()
    }
    let staff = |line: &str, base: &str| item(&rare(&format!("Implicits: 1\n{line}"), base));
    assert_eq!(granted_skill_ids(&staff("Grants Skill: Level 20 Unleash", "Roaring Staff")), ["UnleashPlayer"]);
    assert_eq!(granted_skill_ids(&staff("Grants Skill: Level 20 Lightning Bolt", "Voltaic Staff")), ["LightningBoltPlayer"]);
    // The "Trigger <skill> Skill" line marks the item's own triggered version
    let unique = |kind: &str, name: &str| item(unique_raw(kind, name));
    assert_eq!(granted_skill_ids(&unique("amulet", "Choir of the Storm")), ["UniqueBreachLightningBoltPlayer"]);
    assert_eq!(
        granted_skill_ids(&unique("staff", "Dusk Vigil")),
        ["FireboltPlayer", "UniqueDuskVigilTriggeredBlazingClusterPlayer"]
    );
    assert_eq!(
        granted_skill_ids(&unique("staff", "Earthbound")),
        ["LightningBoltPlayer", "UniqueEarthboundTriggeredSparkPlayer"]
    );
    assert_eq!(granted_skill_ids(&unique("boots", "Corpsewade")), ["CorpsewadeCorpseCloudPlayer"]);
}

/// `new("Item"):Item(raw)` followed by `BuildAndParseRaw()`.
fn reparse(item: &mut Item) {
    item.build_and_parse_raw(&ctx());
}

const SERLES_TRIUMPH_CANNON: &str = r#"
    Rarity: Rare
    Test Subject
    Trarthan Cannon
    Crafted: true
    Sockets: S
    Rune: Serle's Triumph
    Suffix: None
    Suffix: None
    Suffix: None
    Suffix: {range:1}Dexterity4
    Implicits: 0
    {suffix}+20 to Dexterity
"#;

#[test]
fn applies_named_rune_affix_capacity_on_the_first_parse() {
    let mut item = item(SERLES_TRIUMPH_CANNON);
    for pass in 0..2 {
        assert_eq!(item.affix_limit, 7.0, "pass {pass}");
        assert_eq!(item.suffixes.limit, Some(4.0), "pass {pass}");
        assert_eq!(item.suffixes.list[3].mod_id, "Dexterity4", "pass {pass}");
        reparse(&mut item);
    }
    assert_matches_lua(SERLES_TRIUMPH_CANNON);
}

#[test]
fn removes_overflowing_serialized_craft_selections_and_clears_the_last_fracture() {
    let mut item = item(
        r#"
            Rarity: Rare
            Test Subject
            Trarthan Cannon
            Crafted: true
            Sockets: S
            Rune: Serle's Triumph
            Suffix: None
            Suffix: None
            Suffix: None
            Suffix: {fractured}{range:1}Dexterity4
            Implicits: 0
            {fractured}{suffix}+20 to Dexterity
            {custom}{desecrated}{range:0.5}+(10-20) to maximum Life
        "#,
    );
    assert!(item.fractured);
    item.rune_mod_lines[0].disabled = true;
    reparse(&mut item);
    assert_eq!(item.affix_limit, 6.0);
    assert!(item.suffixes.list.get(3).is_none());
    assert!(!item.fractured);
    assert_eq!(item.explicit_mod_lines.len(), 1);
    assert!(item.explicit_mod_lines[0].desecrated);
    assert_eq!(item.explicit_mod_lines[0].range, Some(0.5));
    assert!(item.rune_mod_lines[0].disabled);
    item.rune_mod_lines[0].disabled = false;
    reparse(&mut item);
    assert_eq!(item.affix_limit, 7.0);
    assert_eq!(item.suffixes.list[3].mod_id, "None");
}

#[test]
fn keeps_overflowing_modifiers_from_an_advanced_copy_through_serialization() {
    let raw = r#"
        Item Class: Crossbows
        Rarity: Rare
        Test Subject
        Trarthan Cannon
        --------
        { Suffix Modifier "of the Falcon" (Tier: 4) — Attribute }
        +20(17-20) to Dexterity
        { Suffix Modifier "of the Falcon" (Tier: 4) — Attribute }
        +20(17-20) to Dexterity
        { Suffix Modifier "of the Falcon" (Tier: 4) — Attribute }
        +20(17-20) to Dexterity
        { Suffix Modifier "of the Falcon" (Tier: 4) — Attribute }
        +20(17-20) to Dexterity
    "#;
    let mut item = item(raw);
    assert!(item.crafted);
    assert_eq!(item.suffixes.list.len(), 3);
    assert_eq!(sum(&item.base_mod_list, ModType::Base, None, "Dex"), 80.0);
    reparse(&mut item);
    assert_eq!(item.explicit_mod_lines.len(), 4);
    assert_eq!(sum(&item.base_mod_list, ModType::Base, None, "Dex"), 80.0);
    assert_matches_lua(raw);
}

#[test]
fn keeps_explicit_modifiers_on_a_non_crafted_import() {
    let mut item = item(
        r#"
            Rarity: Rare
            Test Subject
            Trarthan Cannon
            Implicits: 0
            +20 to Dexterity
            +20 to Strength
            +20 to Intelligence
            +20% to Fire Resistance
        "#,
    );
    assert!(!item.crafted);
    assert_eq!(item.explicit_mod_lines.len(), 4);
    reparse(&mut item);
    assert!(!item.crafted);
    assert_eq!(item.explicit_mod_lines.len(), 4);
    assert_eq!(sum(&item.base_mod_list, ModType::Base, None, "Dex"), 20.0);
}

#[test]
fn keeps_a_disabled_crafted_capacity_modifier_through_recrafting() {
    let mut item = item(
        r#"
            Rarity: Rare
            Test Subject
            Sapphire
            Crafted: true
            Prefix: None
            Prefix: None
            Prefix: {range:1}JewelChaosDamage
            Suffix: CraftedJewelAdditionalPrefixAllowed
            Implicits: 0
            {suffix}+1 Prefix Modifier allowed
            {prefix}13% increased Chaos Damage
        "#,
    );
    assert_eq!(item.prefixes.limit, Some(3.0));
    item.explicit_mod_lines[0].disabled = true;
    reparse(&mut item);
    assert!(item.prefixes.list.get(2).is_none());
    assert_eq!(item.affix_limit, 4.0);
    assert_eq!(lines(&item.explicit_mod_lines), ["+1 Prefix Modifier allowed"]);
    assert!(item.explicit_mod_lines[0].disabled);
    item.explicit_mod_lines[0].disabled = false;
    reparse(&mut item);
    assert_eq!(item.affix_limit, 5.0);
    assert_eq!(item.prefixes.list[2].mod_id, "None");
}
