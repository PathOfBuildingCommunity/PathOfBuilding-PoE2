//! `spec/System/TestBuildDisplayStats_spec.lua`: which side bar stats link to a breakdown
//! and what that breakdown shows. Lua builds each spec's build; the checks run on the Rust
//! calculation of its saved file.

use pob_build::BuildDocument;
use pob_calc::model::Env;
use pob_core::Value;
use pob_oracle::Oracle;
use serde_json::json;

use super::{sidebar_entries, sidebar_sections};
use crate::build::state::BuildState;
use crate::format::NumberFormat;
use crate::stats::{DISPLAY_STATS, LineBreakdown, StatRow, stat_rows};
use crate::tabs::calcs::breakdown::{PopupSource, lookup_breakdown};

#[path = "../../../../../../pob-engine/tests/common/mod.rs"]
#[allow(dead_code, unused_imports)]
mod common;

use common::Case;

/// `tree.constants.classes.DexClass`, the class `PassiveSpec` starts with.
const DEX_CLASS: u32 = 2;

#[test]
fn only_underlines_sidebar_stats_with_a_visible_breakdown() {
    let (state, rows) = build(Case { groups: vec!["Fireball 20/0  1".into()], ..Case::default() });
    let env = state.env.as_ref().expect("calculated");
    let underlined: Vec<&StatRow> = rows.iter().filter(|r| r.breakdown.as_ref().is_some_and(|b| b.key.is_some())).collect();
    assert!(!underlined.is_empty());
    for row in underlined {
        assert!(!sidebar_sections(row.breakdown.as_ref().unwrap(), env).is_empty(), "{:?}", row.left);
    }
}

#[test]
fn links_resource_sidebar_stats_to_their_breakdowns() {
    let mut expected = vec![
        ("LifeUnreserved", "LifeReserved"),
        ("LifeUnreservedPercent", "LifeReserved"),
        ("ManaUnreserved", "ManaReserved"),
        ("ManaUnreservedPercent", "ManaReserved"),
        ("SpiritUnreserved", "SpiritReserved"),
        ("SpiritUnreservedPercent", "SpiritReserved"),
        ("LifeLeechGainRate", "LifeLeechGain"),
        ("ManaLeechGainRate", "ManaLeechGain"),
        ("EnergyShieldLeechGainRate", "EnergyShieldLeechGain"),
    ];
    for stat in DISPLAY_STATS {
        let Some(at) = expected.iter().position(|(name, _)| stat.stat == Some(name)) else { continue };
        let (name, breakdown) = expected.remove(at);
        assert_eq!(stat.breakdown, Some(breakdown), "{name}");
    }
    assert!(expected.is_empty(), "{expected:?}");
}

#[test]
fn shows_a_breakdown_for_life_reserved_by_a_modifier() {
    let (state, rows) = build(Case { items: vec!["New Item\nGold Ring\nReserves 25% of Life".into()], ..Case::default() });
    let line = sidebar_line(&rows, "Unreserved Life");
    assert_eq!(line.key.as_deref(), Some("LifeReserved"));
    assert!(!sidebar_sections(line, state.env.as_ref().unwrap()).is_empty());
}

#[test]
fn uses_aggregate_breakdowns_for_dual_wield_attacks() {
    let (state, rows) = build(Case {
        groups: vec!["skillId:MeleeMaceMacePlayer Mace Strike 20/0  1".into()],
        items: vec!["New Item\nMarauding Mace\nQuality: 0\n20% increased Attack Speed".into(), "New Item\nMarauding Mace\nQuality: 0".into()],
        ..Case::default()
    });
    let env = state.env.as_ref().unwrap();
    assert!(main_skill_flag(env, "bothWeaponAttack"));
    assert!(breakdown_text(env, "Speed").contains("Simultaneous hits from each weapon"));
    assert!(breakdown_text(env, "PreEffectiveCritChance").contains("Both weapons"));
    assert!(breakdown_text(env, "CritChance").contains("Both weapons"));
    assert!(!breakdown_text(env, "PreEffectiveCritChance").contains("Crit confirmation roll"));
    assert!(breakdown_text(env, "CritChance").contains("Crit confirmation roll"));
    assert!(!breakdown_text(env, "CritChance").contains("Effective Crit Chance:"));
    assert!(breakdown_text(env, "HitChance").contains("Both weapons"));

    let crit = sidebar_line(&rows, "Crit Chance");
    assert_eq!(crit.key.as_deref(), Some("PreEffectiveCritChance"));
    assert_eq!(sidebar_line(&rows, "Effective Crit Chance").key.as_deref(), Some("CritChance"));
    let entries = sidebar_entries(crit, &PopupSource { env, actor: env.player.clone() });
    assert_eq!(entries.iter().filter(|e| e.breakdown.is_some()).count(), 1);
    assert!(entries.iter().any(|e| e.entry.cfg == Some("weapon1")));
}

#[test]
fn uses_off_hand_breakdowns_for_shield_attacks() {
    let case = |block: Option<u32>| Case {
        groups: vec!["Shield Wall 20/0  1".into()],
        items: vec!["New Item\nShortsword\nQuality: 0".into(), "New Item\nSplintered Tower Shield\nQuality: 0".into()],
        config: match block {
            Some(block) => json!({ "enemyEvasion": 10000, "enemyBlockChance": block }),
            None => json!({ "enemyEvasion": 10000 }),
        },
        ..Case::default()
    };
    let (state, rows) = build(case(None));
    let env = state.env.as_ref().unwrap();
    assert!(!main_skill_flag(env, "weapon1Attack"));
    assert!(main_skill_flag(env, "weapon2Attack"));
    assert_eq!(breakdown(env, "OffHand.Speed"), breakdown(env, "Speed"));
    assert_eq!(breakdown(env, "OffHand.AccuracyHitChance"), breakdown(env, "HitChance"));
    assert_eq!(breakdown(env, "OffHand.PreEffectiveCritChance"), breakdown(env, "PreEffectiveCritChance"));
    assert_eq!(breakdown(env, "OffHand.CritChance"), breakdown(env, "CritChance"));

    let crit = sidebar_line(&rows, "Crit Chance");
    assert_eq!(crit.key.as_deref(), Some("PreEffectiveCritChance"));
    let source = breakdown(env, "PreEffectiveCritChance").and_then(|b| b.as_table()?.get("breakdownSource").cloned());
    assert_eq!(source, Some(Value::Str("OffHand.CritChance".into())));
    assert_eq!(sidebar_line(&rows, "Effective Crit Chance").key.as_deref(), Some("CritChance"));
    let entries = sidebar_entries(crit, &PopupSource { env, actor: env.player.clone() });
    assert!(entries.iter().any(|e| !e.entry.mod_name.names().is_empty()));

    let (state, _) = build(case(Some(25)));
    let env = state.env.as_ref().unwrap();
    assert_eq!(breakdown(env, "OffHand.HitChance"), breakdown(env, "HitChance"));
}

/// Builds the case in Lua as `newBuild()`'s default class with no passives, and loads its
/// saved file.
fn build(case: Case) -> (BuildState, Vec<StatRow>) {
    let case = Case { class_id: DEX_CLASS, ..case };
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let xml = common::lua_build_xml(&oracle, &case);
    let doc = BuildDocument::load(&xml).expect("load document");
    let state = BuildState::from_doc(doc, None, "test".into(), String::new()).expect("load build");
    let (rows, _) = stat_rows(&state.stats, &NumberFormat::default());
    (state, rows)
}

/// `getSidebarLine`: the first stat line whose label ends with `label:`.
fn sidebar_line<'a>(rows: &'a [StatRow], label: &str) -> &'a LineBreakdown {
    let suffix = format!("{label}:");
    rows.iter()
        .find(|r| r.left.as_deref().is_some_and(|l| l.ends_with(&suffix)))
        .and_then(|r| r.breakdown.as_ref())
        .unwrap_or_else(|| panic!("no {label} line"))
}

fn main_skill_flag(env: &Env, flag: &str) -> bool {
    env.player.main_skill().is_some_and(|s| s.has_flag(false, flag))
}

/// `actor.breakdown[key]`, with `OffHand.X` read from the hand's breakdown.
fn breakdown(env: &Env, key: &str) -> Option<Value> {
    lookup_breakdown(&env.player, key)
}

/// `table.concat(actor.breakdown[key], "\n")`.
fn breakdown_text(env: &Env, key: &str) -> String {
    let Some(Value::Table(table)) = breakdown(env, key) else { return String::new() };
    table.seq.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n")
}
