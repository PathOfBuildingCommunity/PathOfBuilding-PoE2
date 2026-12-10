//! Rust calculation objects exposed to Lua as handles: `__rs_get(id, key)` reads a field
//! and `__rs_call(id, method, ...)` runs a mod store query. Lua wraps the handles in
//! proxies (see `rust_calcs.lua`).
//!
//! Fields are named as in the Lua tables they stand for. A field without a Rust
//! counterpart raises an error, so a spec that reads it fails instead of passing on a
//! missing value.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use mlua::{Lua, MultiValue, Value as LuaValue};
use pob_calc::ModCfg;
use pob_calc::mod_store::StoreRef;
use pob_calc::model::{ActorRef, EffectRef, Env, OutputRef, SkillRef};
use pob_core::{Mod, ModType, SkillType, Table, Value};
use pob_oracle::mlua;

pub enum Obj {
    Env(Rc<Env>),
    Actor(ActorRef),
    Skill(SkillRef),
    Effect(EffectRef),
    Store(StoreRef),
    Cfg(Rc<ModCfg>),
    Output(OutputRef),
    Misc(Rc<pob_calc::calcs::MiscCalculator>),
}

impl Obj {
    fn kind(&self) -> &'static str {
        match self {
            Obj::Env(_) => "env",
            Obj::Actor(_) => "actor",
            Obj::Skill(_) => "skill",
            Obj::Effect(_) => "effect",
            Obj::Store(_) => "store",
            Obj::Cfg(_) => "cfg",
            Obj::Output(_) => "output",
            Obj::Misc(_) => "misc",
        }
    }

    fn ptr(&self) -> usize {
        match self {
            Obj::Env(o) => Rc::as_ptr(o) as *const () as usize,
            Obj::Actor(o) => Rc::as_ptr(o) as *const () as usize,
            Obj::Skill(o) => Rc::as_ptr(o) as *const () as usize,
            Obj::Effect(o) => Rc::as_ptr(o) as *const () as usize,
            Obj::Store(o) => Rc::as_ptr(o) as *const () as usize,
            Obj::Cfg(o) => Rc::as_ptr(o) as *const () as usize,
            Obj::Output(o) => Rc::as_ptr(o) as *const () as usize,
            Obj::Misc(o) => Rc::as_ptr(o) as *const () as usize,
        }
    }
}

#[derive(Default)]
struct Registry {
    objects: Vec<Obj>,
    ids: HashMap<(&'static str, usize), usize>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::default();
}

pub fn clear() {
    REGISTRY.with(|r| *r.borrow_mut() = Registry::default());
}

/// Registers `obj` (once per Rust object, so the same object keeps its handle) and
/// returns its Lua handle `{ __rs = id, __kind = kind }`.
pub fn handle(lua: &Lua, obj: Obj) -> mlua::Result<LuaValue> {
    let kind = obj.kind();
    let id = REGISTRY.with(|r| {
        let mut r = r.borrow_mut();
        let key = (kind, obj.ptr());
        if let Some(id) = r.ids.get(&key) {
            return *id;
        }
        let id = r.objects.len();
        r.objects.push(obj);
        r.ids.insert(key, id);
        id
    });
    let t = lua.create_table()?;
    t.set("__rs", id)?;
    t.set("__kind", kind)?;
    Ok(LuaValue::Table(t))
}

fn with_obj<R>(id: usize, f: impl FnOnce(&Obj) -> R) -> mlua::Result<R> {
    REGISTRY.with(|r| {
        let r = r.borrow();
        let obj = r.objects.get(id).ok_or_else(|| mlua::Error::runtime(format!("rust harness: no object {id}")))?;
        Ok(f(obj))
    })
}

fn unsupported(kind: &str, key: &str) -> mlua::Error {
    mlua::Error::runtime(format!("rust harness: {kind}.{key} is not exposed (add it to spec_harness/objects.rs)"))
}

/// `__rs_get(id, key)`.
pub fn get(lua: &Lua, id: usize, key: String) -> mlua::Result<LuaValue> {
    let obj = with_obj(id, |o| match o {
        Obj::Env(e) => Obj::Env(e.clone()),
        Obj::Actor(a) => Obj::Actor(a.clone()),
        Obj::Skill(s) => Obj::Skill(s.clone()),
        Obj::Effect(e) => Obj::Effect(e.clone()),
        Obj::Store(s) => Obj::Store(s.clone()),
        Obj::Cfg(c) => Obj::Cfg(c.clone()),
        Obj::Output(o) => Obj::Output(o.clone()),
        Obj::Misc(o) => Obj::Misc(o.clone()),
    })?;
    match obj {
        Obj::Env(env) => env_field(lua, &env, &key),
        Obj::Actor(actor) => actor_field(lua, &actor, &key),
        Obj::Skill(skill) => skill_field(lua, &skill, &key),
        Obj::Effect(effect) => effect_field(lua, &effect, &key),
        Obj::Store(_) => store_field(lua, &key),
        Obj::Cfg(cfg) => cfg_field(lua, &cfg, &key),
        Obj::Output(output) => output_field(lua, &output, &key),
        Obj::Misc(_) => Err(unsupported("misc", &key)),
    }
}

fn env_field(lua: &Lua, env: &Rc<Env>, key: &str) -> mlua::Result<LuaValue> {
    match key {
        "player" => handle(lua, Obj::Actor(env.player.clone())),
        "enemy" => handle(lua, Obj::Actor(env.enemy.clone())),
        "minion" => env.minion().map_or(Ok(LuaValue::Nil), |m| handle(lua, Obj::Actor(m))),
        "modDB" => handle(lua, Obj::Store(env.mod_db.clone())),
        "enemyDB" => handle(lua, Obj::Store(env.enemy_db.clone())),
        "itemModDB" => handle(lua, Obj::Store(env.item_mod_db.clone())),
        "mode" => str_value(lua, env.mode.as_str()),
        "weaponSetValidationSkillList" => {
            let Some(skills) = env.weapon_set_validation_skill_list.borrow().clone() else { return Ok(LuaValue::Nil) };
            let t = lua.create_table()?;
            for skill in skills {
                t.push(handle(lua, Obj::Skill(skill))?)?;
            }
            Ok(LuaValue::Table(t))
        }
        "enemyLevel" => Ok(LuaValue::Number(env.enemy_level)),
        "weaponSet" => Ok(LuaValue::Number(env.weapon_set.get() as f64)),
        "weaponSetEnvs" => {
            let Some(envs) = env.weapon_set_envs.borrow().clone() else { return Ok(LuaValue::Nil) };
            let t = lua.create_table()?;
            for (set, set_env) in envs {
                t.set(set, handle(lua, Obj::Env(set_env))?)?;
            }
            Ok(LuaValue::Table(t))
        }
        "itemWarnings" => {
            let t = lua.create_table()?;
            for (kind, lines) in env.item_warnings.borrow().iter() {
                let list = lua.create_table()?;
                for line in lines {
                    list.push(warning_entry(lua, kind, line)?)?;
                }
                t.set(kind.as_str(), list)?;
            }
            Ok(LuaValue::Table(t))
        }
        "grantedPassives" => {
            let t = lua.create_table()?;
            for id in env.granted_passives.borrow().iter() {
                t.set(*id, true)?;
            }
            Ok(LuaValue::Table(t))
        }
        "radiusJewelList" => {
            let t = lua.create_table()?;
            for jewel in env.radius_jewel_list.borrow().iter() {
                let row = lua.create_table()?;
                row.set("type", jewel.ty.as_str())?;
                row.set("nodeId", jewel.node_id)?;
                row.set("effectScale", jewel.effect_scale)?;
                t.push(row)?;
            }
            Ok(LuaValue::Table(t))
        }
        "conditionsUsed" | "enemyConditionsUsed" | "minionConditionsUsed" | "multipliersUsed" | "enemyMultipliersUsed"
        | "perStatsUsed" | "enemyPerStatsUsed" | "tagTypesUsed" | "modsUsed" | "skillsUsed" => used_table(lua, env, key),
        _ => Err(unsupported("env", key)),
    }
}

/// The `*Used` tables of a MAIN pass, as `{ [name] = true }` (the Lua values are mod lists;
/// specs only test them for nil).
fn used_table(lua: &Lua, env: &Env, key: &str) -> mlua::Result<LuaValue> {
    let used = env.used.borrow();
    let Some(used) = used.as_ref() else { return Ok(LuaValue::Nil) };
    let names: Vec<&String> = match key {
        "conditionsUsed" => used.conditions_used.keys().collect(),
        "enemyConditionsUsed" => used.enemy_conditions_used.keys().collect(),
        "minionConditionsUsed" => used.minion_conditions_used.keys().collect(),
        "multipliersUsed" => used.multipliers_used.keys().collect(),
        "enemyMultipliersUsed" => used.enemy_multipliers_used.keys().collect(),
        "perStatsUsed" => used.per_stats_used.keys().collect(),
        "enemyPerStatsUsed" => used.enemy_per_stats_used.keys().collect(),
        "tagTypesUsed" => used.tag_types_used.keys().collect(),
        "modsUsed" => used.mods_used.keys().collect(),
        _ => used.skills_used.iter().collect(),
    };
    let t = lua.create_table()?;
    t.set("__presence", true)?;
    for name in names {
        t.set(name.as_str(), true)?;
    }
    Ok(LuaValue::Table(t))
}

fn actor_field(lua: &Lua, actor: &ActorRef, key: &str) -> mlua::Result<LuaValue> {
    match key {
        "output" => handle(lua, Obj::Output(actor.output())),
        "modDB" => handle(lua, Obj::Store(actor.mod_db())),
        "enemy" => actor.enemy().map_or(Ok(LuaValue::Nil), |e| handle(lua, Obj::Actor(e))),
        "mainSkill" => actor.main_skill().map_or(Ok(LuaValue::Nil), |s| handle(lua, Obj::Skill(s))),
        "activeSkillList" => {
            let t = lua.create_table()?;
            for skill in actor.active_skills() {
                t.push(handle(lua, Obj::Skill(skill))?)?;
            }
            Ok(LuaValue::Table(t))
        }
        "weaponData1" => table_value(lua, &actor.weapon_data1().borrow()),
        "weaponData2" => table_value(lua, &actor.weapon_data2().borrow()),
        "level" => Ok(LuaValue::Number(actor.level.get())),
        "breakdown" => {
            let Some(breakdown) = actor.breakdown() else { return Ok(LuaValue::Nil) };
            breakdown_to_lua(lua, &breakdown.borrow()).map(LuaValue::Table)
        }
        "spectreLifeList" | "companionLifeList" => {
            let list = if key == "spectreLifeList" { &actor.spectre_life_list } else { &actor.companion_life_list };
            let Some(list) = list.borrow().clone() else { return Ok(LuaValue::Nil) };
            let t = lua.create_table()?;
            for ally in list {
                let entry = lua.create_table()?;
                entry.set("name", ally.name.as_str())?;
                entry.set("life", ally.life)?;
                t.push(entry)?;
            }
            Ok(LuaValue::Table(t))
        }
        _ => Err(unsupported("actor", key)),
    }
}

fn skill_field(lua: &Lua, skill: &SkillRef, key: &str) -> mlua::Result<LuaValue> {
    match key {
        "infoMessage" => opt_str(lua, skill.info_message.borrow().as_deref()),
        "infoMessage2" => opt_str(lua, skill.info_message2.borrow().as_deref()),
        "infoTrigger" => opt_str(lua, skill.info_trigger.borrow().as_deref()),
        "disableReason" => opt_str(lua, skill.disable_reason.borrow().as_deref()),
        "slotName" => opt_str(lua, skill.slot_name.borrow().as_deref()),
        "skillPart" => Ok(skill.skill_part.get().map_or(LuaValue::Nil, LuaValue::Number)),
        "skillData" => table_value(lua, &skill.skill_data.borrow()),
        "skillModList" => handle(lua, Obj::Store(skill.skill_mod_list())),
        "baseSkillModList" => skill.base_skill_mod_list().map_or(Ok(LuaValue::Nil), |s| handle(lua, Obj::Store(s))),
        "skillCfg" => handle(lua, Obj::Cfg(Rc::new(skill.skill_cfg().clone()))),
        "weapon1Cfg" => skill.weapon1_cfg.borrow().clone().map_or(Ok(LuaValue::Nil), |c| handle(lua, Obj::Cfg(Rc::new(c)))),
        "weapon2Cfg" => skill.weapon2_cfg.borrow().clone().map_or(Ok(LuaValue::Nil), |c| handle(lua, Obj::Cfg(Rc::new(c)))),
        "activeEffect" => handle(lua, Obj::Effect(skill.active_effect.clone())),
        "supportList" => {
            let t = lua.create_table()?;
            for effect in &skill.support_list {
                t.push(handle(lua, Obj::Effect(effect.clone()))?)?;
            }
            Ok(LuaValue::Table(t))
        }
        "effectList" => {
            let t = lua.create_table()?;
            for effect in skill.effect_list.borrow().iter() {
                t.push(handle(lua, Obj::Effect(effect.clone()))?)?;
            }
            Ok(LuaValue::Table(t))
        }
        "skillTypes" => skill_type_set(lua, skill.skill_types.borrow().iter().copied()),
        "skillFlags" => {
            let t = lua.create_table()?;
            for flag in skill.skill_flags(false).iter() {
                t.set(flag.as_str(), true)?;
            }
            Ok(LuaValue::Table(t))
        }
        "minion" => skill.minion().map_or(Ok(LuaValue::Nil), |m| handle(lua, Obj::Actor(m))),
        "minionList" => lua.create_sequence_from(skill.minion_list.borrow().iter().map(String::as_str)).map(LuaValue::Table),
        "triggeredBy" => skill.triggered_by.borrow().clone().map_or(Ok(LuaValue::Nil), |e| handle(lua, Obj::Effect(e))),
        "weapon1Flags" => Ok(LuaValue::Number(skill.weapon1_flags.get() as f64)),
        "weapon2Flags" => Ok(LuaValue::Number(skill.weapon2_flags.get() as f64)),
        _ => {
            let extra = skill.extra.borrow();
            match extra.get(key) {
                Some(value) => value_to_lua(lua, value),
                None => Err(unsupported("skill", key)),
            }
        }
    }
}

fn effect_field(lua: &Lua, effect: &EffectRef, key: &str) -> mlua::Result<LuaValue> {
    match key {
        "grantedEffect" => {
            let ge = effect.granted_effect;
            let t = lua.create_table()?;
            t.set("id", ge.id.as_str())?;
            t.set("name", ge.name.as_str())?;
            t.set("support", ge.support)?;
            t.set("color", ge.color)?;
            t.set("skillTypes", skill_type_set(lua, ge.skill_types.iter().copied())?)?;
            Ok(LuaValue::Table(t))
        }
        "level" => Ok(LuaValue::Number(effect.level())),
        "quality" => Ok(LuaValue::Number(effect.quality())),
        "superseded" => Ok(LuaValue::Boolean(effect.superseded.get())),
        "gemData" => {
            let Some(gem) = effect.gem_data else { return Ok(LuaValue::Nil) };
            let t = lua.create_table()?;
            t.set("name", gem.name.as_str())?;
            t.set("grantedEffectId", gem.granted_effect_id.as_str())?;
            let tags = lua.create_table()?;
            for tag in &gem.tags {
                tags.set(tag.as_str(), true)?;
            }
            t.set("tags", tags)?;
            Ok(LuaValue::Table(t))
        }
        "statSet" | "statSetCalcs" => {
            let sel = effect.stat_set_for(key == "statSetCalcs");
            let Some(sel) = sel.as_ref() else { return Ok(LuaValue::Nil) };
            let t = lua.create_table()?;
            t.set("index", sel.index)?;
            if let Some(set) = sel.stat_set {
                let data = lua.create_table()?;
                data.set("label", set.label.as_deref())?;
                t.set("statSet", data)?;
            }
            let flags = lua.create_table()?;
            for flag in sel.skill_flags.borrow().iter() {
                flags.set(flag.as_str(), true)?;
            }
            t.set("skillFlags", flags)?;
            Ok(LuaValue::Table(t))
        }
        _ => Err(unsupported("effect", key)),
    }
}

/// Store fields are its query methods; Lua turns the marker into a function that calls
/// `__rs_call`.
fn store_field(lua: &Lua, key: &str) -> mlua::Result<LuaValue> {
    match key {
        "Sum" | "More" | "Flag" | "Override" | "List" | "HasMod" | "Max" | "GetCondition" | "GetMultiplier" | "GetStat"
        | "Tabulate" => {
            let t = lua.create_table()?;
            t.set("__method", key)?;
            Ok(LuaValue::Table(t))
        }
        "conditions" | "multipliers" | "mods" => {
            let t = lua.create_table()?;
            t.set("__storeTable", key)?;
            Ok(LuaValue::Table(t))
        }
        _ => Err(unsupported("store", key)),
    }
}

fn cfg_field(lua: &Lua, cfg: &ModCfg, key: &str) -> mlua::Result<LuaValue> {
    match key {
        "flags" => Ok(LuaValue::Number(cfg.flags as f64)),
        "keywordFlags" => Ok(LuaValue::Number(cfg.keyword_flags as f64)),
        "skillName" => opt_str(lua, cfg.skill_name.as_deref()),
        "summonSkillName" => opt_str(lua, cfg.summon_skill_name.as_deref()),
        "slotName" => opt_str(lua, cfg.slot_name.as_deref()),
        "skillPart" => Ok(cfg.skill_part.map_or(LuaValue::Nil, LuaValue::Number)),
        "skillDist" => Ok(cfg.skill_dist.map_or(LuaValue::Nil, LuaValue::Number)),
        "skillCond" => {
            let t = lua.create_table()?;
            for (name, value) in cfg.skill_cond.own_entries() {
                t.set(name, value)?;
            }
            Ok(LuaValue::Table(t))
        }
        _ => Err(unsupported("cfg", key)),
    }
}

fn output_field(lua: &Lua, output: &OutputRef, key: &str) -> mlua::Result<LuaValue> {
    let out = output.borrow();
    if let Some(child) = out.child(key) {
        drop(out);
        return handle(lua, Obj::Output(child));
    }
    value_to_lua(lua, out.value(key))
}

/// `__rs_call(id, method, ...)`: a mod store query. The cfg argument is a cfg handle id,
/// a plain table (converted by [`cfg_from_lua`]) or nil.
pub fn call(lua: &Lua, id: usize, method: String, args: MultiValue) -> mlua::Result<LuaValue> {
    let store = with_obj(id, |o| match o {
        Obj::Store(s) => Some(s.clone()),
        _ => None,
    })?
    .ok_or_else(|| mlua::Error::runtime("rust harness: only mod stores have methods"))?;
    let args: Vec<LuaValue> = args.into_iter().collect();
    let arg = |i: usize| args.get(i).cloned().unwrap_or(LuaValue::Nil);
    let names_from = |start: usize| -> Vec<String> { args.iter().skip(start).filter_map(lua_string).collect() };
    match method.as_str() {
        "Sum" | "HasMod" => {
            let ty = lua_string(&arg(0)).and_then(|t| ModType::parse(&t)).ok_or_else(|| mlua::Error::runtime("rust harness: bad mod type"))?;
            let cfg = cfg_arg(&arg(1))?;
            let names = names_from(2);
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            if method == "Sum" {
                Ok(LuaValue::Number(store.sum(ty, cfg.as_deref(), &names)))
            } else {
                Ok(LuaValue::Boolean(store.has_mod(ty, cfg.as_deref(), &names)))
            }
        }
        "Tabulate" => {
            let ty = lua_string(&arg(0)).and_then(|t| ModType::parse(&t));
            let cfg = cfg_arg(&arg(1))?;
            let names = names_from(2);
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let t = lua.create_table()?;
            for row in store.tabulate(ty, cfg.as_deref(), &names) {
                let entry = lua.create_table()?;
                entry.set("value", value_to_lua(lua, &row.value)?)?;
                entry.set("mod", mod_to_lua(lua, &row.m)?)?;
                t.push(entry)?;
            }
            Ok(LuaValue::Table(t))
        }
        "More" | "Flag" | "Override" | "List" | "Max" => {
            let cfg = cfg_arg(&arg(0))?;
            let names = names_from(1);
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            match method.as_str() {
                "More" => Ok(LuaValue::Number(store.more(cfg.as_deref(), &names))),
                "Flag" => Ok(if store.flag(cfg.as_deref(), &names) { LuaValue::Boolean(true) } else { LuaValue::Nil }),
                "Override" => value_to_lua(lua, &store.override_value(cfg.as_deref(), &names)),
                "Max" => Ok(store.max(cfg.as_deref(), &names).map_or(LuaValue::Nil, LuaValue::Number)),
                _ => {
                    let t = lua.create_table()?;
                    for value in store.list(cfg.as_deref(), &names) {
                        t.push(value_to_lua(lua, &value)?)?;
                    }
                    Ok(LuaValue::Table(t))
                }
            }
        }
        "GetCondition" | "GetMultiplier" | "GetStat" => {
            let name = lua_string(&arg(0)).unwrap_or_default();
            let cfg = cfg_arg(&arg(1))?;
            match method.as_str() {
                "GetCondition" => Ok(LuaValue::Boolean(store.get_condition(&name, cfg.as_deref(), arg(2).as_boolean().unwrap_or(false)))),
                "GetMultiplier" => Ok(LuaValue::Number(store.get_multiplier(&name, cfg.as_deref(), arg(2).as_boolean().unwrap_or(false)))),
                _ => Ok(LuaValue::Number(store.get_stat(&name, cfg.as_deref()))),
            }
        }
        "conditions" => Ok(store.conditions.borrow().get(&lua_string(&arg(0)).unwrap_or_default()).map_or(LuaValue::Nil, |v| LuaValue::Boolean(*v))),
        "multipliers" => Ok(store.multipliers.borrow().get(&lua_string(&arg(0)).unwrap_or_default()).map_or(LuaValue::Nil, |v| LuaValue::Number(*v))),
        "mods" => {
            let mods = store.mods_named(&lua_string(&arg(0)).unwrap_or_default());
            if mods.is_empty() {
                return Ok(LuaValue::Nil);
            }
            let t = lua.create_table()?;
            for m in &mods {
                t.push(mod_to_lua(lua, m)?)?;
            }
            Ok(LuaValue::Table(t))
        }
        _ => Err(unsupported("store", &method)),
    }
}

fn cfg_arg(value: &LuaValue) -> mlua::Result<Option<Rc<ModCfg>>> {
    match value {
        LuaValue::Nil => Ok(None),
        LuaValue::Integer(_) | LuaValue::Number(_) => {
            let id = match value {
                LuaValue::Integer(i) => *i as usize,
                LuaValue::Number(n) => *n as usize,
                _ => unreachable!(),
            };
            with_obj(id, |o| match o {
                Obj::Cfg(c) => Ok(Some(c.clone())),
                _ => Err(mlua::Error::runtime("rust harness: cfg handle expected")),
            })?
        }
        LuaValue::Table(t) => cfg_from_lua(t).map(|c| Some(Rc::new(c))),
        // Lua indexes a string cfg through the string metatable, so every field reads nil.
        LuaValue::String(_) => Ok(Some(Rc::new(ModCfg::default()))),
        _ => Err(mlua::Error::runtime("rust harness: bad cfg argument")),
    }
}

/// A cfg table built by the spec itself (`{ flags = ModFlag.Spell, keywordFlags = ... }`).
fn cfg_from_lua(t: &mlua::Table) -> mlua::Result<ModCfg> {
    let mut cfg = ModCfg::default();
    for pair in t.pairs::<String, LuaValue>() {
        let (key, value) = pair?;
        match key.as_str() {
            "flags" => cfg.flags = lua_number(&value).unwrap_or(0.0) as u64,
            "keywordFlags" => cfg.keyword_flags = lua_number(&value).unwrap_or(0.0) as u64,
            "skillName" => cfg.skill_name = lua_string(&value),
            "slotName" => cfg.slot_name = lua_string(&value),
            "source" => cfg.source = lua_string(&value),
            "actor" => cfg.actor = lua_string(&value),
            "skillDist" => cfg.skill_dist = lua_number(&value),
            "skillCond" => {
                if let LuaValue::Table(cond) = value {
                    for entry in cond.pairs::<String, bool>() {
                        let (name, v) = entry?;
                        cfg.skill_cond.set(name, v);
                    }
                }
            }
            _ => return Err(mlua::Error::runtime(format!("rust harness: cfg.{key} is not supported in spec-built cfg tables"))),
        }
    }
    Ok(cfg)
}

fn lua_number(value: &LuaValue) -> Option<f64> {
    match value {
        LuaValue::Integer(i) => Some(*i as f64),
        LuaValue::Number(n) => Some(*n),
        _ => None,
    }
}

fn lua_string(value: &LuaValue) -> Option<String> {
    match value {
        LuaValue::String(s) => Some(s.to_string_lossy().to_string()),
        _ => None,
    }
}

fn str_value(lua: &Lua, s: &str) -> mlua::Result<LuaValue> {
    lua.create_string(s).map(LuaValue::String)
}

fn opt_str(lua: &Lua, s: Option<&str>) -> mlua::Result<LuaValue> {
    s.map_or(Ok(LuaValue::Nil), |s| str_value(lua, s))
}

/// `{ [SkillType.X] = true }`, keyed by the numeric skill type like the Lua.
fn skill_type_set(lua: &Lua, types: impl Iterator<Item = SkillType>) -> mlua::Result<LuaValue> {
    let t = lua.create_table()?;
    for ty in types {
        t.set(ty.0, true)?;
    }
    Ok(LuaValue::Table(t))
}

fn table_value(lua: &Lua, table: &Table) -> mlua::Result<LuaValue> {
    table_to_lua(lua, table).map(LuaValue::Table)
}

pub fn table_to_lua(lua: &Lua, table: &Table) -> mlua::Result<mlua::Table> {
    let t = lua.create_table()?;
    for value in &table.seq {
        t.push(value_to_lua(lua, value)?)?;
    }
    for (key, value) in &table.map {
        match key.parse::<i64>() {
            Ok(n) if n.to_string() == *key => t.set(n, value_to_lua(lua, value)?)?,
            _ => t.set(key.as_str(), value_to_lua(lua, value)?)?,
        }
    }
    Ok(t)
}

pub fn value_to_lua(lua: &Lua, value: &Value) -> mlua::Result<LuaValue> {
    Ok(match value {
        Value::Nil => LuaValue::Nil,
        Value::Bool(b) => LuaValue::Boolean(*b),
        Value::Num(n) => LuaValue::Number(*n),
        Value::Str(s) => LuaValue::String(lua.create_string(s)?),
        Value::Table(t) => LuaValue::Table(table_to_lua(lua, t)?),
        Value::Mod(m) => mod_to_lua(lua, m)?,
    })
}

fn mod_to_lua(lua: &Lua, m: &Mod) -> mlua::Result<LuaValue> {
    table_to_lua(lua, &m.to_table()).map(LuaValue::Table)
}

/// `modLib.parseMod(line)` by the Rust parser: the mod list (or nil) and the unparsed rest.
pub fn parse_mod(lua: &Lua, line: String) -> mlua::Result<(LuaValue, Option<String>)> {
    let (mods, extra) = pob_engine::parse_item_line(&line);
    let Some(mods) = mods else { return Ok((LuaValue::Nil, extra)) };
    let t = lua.create_table()?;
    for m in &mods {
        t.push(mod_to_lua(lua, m)?)?;
    }
    Ok((LuaValue::Table(t), extra))
}

const DMG_TYPES: [&str; 5] = ["Physical", "Lightning", "Cold", "Fire", "Chaos"];

fn actor_of(id: usize) -> mlua::Result<ActorRef> {
    with_obj(id, |o| match o {
        Obj::Actor(a) => Ok(a.clone()),
        _ => Err(mlua::Error::runtime("rust harness: actor handle expected")),
    })?
}

/// `calcs.takenHitFromDamage(rawDamage, damageType, actor)` on a Rust actor.
pub fn taken_hit(lua: &Lua, id: usize, raw: f64, damage_type: String) -> mlua::Result<(f64, mlua::Table)> {
    let actor = actor_of(id)?;
    let (total, parts) = pob_calc::defence::taken_hit_from_damage(raw, &damage_type, &actor);
    let damages = lua.create_table()?;
    for (name, value) in DMG_TYPES.iter().zip(parts) {
        damages.set(*name, value)?;
    }
    Ok((total, damages))
}

/// `calcs.actionSpeedMod(actor)` on a Rust actor.
pub fn action_speed_mod(id: usize) -> mlua::Result<f64> {
    Ok(pob_calc::perform::action_speed_mod(&actor_of(id)?))
}

/// `calcs.reducePoolsByDamage(nil, damageTable, actor)` on a Rust actor: the scalar pools.
pub fn reduce_pools(lua: &Lua, id: usize, damages: mlua::Table) -> mlua::Result<mlua::Table> {
    let actor = actor_of(id)?;
    let mut parts: pob_calc::defence::DamageParts = [None; 5];
    for (slot, name) in parts.iter_mut().zip(DMG_TYPES) {
        *slot = damages.get::<Option<f64>>(name)?;
    }
    let pools = pob_calc::defence::reduce_pools_by_damage(None, &parts, &actor);
    let t = lua.create_table()?;
    t.set("Ward", pools.ward)?;
    t.set("EnergyShield", pools.energy_shield)?;
    t.set("Mana", pools.mana)?;
    t.set("Life", pools.life)?;
    t.set("LifeLossLostOverTime", pools.life_loss_lost_over_time)?;
    t.set("LifeBelowHalfLossLostOverTime", pools.life_below_half_loss_lost_over_time)?;
    t.set("OverkillDamage", pools.overkill_damage)?;
    t.set("hitPoolRemaining", pools.hit_pool_remaining)?;
    let allies = lua.create_table()?;
    for ally in &pools.allies {
        let entry = lua.create_table()?;
        entry.set("remaining", ally.remaining)?;
        entry.set("percent", ally.percent)?;
        allies.set(ally.name, entry)?;
    }
    t.set("AlliesTakenBeforeYou", allies)?;
    Ok(t)
}

/// A Lua table as a [`Table`]: the sequence part goes to `seq`, other keys to `map`.
pub fn lua_to_table(t: &mlua::Table) -> mlua::Result<Table> {
    let mut out = Table::new();
    let len = t.raw_len();
    for i in 1..=len {
        out.seq.push(lua_to_value(t.raw_get(i)?)?);
    }
    for pair in t.pairs::<LuaValue, LuaValue>() {
        let (k, v) = pair?;
        let key = match k {
            LuaValue::Integer(i) if i >= 1 && (i as usize) <= len => continue,
            LuaValue::Integer(i) => i.to_string(),
            LuaValue::Number(n) => n.to_string(),
            LuaValue::String(s) => s.to_str()?.to_string(),
            _ => continue,
        };
        out.set(key, lua_to_value(v)?);
    }
    Ok(out)
}

fn lua_to_value(v: LuaValue) -> mlua::Result<Value> {
    Ok(match v {
        LuaValue::Boolean(b) => Value::Bool(b),
        LuaValue::Integer(i) => Value::Num(i as f64),
        LuaValue::Number(n) => Value::Num(n),
        LuaValue::String(s) => Value::Str(s.to_str()?.to_string()),
        LuaValue::Table(t) => Value::table(lua_to_table(&t)?),
        _ => Value::Nil,
    })
}

/// An `env.itemWarnings` entry. The Lua keeps `gemGroupCountWarning` entries as
/// `{ allowedGemGroups, gemGroupCount }` and formats them in Build.lua; the Rust stores
/// the formatted line, so the numbers are read back from it.
fn warning_entry(lua: &Lua, kind: &str, line: &str) -> mlua::Result<LuaValue> {
    if kind != "gemGroupCountWarning" {
        return str_value(lua, line);
    }
    let numbers: Vec<f64> = line
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .filter_map(|part| part.trim_end_matches('.').parse().ok())
        .collect();
    lua.create_sequence_from(numbers).map(LuaValue::Table)
}

/// The misc calculator's function: the outputs with `repItemRaw` in `repSlotName`.
pub fn misc_calc(lua: &Lua, id: usize, rep_slot_name: Option<String>, rep_item_raw: Option<String>) -> mlua::Result<LuaValue> {
    let calculator = with_obj(id, |o| match o {
        Obj::Misc(m) => Ok(m.clone()),
        _ => Err(mlua::Error::runtime("rust harness: misc calculator handle expected")),
    })??;
    let rep_item = rep_item_raw.map(|raw| {
        let ctx = pob_items::ItemContext::new(&pob_engine::parse_item_line);
        let mut item = pob_items::Item::new(&ctx, &raw, None, false);
        item.build_mod_list(&ctx);
        Rc::new(pob_engine::items::calc_item(&ctx, &item))
    });
    let over = pob_calc::model::Override { rep_slot_name, rep_item, ..Default::default() };
    handle(lua, Obj::Output(calculator.calc(&over, None)))
}

fn breakdown_to_lua(lua: &Lua, breakdown: &pob_calc::breakdown::Breakdown) -> mlua::Result<mlua::Table> {
    let t = lua.create_table()?;
    for (stat, value) in breakdown.entries() {
        t.set(stat.as_str(), value_to_lua(lua, value)?)?;
    }
    for (key, child) in breakdown.children() {
        t.set(key.as_str(), breakdown_to_lua(lua, &child.borrow())?)?;
    }
    Ok(t)
}
