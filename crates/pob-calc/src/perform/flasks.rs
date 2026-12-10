//! Flask and charm effects (`calcFlaskRecovery`, `calcFlaskMods`, `mergeFlasks`,
//! `calcCharmMods`, `mergeCharms` in `calcs.perform`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pob_core::modifier::format_mod_params;
use pob_core::{Mod, ModType, Value};

use super::actor::{merge_buff, merge_keystones};
use super::{Ctx, FlaskEffects, scaled, strip_whitespace};
use crate::mod_store::{ModCfg, ModRef};
use crate::model::{Env, ItemRef, TableExt};

type BuffMap = BTreeMap<String, Vec<ModRef>>;

/// The flask effect sums, the flask breakdown outputs, the first (non-recovery) flask
/// merge, the charms and the keystones they add.
pub(super) fn merge_flasks_and_charms(ctx: &mut Ctx) {
    let env = ctx.env;
    let mod_db = ctx.mod_db.clone();
    let player_cfg = ModCfg { actor: Some("player".into()), ..Default::default() };
    let main_cfg = ctx.main_cfg();
    let minion = ctx.minion();
    ctx.flask = FlaskEffects {
        effect_inc: mod_db.sum(ModType::Inc, Some(&player_cfg), &["FlaskEffect"]),
        effect_inc_magic: mod_db.sum(ModType::Inc, Some(&player_cfg), &["MagicUtilityFlaskEffect"]),
        effect_inc_non_player: mod_db.sum(ModType::Inc, None, &["FlaskEffect"]),
        effect_inc_magic_non_player: mod_db.sum(ModType::Inc, None, &["MagicUtilityFlaskEffect"]),
        flasks_apply_to_minion: minion.is_some() && mod_db.flag(Some(&main_cfg), &["FlasksApplyToMinion"]),
        quick_silver_applies_to_allies: minion.is_some() && mod_db.flag(Some(&main_cfg), &["QuickSilverAppliesToAllies"]),
        total_rate_inc: mod_db.sum(ModType::Inc, None, &["FlaskRecoveryRate"]),
        dur_inc: mod_db.sum(ModType::Inc, None, &["FlaskDuration"]),
    };
    ctx.non_unique_flasks_apply_to_minion = minion.as_ref().is_some_and(|m| m.mod_db().flag(None, &["ParentNonUniqueFlasksAppliedToYou"]));

    if ctx.breakdown.is_some() {
        let charges_generated = mod_db.sum(ModType::Base, None, &["FlaskChargesGenerated"]);
        let utility = mod_db.sum(ModType::Base, None, &["UtilityFlaskChargesGenerated"]);
        let life = mod_db.sum(ModType::Base, None, &["LifeFlaskChargesGenerated"]);
        let mana = mod_db.sum(ModType::Base, None, &["ManaFlaskChargesGenerated"]);
        let mut out = ctx.output.borrow_mut();
        out.set("FlaskEffect", ctx.flask.effect_inc);
        out.set("FlaskChargeGen", charges_generated);
        out.set("LifeFlaskChargeGen", charges_generated + life);
        out.set("ManaFlaskChargeGen", charges_generated + mana);
        out.set("UtilityFlaskChargeGen", charges_generated + utility);
    }

    let charm_effect_inc = mod_db.sum(ModType::Inc, Some(&player_cfg), &["CharmEffect"]);
    let charm_effect_inc_magic = mod_db.sum(ModType::Inc, Some(&player_cfg), &["MagicCharmEffect"]);
    let charm_limit = mod_db.override_num(None, &["CharmLimit"]).unwrap_or_else(|| mod_db.sum(ModType::Base, None, &["CharmLimit"])).min(3.0);
    if ctx.breakdown.is_some() {
        let mut out = ctx.output.borrow_mut();
        out.set("CharmEffect", charm_effect_inc);
        out.set("CharmLimit", charm_limit);
    }

    if env.mode_combat.get() {
        merge_flasks(ctx, false, true);
        merge_charms(ctx, charm_limit, charm_effect_inc, charm_effect_inc_magic);
        merge_keystones(env);
    }
}

/// The second flask merge, for recovery from flasks, after the buffs are known.
pub(super) fn merge_recovery_flasks(ctx: &mut Ctx) {
    if ctx.env.mode_combat.get() {
        let check_minions = ctx.non_unique_flasks_apply_to_minion;
        merge_flasks(ctx, true, check_minions);
    }
}

/// `env.flasks` / `env.charms` ordered by slot index, then item id.
fn ordered(env: &Env, items: &[ItemRef]) -> Vec<ItemRef> {
    let mut out = items.to_vec();
    out.sort_by(|a, b| {
        let pos_a = env.item_slot_index(a).unwrap_or(0.0);
        let pos_b = env.item_slot_index(b).unwrap_or(0.0);
        pos_a.total_cmp(&pos_b).then(a.id.cmp(&b.id))
    });
    out
}

fn base_flask_flag(item: &ItemRef, key: &str) -> bool {
    item.base.and_then(|b| b.flask.as_ref()).and_then(|f| f.get(key)).is_some_and(Value::truthy)
}

fn base_name(item: &ItemRef) -> String {
    item.base_name.clone().unwrap_or_default()
}

/// The per-flask accumulators of `mergeFlasks`.
#[derive(Default)]
struct FlaskBuffs {
    buffs: BuffMap,
    per_base: BTreeMap<String, BuffMap>,
    non_player: BuffMap,
    per_base_non_player: BTreeMap<String, BuffMap>,
}

/// `mergeFlasks(flasks, onlyRecovery, checkNonRecoveryFlasksForMinions)`.
fn merge_flasks(ctx: &Ctx, only_recovery: bool, check_minions: bool) {
    let env = ctx.env;
    let mod_db = &ctx.mod_db;
    let mut acc = FlaskBuffs::default();
    let mut conditions: BTreeSet<String> = BTreeSet::new();
    let flasks = ordered(env, &env.flasks.borrow());
    let cannot_recover_life = mod_db.flag(None, &["CannotRecoverLifeOutsideLeech"]);
    for item in &flasks {
        let base = base_name(item);
        acc.per_base.entry(base.clone()).or_default();
        acc.per_base_non_player.entry(base.clone()).or_default();
        conditions.insert("UsingFlask".into());
        conditions.insert(format!("Using{}", strip_whitespace(&base)));
        let is_life = base_flask_flag(item, "life");
        let is_mana = base_flask_flag(item, "mana");
        if is_life && !cannot_recover_life {
            conditions.insert("UsingLifeFlask".into());
        }
        if is_mana {
            conditions.insert("UsingManaFlask".into());
        }
        let item_mods = item.mod_list_for_slot(None);
        if only_recovery {
            if is_life && !cannot_recover_life {
                let recovery = calc_flask_recovery(ctx, "Life", item);
                calc_flask_mods(ctx, item, "LifeFlask", &recovery, &[], false, &mut acc, only_recovery, check_minions);
            }
            if is_mana {
                let recovery = calc_flask_recovery(ctx, "Mana", item);
                calc_flask_mods(ctx, item, "ManaFlask", &recovery, &[], false, &mut acc, only_recovery, check_minions);
            }
            if check_minions {
                calc_flask_mods(ctx, item, &base, &item.buff_mod_list, item_mods, true, &mut acc, only_recovery, check_minions);
            }
        } else {
            calc_flask_mods(ctx, item, &base, &item.buff_mod_list, item_mods, false, &mut acc, only_recovery, check_minions);
        }
    }
    if !mod_db.flag(None, &["FlasksDoNotApplyToPlayer"]) {
        for cond in &conditions {
            mod_db.set_condition(cond.clone(), true);
        }
        for list in acc.buffs.values() {
            mod_db.add_list(list);
        }
    }
    let Some(minion) = ctx.minion() else { return };
    let minion_db = minion.mod_db();
    if ctx.flask.flasks_apply_to_minion || ctx.non_unique_flasks_apply_to_minion {
        for cond in &conditions {
            minion_db.set_condition(cond.clone(), true);
        }
        for list in acc.non_player.values() {
            minion_db.add_list(list);
        }
        return;
    }
    if !ctx.flask.quick_silver_applies_to_allies {
        return;
    }
    let Some(quicksilver) = acc.per_base_non_player.get("Quicksilver Flask") else { return };
    minion_db.set_condition("UsingQuicksilverFlask", conditions.contains("UsingQuicksilverFlask"));
    minion_db.set_condition("UsingFlask", conditions.contains("UsingFlask"));
    for list in quicksilver.values() {
        minion_db.add_list(list);
    }
}

/// `calcFlaskRecovery(type, item)`: the recovery mods of a flask whose effect isn't removed.
fn calc_flask_recovery(ctx: &Ctx, ty: &str, item: &ItemRef) -> Vec<ModRef> {
    let mod_db = &ctx.mod_db;
    let mut out = Vec::new();
    let l_ty = ty.to_lowercase();
    let flask_data = item.flask_data.clone().unwrap_or_default();
    if !flask_data.flag(&format!("{l_ty}EffectNotRemoved")) && !mod_db.flag(None, &[&format!("{ty}FlaskEffectNotRemoved")]) {
        return out;
    }
    let name = item.name.as_str();
    let base = flask_data.num(&format!("{l_ty}Base"));
    let dur = flask_data.num("duration");
    let inst_perc = flask_data.num("instantPerc");
    let rec_name = format!("Flask{ty}Recovery");
    let flask_rec_inc = mod_db.sum(ModType::Inc, None, &[&rec_name]);
    let flask_rec_more = mod_db.more(None, &[&rec_name]);
    let flask_rate_inc = mod_db.sum(ModType::Inc, None, &[&format!("Flask{ty}RecoveryRate")]);
    let dur_inc = ctx.flask.dur_inc;
    let mut flask_total = base * (1.0 - inst_perc / 100.0) * (1.0 + flask_rec_inc / 100.0) * flask_rec_more * (1.0 + dur_inc / 100.0);
    let flask_dur = dur * (1.0 + dur_inc / 100.0) / (1.0 + ctx.flask.total_rate_inc / 100.0) / (1.0 + flask_rate_inc / 100.0);

    // Low life flask recovery isn't scaled by flask effect, so the effect applied later is
    // divided out here.
    let low_life_more = mod_db.more(None, &["FlaskLifeRecoveryLowLife"]);
    if low_life_more > 1.0 {
        flask_total *= if l_ty == "life" { (low_life_more - 1.0) / (1.0 + ctx.flask.effect_inc / 100.0) + 1.0 } else { 1.0 };
    }

    let rate = flask_total / flask_dur;
    let mut push = |stat: &str, value: f64| out.push(Rc::new(Mod::new(stat, ModType::Base, value).with_source(name)));
    if !mod_db.flag(None, &[&format!("{ty}FlaskDoesNotApply")]) {
        push(&format!("{ty}Recovery"), rate);
    }
    if mod_db.flag(None, &[&format!("{ty}FlaskAppliesToEnergyShield")]) {
        push("EnergyShieldRecovery", rate);
    }
    if mod_db.flag(None, &[&format!("{ty}FlaskAppliesToLife")]) {
        push("LifeRecovery", rate);
    }
    let ward_recovery_percent = if ty == "Life" { mod_db.sum(ModType::Base, None, &["LifeFlaskRecoveryAppliesToWard"]) } else { 0.0 };
    if ward_recovery_percent > 0.0 {
        push("WardRecovery", rate * ward_recovery_percent / 100.0);
    }
    out
}

/// The `mergeBuff` key of a flask's or charm's own mods: the title of uniques, else the
/// concatenated mod parameters.
fn mod_list_key(item: &ItemRef, mods: &[ModRef]) -> String {
    if item.is_unique_or_relic() {
        return item.title.clone().unwrap_or_default();
    }
    mods.iter().map(|m| format!("{}&", format_mod_params(m))).collect()
}

/// `calcFlaskMods(...)`.
#[allow(clippy::too_many_arguments)]
fn calc_flask_mods(
    ctx: &Ctx,
    item: &ItemRef,
    base_name_key: &str,
    buff_mod_list: &[ModRef],
    mod_list: &[ModRef],
    only_minion: bool,
    acc: &mut FlaskBuffs,
    only_recovery: bool,
    check_minions: bool,
) {
    let f = &ctx.flask;
    let item_effect_inc = item.flask_data.as_ref().map_or(0.0, |d| d.num("effectInc"));
    let mut effect_inc = f.effect_inc + item_effect_inc;
    let mut effect_inc_non_player = f.effect_inc_non_player + item_effect_inc;
    if item.rarity == "MAGIC" && !(base_flask_flag(item, "life") || base_flask_flag(item, "mana")) {
        effect_inc += f.effect_inc_magic;
        effect_inc_non_player += f.effect_inc_magic_non_player;
    }
    let effect_mod = 1.0 + effect_inc / 100.0;
    let effect_mod_non_player = 1.0 + effect_inc_non_player / 100.0;
    let base = base_name(item);
    let applies_to_minion = (!only_recovery || check_minions)
        && (f.flasks_apply_to_minion
            || f.quick_silver_applies_to_allies
            || (ctx.non_unique_flasks_apply_to_minion && !item.is_unique_or_relic()));

    if !buff_mod_list.is_empty() {
        if !only_minion {
            let src = scaled(buff_mod_list, effect_mod);
            merge_buff(&src, &mut acc.buffs, base_name_key);
            merge_buff(&src, acc.per_base.entry(base.clone()).or_default(), base_name_key);
        }
        if applies_to_minion {
            let src = scaled(buff_mod_list, effect_mod_non_player);
            merge_buff(&src, &mut acc.non_player, base_name_key);
            merge_buff(&src, acc.per_base_non_player.entry(base.clone()).or_default(), base_name_key);
        }
    }

    if !mod_list.is_empty() {
        let src = scaled(mod_list, effect_mod);
        let key = mod_list_key(item, mod_list);
        if !only_recovery {
            merge_buff(&src, &mut acc.buffs, &key);
            merge_buff(&src, acc.per_base.entry(base.clone()).or_default(), &key);
        }
        if applies_to_minion {
            let src = scaled(mod_list, effect_mod_non_player);
            merge_buff(&src, &mut acc.non_player, &key);
            merge_buff(&src, acc.per_base_non_player.entry(base).or_default(), &key);
        }
    }
}

/// `mergeCharms(charms)` with `calcCharmMods`.
fn merge_charms(ctx: &Ctx, mut charm_limit: f64, effect_inc: f64, effect_inc_magic: f64) {
    let env = ctx.env;
    let mod_db = &ctx.mod_db;
    let mut buffs: BuffMap = BTreeMap::new();
    let mut per_base: BTreeMap<String, BuffMap> = BTreeMap::new();
    let mut conditions: BTreeSet<String> = BTreeSet::new();
    for item in ordered(env, &env.charms.borrow()) {
        if charm_limit <= 0.0 {
            break;
        }
        charm_limit -= 1.0;
        let base = base_name(&item);
        per_base.entry(base.clone()).or_default();
        conditions.insert("UsingCharm".into());
        conditions.insert(format!("Using{}", strip_whitespace(&base)));

        let mut charm_effect_inc = effect_inc + item.charm_data.as_ref().map_or(0.0, |d| d.num("effectInc"));
        if item.rarity == "MAGIC" {
            charm_effect_inc += effect_inc_magic;
        }
        let effect_mod = 1.0 + charm_effect_inc / 100.0;
        if !item.buff_mod_list.is_empty() {
            let src = scaled(&item.buff_mod_list, effect_mod);
            merge_buff(&src, &mut buffs, &base);
            merge_buff(&src, per_base.entry(base.clone()).or_default(), &base);
        }
        let mod_list = item.mod_list_for_slot(None);
        if !mod_list.is_empty() {
            let src = scaled(mod_list, effect_mod);
            let key = mod_list_key(&item, mod_list);
            merge_buff(&src, &mut buffs, &key);
            merge_buff(&src, per_base.entry(base).or_default(), &key);
        }
    }
    ctx.output.borrow_mut().set("EmptyCharms", charm_limit);
    for cond in conditions {
        mod_db.set_condition(cond, true);
    }
    for list in buffs.values() {
        mod_db.add_list(list);
    }
}
