//! `spec/System/TestSkillsTab_spec.lua` and `spec/System/TestGemSelectControl_spec.lua`:
//! skill set edits at the document, tab and service level, removed granted-skill groups,
//! weapon-set rules, the gem note tooltip hint and the gem field's cancel paths.

use eframe::egui::{self, Context, Event, Pos2, RawInput, Rect, vec2};
use pob_build::BuildDocument;
use pob_build::skills::{GemInstance as DocGem, RemovedKey, SkillsTab as DocSkills, SocketGroup as DocGroup};
use pob_calc::model::{GemInstance, GroupRef, SocketGroup};

use super::SkillsTab;
use super::context::{tooltip_context, tooltip_gem};
use super::edit::{self, GroupEdit, group_at, is_generated_source_gem};
use super::gem_search::{GemFilter, build_list, populate};
use super::gem_select::{GemSelect, SelectEvent, sync_selection};
use super::gem_sort::{SortCache, SortSettings};
use super::gem_tooltip::{TipOptions, gem_tooltip};
use super::group_detail::weapon_set_validity;
use super::sets::{self, SetAction};
use super::tooltip::TipLine;
use pob_engine::weapon_sets::is_locked;
use crate::build::state::BuildState;
use crate::settings::Settings;

fn new_build() -> BuildState {
    BuildState::new_build(Some(90.0), 0.0).expect("new build")
}

/// A build with one pasted group, and the tab showing it.
fn build_with(text: &str) -> (BuildState, SkillsTab, GroupRef) {
    let mut build = new_build();
    let mut tab = SkillsTab::default();
    tab.paste(&mut build, text);
    let group = tab.display.and_then(|i| group_at(&build, i)).expect("pasted group");
    (build, tab, group)
}

fn tip_texts(lines: &[TipLine]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|l| match l {
            TipLine::Text { text, .. } => Some(text.clone()),
            TipLine::Separator(_) => None,
        })
        .collect()
}

fn doc_gem(name: &str, level: f64, quality: f64) -> DocGem {
    DocGem::new(name, level, quality)
}

fn doc_group(label: &str, enabled: bool, gems: Vec<DocGem>) -> DocGroup {
    DocGroup { label: Some(label.into()), enabled, set1: true, set2: true, gem_list: gems, ..Default::default() }
}

#[test]
fn only_shows_the_build_note_shortcut_when_it_is_available() {
    let build = new_build();
    let data = pob_data::global().gem("Metadata/Items/Gems/SkillGemExplosiveGrenade").expect("Explosive Grenade");
    let gem = GemInstance { gem_data: Some(data), level: 20.0, quality: 0.0, enabled: true, ..Default::default() };
    let tg = tooltip_gem(&gem, Some("Test note".into())).expect("tooltip gem");
    let ctx = tooltip_context(&build, &Settings::default());
    let without = tip_texts(&gem_tooltip(&ctx, &tg, TipOptions::default()).lines);
    assert!(without.iter().all(|t| !t.contains("Shift + Right-Click")), "{without:?}");
    let with = tip_texts(&gem_tooltip(&ctx, &tg, TipOptions { note: true, ..Default::default() }).lines);
    assert!(with.iter().any(|t| t.contains("Shift + Right-Click")));
    assert!(with.iter().any(|t| t.contains("Test note")));
}

/// `SkillSetStateManagement > Default values`: a new build's first skill set has its group
/// lists and id, in the document and in the live model.
#[test]
fn initializes_new_skill_sets_with_default_structure() {
    let build = new_build();
    let set = build.doc.skills.skill_sets.get(&1).expect("skill set 1");
    assert_eq!(set.id, 1);
    assert!(set.socket_groups.is_empty());
    assert!(set.removed_socket_groups.is_empty());
    let live = build.calc.skills_tab.borrow();
    assert!(live.socket_group_list.is_empty() && live.removed_socket_group_list.is_empty());
}

/// `TestSkills_spec.lua` "Test socket group pasting with corruption levels and count".
#[test]
fn socket_group_pasting_keeps_corruption_levels_and_count() {
    let cases = [("Wave of Frost 20/0  3 C+1\n Culmination I 1/0  1", 0, 3.0, 1.0), ("Culmination I 1/0  1\nWave of Frost 20/20  2 C-1", 1, 2.0, -1.0)];
    for (text, index, count, corrupt_level) in cases {
        let pasted = super::clipboard::parse_paste(text).expect("pasted group");
        assert_eq!(pasted.group.gem_list[index].borrow().count, count, "{text}: before the frame");
        let (_build, _tab, group) = build_with(text);
        let gem = group.borrow().gem_list[index].clone();
        let gem = gem.borrow();
        assert_eq!((gem.count, gem.corrupted, gem.corrupt_level), (count, true, corrupt_level), "{text}");
    }
}

#[test]
fn new_skill_set_creates_a_set_with_the_given_id() {
    let mut skills = DocSkills::new();
    assert_eq!(skills.new_skill_set(Some(2), Some("New Skill Set")), 2);
    assert_eq!(skills.skill_sets[&2].title.as_deref(), Some("New Skill Set"));
    assert_eq!(skills.skill_sets[&2].id, 2);
}

/// `NewSkillSet`, `CopySkillSet` and `RenameSkillSet` each set the build's modified flag.
#[test]
fn skill_set_edits_update_the_mod_flag() {
    let mut build = new_build();
    for action in [SetAction::New("New Skill".into()), SetAction::Copy(1, "Copied Skill".into()), SetAction::Rename(1, "Renamed".into())] {
        build.unsaved = false;
        sets::apply(&mut build, action);
        assert!(build.unsaved);
    }
}

#[test]
fn copy_skill_set_copies_under_a_new_name_and_id() {
    let mut skills = DocSkills::new();
    skills.active_mut().socket_groups = vec![doc_group("Main", true, vec![doc_gem("Fireball", 20.0, 0.0)])];
    let id = skills.copy_skill_set(1, Some("Copied Skill")).expect("copy");
    assert_eq!(id, 2, "the copy takes the next id");
    assert_eq!(skills.skill_set_order, vec![1, 2]);
    assert_eq!(skills.skill_sets[&2].title.as_deref(), Some("Copied Skill"));
    assert_eq!(skills.skill_sets[&2].socket_groups, skills.skill_sets[&1].socket_groups);

    skills.skill_sets.get_mut(&1).unwrap().socket_groups[0].gem_list[0].name_spec = "Modified".into();
    let copied = &skills.skill_sets[&2].socket_groups[0].gem_list[0];
    assert_eq!((copied.name_spec.as_str(), copied.level), ("Fireball", Some(20.0)), "the copy's gems are its own");
}

#[test]
fn rename_skill_set_renames_only_existing_sets() {
    let mut skills = DocSkills::new();
    skills.rename_skill_set(1, "Renamed Skill");
    assert_eq!(skills.skill_sets[&1].title.as_deref(), Some("Renamed Skill"));
    skills.rename_skill_set(999, "Non-existent");
    assert!(!skills.skill_sets.contains_key(&999));
}

#[test]
fn delete_skill_set_removes_the_set_and_its_order_entry() {
    let mut skills = DocSkills::new();
    skills.new_skill_set(Some(2), Some("Skill To Delete"));
    skills.delete_skill_set(2, 1);
    assert!(!skills.skill_sets.contains_key(&2));
    assert_eq!(skills.skill_set_order, vec![1]);
    skills.delete_skill_set(1, 0);
    assert!(skills.skill_set_order.is_empty(), "the tab-level delete can remove the last set");
    assert!(!skills.skill_sets.contains_key(&1));
}

#[test]
fn set_active_skill_set_falls_back_to_the_first_set() {
    let mut skills = DocSkills::new();
    skills.set_active_skill_set(Some(999));
    assert_eq!(skills.active_skill_set_id, 1);
}

/// `SkillsSetService`: each change is one undo state of the tab and switches sets as Lua does.
#[test]
fn the_skill_set_service_activates_sets_and_adds_undo_states() {
    let mut build = new_build();
    let mut tab = SkillsTab::default();
    tab.undo.reset(&build);
    let mut depth = tab.undo.depth();
    let mut step = |tab: &mut SkillsTab, build: &mut BuildState, action: SetAction, added: usize| {
        tab.apply_set(build, action);
        assert_eq!(tab.undo.depth(), depth + added);
        depth += added;
    };

    step(&mut tab, &mut build, SetAction::New("First Skill".into()), 1);
    assert_eq!(build.doc.skills.skill_sets[&2].title.as_deref(), Some("First Skill"));
    assert_eq!(build.doc.skills.active_skill_set_id, 2, "a new set becomes active");

    step(&mut tab, &mut build, SetAction::Copy(2, "Second Skill".into()), 1);
    assert_eq!(build.doc.skills.skill_set_order, vec![1, 2, 3]);
    assert_eq!(build.doc.skills.skill_sets[&3].title.as_deref(), Some("Second Skill"));
    assert_eq!(build.doc.skills.active_skill_set_id, 3, "a copy becomes active");

    step(&mut tab, &mut build, SetAction::Rename(2, "New Name".into()), 1);
    assert_eq!(build.doc.skills.skill_sets[&2].title.as_deref(), Some("New Name"));
    step(&mut tab, &mut build, SetAction::Rename(10, "Non-existent".into()), 1);
    assert!(!build.doc.skills.skill_sets.contains_key(&10));

    step(&mut tab, &mut build, SetAction::Delete(3), 1);
    assert!(!build.doc.skills.skill_sets.contains_key(&3));
    assert_eq!(build.doc.skills.skill_set_order, vec![1, 2]);
    assert_eq!(build.doc.skills.active_skill_set_id, 2, "deleting the active set activates the one before it");

    step(&mut tab, &mut build, SetAction::Delete(1), 1);
    assert_eq!(build.doc.skills.skill_set_order, vec![2]);
    step(&mut tab, &mut build, SetAction::Delete(2), 0);
    assert_eq!(build.doc.skills.skill_set_order, vec![2], "the last set cannot be deleted");
}

#[test]
fn nested_gem_data_survives_skill_set_switches() {
    let mut build = new_build();
    for name in ["Set 1", "Set 2", "Set 3"] {
        sets::apply(&mut build, SetAction::New(name.into()));
    }
    sets::apply(&mut build, SetAction::Activate(1));
    build.doc.skills.skill_sets.get_mut(&4).unwrap().socket_groups = vec![doc_group("", true, vec![doc_gem("Fireball", 20.0, 20.0)])];
    sets::apply(&mut build, SetAction::Activate(4));
    let saved = &build.doc.skills.skill_sets[&4].socket_groups[0].gem_list[0];
    assert_eq!((saved.name_spec.as_str(), saved.level, saved.quality), ("Fireball", Some(20.0), Some(20.0)));
    let live = build.calc.socket_groups().iter().find(|g| g.borrow().source.is_none()).cloned().expect("the set's group");
    let gem = live.borrow().gem_list[0].clone();
    assert_eq!((gem.borrow().level, gem.borrow().quality), (20.0, 20.0));
}

fn removed_key() -> RemovedKey {
    RemovedKey { source: "Item:Test".into(), slot: "Weapon 1".into(), skill_id: "Fireball".into() }
}

#[test]
fn copying_a_skill_set_keeps_its_groups_and_removed_groups() {
    let mut skills = DocSkills::new();
    skills.active_mut().socket_groups = vec![doc_group("Original", false, Vec::new())];
    skills.active_mut().removed_socket_groups.insert(removed_key(), doc_group("Cached", true, vec![doc_gem("Arcane Tempo I", 1.0, 0.0)]));
    let id = skills.copy_skill_set(1, Some("Copy Test")).expect("copy");
    let copy = &skills.skill_sets[&id];
    assert_eq!(copy.socket_groups[0].label.as_deref(), Some("Original"));
    assert!(!copy.socket_groups[0].enabled);
    assert_eq!(copy.removed_socket_groups[&removed_key()].label.as_deref(), Some("Cached"));
    skills.skill_sets.get_mut(&1).unwrap().removed_socket_groups.get_mut(&removed_key()).unwrap().label = Some("Changed".into());
    assert_eq!(skills.skill_sets[&id].removed_socket_groups[&removed_key()].label.as_deref(), Some("Cached"));
}

#[test]
fn undo_states_keep_their_own_removed_groups() {
    let mut build = new_build();
    build.doc.skills.active_mut().removed_socket_groups.insert(removed_key(), doc_group("Granted", true, vec![doc_gem("Fireball", 1.0, 0.0)]));
    let mut tab = SkillsTab::default();
    tab.undo.reset(&build);
    let cached = build.doc.skills.active_mut().removed_socket_groups.get_mut(&removed_key()).unwrap();
    cached.gem_list[0].level = Some(2.0);
    tab.undo.add(&build);
    build.doc.skills.active_mut().removed_socket_groups.clear();
    tab.undo.add(&build);
    assert!(tab.undo.undo(&mut build));
    assert!(tab.undo.undo(&mut build));
    let restored = &build.doc.skills.active().removed_socket_groups[&removed_key()];
    assert_eq!(restored.gem_list[0].level, Some(1.0), "the first state was not changed by later edits");
}

#[test]
fn removed_granted_skill_groups_survive_save_and_load() {
    let mut build = new_build();
    let mut group = doc_group("Cached", true, vec![doc_gem("Arcane Tempo I", 1.0, 0.0)]);
    group.set2 = false;
    build.doc.skills.active_mut().removed_socket_groups.insert(removed_key(), group);
    let reloaded = BuildDocument::load(&build.doc.save()).expect("reload");
    let restored = &reloaded.skills.active().removed_socket_groups[&removed_key()];
    assert_eq!(restored.label.as_deref(), Some("Cached"));
    assert_eq!(restored.gem_list[0].name_spec, "Arcane Tempo I");
    assert!(!restored.set2);
}

#[test]
fn generated_source_gems_cannot_be_renamed_or_deleted() {
    let gem = GemInstance { skill_id: Some("ThornsPlayer".into()), level: 1.0, enabled: true, ..Default::default() };
    let group = SocketGroup { source: Some("Thorns".into()), enabled: true, gem_list: vec![std::rc::Rc::new(std::cell::RefCell::new(gem))], ..Default::default() };
    assert!(is_generated_source_gem(&group, 0));
}

#[test]
fn weapon_set_validity_waits_for_the_first_calculation() {
    let (mut build, _tab, group) = build_with("Spark 20/0  1");
    build.env = None;
    build.weapon_sets = Default::default();
    assert_eq!(weapon_set_validity(&mut build, &group), [true, true]);
    assert!(build.weapon_sets.is_empty(), "nothing is calculated without an output");
}

/// The main calculation answers for its own weapon set; the other set is only calculated
/// once a checkbox asks for it.
#[test]
fn the_inactive_weapon_set_is_calculated_only_when_asked() {
    let (mut build, _tab, group) = build_with("Spark 20/0  1");
    let index = build.calc.skills_tab.borrow().index_of(&group).expect("group index");
    edit::set_main_group(&mut build, index);
    build.weapon_sets = Default::default();
    let (calc, env, revision) = (build.calc.clone(), build.env.clone().expect("calculated"), build.revision);
    build.weapon_sets.cache_env(&calc, Some(&env), revision);
    assert_eq!(build.weapon_sets.cached(&group), [Some(true), None]);
    assert_eq!(weapon_set_validity(&mut build, &group), [true, true]);
    assert_eq!(build.weapon_sets.cached(&group), [Some(true), Some(true)]);
}

#[test]
fn default_attacks_keep_the_weapon_set_of_their_slot() {
    let build = new_build();
    let xml = build.doc.save().replacen("<SkillSet id=\"1\"/>", "<SkillSet id=\"1\"><Skill enabled=\"true\" source=\"Default Attack\" slot=\"Weapon 1 Swap\"/></SkillSet>", 1);
    assert_ne!(xml, build.doc.save(), "the test build has a skill set element");
    let mut doc = BuildDocument::load(&xml).expect("load");
    let group = doc.skills.active_mut().socket_groups.last_mut().expect("loaded group");
    DocSkills::process_socket_group(group);
    assert_eq!((group.set1, group.set2), (false, true));
    let live = SocketGroup { source: Some("Default Attack".into()), slot: Some("Weapon 1 Swap".into()), ..Default::default() };
    assert!(is_locked(&build.calc, &live));
    let saved = doc.save();
    assert!(saved.contains("source=\"Default Attack\"") && saved.contains("slot=\"Weapon 1 Swap\""), "{saved}");
}

#[test]
fn both_weapon_sets_cannot_be_unticked() {
    let mut build = new_build();
    let index = edit::new_group(&mut build);
    let group = group_at(&build, index).expect("new group");
    edit::edit_group(&mut build, &group, GroupEdit::Set(2, false));
    edit::edit_group(&mut build, &group, GroupEdit::Set(1, false));
    assert_eq!((group.borrow().set1, group.borrow().set2), (true, false));
}

#[test]
fn skills_reserving_in_every_weapon_set_are_forced_into_both() {
    let mut build = new_build();
    let gem = GemInstance { skill_id: Some("BlinkReservationPlayer".into()), level: 1.0, quality: 0.0, enabled: true, count: 1.0, ..Default::default() };
    let group = SocketGroup::new_ref(SocketGroup { enabled: true, set1: true, set2: false, gem_list: vec![std::rc::Rc::new(std::cell::RefCell::new(gem))], ..Default::default() });
    edit::process(&build, &group);
    let index = {
        let mut tab = build.calc.skills_tab.borrow_mut();
        tab.socket_group_list.push(group.clone());
        tab.socket_group_list.len() - 1
    };
    edit::set_main_group(&mut build, index);
    let g = group.borrow();
    assert!(g.forced_both);
    assert_eq!((g.set1, g.set2), (true, true));
}

fn sort_cache(build: &BuildState, group: &GroupRef) -> SortCache {
    let skills = &build.doc.skills;
    let settings = SortSettings {
        revision: build.revision,
        group: std::rc::Rc::as_ptr(group),
        slot: 0,
        gem: None,
        default_level: skills.default_gem_level.clone(),
        character_level: build.doc.build.character_level,
        default_quality: skills.default_gem_quality,
        field: skills.sort_gems_by_dps_field.clone(),
        support_types: skills.show_support_gem_types.clone(),
        legacy: skills.show_legacy_gems,
        only_tag: None,
    };
    SortCache::new(build, settings, populate(&GemFilter::new(skills, build.doc.build.character_level, None)), group)
}

/// Opening the field queues the DPS sort: it runs a slice per frame until every
/// candidate is measured.
#[test]
fn opening_the_gem_field_queues_the_dps_sort() {
    let (build, _tab, group) = build_with("Fireball 20/0  1");
    let cache = sort_cache(&build, &group);
    assert!(!cache.is_done(), "the sort waits to be stepped");
    assert!(cache.progress() < 100);
}

/// `OnFocusGained` on the first gem's field of a new build with a Fireball group, then the
/// queued sort run to the end.
const LUA_FOCUSED_SORT: &str = r#"
newBuild()
build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
runCallback("OnFrame")
local control = build.skillsTab.gemSlots[1].nameSpec
local before = control.dpsBuildFlag
control:OnFocusGained()
local sortCache = control.sortCache
local pending = { }
for i, id in ipairs(sortCache.pendingGems) do pending[i] = control.gems[id].name end
table.sort(pending)
return { before = before, flag = control.dpsBuildFlag, options = sortCache.fastCalcOptions, pending = pending, base = sortCache.baseDPS }
"#;

/// Lua runs the queued calculations through an accelerated environment reused between
/// gems, so their values depend on the `pairs` order of the gem table; the queue itself,
/// the options and the base DPS are what the sort starts from.
#[test]
fn queues_dps_sorting_with_poe2_s_fast_calculation_options() {
    let oracle = pob_oracle::Oracle::boot(&pob_oracle::Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.eval_json(LUA_FOCUSED_SORT).expect("Lua sort");
    assert_eq!(lua["before"], serde_json::json!(false));
    assert_eq!(lua["flag"], serde_json::json!(true));
    let options = serde_json::json!({ "nodeAlloc": true, "requirementsItems": true, "requirementsGems": true, "skipEHP": true, "fullDPSOnly": false });
    assert_eq!(lua["options"], options);

    let mut build = BuildState::new_build(None, 0.0).expect("new build");
    let mut tab = SkillsTab::default();
    tab.paste(&mut build, "Fireball 20/0  1");
    let group = tab.display.and_then(|i| group_at(&build, i)).expect("pasted group");
    let mut cache = sort_cache(&build, &group);
    assert!(!cache.is_done(), "opening the field queues the sort");
    let mut pending: Vec<String> = cache.pending().iter().map(|g| g.name.clone()).collect();
    pending.sort();
    let want_pending: Vec<String> = lua["pending"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect();
    assert_eq!(pending, want_pending);
    cache.step(&mut build, &group, std::time::Duration::ZERO);
    let want_base = lua["base"].as_f64().expect("base DPS");
    assert!((cache.base_dps() - want_base).abs() <= want_base.abs() * 1e-9, "rust {}, lua {want_base}", cache.base_dps());
}

#[test]
fn the_current_gem_stays_selected_when_the_list_is_resorted() {
    let (mut build, _tab, group) = build_with("Fireball 20/0  1");
    let mut cache = sort_cache(&build, &group);
    while cache.step(&mut build, &group, std::time::Duration::from_secs(5)) && !cache.is_done() {}
    let filter = GemFilter::new(&build.doc.skills, build.doc.build.character_level, None);
    let list = build_list(&cache.gems, &filter, "", &cache.keys);
    let sel = sync_selection(&list, "fireball");
    assert!(sel > 0);
    let gem = pob_data::global().gem(&list[sel - 1]).expect("gem");
    assert_eq!(gem.name.to_lowercase(), "fireball");
}

/// A gem field driven by egui input: typing previews a gem in the slot.
struct GemHarness {
    ctx: Context,
    build: BuildState,
    select: GemSelect,
    settings: Settings,
    group: GroupRef,
}

impl GemHarness {
    fn new() -> Self {
        let (build, _tab, group) = build_with("Fireball 20/0  1");
        Self { ctx: Context::default(), build, select: GemSelect::default(), settings: Settings::default(), group }
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0))), events, ..Default::default() };
        let Self { ctx, build, select, settings, group } = self;
        ctx.run_ui(input, |ui| {
            if let Some(SelectEvent::Change(change)) = select.ui(ui, build, settings, group, 0, true) {
                edit::change_gem(build, group, 0, change);
            }
        })
        .drop_without_applying_deltas();
    }

    fn slot_gem(&self) -> String {
        self.group.borrow().gem_list[0].borrow().gem_data.map(|g| g.name.clone()).unwrap_or_default()
    }

    /// Opens the field and types "Spark", which the slot previews.
    fn preview_spark(&mut self) {
        self.select.focus_slot(&self.build, &self.group, 0);
        self.frame(Vec::new());
        self.frame(Vec::new());
        self.frame(vec![Event::Text("Spark".into())]);
        assert_eq!(self.slot_gem(), "Spark", "typing previews the top match");
    }
}

#[test]
fn losing_focus_restores_the_slot_gem() {
    let mut h = GemHarness::new();
    h.preview_spark();
    let id = h.select.last_id.expect("field id");
    h.ctx.memory_mut(|m| m.surrender_focus(id));
    h.frame(Vec::new());
    h.frame(Vec::new());
    assert_eq!(h.slot_gem(), "Fireball");
}

#[test]
fn clicking_outside_the_dropdown_restores_the_slot_gem() {
    let mut h = GemHarness::new();
    h.preview_spark();
    let outside = egui::pos2(1200.0, 780.0);
    let click = |pressed| Event::PointerButton { pos: outside, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    h.frame(vec![Event::PointerMoved(outside), click(true)]);
    h.frame(vec![click(false)]);
    h.frame(Vec::new());
    assert_eq!(h.slot_gem(), "Fireball");
}

/// `TestImportReimport_spec` "clears the stale socket group selection when reimporting
/// skills": after the build screen hands the import's state over, no group is displayed or
/// selected, and the groups are new objects.
#[test]
fn reimporting_skills_clears_the_stale_group_selection() {
    let (mut build, mut tab, old) = build_with("Fireball 20/0  1\n");
    tab.track_calc(&build);
    assert_eq!(tab.display, Some(0));
    let character = serde_json::json!({
        "level": 12,
        "equipment": [{ "id": "gloves", "frameType": 0, "name": "", "typeLine": "Linen Wraps", "inventoryId": "Gloves", "ilvl": 10, "properties": [] }],
        "skills": [{ "support": false, "typeLine": "Dark Effigy", "properties": [{ "name": "Level", "values": [["1", 0]] }] }],
        "passives": { "hashes": [], "specialisations": {}, "skill_overrides": {}, "jewel_data": {}, "quest_stats": [] },
    });
    let mut undo = crate::tabs::outside_undo::OutsideUndo::default();
    crate::tabs::import::character_ui::import_pasted_character(&mut build, &character, &mut undo).expect("import");
    assert!(undo.skills_replaced);
    tab.record_outside_undo(undo.skills, &build);
    tab.clear_display(&build);
    tab.track_calc(&build);
    assert_eq!(tab.display, None);
    let first = group_at(&build, 0).expect("imported group");
    assert!(!std::rc::Rc::ptr_eq(&first, &old));
}
