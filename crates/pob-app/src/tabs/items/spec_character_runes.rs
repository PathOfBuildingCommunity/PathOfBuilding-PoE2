//! Busted spec ports: `TestMartialArtistRunes` of `spec/System/TestItemsTab_spec.lua`
//! (character rune slots granted by "Can tattoo runes onto your body").

use pob_build::BuildDocument;
use pob_calc::model::Override;
use pob_core::{Table, Value};
use pob_oracle::Oracle;

use super::actions::Action;
use super::db::item_context;
use super::env_flags;
use super::model::Model;
use super::runes::{RuneOption, character_slot_runes};
use super::sets::selected_rune;
use super::slots::RUNE_SLOTS;
use super::slots_ui::rune_tooltip_lines;
use super::spec_items_tab::Harness;
use super::tooltip::TipContext;
use super::tooltip_ui::TooltipCache;
use crate::stats::stat_rows;
use crate::tabs::calcs::breakdown::sidebar::sidebar_sections;

const LUA_RUNES_ON_CHARACTER: &str = r#"
newBuild()
build.configTab.input.customMods = "Can tattoo runes onto your body, gaining"
build.configTab:BuildModList()
build.buildFlag = true
runCallback("OnFrame")
return build:SaveDB("x")
"#;
const HELMET: &str = "Helmet Rune #1";
const BOOTS: &str = "Boots Rune #1";

#[test]
fn creates_the_expected_character_rune_slots() {
    let names: Vec<&str> = RUNE_SLOTS.iter().map(|(name, _, _)| *name).collect();
    assert_eq!(names, ["Helmet Rune #1", "Body Armour Rune #1", "Body Armour Rune #2", "Gloves Rune #1", "Boots Rune #1"]);
}

#[test]
fn only_lists_global_runes_that_can_be_socketed_in_chakra_slots() {
    let list = character_slot_runes("helmet");
    assert_eq!(list[0].label, "None");
    assert!(list.len() > 1);
    for rune in &list[1..] {
        assert!(rune.can_socket_in_chakra_slots, "{}", rune.name);
        assert!(!rune.mod_lines.is_empty(), "{}", rune.name);
    }
}

#[test]
fn applies_a_global_armour_runes_mods_to_the_character() {
    let mut h = runes_on_character();
    let base = fire_res(&h);
    select_rune(&mut h, HELMET, "Desert Rune");
    assert_eq!(fire_res(&h), base + 14.0);
}

#[test]
fn shows_character_rune_attributes_in_the_sidebar_breakdown() {
    let mut h = runes_on_character();
    select_rune(&mut h, BOOTS, "Lesser Resolve Rune");
    let (rows, _) = stat_rows(&h.build.stats, &h.settings.number_format);
    let line = rows.iter().filter_map(|r| r.breakdown.as_ref()).find(|b| b.key.as_deref() == Some("Int")).expect("an Int line");
    let env = h.build.env.as_ref().expect("calculated");
    assert!(!sidebar_sections(line, env).is_empty());
}

/// `calcFunc({ repSlotName, repRune })` for a Desert Rune hovered in the helmet slot.
const LUA_HOVERED_RUNE: &str = r#"
newBuild()
build.configTab.input.customMods = "Can tattoo runes onto your body, gaining"
build.configTab:BuildModList()
build.buildFlag = true
runCallback("OnFrame")
local slot = build.itemsTab.runeSlots["Helmet Rune #1"]
slot:SelByValue("Desert Rune", "name")
local rune = slot:GetSelValue()
slot:SelByValue("None", "name")
return build.calcsTab:GetMiscCalculator()({ repSlotName = "Helmet Rune #1", repRune = rune }).FireResistTotal
"#;

#[test]
fn calculates_a_hovered_character_rune_without_treating_it_as_an_item() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.eval_json(LUA_HOVERED_RUNE).expect("Lua hover calc");
    let h = runes_on_character();
    let over = Override { rep_slot_name: Some(HELMET.into()), rep_rune: Some(rune("Desert Rune").choice()), ..Default::default() };
    let output = h.build.compare(&over).expect("the hovered rune calculates");
    assert_eq!(num(&output, "FireResistTotal"), lua.as_f64().unwrap());
}

#[test]
fn caches_hovered_rune_calculations_until_the_build_changes() {
    let mut h = runes_on_character();
    let ctx = item_context(&h.settings);
    let model = Model::load(&ctx, &h.build.doc.items);
    let flags = env_flags(&h.build);
    let views = model.slot_views(&h.build.doc.items, &flags, Some(&h.build.spec()));
    let desert = rune("Desert Rune");
    let key = ("character_rune", HELMET, &desert.name, true);
    let mut tips = TooltipCache::default();
    let mut calcs = 0;
    for bump in [false, false, true] {
        if bump {
            h.build.revision += 1;
        }
        let cx = TipContext {
            build: &h.build,
            settings: &h.settings,
            item_ctx: &ctx,
            model: &model,
            views: &views,
            flags,
            show_stat_differences: true,
            in_items_tab: true,
            shift: false,
        };
        tips.lines(&cx, key, || {
            calcs += 1;
            rune_tooltip_lines(&cx, HELMET, desert, true)
        });
    }
    assert_eq!(calcs, 2);
}

#[test]
fn selecting_none_applies_no_rune_mods() {
    let mut h = runes_on_character();
    let base = fire_res(&h);
    select_rune(&mut h, HELMET, "Desert Rune");
    assert_eq!(fire_res(&h), base + 14.0);
    select_rune(&mut h, HELMET, "None");
    assert_eq!(fire_res(&h), base);
}

#[test]
fn stacks_runes_from_independent_character_slots() {
    let mut h = runes_on_character();
    let base = fire_res(&h);
    select_rune(&mut h, HELMET, "Desert Rune");
    select_rune(&mut h, BOOTS, "Desert Rune");
    assert_eq!(fire_res(&h), base + 28.0);
}

#[test]
fn restores_rune_selections_with_undo_and_redo() {
    let mut h = runes_on_character();
    select_rune(&mut h, HELMET, "Desert Rune");
    assert_eq!(active_rune(&h, HELMET), "Desert Rune");
    h.apply(vec![Action::Undo]);
    assert_eq!(active_rune(&h, HELMET), "None");
    h.apply(vec![Action::Redo]);
    assert_eq!(active_rune(&h, HELMET), "Desert Rune");
}

#[test]
fn keeps_rune_selections_with_their_item_set() {
    let mut h = runes_on_character();
    select_rune(&mut h, HELMET, "Desert Rune");
    h.apply(vec![Action::NewSet("Second".into())]);
    let second = h.items().active_item_set_id;
    assert_eq!(active_rune(&h, HELMET), "None");
    select_rune(&mut h, HELMET, "Glacial Rune");
    h.apply(vec![Action::SetActiveSet(1)]);
    assert_eq!(active_rune(&h, HELMET), "Desert Rune");
    h.apply(vec![Action::SetActiveSet(second)]);
    assert_eq!(active_rune(&h, HELMET), "Glacial Rune");
}

#[test]
fn saves_and_loads_character_rune_selections() {
    let mut h = runes_on_character();
    select_rune(&mut h, HELMET, "Desert Rune");
    let loaded = BuildDocument::load(&h.build.doc.save()).expect("the save loads");
    let set = loaded.items.active_item_set().expect("an active set");
    assert_eq!(selected_rune(set, HELMET), "Desert Rune");
}

#[test]
fn sets_the_socket_runes_on_character_flag_when_granted_by_a_mod() {
    assert!(!env_flags(&Harness::new().build).socket_runes_on_character);
    assert!(env_flags(&runes_on_character().build).socket_runes_on_character);
}

#[test]
fn warns_when_a_limited_rune_exceeds_its_augment_limit() {
    let mut h = runes_on_character();
    select_rune(&mut h, "Body Armour Rune #1", "Craiceann's Rune of Warding");
    select_rune(&mut h, "Body Armour Rune #2", "Craiceann's Rune of Warding");
    assert_eq!(warnings(&h).first().map(String::as_str), Some("You are exceeding augment limit with: Craiceann's Rune of Warding"));
}

#[test]
fn groups_runes_that_share_a_named_augment_limit() {
    let mut h = runes_on_character();
    select_rune(&mut h, HELMET, "Legacy of Elevore");
    select_rune(&mut h, "Body Armour Rune #1", "Legacy of Bramblejack");
    assert_eq!(warnings(&h).first().map(String::as_str), Some("You are exceeding augment limit with: Legacy of Bramblejack, Legacy of Elevore"));
}

#[test]
fn does_not_group_unrelated_individually_limited_runes() {
    let mut h = runes_on_character();
    select_rune(&mut h, BOOTS, "Farrul's Rune of Grace");
    select_rune(&mut h, "Body Armour Rune #1", "Craiceann's Rune of Warding");
    assert!(warnings(&h).is_empty(), "{:?}", warnings(&h));
}

/// A new build whose custom modifiers grant the character rune slots, made in Lua.
fn runes_on_character() -> Harness {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let xml = oracle.eval_json(LUA_RUNES_ON_CHARACTER).expect("Lua build");
    let h = Harness::from_doc(BuildDocument::load(xml.as_str().unwrap()).unwrap());
    assert!(env_flags(&h.build).socket_runes_on_character, "the custom mod grants the rune slots");
    h
}

fn select_rune(h: &mut Harness, slot: &str, rune: &str) {
    h.apply(vec![Action::SetRune { slot: slot.into(), rune: rune.into() }]);
}

fn active_rune(h: &Harness, slot: &str) -> String {
    selected_rune(h.items().active_item_set().expect("an active set"), slot).to_string()
}

fn fire_res(h: &Harness) -> f64 {
    num(&h.build.stats.player.output, "FireResistTotal")
}

fn warnings(h: &Harness) -> Vec<String> {
    stat_rows(&h.build.stats, &h.settings.number_format).1
}

/// The helmet rune slot's entry for the rune.
fn rune(name: &str) -> &'static RuneOption {
    character_slot_runes("helmet").into_iter().find(|r| r.name == name).expect("a helmet slot rune")
}

fn num(output: &Table, key: &str) -> f64 {
    output.get(key).and_then(Value::as_num).unwrap_or_else(|| panic!("{key} in the output"))
}
