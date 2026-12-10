//! TestImportTab_spec and TestImportReimport_spec: the character JSON mapped onto a build.

use std::collections::BTreeMap;

use pob_build::BuildDocument;
use pob_build::config::ConfigValue;
use pob_engine::import::{ItemImporter, item_context};
use pob_items::Item;
use serde_json::{Value as Json, json};

use super::doc_items::DocItems;
use super::*;

const LEVEL: u32 = 12;

fn import_item(json: &Json) -> BuildDocument {
    let mut doc = BuildDocument::new();
    let mut jewels = BTreeMap::new();
    let mut items = DocItems { doc: &mut doc, tree_jewels: &mut jewels };
    ItemImporter { items: &mut items, jewel_slots: &[], ignore_weapon_swap: false }.import_item(json, None);
    doc
}

fn equipped(doc: &mut BuildDocument, slot: &str) -> Option<Item> {
    let mut jewels = BTreeMap::new();
    let items = DocItems { doc, tree_jewels: &mut jewels };
    let raw = items.equipped(slot)?.raw.clone();
    Some(Item::new(&item_context(), &raw, None, false))
}

fn rune(doc: &BuildDocument, slot: &str) -> Option<String> {
    let set = doc.items.active_item_set()?;
    set.rune_slots.iter().find(|(s, _)| s == slot).map(|(_, r)| r.clone())
}

/// `makeImportItem`.
fn import_item_json(type_line: &str, inventory_id: &str, id: &str) -> Json {
    json!({ "id": id, "frameType": 0, "name": "", "typeLine": type_line, "inventoryId": inventory_id, "ilvl": 10, "properties": [] })
}

fn gem_entry(support: bool, type_line: &str, level: u32) -> Json {
    json!({
        "support": support,
        "typeLine": type_line,
        "properties": [{ "name": "Level", "values": [[level.to_string(), 0]] }, { "name": "Quality", "values": [["+0%", 0]] }],
    })
}

fn payload(equipment: Vec<Json>, skills: Vec<Json>) -> Json {
    json!({ "level": LEVEL, "equipment": equipment, "skills": skills })
}

fn new_build() -> BuildState {
    BuildState::new_build(None, 0.0).expect("new build")
}

/// "imports the Runic Ward item property and same-named bases".
#[test]
fn imports_runic_ward_and_same_named_bases() {
    let mut doc = import_item(&json!({
        "id": "runic-ward-test", "frameType": 0, "name": "", "typeLine": "Runeforged Sentinel Greathelm",
        "inventoryId": "Helm", "ilvl": 52, "properties": [{ "name": "[Ward|Runic Ward]", "values": [["180", 0]] }],
    }));
    let helmet = equipped(&mut doc, "Helmet").expect("helmet");
    assert!(helmet.raw.contains("Runic Ward: 180"), "{}", helmet.raw);

    let mut doc = import_item(&json!({
        "id": "two-stone-ring-test", "frameType": 2, "name": "Doom Loop", "typeLine": "Two-Stone Ring",
        "inventoryId": "Ring", "ilvl": 60, "implicitMods": ["+14% to Cold and Lightning Resistances"],
    }));
    let ring = equipped(&mut doc, "Ring 1").expect("ring");
    assert_eq!(ring.base.map(|b| b.id.as_str()), Some("Metadata/Items/Rings/FourRing13c"));
}

/// "imports character runes into their Chakra slot".
#[test]
fn imports_character_runes() {
    let doc = import_item(&json!({ "inventoryId": "Chakra", "x": 2, "baseType": "Desert Rune" }));
    assert_eq!(rune(&doc, "Body Armour Rune #2").as_deref(), Some("Desert Rune"));
    let doc = import_item(&json!({ "inventoryId": "Chakra", "x": 0, "baseType": "Not A Rune" }));
    assert_eq!(rune(&doc, "Helmet Rune #1"), None);
}

/// "imports item socketed jewels using jewel socket order instead of raw socket index".
#[test]
fn imports_socketed_jewels_by_jewel_socket_order() {
    let mut gloves = import_item_json("Linen Wraps", "Gloves", "test-import-gloves");
    gloves["sockets"] = json!([{ "type": "rune" }, { "type": "jewel" }]);
    gloves["socketedItems"] = json!([
        { "baseType": "Greater Rune of Nobility" },
        { "id": "test-import-jewel", "frameType": 2, "name": "Vivid Ornament", "typeLine": "Sapphire", "baseType": "Sapphire",
          "inventoryId": "PassiveJewels", "ilvl": 10, "properties": [], "socket": 1 },
    ]);
    let mut doc = import_item(&gloves);
    let jewel = equipped(&mut doc, "Gloves Jewel Socket 1").expect("socketed jewel");
    assert_eq!(jewel.unique_id.as_deref(), Some("test-import-jewel"));
    assert!(equipped(&mut doc, "Gloves Jewel Socket 2").is_none());
    let gloves = equipped(&mut doc, "Gloves").unwrap();
    assert_eq!(gloves.runes, ["Greater Rune of Nobility"]);
}

/// "uses unique database and rune levels when importing unique items from account data".
#[test]
fn uses_unique_database_and_rune_levels() {
    let mut body = import_item_json("Rusted Cuirass", "BodyArmour", "test-import-bramblejack");
    body["frameType"] = json!(3);
    body["name"] = json!("Bramblejack");
    body["requirements"] = json!([{ "name": "Level", "values": [["22", 0]] }]);
    let mut doc = import_item(&body);
    let item = equipped(&mut doc, "Body Armour").unwrap();
    assert_eq!(item.name, "Bramblejack, Rusted Cuirass");
    assert_eq!(item.requirements.level.unwrap_or(0.0), 0.0);

    body["sockets"] = json!([{ "type": "rune" }]);
    body["socketedItems"] = json!([{ "baseType": "Legacy of Blackbraid" }]);
    let mut doc = import_item(&body);
    assert_eq!(equipped(&mut doc, "Body Armour").unwrap().requirements.level, Some(65.0));
}

/// "imports scaled Darkness Enthroned augments from account data without rescaling them".
#[test]
fn keeps_scaled_augment_lines() {
    let mut belt = import_item_json("Fine Belt", "Belt", "test-import-darkness-enthroned");
    belt["frameType"] = json!(3);
    belt["name"] = json!("Darkness Enthroned");
    belt["sockets"] = json!([{ "type": "rune" }, { "type": "rune" }]);
    belt["socketedItems"] = json!([{ "baseType": "Rune of the Blossom" }, { "baseType": "Fox Idol" }]);
    belt["runeMods"] = json!([
        "+83 to Spirit",
        "Idols socketed in this item gain the benefits of their Bonded modifiers",
        "-1 to Spirit per 2 Levels",
        "Bonded: +8% to Quality of all Skills",
    ]);
    belt["explicitMods"] = json!([
        "This item gains bonuses from Socketed Items as though it was a Body Armour",
        "66% increased effect of Socketed Augment Items",
    ]);
    let mut doc = import_item(&belt);
    let item = equipped(&mut doc, "Belt").unwrap();
    assert_eq!(item.runes, ["Rune of the Blossom", "Fox Idol"]);
    for line in ["+83 to Spirit", "-1 to Spirit per 2 Levels", "Bonded: +8% to Quality of all Skills"] {
        assert!(item.raw.contains(line), "{line} missing from\n{}", item.raw);
    }
}

/// "imports Split Personality alternate class start from character JSON".
#[test]
fn imports_split_personality_alternate_class_start() {
    let mut build = new_build();
    let (socket, templar_start, hashes) = {
        let spec = build.spec();
        let socket = spec.nodes.get(&60735).expect("socket node");
        assert!(spec.nodes.contains_key(&13855));
        assert!(!spec.tree.class_name_map.contains_key("Templar"));
        let mut hashes = vec![60735, 13855];
        hashes.extend(socket.path.iter().flatten().copied());
        (60735, spec.tree.class_start_node_name_map["Templar"], hashes)
    };
    let character = json!({
        "name": "Split Import Test", "class": "Witch2", "league": "Test", "level": 90,
        "jewels": [{
            "id": "split-personality-test", "frameType": 3, "name": "Split Personality", "typeLine": "Ruby",
            "inventoryId": "PassiveJewels", "x": 4, "ilvl": 84, "properties": [],
            "explicitMods": ["Can Allocate Passive Skills from the Templar's starting point"],
        }],
        "passives": { "hashes": hashes, "specialisations": {}, "skill_overrides": {}, "jewel_data": {}, "quest_stats": [] },
    });
    import_passive_tree_and_jewels(&mut build, &character, &ImportOptions::default());
    let spec = build.spec();
    let item_id = spec.jewels.get(&socket).copied().expect("jewel socketed");
    let raw = &build.doc.items.items.iter().find(|e| e.id == Some(item_id as f64)).unwrap().raw;
    assert!(raw.contains("Split Personality"));
    assert_eq!(spec.nodes[&templar_start].path_dist, 0);
    assert!(spec.nodes[&13855].alloc);
    assert!(spec.nodes[&13855].connected_to_start);
    assert_eq!(build.doc.build.character_level, 90.0);
    assert!(!build.doc.build.character_level_auto_mode);
    assert_eq!(build.doc.config.input("resistancePenalty"), Some(&ConfigValue::Num(-60.0)));
}

/// "clears character runes when replacing imported equipment", plus the item replacement
/// by unique id.
#[test]
fn replacing_equipment_clears_runes_and_old_items() {
    let mut build = new_build();
    build.doc.items.item_sets.get_mut(&build.doc.items.active_item_set_id).unwrap().rune_slots.push(("Helmet Rune #1".into(), "Desert Rune".into()));
    let options = ImportOptions { clear_skills: false, ..ImportOptions::default() };
    import_items_and_skills(&mut build, &payload(vec![import_item_json("Wrapped Cap", "Helm", "helmet")], vec![]), &options);
    assert_eq!(rune(&build.doc, "Helmet Rune #1").as_deref(), Some("None"));
    assert_eq!(build.doc.items.items.len(), 1);
    import_items_and_skills(&mut build, &payload(vec![import_item_json("Linen Wraps", "Gloves", "gloves")], vec![]), &options);
    assert_eq!(build.doc.items.items.len(), 1, "the old helmet is deleted");
    assert_eq!(build.doc.build.character_level, f64::from(LEVEL));
}

/// "preserves full DPS state and manually disabled gems when reimporting items and skills",
/// through the build: the restored state survives the rebuild.
#[test]
fn reimport_preserves_group_state() {
    let mut build = new_build();
    let mut effigy = gem_entry(false, "Dark Effigy", 1);
    effigy["socketedItems"] = json!([gem_entry(true, "Controlled Destruction", 1)]);
    let options = ImportOptions { clear_items: false, ..ImportOptions::default() };
    import_items_and_skills(&mut build, &payload(vec![], vec![effigy.clone()]), &options);
    assert_eq!(build.doc.build.main_socket_group, 1.0);
    {
        let groups = &mut build.doc.skills.active_mut().socket_groups;
        groups[0].include_in_full_dps = Some(true);
        groups[0].main_active_skill = Some(2.0);
        groups[0].gem_list[1].enabled = false;
    }
    build.reload();

    effigy["properties"][0]["values"][0][0] = json!("2");
    import_items_and_skills(&mut build, &payload(vec![import_item_json("Wrapped Cap", "Helm", "helmet")], vec![effigy]), &options);
    let group = &build.doc.skills.active().socket_groups[0];
    assert_eq!(group.include_in_full_dps, Some(true));
    assert_eq!(group.main_active_skill, Some(2.0));
    assert_eq!(group.gem_list[0].level, Some(2.0));
    assert!(!group.gem_list[1].enabled);
    let live = build.calc.skills_tab.borrow();
    assert_eq!(live.socket_group_list.len(), 1);
}

/// "resolves imported default attack variants from equipment": the equipped weapons are
/// read back from the imported items.
#[test]
fn default_attack_follows_imported_weapons() {
    let mut build = new_build();
    let equipment = vec![import_item_json("Wooden Club", "Weapon", "main-hand"), import_item_json("Wooden Club", "Offhand", "off-hand")];
    let mut skill = gem_entry(false, "Mace Strike", 1);
    skill["socketedItems"] = json!([gem_entry(true, "Minion Pact I", 1)]);
    import_items_and_skills(&mut build, &payload(equipment, vec![skill]), &ImportOptions::default());
    let group = &build.doc.skills.active().socket_groups[0];
    assert_eq!(group.gem_list[0].gem_id.as_deref(), Some("Metadata/Items/Gems/SkillGemPlayerDefaultMaceMace"));
    assert_eq!(group.gem_list[1].name_spec, "Minion Pact I");
}

/// The ImportTab's character import is undoable in the Items and Skills tabs: it records an
/// undo state for each (`itemsTab:AddUndoState()`, `skillsTab:AddUndoState()`), which the
/// build screen hands to the tabs after the frame.
#[test]
fn character_import_is_undoable_in_the_items_and_skills_tabs() {
    let mut build = new_build();
    let mut items_tab = crate::tabs::items::ItemsTab::new();
    let mut skills_tab = crate::tabs::skills::SkillsTab::default();
    let mut character = payload(vec![import_item_json("Wrapped Cap", "Helm", "helmet")], vec![gem_entry(false, "Mace Strike", 5)]);
    character["passives"] = json!({ "hashes": [], "specialisations": {}, "skill_overrides": {}, "jewel_data": {}, "quest_stats": [] });
    let mut undo = crate::tabs::outside_undo::OutsideUndo::default();
    crate::tabs::import::character_ui::import_pasted_character(&mut build, &character, &mut undo).expect("import");
    assert_eq!(build.doc.items.items.len(), 1);
    assert_eq!(build.calc.socket_groups().len(), 1);
    assert_eq!((undo.items.len(), undo.skills.len()), (2, 1), "the tree import edits the jewels too");

    items_tab.record_outside_undo(undo.items);
    skills_tab.record_outside_undo(undo.skills, &build);
    items_tab.step_history(&mut build, true);
    items_tab.step_history(&mut build, true);
    assert!(build.doc.items.items.is_empty(), "the items are undone");
    assert!(skills_tab.step_history(&mut build, true));
    assert!(build.calc.socket_groups().is_empty(), "the skills are undone");
    assert!(skills_tab.step_history(&mut build, false));
    assert_eq!(build.calc.socket_groups().len(), 1, "and redone");
}

/// "downlevels item-granted skills to meet attribute requirements": a level 19 Discipline
/// from a sceptre keeps its source level and drops to the level the attributes allow.
#[test]
fn downlevels_item_granted_skills_to_meet_attribute_requirements() {
    use pob_calc::calcs::build_output;
    use pob_calc::model::Mode;

    let mut build = new_build();
    let mut sceptre = import_item_json("Stoic Sceptre", "Offhand", "sceptre");
    sceptre["explicitMods"] = json!(["Grants Skill: Level 19 Discipline"]);
    let mut character = payload(vec![sceptre], vec![gem_entry(false, "Discipline", 19)]);
    character["level"] = json!(94);
    let attributes = build_output(&build.calc, Mode::Main).player.output();
    let (str, int) = (attributes.borrow().num("Str"), attributes.borrow().num("Int"));
    import_items_and_skills(&mut build, &character, &ImportOptions::default());
    let calc = build.calc.clone();
    calc.config.mod_list.add_mod(pob_core::Mod::new("Str", pob_core::ModType::Base, 98.0 - str));
    calc.config.mod_list.add_mod(pob_core::Mod::new("Int", pob_core::ModType::Base, 107.0 - int));
    build_output(&calc, Mode::Main);
    let group = calc.socket_groups()[0].clone();
    let gem = group.borrow().gem_list[0].clone();
    let gem = gem.borrow();
    assert_eq!((gem.source_level, gem.level), (Some(19.0), 18.0));
}
