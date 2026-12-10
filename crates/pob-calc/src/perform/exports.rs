//! The end of the party export (`buffExports`): the enemy's conditions and modifiers, the
//! player stats other members copy, and mine auras pre-stacked by their mine count.

use std::rc::Rc;

use pob_core::lua_fmt::num_to_string;
use pob_core::{Mod, TagType, Value};

use super::Ctx;
use crate::mod_store::{ModRef, StoreRef};
use crate::model::{BuffExports, ExportedBuff, Output, TableExt};

const DAMAGE_TYPES: [&str; 5] = ["Physical", "Lightning", "Cold", "Fire", "Chaos"];

/// `partyTab:setBuffExports(buffExports)`, after the enemy and player parts are added.
pub(super) fn finish(ctx: &mut Ctx) {
    let Some(mut exports) = ctx.exports.take() else { return };
    enemy_exports(&ctx.enemy_db, &mut exports);
    let output = ctx.output.borrow();
    player_mods(ctx, &output, &mut exports);
    prestack_mine_auras(&mut exports);
    link_player_mods(ctx, &output, &mut exports);
    *ctx.env.build.buff_exports.borrow_mut() = Some(exports);
}

/// The enemy's conditions, and its resistance, damage, action speed, crit and multiplier
/// mods that come from this build rather than the config or a party member.
fn enemy_exports(enemy_db: &StoreRef, exports: &mut BuffExports) {
    let Some(mods) = enemy_db.storage_db() else { return };
    let first_value = |name: &str| mods.get(name).and_then(|list| list.first()).is_some_and(|m| m.value.truthy());
    for (name, list) in mods.iter() {
        if name.contains("Condition") && !name.contains("Party") {
            exports.enemy_conditions.insert(name.clone());
            continue;
        }
        if !is_exported_enemy_stat(name) {
            continue;
        }
        for m in list {
            if !is_exported_enemy_mod(m) {
                continue;
            }
            let tag_holds = m.tags.first().is_none_or(|tag| {
                let condition = tag.ty != TagType::Condition
                    || tag.str("var").is_some_and(|var| first_value(&format!("Condition:{var}")))
                    || tag.str_list("varList").first().is_some_and(|var| first_value(&format!("Condition:{var}")));
                let multiplier = tag.ty != TagType::Multiplier || tag.str("var").is_some_and(|var| first_value(&format!("Multiplier:{var}")));
                condition && multiplier
            });
            if tag_holds {
                exports.enemy_mods.entry(name.clone()).or_default().push(m.clone());
            }
        }
    }
}

fn is_exported_enemy_stat(name: &str) -> bool {
    (name.contains("Resist") && !name.contains("Totem") && !name.contains("Max"))
        || name.contains("Damage")
        || name.contains("ActionSpeed")
        || name.contains("SelfCrit")
        || (name.contains("Multiplier") && !name.contains("Max") && !name.contains("Impale"))
}

fn is_exported_enemy_mod(m: &Mod) -> bool {
    let source = m.source.as_deref().unwrap_or_default();
    let zero = matches!(m.value, Value::Num(v) if v == 0.0);
    let curse_or_aura = m.tags.iter().any(|tag| matches!(tag.str("effectType"), Some("Curse" | "AuraDebuff")));
    !zero && source != "EnemyConfig" && source != "Base" && !source.contains("Delirious") && !source.starts_with("Party") && !curse_or_aura
}

/// The player's resistances, maximum endurance charges, movement speed and fortification
/// for the party members whose stats copy them.
fn player_mods(ctx: &Ctx, output: &Output, exports: &mut BuffExports) {
    let mod_db = &ctx.env.mod_db;
    for damage_type in DAMAGE_TYPES {
        let Some(resist) = output.get(&format!("{damage_type}Resist")) else { continue };
        if mod_db.flag(None, &[&format!("Enemy{damage_type}ResistEqualToYours")]) {
            exports.player_mods.insert(format!("Enemy{damage_type}ResistEqualToYours"));
            exports.player_mods.insert(format!("{damage_type}Resist={}", num_to_string(resist)));
        }
    }
    if let Some(max) = output.get("EnduranceChargesMax")
        && mod_db.flag(None, &["PartyMemberMaximumEnduranceChargesEqualToYours"])
    {
        exports.player_mods.insert("PartyMemberMaximumEnduranceChargesEqualToYours".into());
        exports.player_mods.insert(format!("EnduranceChargesMax={}", num_to_string(max)));
    }
    exports.player_mods.insert(format!("MovementSpeedMod|percent|max={}", num_to_string(output.num("MovementSpeedMod") * 100.0)));
    if exports.extra_aura.iter().any(|m| m.name == "YourFortifyEqualToParent") {
        exports.player_mods.insert("PartyMemberFortifyEqualToYours".into());
        exports.player_mods.insert(format!("FortificationStacks={}", num_to_string(output.num("FortificationStacks"))));
    }
}

/// Mine auras scaled by the enemy's `Multiplier:<aura>Stack`, which leaves the exported
/// enemy mods; auras without stacks are dropped.
fn prestack_mine_auras(exports: &mut BuffExports) {
    let mines: Vec<String> = exports.aura.keys().filter(|name| name.contains("Mine") && !name.contains(" Limit")).cloned().collect();
    for name in mines {
        let stacks = exports.enemy_mods.remove(&format!("Multiplier:{name}Stack"));
        let stack_count = match stacks.as_deref() {
            Some([single]) => single.value.num_or(0.0),
            _ => 0.0,
        };
        for key in [name.clone(), format!("{name} Limit")] {
            let Some(aura) = exports.aura.remove(&key) else { continue };
            if stack_count != 0.0 {
                exports.aura.insert(key, stacked(aura, stack_count));
            }
        }
    }
}

/// The mods that scale with `ActiveMineCount`, multiplied by the stack count instead.
fn stacked(aura: ExportedBuff, stack_count: f64) -> ExportedBuff {
    let stack = |m: &ModRef| {
        let Some(index) = m.tags.iter().position(|tag| tag.str("effectStackVar") == Some("ActiveMineCount")) else { return m.clone() };
        let mut m = (**m).clone();
        m.tags[index].set("effectStackVar", Value::Nil);
        m.value = Value::Num(m.value.num_or(0.0) * stack_count);
        Rc::new(m)
    };
    ExportedBuff { mod_list: aura.mod_list.iter().map(stack).collect(), ..aura }
}

/// The player stats the exported links copy to the linked member.
fn link_player_mods(ctx: &Ctx, output: &Output, exports: &mut BuffExports) {
    let stat = |key: &str| format!("{key}={}", output.get(key).map_or("nil".into(), num_to_string));
    let mut stats = Vec::new();
    for (name, link) in &exports.link {
        if name == "Flame Link" {
            stats.push(stat("Life"));
        }
        for m in &link.mod_list {
            match m.name.as_str() {
                "MaximumBlockAttackChanceIsEqualToParent" => stats.push(stat("BlockChanceMax")),
                "BlockAttackChanceIsEqualToParent" => stats.push(stat("BlockChance")),
                "TakenFromParentESBeforeYou" => stats.push(stat("EnergyShieldRecoveryCap")),
                "MainHandCritIsEqualToParent" => stats.push(main_hand_crit(ctx, output)),
                _ => {}
            }
        }
    }
    exports.player_mods.extend(stats);
}

fn main_hand_crit(ctx: &Ctx, output: &Output) -> String {
    let crit = match output.child("MainHand") {
        Some(main_hand) => main_hand.borrow().get("CritChance"),
        None => ctx.env.player.weapon_data1().borrow().opt_num("CritChance"),
    };
    format!("MainHand.CritChance={}", crit.map_or("nil".into(), num_to_string))
}
