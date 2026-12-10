//! `spec/System/TestSkills_spec.lua` cases that read game data and skills-tab state
//! directly rather than a calculated build: quality stats, their descriptions and the gem
//! group count of hand-built groups.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use pob_build::BuildDocument;
use pob_calc::ModStore;
use pob_calc::calc_tools::{SkillInstance, build_skill_instance_stats};
use pob_calc::model::{GemInstance, Mode, SocketGroup};
use pob_data::stat_describer::{StatRange, describe_stats};
use pob_data::{Gem, GrantedEffect};

/// A new build with the latest tree, as the Lua `newBuild()`.
fn new_build() -> Rc<pob_calc::model::CalcBuild> {
    let mut doc = BuildDocument::new();
    doc.tree.specs[0].tree_version = Some(pob_engine::LATEST_TREE_VERSION.into());
    pob_engine::load_build(&doc.save()).expect("new build")
}

#[test]
fn applies_advanced_thaumaturgy_quality_stats_only_when_enabled() {
    let build = new_build();
    let node_mods = build.spec.borrow().nodes.get(&14429).expect("Advanced Thaumaturgy").content.mod_list.clone();
    let mods = ModStore::new_list(None);
    for m in node_mods {
        mods.add_mod(m);
    }
    assert!(mods.flag(None, &["GemlingQuality"]));

    let effect = pob_data::global().skills.get("AlchemistsBoonPlayer").expect("Alchemist's Boon");
    let instance = SkillInstance { level: 20.0, quality: 20.0, actor_level: None };
    let stats = build_skill_instance_stats(instance, effect, &effect.stat_sets[0], false);
    assert!(stats.contains_key("skill_alchemists_boon_generate_x_charges_for_any_flask_per_minute"));
    assert!(!stats.contains_key("alchemists_boon_attack_speed_granted_+%_during_life_flask"));
    assert!(!stats.contains_key("alchemists_boon_cast_speed_granted_+%_during_mana_flask"));

    let stats = build_skill_instance_stats(instance, effect, &effect.stat_sets[0], true);
    assert_eq!(stats.get("alchemists_boon_attack_speed_granted_+%_during_life_flask"), Some(&20.0));
    assert_eq!(stats.get("alchemists_boon_cast_speed_granted_+%_during_mana_flask"), Some(&20.0));
}

#[test]
fn describes_quality_stats_from_secondary_skill_stat_sets() {
    let effect = pob_data::global().skills.get("ExplosiveSpearPlayer").expect("Explosive Spear");
    let quality_stat = effect.quality_stats.idx(1);
    let sets: Vec<f64> = quality_stat.idx(3).as_table().map(|t| t.seq.iter().filter_map(pob_core::Value::as_num).collect()).unwrap_or_default();
    assert_eq!(sets, [1.0, 2.0]);
    let stats: BTreeMap<String, StatRange> = [("active_skill_base_area_of_effect_radius".to_string(), StatRange::fixed(4.0))].into();
    let scope = |index: usize| effect.stat_sets[index].stat_description_scope.clone().unwrap_or_default();
    let (first, _) = describe_stats(&stats, &scope(0), true).expect("first stat set");
    let (quality, _) = describe_stats(&stats, &scope(sets[0] as usize), true).expect("quality stat set");
    assert!(first.is_empty());
    assert!(quality.first().is_some_and(|line| line.contains("Explosion radius")), "{quality:?}");
}

/// The Lua case puts the fake `grantedEffect` flags on `gemData.grantedEffect`; the Rust
/// gem data names its effect by id, so each fake effect sits on the gem instance, which
/// both implementations read first.
#[test]
fn does_not_count_item_or_tree_granted_active_skills_as_gem_groups() {
    let build = new_build();
    pob_calc::calcs::wipe_global_cache();
    let env = pob_calc::calcs::build_output(&build, Mode::Main);
    let groups = vec![
        group(false, vec![fake_gem("Disabled Skill", None, true, false)]),
        group(true, vec![fake_gem("Disabled Gem", None, false, false)]),
        group(true, vec![fake_gem("Item Skill", Some(effect(|e| e.from_item = true)), true, false)]),
        group(true, vec![fake_gem("Tree Skill", Some(effect(|e| e.from_tree = true)), true, false)]),
        group(true, vec![fake_gem("Stored Item Skill", None, true, true)]),
        group(
            true,
            vec![
                fake_gem("Socketed Skill", None, true, false),
                fake_gem(
                    "Item Support",
                    Some(effect(|e| {
                        e.support = true;
                        e.from_item = true;
                    })),
                    true,
                    false,
                ),
            ],
        ),
    ];
    build.skills_tab.borrow_mut().socket_group_list = groups;
    assert_eq!(pob_calc::perform::gem_group_count(&env), 1.0);
}

fn group(enabled: bool, gems: Vec<GemInstance>) -> pob_calc::model::GroupRef {
    let gem_list = gems.into_iter().map(|g| Rc::new(RefCell::new(g))).collect();
    SocketGroup::new_ref(SocketGroup { enabled, gem_list, ..Default::default() })
}

fn fake_gem(name: &str, granted_effect: Option<&'static GrantedEffect>, enabled: bool, from_item: bool) -> GemInstance {
    let mut data: Gem = pob_data::global().gem("Metadata/Items/Gems/SkillGemFireball").expect("Fireball").clone();
    data.name = name.into();
    GemInstance { gem_data: Some(Box::leak(Box::new(data))), granted_effect, enabled, from_item, ..Default::default() }
}

/// An active skill effect with the given flags.
fn effect(flags: impl Fn(&mut GrantedEffect)) -> &'static GrantedEffect {
    let mut effect = pob_data::global().skills.get("FireballPlayer").expect("Fireball effect").clone();
    effect.support = false;
    effect.from_item = false;
    effect.from_tree = false;
    flags(&mut effect);
    Box::leak(Box::new(effect))
}
