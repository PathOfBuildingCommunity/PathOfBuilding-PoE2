//! Build generation in the Lua UI, environment dumps from both implementations and a
//! structural diff.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pob_calc::model::{ActorRef, CalcBuild, Env, Mode, SkillRef};
use pob_calc::setup::init_env;
use pob_calc::{ModCfg, ModRef, ModStore};
use pob_core::modifier::format_source_mod;
use pob_core::{Table, Value};
use pob_oracle::Oracle;
use serde_json::{Map, Value as Json, json};

/// Keys whose values are mod lists; they are compared as sorted formatted mods.
const MOD_KEYS: [&str; 4] = ["modDB", "enemyDB", "mods", "baseMods"];
/// String lists whose order is part of the result.
const ORDERED_KEYS: [&str; 3] = ["supports", "effects", "gems"];

#[derive(Default)]
pub struct Case {
    pub name: String,
    pub class_id: u32,
    pub ascend_class_id: u32,
    pub nodes: u32,
    pub groups: Vec<String>,
    pub items: Vec<String>,
    /// Raw items equipped after switching to the second weapon set.
    pub swap_items: Vec<String>,
    /// Names from the unique database, equipped like the UI's "add to build".
    pub uniques: Vec<String>,
    /// Raw jewels or unique names, each socketed in the next-closest tree jewel socket.
    pub jewels: Vec<String>,
    /// Up to this many small passives and notables in each jewel's radius (every other one
    /// by id) are allocated after socketing it.
    pub radius_nodes: u32,
    pub config: Json,
    /// Ticks the activate box of every filled flask and charm slot.
    pub active_flasks: bool,
}

pub fn prepare(oracle: &Oracle) {
    oracle.exec(r#"__dump = dofile("../crates/pob-oracle/lua/dump_data.lua")"#).expect("load dumper");
    oracle.exec(LUA_HELPERS).expect("load helpers");
}

const LUA_MAKE_BUILD: &str = r#"
newBuild()
build.characterLevel = __case.level
build.characterLevelAutoMode = false
local spec = build.spec
spec:SelectClass(__case.classId)
if __case.ascendClassId > 0 then spec:SelectAscendClass(__case.ascendClassId) end
local ids = { }
for id, node in pairs(spec.nodes) do
    if node.path and #node.path <= 6 and (node.type == "Normal" or node.type == "Notable") then table.insert(ids, id) end
end
table.sort(ids)
if __case.nodes > 0 then
    for i = 1, #ids, math.max(1, math.floor(#ids / __case.nodes)) do
        spec:AllocNode(spec.nodes[ids[i]])
    end
end
build.treeTab:SetActiveSpec(1)
local st = build.skillsTab
for _, text in ipairs(__case.groups) do st:PasteSocketGroup(text) end
local items = build.itemsTab
for _, raw in ipairs(__case.items) do
    items:CreateDisplayItemFromRaw(raw, true)
    if items.displayItem then items:AddDisplayItem() end
end
if #__case.swapItems > 0 then
    items.activeItemSet.useSecondWeaponSet = true
    for _, raw in ipairs(__case.swapItems) do
        items:CreateDisplayItemFromRaw(raw, true)
        if items.displayItem then items:AddDisplayItem() end
    end
end
local function uniqueRaw(title)
    for _, item in pairs(main.uniqueDB.list) do
        if item.title == title then return item:BuildRaw() end
    end
    error("no unique " .. title)
end
for _, title in ipairs(__case.uniques) do
    items:CreateDisplayItemFromRaw(uniqueRaw(title), true)
    if items.displayItem then items:AddDisplayItem() end
end
local sockets = { }
for id, node in pairs(spec.nodes) do
    if node.type == "Socket" and node.path and not node.expansionJewel then table.insert(sockets, id) end
end
table.sort(sockets, function(a, b)
    local pa, pb = #spec.nodes[a].path, #spec.nodes[b].path
    if pa ~= pb then return pa < pb end
    return a < b
end)
for i, raw in ipairs(__case.jewels) do
    local nodeId = sockets[i]
    spec:AllocNode(spec.nodes[nodeId])
    if not raw:find("\n") then raw = uniqueRaw(raw) end
    items:CreateDisplayItemFromRaw(raw, true)
    local jewel = items.displayItem
    if jewel then
        items:AddDisplayItem(true)
        items.sockets[nodeId]:SetSelItemId(jewel.id)
    end
    local radius = jewel and spec.nodes[nodeId].nodesInRadius and spec.nodes[nodeId].nodesInRadius[spec:GetJewelRadiusIndex(jewel) or 0]
    if radius and __case.radiusNodes > 0 then
        local inRadius = { }
        for id, n in pairs(radius) do
            if (n.type == "Normal" or n.type == "Notable") and not n.ascendancyName then table.insert(inRadius, id) end
        end
        table.sort(inRadius)
        local count = 0
        for i = 1, #inRadius, 2 do
            local n = spec.nodes[inRadius[i]]
            if count < __case.radiusNodes and n and not n.alloc and n.path then
                spec:AllocNode(n)
                count = count + 1
            end
        end
    end
end
if __case.activeFlasks then
    for name, slot in pairs(items.slots) do
        if (name:match("^Flask") or name:match("^Charm")) and slot.selItemId ~= 0 then slot.controls.activate.state = true; slot.controls.activate.changeFunc(true) end
    end
end
local ct = build.configTab
for k, v in pairs(__case.config) do ct.input[k] = v end
ct:BuildModList()
build.buildFlag = true
runCallback("OnFrame")
local xml = build:SaveDB("x")
loadBuildFromXML(xml)
runCallback("OnFrame")
return build:SaveDB("x")
"#;

const LUA_HELPERS: &str = r#"
local function cleanMod(m)
    local c = { name = m.name, type = m.type, value = m.value, flags = m.flags, keywordFlags = m.keywordFlags, source = m.source }
    for i, tag in ipairs(m) do c[i] = tag end
    return c
end
local function listMods(list)
    local out = { }
    for _, m in ipairs(list or { }) do out[#out + 1] = cleanMod(m) end
    return out
end
local function dbMods(db)
    local out = { }
    for _, l in pairs(db.mods) do for _, m in ipairs(l) do out[#out + 1] = cleanMod(m) end end
    return out
end
local function plain(t)
    local out = { }
    for k, v in pairs(t or { }) do
        local tv = type(v)
        if type(k) == "string" and (tv == "number" or tv == "string" or tv == "boolean") and (tv ~= "number" or v == v) then out[k] = v end
    end
    return out
end
local function keys(t)
    local out = { }
    for k, v in pairs(t or { }) do if v then out[#out + 1] = tostring(k) end end
    table.sort(out)
    return out
end
local function groupIndex(group)
    for i, g in ipairs(build.skillsTab.socketGroupList) do if g == group then return i end end
    return 0
end
local skillInfo
skillInfo = function(env, skill)
    local se = skill.activeEffect
    local ss = se.statSet
    local cfg = skill.skillCfg or { }
    local info = {
        id = se.grantedEffect.id, level = se.level, quality = se.quality,
        supports = { }, effects = { },
        skillTypes = keys(skill.skillTypes),
        skillFlags = keys(ss and ss.skillFlags),
        skillData = plain(skill.skillData),
        mods = listMods(skill.skillModList),
        baseMods = listMods(skill.baseSkillModList),
        cfg = { flags = cfg.flags, keywordFlags = cfg.keywordFlags, skillName = cfg.skillName, summonSkillName = cfg.summonSkillName,
            skillGrantedEffectId = cfg.skillGrantedEffect and cfg.skillGrantedEffect.id, slotName = cfg.slotName, skillPart = cfg.skillPart, skillDist = cfg.skillDist,
            skillCond = keys(cfg.skillCond) },
        weapon1Flags = skill.weapon1Flags, weapon2Flags = skill.weapon2Flags,
        slotName = skill.slotName, disableReason = skill.disableReason, group = skill.socketGroup and groupIndex(skill.socketGroup) or 0,
    }
    for _, s in ipairs(skill.supportList) do info.supports[#info.supports + 1] = s.grantedEffect.id .. "@" .. s.level end
    for _, e in ipairs(skill.effectList or { }) do info.effects[#info.effects + 1] = e.grantedEffect.id end
    if skill.minion then
        local minion = skill.minion
        minion.modDB = new("ModDB"):ModDB()
        minion.modDB.actor = minion
        calcs.createMinionSkills(env, skill)
        local m = { type = minion.type, level = minion.level, weaponData1 = plain(minion.weaponData1), weaponData2 = plain(minion.weaponData2),
            mainSkill = minion.mainSkill and minion.mainSkill.activeEffect.grantedEffect.id, skills = { },
            modDB = dbMods(minion.modDB), conditions = keys(minion.modDB.conditions) }
        for i, ms in ipairs(minion.activeSkillList) do m.skills[i] = skillInfo(env, ms) end
        info.minion = m
    end
    return info
end
function __initEnvDump()
    calcs = build.calcsTab.calcs
    local env = calcs.initEnv(build, "MAIN")
    local out = {
        mainSocketGroup = env.mainSocketGroup, weaponSet = env.weaponSet,
        modDB = dbMods(env.modDB), conditions = keys(env.modDB.conditions), multipliers = plain(env.modDB.multipliers),
        enemyDB = dbMods(env.enemyDB), enemyConditions = keys(env.enemyDB.conditions), enemyMultipliers = plain(env.enemyDB.multipliers),
        items = { }, weaponData1 = plain(env.player.weaponData1), weaponData2 = plain(env.player.weaponData2),
        mainSkill = env.player.mainSkill and env.player.mainSkill.activeEffect.grantedEffect.id,
        skills = { }, groups = { },
    }
    for slot, item in pairs(env.player.itemList) do out.items[slot] = item.name end
    for i, s in ipairs(env.player.activeSkillList) do out.skills[i] = skillInfo(env, s) end
    for i, g in ipairs(build.skillsTab.socketGroupList) do
        local gems = { }
        for _, gem in ipairs(g.gemList) do gems[#gems + 1] = tostring(gem.skillId) .. "@" .. tostring(gem.level) end
        out.groups[i] = { label = g.label or "", displayLabel = g.displayLabel, source = g.source, slot = g.slot, enabled = g.enabled,
            set1 = g.set1 or false, set2 = g.set2 or false, gems = gems }
    end
    return __dump.toJSON(out)
end
"#;

/// The first non-hidden base name of each item type the cases use.
pub fn item_bases(oracle: &Oracle) -> Json {
    oracle
        .eval_json(
            r#"
            local found = { }
            local wanted = { Ring = true, ["Body Armour"] = true, Helmet = true, Amulet = true, Belt = true, Gloves = true, Boots = true,
                Bow = true, Quiver = true, ["Two Hand Mace"] = true, ["One Hand Mace"] = true, Wand = true, Focus = true, Shield = true,
                Staff = true, Sceptre = true, Crossbow = true, Flask = true, Charm = true }
            local names = { }
            for name, base in pairs(data.itemBases) do
                if wanted[base.type] and not base.hidden then table.insert(names, name) end
            end
            table.sort(names)
            for _, id in ipairs(names) do
                local base = data.itemBases[id]
                if not found[base.type] then found[base.type] = base.name or id end
            end
            return found
            "#,
        )
        .expect("item bases")
}

/// A raw rare item of the given type with the given mod lines.
pub fn rare_item(bases: &Json, ty: &str, mods: &str) -> String {
    let base = bases.get(ty).and_then(Json::as_str).unwrap_or_else(|| panic!("no {ty} base"));
    format!("Rarity: RARE\nParity Piece\n{base}\nItem Level: 80\n--\n{mods}")
}

pub fn cases(oracle: &Oracle) -> Vec<Case> {
    let bases = item_bases(oracle);
    let rare = |ty: &str, mods: &str| rare_item(&bases, ty, mods);
    let armour = |extra: &str| -> Vec<String> {
        ["Body Armour", "Helmet", "Gloves", "Boots", "Belt", "Amulet", "Ring"]
            .iter()
            .map(|ty| rare(ty, &format!("+25 to maximum Life\n+12% to Fire Resistance\n{extra}")))
            .collect()
    };
    let with = |mut list: Vec<String>, extra: &[String]| {
        list.extend_from_slice(extra);
        list
    };
    vec![
        Case {
            name: "spell caster".into(),
            class_id: 7,
            nodes: 14,
            groups: vec![
                "Label: Main\nFireball 20/0  1\nControlled Destruction 20/0  1\nArcane Surge 20/0  1".into(),
                "Spark 15/10  1\nFork 15/0  1".into(),
                "Herald of Ice 20/0  1".into(),
            ],
            items: with(armour("+30 to maximum Mana"), &[rare("Wand", "Adds 3 to 9 Lightning Damage to Spells"), rare("Focus", "+20 to maximum Energy Shield")]),
            config: json!({ "enemyIsBoss": "Pinnacle", "conditionStationary": 3, "buffOnslaught": true, "enemyLevel": 84 }),
            ..Default::default()
        },
        Case {
            name: "minions".into(),
            class_id: 1,
            nodes: 8,
            groups: vec!["Raise Zombie 20/0  1\nMinion Instability 20/0  1".into(), "Skeletal Warrior 18/0  1".into()],
            items: with(armour("+15% to Cold Resistance"), &[rare("Sceptre", "+10 to Intelligence")]),
            config: json!({ "conditionLowLife": true }),
            ..Default::default()
        },
        Case {
            name: "bow attacks".into(),
            class_id: 2,
            nodes: 16,
            groups: vec!["Lightning Arrow 20/0  1\nFork 20/0  1".into(), "Ice Shot 12/0  1".into()],
            items: with(armour("+20 to Dexterity"), &[
                rare("Bow", "Adds 10 to 20 Physical Damage\n15% increased Attack Speed"),
                rare("Quiver", "+30 to Accuracy Rating"),
            ]),
            config: json!({ "enemyIsBoss": "None", "conditionFullLife": true }),
            ..Default::default()
        },
        Case {
            name: "two hand mace".into(),
            class_id: 6,
            nodes: 20,
            groups: vec!["Boneshatter 20/0  1\nHeavy Swing 20/0  1".into(), "Rolling Slam 10/0  1".into(), "Shield Charge 5/0  1".into()],
            items: with(armour("+25 to Strength"), &[rare("Two Hand Mace", "Adds 12 to 24 Physical Damage\n80% increased Physical Damage")]),
            config: json!({ "multiplierRage": 10, "enemyLevel": 70 }),
            ..Default::default()
        },
        Case {
            name: "unarmed default".into(),
            class_id: 10,
            nodes: 4,
            groups: vec![],
            ..Default::default()
        },
        Case {
            name: "dual wield and swap".into(),
            class_id: 9,
            nodes: 12,
            groups: vec!["Rolling Slam 15/0  1".into(), "Explosive Grenade 10/0  1".into()],
            items: with(armour("+15 to Strength"), &[
                rare("One Hand Mace", "Adds 4 to 8 Physical Damage"),
                rare("One Hand Mace", "10% increased Attack Speed"),
                rare("Flask", "20% increased Recovery rate"),
                rare("Charm", "10% increased Duration"),
            ]),
            swap_items: vec![rare("Crossbow", "Adds 6 to 12 Physical Damage")],
            config: json!({ "conditionOnConsecratedGround": true }),
            ..Default::default()
        },
        Case {
            name: "uniques and jewels".into(),
            class_id: 6,
            ascend_class_id: 1,
            nodes: 10,
            groups: vec!["Boneshatter 20/0  1".into()],
            items: ["Helmet", "Gloves", "Boots", "Ring"]
                .iter()
                .map(|ty| rare(ty, "+10 to Strength\n+15% to Cold Resistance"))
                .chain([rare("Two Hand Mace", "Adds 5 to 9 Physical Damage")])
                .collect(),
            uniques: ["Andvarius", "Tabula Rasa", "Bijouborne", "Astramentis"].map(String::from).to_vec(),
            jewels: vec![
                "The Adorned".into(),
                "Rarity: MAGIC\nRuby\n--\n12% increased Melee Damage\n--\nCorrupted".into(),
                "Rarity: RARE\nParity Jewel\nEmerald\n--\n10% increased Attack Speed\n8% increased Accuracy Rating".into(),
            ],
            config: json!({ "conditionLowLife": true, "buffFortification": true, "multiplierEnduranceCharges": 2 }),
            ..Default::default()
        },
    ]
}

/// The Lua build's settled XML and the Lua environment dump.
pub fn lua_dump(oracle: &Oracle, case: &Case) -> (String, Json) {
    let xml = lua_build_xml(oracle, case);
    let text: String = oracle.lua().load("return __initEnvDump()").eval().expect("Lua dumps initEnv");
    let mut dump: Json = serde_json::from_str(&text).expect("dump json");
    normalise_lua(&mut dump);
    (xml, dump)
}

/// Generates the case's build in the Lua UI and returns its settled XML; the build stays
/// loaded in the oracle.
pub fn lua_build_xml(oracle: &Oracle, case: &Case) -> String {
    let config = if case.config.is_null() { json!({}) } else { case.config.clone() };
    let input = json!({
        "classId": case.class_id, "ascendClassId": case.ascend_class_id, "nodes": case.nodes, "groups": case.groups,
        "items": case.items, "swapItems": case.swap_items, "uniques": case.uniques, "jewels": case.jewels, "radiusNodes": case.radius_nodes, "config": config, "level": 80, "activeFlasks": case.active_flasks,
    });
    oracle.lua().globals().set("__json_text", input.to_string()).expect("set case");
    oracle.exec("__case = require('dkjson').decode(__json_text)").expect("decode case");
    oracle.lua().load(LUA_MAKE_BUILD).eval().expect("Lua builds the case")
}

/// Replaces Lua mod lists by sorted formatted mods.
fn normalise_lua(v: &mut Json) {
    match v {
        Json::Object(map) => {
            for (key, value) in map.iter_mut() {
                if MOD_KEYS.contains(&key.as_str()) {
                    *value = format_lua_mods(value);
                } else {
                    normalise_lua(value);
                }
            }
        }
        Json::Array(list) => list.iter_mut().for_each(normalise_lua),
        _ => {}
    }
}

fn format_lua_mods(v: &Json) -> Json {
    let mut out: Vec<String> = match v {
        Json::Array(list) => list
            .iter()
            .map(|m| {
                let value: Value = serde_json::from_value(m.clone()).expect("mod value");
                value.as_mod().map(format_source_mod).unwrap_or_else(|| format!("<not a mod: {m}>"))
            })
            .collect(),
        _ => Vec::new(),
    };
    out.sort();
    json!(out)
}

/// The Rust environment dump, after the load-time `buildOutput` pass Lua also runs.
pub fn rust_dump(xml: &str) -> Json {
    let build = pob_engine::load_build(xml).expect("Rust loads the build");
    pob_calc::calcs::build_output(&build, Mode::Main);
    let env = init_env(&build, Mode::Main, Default::default(), None).env;
    let player = &env.player;
    let items: Map<String, Json> = player.item_list.borrow().iter().map(|(slot, item)| (slot.clone(), json!(item.name))).collect();
    let skills: Vec<Json> = player.active_skills().iter().map(|s| skill_info(&env, &build, s)).collect();
    json!({
        "mainSocketGroup": env.main_socket_group.get(),
        "weaponSet": env.weapon_set.get(),
        "modDB": format_mods(&env.mod_db.mods()),
        "conditions": truthy_keys(&env.mod_db.conditions.borrow()),
        "multipliers": multipliers(&env.mod_db.multipliers.borrow()),
        "enemyDB": format_mods(&env.enemy_db.mods()),
        "enemyConditions": truthy_keys(&env.enemy_db.conditions.borrow()),
        "enemyMultipliers": multipliers(&env.enemy_db.multipliers.borrow()),
        "items": items,
        "weaponData1": plain(&player.weapon_data1().borrow()),
        "weaponData2": plain(&player.weapon_data2().borrow()),
        "mainSkill": player.main_skill().map(|s| s.active_effect.granted_effect.id.clone()),
        "skills": skills,
        "groups": groups(&build),
    })
}

fn skill_info(env: &Env, build: &CalcBuild, skill: &SkillRef) -> Json {
    let effect = &skill.active_effect;
    let num = pob_core::lua_fmt::num_to_string;
    let supports: Vec<String> = skill.support_list.iter().map(|s| format!("{}@{}", s.granted_effect.id, num(s.level()))).collect();
    let effects: Vec<String> = skill.effect_list.borrow().iter().map(|e| e.granted_effect.id.clone()).collect();
    let types: BTreeSet<String> = skill.skill_types.borrow().iter().map(|t| t.0.to_string()).collect();
    let flags: Vec<String> = effect.stat_set.borrow().as_ref().map(|s| s.skill_flags.borrow().iter().cloned().collect()).unwrap_or_default();
    let cfg = skill.skill_cfg.borrow().clone();
    let mods = skill.skill_mod_list.borrow().as_ref().map(|l| l.mods()).unwrap_or_default();
    let base_mods = skill.base_skill_mod_list().map(|l| l.mods()).unwrap_or_default();
    let group = skill.socket_group.as_ref().and_then(|g| build.skills_tab.borrow().index_of(g)).unwrap_or(0);
    let mut info = json!({
        "id": effect.granted_effect.id,
        "level": effect.level(),
        "quality": effect.quality(),
        "supports": supports,
        "effects": effects,
        "skillTypes": sorted(types.into_iter().collect()),
        "skillFlags": sorted(flags),
        "skillData": plain(&skill.skill_data.borrow()),
        "mods": format_mods(&mods),
        "baseMods": format_mods(&base_mods),
        "cfg": cfg_info(&cfg),
        "weapon1Flags": skill.weapon1_flags.get(),
        "weapon2Flags": skill.weapon2_flags.get(),
        "slotName": skill.slot_name.borrow().clone(),
        "disableReason": skill.disable_reason.borrow().clone(),
        "group": group,
    });
    if let Some(minion) = skill.minion() {
        info["minion"] = minion_info(env, build, skill, &minion);
    }
    strip_nulls(&mut info);
    info
}

fn minion_info(env: &Env, build: &CalcBuild, skill: &SkillRef, minion: &ActorRef) -> Json {
    minion.set_mod_db(ModStore::new_db(None));
    pob_calc::active_skill::create_minion_skills(env, skill);
    let skills: Vec<Json> = minion.active_skills().iter().map(|s| skill_info(env, build, s)).collect();
    json!({
        "type": minion.minion.as_ref().map(|m| m.minion_type.clone()),
        "level": minion.level.get(),
        "weaponData1": plain(&minion.weapon_data1().borrow()),
        "weaponData2": plain(&minion.weapon_data2().borrow()),
        "mainSkill": minion.main_skill().map(|s| s.active_effect.granted_effect.id.clone()),
        "skills": skills,
        "modDB": format_mods(&minion.mod_db().mods()),
        "conditions": truthy_keys(&minion.mod_db().conditions.borrow()),
    })
}

fn cfg_info(cfg: &ModCfg) -> Json {
    let cond: Vec<String> = cfg.skill_cond.own_entries().into_iter().filter(|(_, v)| *v).map(|(k, _)| k).collect();
    let mut out = json!({
        "flags": cfg.flags,
        "keywordFlags": cfg.keyword_flags,
        "skillName": cfg.skill_name,
        "summonSkillName": cfg.summon_skill_name,
        "skillGrantedEffectId": cfg.skill_granted_effect_id,
        "slotName": cfg.slot_name,
        "skillPart": cfg.skill_part,
        "skillDist": cfg.skill_dist,
        "skillCond": sorted(cond),
    });
    strip_nulls(&mut out);
    out
}

fn groups(build: &Rc<CalcBuild>) -> Vec<Json> {
    let num = pob_core::lua_fmt::num_to_string;
    build
        .socket_groups()
        .iter()
        .map(|g| {
            let g = g.borrow();
            let gems: Vec<String> = g
                .gem_list
                .iter()
                .map(|gem| {
                    let gem = gem.borrow();
                    format!("{}@{}", gem.skill_id.as_deref().unwrap_or("nil"), num(gem.level))
                })
                .collect();
            let mut out = json!({
                "label": g.label.clone().unwrap_or_default(),
                "displayLabel": g.display_label,
                "source": g.source,
                "slot": g.slot,
                "enabled": g.enabled,
                "set1": g.set1,
                "set2": g.set2,
                "gems": gems,
            });
            strip_nulls(&mut out);
            out
        })
        .collect()
}

fn format_mods(mods: &[ModRef]) -> Json {
    let mut out: Vec<String> = mods.iter().map(|m| format_source_mod(m)).collect();
    out.sort();
    json!(out)
}

fn truthy_keys(map: &std::collections::HashMap<String, bool>) -> Json {
    sorted(map.iter().filter(|(_, v)| **v).map(|(k, _)| k.clone()).collect())
}

fn multipliers(map: &std::collections::HashMap<String, f64>) -> Json {
    let out: BTreeMap<&String, f64> = map.iter().filter(|(_, v)| !v.is_nan()).map(|(k, v)| (k, *v)).collect();
    json!(out)
}

fn plain(t: &Table) -> Json {
    let mut out = Map::new();
    for (k, v) in &t.map {
        match v {
            Value::Num(n) if !n.is_nan() => out.insert(k.clone(), json!(n)),
            Value::Str(s) => out.insert(k.clone(), json!(s)),
            Value::Bool(b) => out.insert(k.clone(), json!(b)),
            _ => None,
        };
    }
    Json::Object(out)
}

fn sorted(mut list: Vec<String>) -> Json {
    list.sort();
    json!(list)
}

fn strip_nulls(v: &mut Json) {
    if let Json::Object(map) = v {
        map.retain(|_, v| !v.is_null());
    }
}

/// Structural diff with numeric tolerance. String arrays are compared as multisets,
/// except the ordered lists named in [`ORDERED_KEYS`].
pub fn diff(path: &str, lua: &Json, rust: &Json, out: &mut Vec<String>) {
    let ordered = ORDERED_KEYS.iter().any(|k| path.ends_with(&format!(".{k}")));
    match (lua, rust) {
        (Json::Object(a), Json::Object(b)) => {
            let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for key in keys {
                let sub = format!("{path}.{key}");
                match (a.get(key), b.get(key)) {
                    (Some(x), Some(y)) => diff(&sub, x, y, out),
                    (Some(x), None) if !x.is_null() => out.push(format!("{sub}: lua={x} rust=<missing>")),
                    (None, Some(y)) if !y.is_null() => out.push(format!("{sub}: lua=<missing> rust={y}")),
                    _ => {}
                }
            }
        }
        (Json::Array(a), Json::Array(b)) if !ordered && a.iter().chain(b.iter()).all(Json::is_string) => {
            let mut counts: BTreeMap<&str, i64> = BTreeMap::new();
            a.iter().filter_map(Json::as_str).for_each(|s| *counts.entry(s).or_default() += 1);
            b.iter().filter_map(Json::as_str).for_each(|s| *counts.entry(s).or_default() -= 1);
            for (entry, count) in counts {
                match count {
                    0 => {}
                    n if n > 0 => out.push(format!("{path}: lua has {n} more of {entry}")),
                    n => out.push(format!("{path}: rust has {} more of {entry}", -n)),
                }
            }
        }
        (Json::Array(a), Json::Array(b)) => {
            if a.len() != b.len() {
                out.push(format!("{path}: lua has {} entries, rust {}", a.len(), b.len()));
            }
            for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
                diff(&format!("{path}[{}]", i + 1), x, y, out);
            }
        }
        (Json::Number(x), Json::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap_or(0.0), y.as_f64().unwrap_or(0.0));
            if (x - y).abs() > 1e-9 * x.abs().max(1.0) {
                out.push(format!("{path}: lua={x} rust={y}"));
            }
        }
        // Empty Lua tables encode as objects.
        (Json::Object(a), Json::Array(b)) | (Json::Array(b), Json::Object(a)) if a.is_empty() && b.is_empty() => {}
        _ if lua == rust => {}
        _ => out.push(format!("{path}: lua={lua} rust={rust}")),
    }
}
