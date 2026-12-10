//! TestImportReimport_spec: what a skills reimport keeps, and how imported skills join the
//! groups the calculation generates. Checked on the live socket groups after the reload.

use std::collections::BTreeMap;

use pob_calc::model::GroupRef;
use serde_json::{Value as Json, json};

use super::doc_items::DocItems;
use super::*;

fn new_build() -> BuildState {
    BuildState::new_build(None, 0.0).expect("new build")
}

/// `makeImportItem`.
fn item(type_line: &str, inventory_id: &str, id: &str) -> Json {
    json!({ "id": id, "frameType": 0, "name": "", "typeLine": type_line, "inventoryId": inventory_id, "ilvl": 10, "properties": [] })
}

/// `makeGemEntry`.
fn gem(support: bool, type_line: &str, level: u32, socketed: &[Json]) -> Json {
    json!({
        "support": support,
        "typeLine": type_line,
        "properties": [{ "name": "Level", "values": [[level.to_string(), 0]] }, { "name": "Quality", "values": [["+0%", 0]] }],
        "socketedItems": socketed,
    })
}

fn payload(level: u32, equipment: Vec<Json>, skills: Vec<Json>) -> Json {
    json!({ "level": level, "equipment": equipment, "skills": skills })
}

fn options(clear_items: bool) -> ImportOptions {
    ImportOptions { clear_items, clear_skills: true, ..ImportOptions::default() }
}

fn live_groups(build: &BuildState) -> Vec<GroupRef> {
    build.calc.skills_tab.borrow().socket_group_list.clone()
}

/// The live groups whose first gem is `name`.
fn groups_of(build: &BuildState, name: &str) -> Vec<GroupRef> {
    live_groups(build).into_iter().filter(|g| g.borrow().gem_list.first().is_some_and(|gem| gem.borrow().name_spec == name)).collect()
}

fn is_equipped(build: &mut BuildState, slot: &str) -> bool {
    let mut jewels = BTreeMap::new();
    DocItems { doc: &mut build.doc, tree_jewels: &mut jewels }.equipped(slot).is_some()
}

/// "preserves full DPS state and disabled gems when reimporting with deleted equipment".
#[test]
fn reimport_with_deleted_equipment_preserves_group_state() {
    let mut build = new_build();
    let effigy = |level| gem(false, "Dark Effigy", level, &[gem(true, "Controlled Destruction", 1, &[])]);
    import_items_and_skills(&mut build, &payload(12, vec![], vec![effigy(1)]), &options(false));
    {
        let group = &mut build.doc.skills.active_mut().socket_groups[0];
        group.include_in_full_dps = Some(true);
        group.main_active_skill = Some(2.0);
        group.gem_list[1].enabled = false;
    }
    build.reload();

    import_items_and_skills(&mut build, &payload(12, vec![item("Wrapped Cap", "Helm", "helmet")], vec![effigy(2)]), &options(true));
    let group = live_groups(&build)[0].clone();
    let group = group.borrow();
    assert!(group.include_in_full_dps);
    assert_eq!(group.main_active_skill, Some(2.0));
    assert_eq!(group.gem_list[0].borrow().level, 2.0);
    assert!(!group.gem_list[1].borrow().enabled);
}

/// `assertReimportPreservesSkillSubstate`: a gem's per-skill selection set before a reimport
/// is still set after it.
fn assert_reimport_keeps(equipment: Json, name: &str, set: impl Fn(&mut pob_build::skills::GemInstance, &str), check: impl Fn(&pob_calc::model::GemInstance, &str)) {
    let mut build = new_build();
    import_items_and_skills(&mut build, &payload(12, vec![], vec![gem(false, name, 20, &[])]), &options(false));
    let effect = {
        let gem = &mut build.doc.skills.active_mut().socket_groups[0].gem_list[0];
        let effect = gem.skill_id.clone().expect("granted effect");
        set(gem, &effect);
        effect
    };
    build.reload();

    import_items_and_skills(&mut build, &payload(12, vec![equipment], vec![gem(false, name, 20, &[])]), &options(false));
    let groups = groups_of(&build, name);
    assert_eq!(groups.len(), 1, "{name}");
    let gem = groups[0].borrow().gem_list[0].clone();
    check(&gem.borrow(), &effect);
}

/// "preserves skill part selection when reimporting items and skills".
#[test]
fn reimport_keeps_skill_part() {
    assert_reimport_keeps(
        item("Twig Focus", "Offhand", "focus"),
        "Dark Effigy",
        |gem, _| (gem.skill_part, gem.skill_part_calcs) = (Some(2.0), Some(2.0)),
        |gem, _| assert_eq!((gem.skill_part, gem.skill_part_calcs), (Some(2.0), Some(2.0))),
    );
}

/// "preserves stage count when reimporting items and skills".
#[test]
fn reimport_keeps_stage_count() {
    assert_reimport_keeps(
        item("Withered Wand", "Weapon", "wand"),
        "Flameblast",
        |gem, _| (gem.skill_stage_count, gem.skill_stage_count_calcs) = (Some(8.0), Some(8.0)),
        |gem, _| assert_eq!((gem.skill_stage_count, gem.skill_stage_count_calcs), (Some(8.0), Some(8.0))),
    );
}

/// "preserves minion skill when reimporting items and skills".
#[test]
fn reimport_keeps_minion_skill() {
    assert_reimport_keeps(
        item("Linen Wraps", "Gloves", "gloves"),
        "Skeletal Sniper",
        |gem, _| (gem.skill_minion_skill, gem.skill_minion_skill_calcs) = (Some(2.0), Some(2.0)),
        |gem, _| assert_eq!((gem.skill_minion_skill, gem.skill_minion_skill_calcs), (Some(2.0), Some(2.0))),
    );
}

/// "preserves minion skill stat set when reimporting items and skills".
#[test]
fn reimport_keeps_minion_skill_stat_set() {
    assert_reimport_keeps(
        item("Linen Wraps", "Gloves", "gloves"),
        "Skeletal Sniper",
        |gem, effect| {
            (gem.skill_minion_skill, gem.skill_minion_skill_calcs) = (Some(2.0), Some(2.0));
            gem.skill_minion_skill_stat_set_index_lookup = Some(BTreeMap::from([(effect.to_string(), vec![(2.0, 3.0)])]));
            gem.skill_minion_skill_stat_set_index_lookup_calcs = Some(BTreeMap::from([(effect.to_string(), vec![(2.0, 2.0)])]));
        },
        |gem, effect| {
            assert_eq!((gem.skill_minion_skill, gem.skill_minion_skill_calcs), (Some(2.0), Some(2.0)));
            let lookup = |table: &Option<BTreeMap<String, BTreeMap<usize, f64>>>| table.as_ref().and_then(|t| t.get(effect)).and_then(|t| t.get(&2)).copied();
            assert_eq!(lookup(&gem.skill_minion_skill_stat_set_index_lookup), Some(3.0));
            assert_eq!(lookup(&gem.skill_minion_skill_stat_set_index_lookup_calcs), Some(2.0));
        },
    );
}

/// "preserves active skill stat set when reimporting items and skills".
#[test]
fn reimport_keeps_active_skill_stat_set() {
    assert_reimport_keeps(
        item("Linen Wraps", "Gloves", "gloves"),
        "Fireball",
        |gem, effect| {
            gem.stat_set = Some(BTreeMap::from([(effect.to_string(), 3.0)]));
            gem.stat_set_calcs = Some(BTreeMap::from([(effect.to_string(), 2.0)]));
        },
        |gem, effect| {
            assert_eq!(gem.stat_set.as_ref().and_then(|s| s.get(effect)).copied(), Some(3.0));
            assert_eq!(gem.stat_set_calcs.as_ref().and_then(|s| s.get(effect)).copied(), Some(2.0));
        },
    );
}

/// "keeps an imported shield equipped with Bringer of Rain and a two-handed mace".
#[test]
fn bringer_of_rain_keeps_the_shield_and_two_handed_mace() {
    let mut build = new_build();
    let mut helmet = item("Decorated Helm", "Helm", "test-import-bringer-of-rain");
    helmet["frameType"] = json!(3);
    helmet["name"] = json!("The Bringer of Rain");
    helmet["explicitMods"] = json!(["You can wield Two-Handed Axes, Maces and Swords in one hand"]);
    let mut mace_strike = gem(false, "Mace Strike", 20, &[]);
    mace_strike["weaponRequirements"] = json!([{ "name": "", "values": [["[Mace|Two Hand Mace]", 0]] }]);
    let equipment = vec![item("Glacial Fortress", "Offhand2", "test-import-shield"), item("Ironwood Greathammer", "Weapon2", "test-import-two-handed-mace"), helmet];
    import_items_and_skills(&mut build, &payload(12, equipment, vec![mace_strike]), &options(true));
    assert!(is_equipped(&mut build, "Weapon 1 Swap"));
    assert!(is_equipped(&mut build, "Weapon 2 Swap"));
    let gem = &build.doc.skills.active().socket_groups[0].gem_list[0];
    assert_eq!(gem.gem_id.as_deref(), Some("Metadata/Items/Gems/SkillGemPlayerDefault2HMace"));
}

/// "imports level-one Spear Throw entries into auto-levelled default attack groups".
#[test]
fn spear_throw_entries_join_the_default_attack_groups() {
    let mut build = new_build();
    let spear = |type_line, slot, id| {
        let mut spear = item(type_line, slot, id);
        spear["grantedSkills"] = json!([{ "name": "Grants Skill", "values": [["Spear Throw", 25]] }]);
        spear
    };
    let skills = vec![gem(false, "Spear Throw", 1, &[gem(true, "Minion Pact I", 1, &[])]), gem(false, "Spear Throw", 1, &[])];
    let payload = payload(90, vec![spear("Soaring Spear", "Weapon", "spear-1"), spear("Grand Spear", "Weapon2", "spear-2")], skills);
    for pass in 1..=2 {
        import_items_and_skills(&mut build, &payload, &options(false));
        let groups: Vec<GroupRef> = live_groups(&build).into_iter().filter(|g| g.borrow().gem_list[0].borrow().skill_id.as_deref() == Some("SpearThrowPlayer")).collect();
        assert_eq!(groups.len(), 2, "pass {pass}");
        let supports: usize = groups.iter().map(|g| g.borrow().gem_list.len() - 1).sum();
        assert_eq!(supports, 1, "pass {pass}");
        let mut slots = Vec::new();
        for group in &groups {
            let group = group.borrow();
            assert_eq!(group.source.as_deref(), Some("Default Attack"), "pass {pass}");
            assert_eq!(group.gem_list[0].borrow().level, 20.0, "pass {pass}");
            slots.push(group.slot.clone().unwrap_or_default());
        }
        slots.sort();
        assert_eq!(slots, ["Weapon 1", "Weapon 1 Swap"], "pass {pass}");
    }
}

/// "assigns imported skills to their only valid weapon set immediately".
#[test]
fn imported_skills_take_their_only_valid_weapon_set() {
    let mut build = new_build();
    let skills = vec![gem(false, "Mirage Archer", 20, &[gem(false, "Ice Shot", 20, &[])])];
    import_items_and_skills(&mut build, &payload(12, vec![item("Crude Bow", "Weapon", "test-import-bow")], skills), &options(true));
    let group = live_groups(&build)[0].clone();
    let group = group.borrow();
    assert!(group.set1);
    assert!(!group.set2);
}

/// "attaches imported item-granted skills to their generated source group".
#[test]
fn item_granted_skills_join_their_source_group() {
    let mut build = new_build();
    let mut sceptre = item("Stoic Sceptre", "Offhand", "sceptre");
    sceptre["explicitMods"] = json!(["Grants Skill: Level 20 Azmerian Wolf"]);
    let skills = vec![gem(false, "Azmerian Wolf", 20, &[gem(true, "Feeding Frenzy II", 1, &[])])];
    import_items_and_skills(&mut build, &payload(12, vec![sceptre], skills), &options(true));
    let wolves = groups_of(&build, "Azmerian Wolf");
    assert_eq!(wolves.len(), 1);
    let group = wolves[0].borrow();
    assert_eq!(group.slot.as_deref(), Some("Weapon 2"));
    assert!(group.source_item.is_some());
    assert!(group.gem_list[0].borrow().from_item);
    assert_eq!(group.gem_list[1].borrow().name_spec, "Feeding Frenzy II");
}

/// "attaches imported auto-levelled tree skills to their generated source group".
#[test]
fn tree_granted_skills_join_their_source_group() {
    const WILD_PROTECTOR: pob_tree::NodeId = 62743;
    let mut build = new_build();
    build.doc.build.character_level = 94.0;
    {
        let mut spec = build.spec_mut();
        let ascendancy = &spec.tree.ascend_name_map["Spirit Walker"];
        let (class_id, ascend_class_id) = (ascendancy.class_id, ascendancy.ascend_class_id);
        spec.select_class(class_id);
        spec.select_ascend_class(ascend_class_id);
        spec.alloc_node(WILD_PROTECTOR, None);
        assert!(spec.is_allocated(WILD_PROTECTOR));
    }
    build.rebuild();
    let skills = vec![gem(false, "Wild Protector", 20, &[gem(true, "Feeding Frenzy II", 1, &[])])];
    import_items_and_skills(&mut build, &payload(94, vec![], skills), &options(true));
    let protectors = groups_of(&build, "Wild Protector");
    assert_eq!(protectors.len(), 1);
    let group = protectors[0].borrow();
    assert_eq!(group.source_node, Some(WILD_PROTECTOR));
    assert!(group.gem_list[0].borrow().from_tree);
    assert_eq!(group.gem_list[0].borrow().level, 20.0);
    assert_eq!(group.gem_list[1].borrow().name_spec, "Feeding Frenzy II");
}
