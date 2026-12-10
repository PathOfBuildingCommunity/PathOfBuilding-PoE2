//! Accuracy, hit chance and enemy block of a pass (`CalcOffence.lua`, the start of the
//! "Calculate how often you hit" pass loop).

use pob_core::common::{round, round_to};
use pob_core::lua_fmt::num_to_string;
use pob_core::{Mod, ModTag, ModType, TagType, Value};

use super::{Ctx, Pass};
use crate::breakdown::{Chain, ChainLink, fmt, multi_chain};
use crate::calc_tools::{mod_mult, val};
use crate::defence::hit_chance;
use crate::model::TableExt;

/// `distances`: the reference distances (in metres) of the hit chance breakdown.
const DISTANCES: [f64; 3] = [2.0, 5.0, 9.0];
/// `buffers.dist` / `buffers.chance`: padding that aligns the breakdown numbers, indexed
/// by the printed length.
const DIST_BUFFERS: [&str; 4] = ["     ", "   ", "  ", ""];
const CHANCE_BUFFERS: [&str; 3] = ["    ", "  ", ""];

/// `storedMainHandAccuracy` and `storedMainHandAccuracyVsEnemy`.
pub(super) type StoredAccuracy = Option<(f64, f64)>;

/// Accuracy against the enemy and what the hit chance breakdown needs to redo it at
/// other distances.
struct VsEnemy {
    accuracy: f64,
    /// `accuracyVsEnemyBase`: before the distance penalty.
    base: f64,
    enemy_distance: f64,
    no_distance_penalty: bool,
    falloff_start: f64,
    falloff_end: f64,
    mod_value: f64,
}

impl VsEnemy {
    /// The accuracy multiplier at `distance` (in tenths of a metre).
    fn penalty(&self, distance: f64) -> f64 {
        1.0 - ((distance - self.falloff_start) / (self.falloff_end - self.falloff_start)) * self.mod_value / 100.0
    }
}

pub(super) fn run_pass(ctx: &Ctx, pass: &Pass, stored: &mut StoredAccuracy) {
    let vs_enemy = accuracy(ctx, pass, stored);
    accuracy_hit_chance(ctx, pass, &vs_enemy);
    enemy_block(ctx, pass);

    // Precise Technique is checked per pass as the hands can differ.
    let cond_name = format!("{}AccRatingHigherThanMaxLife", pass.label.replace(' ', ""));
    let accuracy = pass.output.borrow().num("Accuracy");
    let life = ctx.env.player.output().borrow().num("Life");
    ctx.skill_mod_list.set_condition(cond_name, accuracy > life);
}

fn accuracy(ctx: &Ctx, pass: &Pass, stored: &mut StoredAccuracy) -> VsEnemy {
    let data = pob_data::global();
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let base = sml.sum(ModType::Base, cfg, &["Accuracy"]);
    let base_vs_enemy = sml.sum(ModType::Base, cfg, &["Accuracy", "AccuracyVsEnemy"]);
    let inc = sml.sum(ModType::Inc, cfg, &["Accuracy"]);
    let inc_vs_enemy = sml.sum(ModType::Inc, cfg, &["Accuracy", "AccuracyVsEnemy"]);
    let more = sml.more(cfg, &["Accuracy"]);
    let more_vs_enemy = sml.more(cfg, &["Accuracy", "AccuracyVsEnemy"]);

    // `Sum(...) / 10 or 25`: the `or 25` never applies.
    let enemy_distance = ctx.env.mod_db.sum(ModType::Base, None, &["Multiplier:enemyDistance"]) / 10.0;
    let falloff_start = data.misc_num("AccuracyFalloffStart");
    let falloff_end = data.misc_num("AccuracyFalloffEnd");
    let enemy_distance_capped = (enemy_distance * 10.0).min(falloff_end).max(falloff_start);
    let mod_value = (data.misc_num("MaxAccuracyRangePenalty") * mod_mult(sml, cfg, &["AccuracyPenalty"])).floor();
    let mut vs_enemy = VsEnemy {
        accuracy: 0.0,
        base: 0.0,
        enemy_distance,
        no_distance_penalty: false,
        falloff_start,
        falloff_end,
        mod_value,
    };
    let accuracy_penalty = vs_enemy.penalty(enemy_distance_capped);

    let accuracy = (base * (1.0 + inc / 100.0) * more).floor().max(0.0);
    pass.output.borrow_mut().set("Accuracy", accuracy);
    vs_enemy.accuracy = (base_vs_enemy * (1.0 + inc_vs_enemy / 100.0) * more_vs_enemy).floor().max(0.0);
    vs_enemy.base = vs_enemy.accuracy;
    vs_enemy.no_distance_penalty = ctx.mod_db.flag(cfg, &["NoAccuracyDistancePenalty"]);
    if !vs_enemy.no_distance_penalty {
        vs_enemy.accuracy = (vs_enemy.accuracy * accuracy_penalty).floor();
    }
    if let Some(b) = &pass.breakdown {
        let mut lines = Vec::new();
        multi_chain(
            &mut lines,
            &Chain {
                base: Some(ChainLink::new("%g ^8(base)", base)),
                links: vec![
                    ChainLink::new("%.2f ^8(increased/reduced)", 1.0 + inc / 100.0),
                    ChainLink::new("%.2f ^8(more/less)", more),
                ],
                total: Some(fmt("= %g", &[accuracy.into()])),
                ..Default::default()
            },
        );
        if accuracy != vs_enemy.accuracy {
            lines.push(String::new());
            multi_chain(
                &mut lines,
                &Chain {
                    label: Some("Effective Accuracy vs Enemy".into()),
                    base: Some(ChainLink::new("%g ^8(base)", base_vs_enemy)),
                    links: vec![
                        ChainLink::new("%.2f ^8(distance penalty)", accuracy_penalty),
                        ChainLink::new("%.2f ^8(increased/reduced)", 1.0 + inc_vs_enemy / 100.0),
                        ChainLink::new("%.2f ^8(more/less)", more_vs_enemy),
                    ],
                    total: Some(fmt("= %g", &[vs_enemy.accuracy.into()])),
                    ..Default::default()
                },
            );
        }
        b.borrow_mut().set_lines("Accuracy", lines);
    }

    let uses_main_hand = sml.flag(None, &["Condition:OffHandAccuracyIsMainHandAccuracy"]);
    if uses_main_hand && pass.label == "Main Hand" {
        *stored = Some((accuracy, vs_enemy.accuracy));
    } else if uses_main_hand
        && pass.label == "Off Hand"
        && let Some((main_accuracy, main_vs_enemy)) = *stored
    {
        pass.output.borrow_mut().set("Accuracy", main_accuracy);
        vs_enemy.accuracy = main_vs_enemy;
        if let Some(b) = &pass.breakdown {
            let line = format!("Using Main Hand Accuracy due to Mastery: {}", num_to_string(main_accuracy));
            b.borrow_mut().set_lines("Accuracy", vec![line]);
        }
    }
    vs_enemy
}

fn accuracy_hit_chance(ctx: &Ctx, pass: &Pass, vs_enemy: &VsEnemy) {
    // Fake hits cannot miss because they're not actually hits.
    if !ctx.is_attack || ctx.flag("fakeHit") {
        pass.output.borrow_mut().set("AccuracyHitChance", 100.0);
        return;
    }
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let enemy_evasion = round(val(&ctx.enemy_db, "Evasion", None)).max(0.0);
    let hit_chance_mod = mod_mult(sml, cfg, &["HitChance"]);
    let cannot_be_evaded = sml.flag(cfg, &["CannotBeEvaded"])
        || ctx.skill.data_flag("cannotBeEvaded")
        || (ctx.env.mode_effective.get() && ctx.enemy_db.flag(None, &["CannotEvade"]));
    let capped = if cannot_be_evaded { 100.0 } else { hit_chance(enemy_evasion, vs_enemy.accuracy, false) * hit_chance_mod };
    pass.output.borrow_mut().set("AccuracyHitChance", capped);
    // `exceedsHitChance` is a hit chance (always truthy) when the flag is set.
    let exceeds = sml.flag(cfg, &["Condition:HitChanceCanExceed100"]);
    let uncapped = exceeds.then(|| (hit_chance(enemy_evasion, vs_enemy.accuracy, true) * mod_mult(sml, cfg, &["HitChance"])).max(capped));
    // `Flag` returns nil when unset, so without the flag the output is nil.
    pass.output.borrow_mut().set("AccuracyHitChanceUncapped", uncapped.map_or(Value::Nil, Value::Num));
    let hand_condition = if pass.label == "Off Hand" { "OffHandAttack" } else { "MainHandAttack" };
    if let Some(uncapped) = uncapped
        && uncapped - 100.0 > 0.0
    {
        sml.add_mod(
            Mod::new("Multiplier:ExcessHitChance", ModType::Base, round_to(uncapped - 100.0, 2))
                .with_source("HitChanceCanExceed100")
                .with_tag(ModTag::new(TagType::Condition).with("var", hand_condition)),
        );
    }
    let Some(b) = &pass.breakdown else { return };

    let level_source = if ctx.env.config_input().flag("enemyLevel") {
        " ^8(overridden from the Configuration tab"
    } else {
        " ^8(can be overridden in the Configuration tab)"
    };
    let mut lines = vec![
        format!("Enemy level: {}{level_source}", num_to_string(ctx.env.enemy_level)),
        format!("Enemy evasion: {}", num_to_string(enemy_evasion)),
        String::new(),
        "Approximate hit chance at:".to_string(),
    ];
    for distance in hit_chance_distances(vs_enemy.enemy_distance) {
        let is_config = distance == vs_enemy.enemy_distance;
        let adjusted_accuracy = if is_config {
            vs_enemy.accuracy
        } else {
            let penalty = if vs_enemy.no_distance_penalty { 1.0 } else { vs_enemy.penalty(distance * 10.0) };
            (vs_enemy.base * penalty).floor()
        };
        let entry_capped = if is_config {
            capped
        } else if cannot_be_evaded {
            100.0
        } else {
            hit_chance(enemy_evasion, adjusted_accuracy, false) * hit_chance_mod
        };
        let entry_uncapped = exceeds.then(|| (hit_chance(enemy_evasion, adjusted_accuracy, true) * hit_chance_mod).max(entry_capped));
        let excess = entry_uncapped.filter(|u| *u > 100.0).map(|u| u - entry_capped);
        let distance_text = num_to_string(distance);
        let capped_text = num_to_string(entry_capped);
        let excess_text = excess.map_or(String::new(), |excess| {
            let excess = num_to_string(excess);
            format!(" ^8(+{}{excess}%)", CHANCE_BUFFERS.get(excess.len()).unwrap_or(&""))
        });
        lines.push(format!(
            "{}{distance_text}m: {}{capped_text}%{excess_text}{}",
            DIST_BUFFERS.get(distance_text.len() - 1).unwrap_or(&""),
            CHANCE_BUFFERS.get(capped_text.len() - 1).unwrap_or(&""),
            if is_config { " ^8(current config)" } else { "" },
        ));
    }
    if exceeds {
        lines.push(String::new());
        lines.push("^8Note: Your hit chance can exceed 100%.\nExcess values are shown as (+x%)".to_string());
        lines.push(String::new());
    }
    b.borrow_mut().set_lines("AccuracyHitChance", lines);
}

/// `hitChances`: the configured enemy distance merged into [`DISTANCES`].
fn hit_chance_distances(enemy_distance: f64) -> Vec<f64> {
    let mut distances = vec![enemy_distance];
    for distance in DISTANCES {
        let last = distances[distances.len() - 1];
        if distance < last {
            distances.insert(distances.len() - 1, distance);
        } else if distance > last {
            distances.push(distance);
        }
    }
    distances
}

fn enemy_block(ctx: &Ctx, pass: &Pass) {
    let cfg = Some(&pass.cfg);
    let block = ctx.enemy_db.sum(ModType::Base, cfg, &["BlockChance"]).min(100.0);
    let block = (block - ctx.skill_mod_list.sum(ModType::Base, cfg, &["reduceEnemyBlock"])).max(0.0);
    pass.output.borrow_mut().set("enemyBlockChance", block);
    let cannot_block = ctx.enemy_db.flag(None, &["CannotBlockAttacks"]) && ctx.is_attack || ctx.flag("fakeHit");
    let block = if cannot_block { 0.0 } else { block };
    let accuracy_hit_chance = {
        let mut out = pass.output.borrow_mut();
        out.set("enemyBlockChance", block);
        let accuracy_hit_chance = out.num("AccuracyHitChance");
        out.set("HitChance", accuracy_hit_chance * (1.0 - block / 100.0));
        accuracy_hit_chance
    };
    if block > 0.0 && !ctx.is_attack {
        ctx.output.borrow_mut().set("enemyHasSpellBlock", true);
    }
    let Some(b) = pass.breakdown.as_ref().filter(|_| block > 0.0) else { return };
    let hit_chance = pass.output.borrow().num("HitChance");
    let mut lines = Vec::new();
    if accuracy_hit_chance < 100.0 {
        lines.push(format!("Accuracy Hit Chance: {}%", num_to_string(accuracy_hit_chance)));
    }
    lines.push(format!("Enemy Block Chance: {}%", num_to_string(block)));
    lines.push(format!("Approximate hit chance: {}%", num_to_string(hit_chance)));
    b.borrow_mut().set_lines("HitChance", lines);
}
