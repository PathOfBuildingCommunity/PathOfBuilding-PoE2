//! Block, spell suppression and dodge chances.

use pob_core::common::round;
use pob_core::lua_fmt::num_to_string;
use pob_core::{Mod, ModType};

use super::OutputAccess;
use crate::calc_tools;
use crate::model::{ActorRef, Env, OutputRef, TableExt};

/// The block section of `calcs.defence`.
pub(super) fn block(env: &Env, actor: &ActorRef) {
    let db = actor.mod_db();
    let enemy_db = actor.enemy().expect("actor has an enemy").mod_db();
    let output = actor.output();
    let data = pob_data::global();
    let block_chance_cap = data.misc_num("BlockChanceCap");
    let linked_output = |linked: Option<ActorRef>, key: &str| linked.map_or(0.0, |a| a.output().num(key));

    let block_max_override = db.override_num(None, &["BlockChanceMax"]);
    if db.flag(None, &["MaxBlockChanceModsApplyMaxResist"]) {
        output.put("BlockChanceMax", block_max_override.unwrap_or_else(|| db.sum(ModType::Base, None, &["BaseBlockChanceMax"])));
    } else {
        let max = block_max_override
            .unwrap_or_else(|| db.sum(ModType::Base, None, &["BaseBlockChanceMax"]) + db.sum(ModType::Base, None, &["BlockChanceMax"]));
        output.put("BlockChanceMax", max.min(block_chance_cap));
    }
    if db.flag(None, &["MaximumBlockAttackChanceIsEqualToParent"]) {
        output.put("BlockChanceMax", linked_output(actor.parent(), "BlockChanceMax"));
    } else if db.flag(None, &["MaximumBlockAttackChanceIsEqualToPartyMember"]) {
        output.put("BlockChanceMax", linked_output(actor.party_members(), "BlockChanceMax"));
    }
    output.put("BlockChanceOverCap", 0.0);
    output.put("SpellBlockChanceOverCap", 0.0);
    let mut base_block_chance = 0.0;
    for slot in ["Weapon 2", "Weapon 3"] {
        if let Some(armour_data) = actor.item(slot).and_then(|item| item.armour_data.clone()) {
            base_block_chance += armour_data.num("BlockChance");
        }
    }
    output.put("ShieldBlockChance", base_block_chance);
    base_block_chance = db.override_num(None, &["ReplaceShieldBlock"]).unwrap_or(base_block_chance);
    let block_chance_max = output.num("BlockChanceMax");
    if db.flag(None, &["BlockAttackChanceIsEqualToParent"]) {
        output.put("BlockChance", linked_output(actor.parent(), "BlockChance").min(block_chance_max));
    } else if db.flag(None, &["BlockAttackChanceIsEqualToPartyMember"]) {
        output.put("BlockChance", linked_output(actor.party_members(), "BlockChance").min(block_chance_max));
    } else if db.flag(None, &["MaxBlockIfNotBlockedRecently"]) {
        output.put("BlockChance", block_chance_max);
    } else {
        let inc = db.sum(ModType::Inc, None, &["BlockChance"]);
        let more = db.more(None, &["BlockChance"]);
        let total_block_chance = round((base_block_chance + db.sum(ModType::Base, None, &["BlockChance"])) * (1.0 + inc / 100.0) * more);
        output.put("BlockChance", total_block_chance.min(block_chance_max));
        output.put("BlockChanceOverCap", (total_block_chance - block_chance_max).max(0.0));
    }
    let projectile_block = output.num("BlockChance")
        + db.sum(ModType::Base, None, &["ProjectileBlockChance"]) * calc_tools::mod_mult(&db, None, &["BlockChance"]);
    output.put("ProjectileBlockChance", projectile_block.min(block_chance_max));
    if db.flag(None, &["SpellBlockChanceMaxIsBlockChanceMax"]) {
        output.put("SpellBlockChanceMax", block_chance_max);
    } else {
        let max = block_max_override.unwrap_or_else(|| {
            db.sum(ModType::Base, None, &["BaseSpellBlockChanceMax"])
                + db.sum(ModType::Base, None, &["SpellBlockChanceMax"])
                + db.sum(ModType::Base, None, &["BlockChanceMax"])
        });
        output.put("SpellBlockChanceMax", max.min(block_chance_cap));
    }
    let spell_block_max = output.num("SpellBlockChanceMax");
    if db.flag(None, &["MaxSpellBlockIfNotBlockedRecently"]) {
        output.put("SpellBlockChance", spell_block_max);
        output.put("SpellProjectileBlockChance", spell_block_max);
    } else if db.flag(None, &["SpellBlockChanceIsBlockChance"]) {
        output.put("SpellBlockChance", output.num("BlockChance"));
        output.put("SpellProjectileBlockChance", output.num("ProjectileBlockChance"));
        output.put("SpellBlockChanceOverCap", output.num("BlockChanceOverCap"));
    } else {
        let inc = db.sum(ModType::Inc, None, &["BlockChance"]);
        let more = db.more(None, &["BlockChance"]);
        // The Lua scales only the spell block mods, not the block chance it adds them to.
        let total_spell_block_chance = round(output.num("BlockChance") + db.sum(ModType::Base, None, &["SpellBlockChance"]) * (1.0 + inc / 100.0) * more);
        output.put("SpellBlockChance", total_spell_block_chance.min(spell_block_max));
        output.put("SpellBlockChanceOverCap", (total_spell_block_chance - spell_block_max).max(0.0));
        let spell_projectile_block_chance = (output.num("SpellBlockChance")
            + db.sum(ModType::Base, None, &["ProjectileSpellBlockChance"]) * calc_tools::mod_mult(&db, None, &["SpellBlockChance"]))
        .min(spell_block_max);
        output.put("SpellProjectileBlockChance", spell_projectile_block_chance.max(output.num("ProjectileBlockChance")).max(0.0));
    }
    if let Some(breakdown) = actor.breakdown() {
        let n = num_to_string;
        let mut bd = breakdown.borrow_mut();
        bd.set_lines("BlockChance", vec![
            format!("Base: {}%", n(base_block_chance)),
            format!("Max: {}%", n(output.num("BlockChanceMax"))),
            format!("Total: {}%", n(output.num("BlockChance") + output.num("BlockChanceOverCap"))),
        ]);
        bd.set_lines("SpellBlockChance", vec![
            format!("Max: {}%", n(output.num("SpellBlockChanceMax"))),
            format!("Total: {}%", n(output.num("SpellBlockChance") + output.num("SpellBlockChanceOverCap"))),
        ]);
    }
    if db.flag(None, &["CannotBlockAttacks"]) || enemy_db.flag(None, &["CannotBeBlocked"]) {
        output.put("BlockChance", 0.0);
        output.put("ProjectileBlockChance", 0.0);
    }
    if db.flag(None, &["CannotBlockSpells"]) || enemy_db.flag(None, &["CannotBeBlocked"]) {
        output.put("SpellBlockChance", 0.0);
        output.put("SpellProjectileBlockChance", 0.0);
    }
    let unlucky_worst_of = env.config_input().opt_num("EHPUnluckyWorstOf").unwrap_or(1.0);
    for block_type in ["BlockChance", "ProjectileBlockChance", "SpellBlockChance", "SpellProjectileBlockChance"] {
        let effective_key = format!("Effective{block_type}");
        let effective = if env.mode_effective.get() {
            (output.num(block_type) - enemy_db.sum(ModType::Base, None, &["reduceEnemyBlock"])).max(0.0)
        } else {
            output.num(block_type)
        };
        output.put(effective_key.clone(), effective);
        let mut luck = 1.0;
        if env.mode_effective.get() {
            let lucky = if db.flag(None, &[&format!("{block_type}IsLucky")]) { 2.0 } else { 1.0 };
            let unlucky = if db.flag(None, &[&format!("{block_type}IsUnlucky")]) { 2.0 } else { 1.0 };
            luck = luck * lucky / unlucky;
        }
        luck /= unlucky_worst_of;
        apply_luck(&output, &effective_key, luck);
    }
    let average = (output.num("EffectiveBlockChance")
        + output.num("EffectiveProjectileBlockChance")
        + output.num("EffectiveSpellBlockChance")
        + output.num("EffectiveSpellProjectileBlockChance"))
        / 4.0;
    output.put("EffectiveAverageBlockChance", average);
    output.put("BlockEffect", 100.0 - db.sum(ModType::Base, None, &["BlockEffect"]));
    if output.num("BlockEffect") != 0.0 {
        output.put("ShowBlockEffect", true);
        output.put("DamageTakenOnBlock", 100.0 - output.num("BlockEffect"));
    }
}

/// Re-rolls a chance until the luck factor reaches 1: lucky halves the miss chance
/// squared, unlucky squares the chance.
fn apply_luck(output: &OutputRef, key: &str, mut luck: f64) {
    while luck != 1.0 {
        let chance = output.num(key);
        if luck > 1.0 {
            luck /= 2.0;
            output.put(key, (1.0 - (1.0 - chance / 100.0).powi(2)) * 100.0);
        } else {
            luck *= 2.0;
            output.put(key, chance / 100.0 * chance);
        }
    }
}

/// The spell suppression and dodge sections of `calcs.defence`. Returns the
/// `spellSuppressionChance` local the later sections read.
pub(super) fn suppression_and_dodge(env: &Env, actor: &ActorRef) -> f64 {
    let db = actor.mod_db();
    let enemy = actor.enemy().expect("actor has an enemy");
    let enemy_db = enemy.mod_db();
    let output = actor.output();
    let data = pob_data::global();
    let suppression_cap = data.misc_num("SuppressionChanceCap");

    let spell_suppression_chance = db.sum(ModType::Base, None, &["SpellSuppressionChance"]);
    let total_spell_suppression_chance = db.override_num(None, &["SpellSuppressionChance"]).unwrap_or(spell_suppression_chance);

    if db.flag(None, &["ConvertSpellSuppressionToSpellDodge"]) {
        db.add_mod(Mod::new("SpellDodgeChance", ModType::Base, spell_suppression_chance / 2.0).with_source("Acrobatics"));
    }

    output.put("SpellSuppressionChance", total_spell_suppression_chance.min(suppression_cap));
    output.put(
        "SpellSuppressionEffect",
        (data.misc_num("SuppressionEffect") + db.sum(ModType::Base, None, &["SpellSuppressionEffect"])).max(0.0),
    );

    let effective = if enemy_db.flag(None, &["CannotBeSuppressed"]) { 0.0 } else { output.num("SpellSuppressionChance") };
    output.put("EffectiveSpellSuppressionChance", effective);
    let mut luck = 1.0;
    if env.mode_effective.get() {
        let lucky = if db.flag(None, &["SpellSuppressionChanceIsLucky"]) { 2.0 } else { 1.0 };
        let unlucky = if db.flag(None, &["SpellSuppressionChanceIsUnlucky"]) { 2.0 } else { 1.0 };
        luck = luck * lucky / unlucky;
    }
    luck /= env.config_input().opt_num("EHPUnluckyWorstOf").unwrap_or(1.0);
    apply_luck(&output, "EffectiveSpellSuppressionChance", luck);

    output.put("SpellSuppressionChanceOverCap", (total_spell_suppression_chance - suppression_cap).max(0.0));

    let total_attack_dodge_chance = db.sum(ModType::Base, None, &["AttackDodgeChance"]);
    let total_spell_dodge_chance = db.sum(ModType::Base, None, &["SpellDodgeChance"]);
    let attack_dodge_chance_max = data.misc_num("DodgeChanceCap");
    let spell_dodge_chance_max = db.override_num(None, &["SpellDodgeChanceMax"]).unwrap_or_else(|| db.sum(ModType::Base, None, &["SpellDodgeChanceMax"]));
    let enemy_reduce_dodge_chance = enemy_db.sum(ModType::Base, None, &["reduceEnemyDodge"]);
    let cannot_be_dodged = enemy_db.flag(None, &["CannotBeDodged"]);

    output.put("AttackDodgeChance", total_attack_dodge_chance.min(attack_dodge_chance_max));
    let effective_attack =
        if cannot_be_dodged { 0.0 } else { (total_attack_dodge_chance - enemy_reduce_dodge_chance).max(0.0).min(attack_dodge_chance_max) };
    output.put("EffectiveAttackDodgeChance", effective_attack);
    output.put("SpellDodgeChance", total_spell_dodge_chance.min(spell_dodge_chance_max));
    let effective_spell =
        if cannot_be_dodged { 0.0 } else { (total_spell_dodge_chance - enemy_reduce_dodge_chance).max(0.0).min(spell_dodge_chance_max) };
    output.put("EffectiveSpellDodgeChance", effective_spell);
    if env.mode_effective.get() && db.flag(None, &["DodgeChanceIsUnlucky"]) {
        output.put("EffectiveAttackDodgeChance", effective_attack / 100.0 * effective_attack);
        output.put("EffectiveSpellDodgeChance", effective_spell / 100.0 * effective_spell);
    }
    output.put("AttackDodgeChanceOverCap", (total_attack_dodge_chance - attack_dodge_chance_max).max(0.0));
    output.put("SpellDodgeChanceOverCap", (total_spell_dodge_chance - spell_dodge_chance_max).max(0.0));

    let enemy_speed = env
        .config_input()
        .opt_num("enemySpeed")
        .or_else(|| env.config_placeholder().opt_num("enemySpeed"))
        .unwrap_or(700.0);
    let enemy_skill_time = enemy_speed / (1.0 + enemy_db.sum(ModType::Inc, None, &["Speed"]) / 100.0) / 1000.0 / crate::perform::action_speed_mod(&enemy);
    output.put("enemySkillTime", enemy_skill_time);

    if let Some(breakdown) = actor.breakdown() {
        let n = num_to_string;
        let mut bd = breakdown.borrow_mut();
        bd.set_lines("AttackDodgeChance", vec![
            format!("Base: {}%", n(total_attack_dodge_chance)),
            format!("Max: {}%", n(attack_dodge_chance_max)),
            format!("Total: {}%", n(output.num("AttackDodgeChance") + output.num("AttackDodgeChanceOverCap"))),
        ]);
        bd.set_lines("SpellDodgeChance", vec![
            format!("Base: {}%", n(total_spell_dodge_chance)),
            format!("Max: {}%", n(spell_dodge_chance_max)),
            format!("Total: {}%", n(output.num("SpellDodgeChance") + output.num("SpellDodgeChanceOverCap"))),
        ]);
    }
    spell_suppression_chance
}
