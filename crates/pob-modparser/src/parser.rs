//! `parseMod`: special lines first, then the generic form / tag / name / flag scan.

use pob_core::flags::{KeywordFlag, ModFlag};
use pob_core::{Mod, SkillType, Table, Value};
use pob_lua_pattern as lp;

use crate::create::{mod_type, to_tag};
use crate::immune::parse_immune;
use crate::jewel::parse_jewel_line;
use crate::lua::{
    arg, capture_value, cat, coerce_str, index, ipairs, list, md, mixed, neg, seq, st, tbl,
    tonumber, truthy,
};
use crate::scan::{PatternList, ScanMatch, scan};
use crate::tables::{Tables, tables};

/// A parse result in Lua terms: the mod list (a table, or `nil`) and the unparsed
/// remainder (`nil` when everything was understood).
pub(crate) type LuaResult = (Value, Option<String>);

pub(crate) fn parse_line(line: &str, order: u8) -> LuaResult {
    let t = tables();
    let lower = line.to_ascii_lowercase();
    if let Some(mods) = parse_jewel_line(&t.jewel_funcs, &lower) {
        return (mods, None);
    }
    if t.unsupported.get(&lower).is_some() {
        return (list![], Some(line.to_string()));
    }
    let (special, rest) = scan(line, &t.special, false);
    if let Some(m) = special.filter(|_| rest.is_empty()) {
        let mut args = vec![tonumber(arg(&m.caps, 0))];
        args.extend(m.caps.iter().cloned());
        return m.entry.call_extra(&args);
    }
    if let Some(c) = lp::matches(line, "^Added Small Passive Skills also grant: (.+)$") {
        return (
            list![md!("AddToClusterJewelNode", "LIST", capture_value(&c, 0))],
            None,
        );
    }
    parse_generic(t, &format!("{line} "), order)
}

/// Everything a line contributes besides its form: the scans for flags and tags.
struct Parts {
    pre_flag: Value,
    skill_tag: Value,
    mod_tag: Value,
    mod_tag2: Value,
    mod_flag: Value,
}

/// The mod name, type and value chosen by the form.
pub(crate) struct Shape {
    pub name: Value,
    pub ty: Value,
    pub value: Value,
    pub suffix: Value,
    pub extra_tags: Value,
}

fn parse_generic(t: &Tables, line: &str, order: u8) -> LuaResult {
    let (pre_flag, line) = scan(line, &t.pre_flags, false);
    let pre_flag = pre_flag.map(|m| m.entry.call(&m.caps)).unwrap_or_default();
    let (skill_tag, line) = scan(&line, &t.pre_skill_names, false);
    let skill_tag = static_value(skill_tag);

    let (form, line) = scan(&line, &t.forms, false);
    let Some(form) = form else {
        return (Value::Nil, Some(line));
    };
    let form_name = coerce_str(form.entry.as_static().expect("forms are static"));
    let mut form_cap = form.caps;

    let (mod_tag, line) = scan(&line, &t.mod_tags, false);
    let mod_tag = call_tag(mod_tag);
    let (mod_tag2, line) = if truthy(&mod_tag) {
        let (m, line) = scan(&line, &t.mod_tags, false);
        (call_tag(m), line)
    } else {
        (Value::Nil, line)
    };

    let mut parts = Parts {
        pre_flag,
        skill_tag,
        mod_tag,
        mod_tag2,
        mod_flag: Value::Nil,
    };
    let mut line = line;
    if order == 2 && !truthy(&parts.skill_tag) {
        (parts.skill_tag, line) = scan_value(&line, &t.skill_names, false);
    }
    let mod_name;
    let typed_names = match form_name.as_str() {
        "PEN" => Some(&t.pen_types),
        "BASECOST" => Some(&t.base_cost_types),
        "TOTALCOST" => Some(&t.cost_types),
        _ => None,
    };
    if let Some(names) = typed_names {
        (mod_name, line) = scan_value(&line, names, true);
        if !truthy(&mod_name) {
            return (list![], Some(line));
        }
        (_, line) = scan_value(&line, &t.mod_names, true);
    } else if form_name == "FLAG" {
        let flag_type;
        (flag_type, line) = scan_value(&line, &t.flag_types, false);
        if !truthy(&flag_type) {
            return (Value::Nil, Some(line));
        }
        set_cap(&mut form_cap, 0, flag_type);
        (mod_name, line) = scan_value(&line, &t.mod_names, true);
    } else {
        (mod_name, line) = scan_value(&line, &t.mod_names, true);
    }
    if order == 1 && !truthy(&parts.skill_tag) {
        (parts.skill_tag, line) = scan_value(&line, &t.skill_names, false);
    }
    (parts.mod_flag, line) = scan_value(&line, &t.mod_flags, true);

    let cap1 = arg(&form_cap, 0);
    let number = tonumber(cap1.clone());
    let mut shape = Shape {
        name: mod_name,
        ty: Value::from("BASE"),
        value: if truthy(&number) { number } else { cap1 },
        suffix: Value::Nil,
        extra_tags: Value::Nil,
    };
    if let Err(rest) = apply_form(t, &form_name, &form_cap, &mut shape, &mut parts, &mut line) {
        return rest;
    }
    if !truthy(&shape.name) {
        return (list![], Some(line));
    }
    let mods = build_mods(shape, &parts);
    let extra = lp::find(&line, "%S", 1, false).map(|_| line.clone());
    (mods, extra)
}

/// Adjusts the shape for the form; `Err` is an early return of `parseMod`.
fn apply_form(
    t: &Tables,
    form: &str,
    cap: &[Value],
    s: &mut Shape,
    parts: &mut Parts,
    line: &mut String,
) -> Result<(), LuaResult> {
    let suffix = |line: &mut String| {
        let (v, rest) = scan_value(line, &t.suffix_types, true);
        *line = rest;
        v
    };
    let hand_attack = || tbl! { tag = tbl! { type = "Condition", var = "{Hand}Attack" } };
    match form {
        "INC" => s.ty = Value::from("INC"),
        "RED" => {
            s.value = neg(s.value.clone());
            s.ty = Value::from("INC");
        }
        "MORE" => s.ty = Value::from("MORE"),
        "LESS" => {
            s.value = neg(s.value.clone());
            s.ty = Value::from("MORE");
        }
        "BASE" | "GAIN" | "GRANTS_GLOBAL" => s.suffix = suffix(line),
        "LOSE" => {
            s.value = neg(s.value.clone());
            s.suffix = suffix(line);
        }
        "GRANTS" => {
            s.extra_tags = hand_attack();
            s.suffix = suffix(line);
        }
        "REMOVES" => {
            s.value = neg(s.value.clone());
            s.extra_tags = hand_attack();
            s.suffix = suffix(line);
        }
        "REGENPERCENT" | "REGENFLAT" => {
            s.name = lookup(&t.regen_types, &arg(cap, 1));
            if form == "REGENPERCENT" {
                s.suffix = Value::from("Percent");
            }
        }
        "DEGENPERCENT" | "DEGENFLAT" => {
            s.name = lookup(&t.degen_types, &arg(cap, 1));
            if form == "DEGENPERCENT" {
                s.suffix = Value::from("Percent");
            }
        }
        "DEGEN" => {
            let damage_type = lookup(&t.dmg_types, &arg(cap, 1));
            if !truthy(&damage_type) {
                return Err((list![], Some(line.clone())));
            }
            s.name = cat!(damage_type, "Degen");
            s.suffix = Value::from("");
        }
        "DMG" | "DMGATTACKS" | "DMGSPELLS" | "DMGTHORNS" | "DMGBOTH" => {
            let damage_type = lookup(&t.dmg_types, &arg(cap, 2));
            if !truthy(&damage_type) {
                return Err((list![], Some(line.clone())));
            }
            s.value = list![tonumber(arg(cap, 0)), tonumber(arg(cap, 1))];
            s.name = list![cat!(damage_type.clone(), "Min"), cat!(damage_type, "Max")];
            let default_flag = match form {
                "DMGATTACKS" => tbl! { keywordFlags = KeywordFlag::Attack },
                "DMGSPELLS" => tbl! { keywordFlags = KeywordFlag::Spell },
                "DMGTHORNS" => tbl! { flags = ModFlag::Thorns },
                "DMGBOTH" => tbl! { keywordFlags = KeywordFlag::Attack | KeywordFlag::Spell },
                _ => Value::Nil,
            };
            if !truthy(&parts.mod_flag) {
                parts.mod_flag = default_flag;
            }
        }
        "DMGTHORNSBASE" => {
            let damage_type = lookup(&t.dmg_types, &arg(cap, 0));
            if !truthy(&damage_type) {
                return Err((list![], Some(line.clone())));
            }
            s.value = list![1, 1];
            let names = vec![cat!(damage_type.clone(), "Min"), cat!(damage_type, "Max")];
            s.name = mixed(
                names,
                vec![(Value::from("flags"), Value::from(ModFlag::Thorns))],
            );
            if !truthy(&parts.mod_flag) {
                parts.mod_flag = tbl! { flags = ModFlag::Thorns };
            }
        }
        "FLAG" => {
            let is_table = matches!(s.value, Value::Table(_));
            s.name = if is_table {
                index(&s.value, "name")
            } else {
                s.value.clone()
            };
            s.ty = if is_table {
                index(&s.value, "type")
            } else {
                Value::from("FLAG")
            };
            s.value = if is_table {
                index(&s.value, "value")
            } else {
                Value::Bool(true)
            };
        }
        "IMMUNE" => parse_immune(t, s, line)?,
        "OVERRIDE" => s.ty = Value::from("OVERRIDE"),
        "DOUBLED" => apply_doubled(s),
        _ => {}
    }
    Ok(())
}

/// `type(modValue) == "table" and modValue.<key> or <default>`.
pub(crate) fn table_field_or(value: &Value, key: &str, default: Value) -> Value {
    if !matches!(value, Value::Table(_)) {
        return default;
    }
    let field = index(value, key);
    if truthy(&field) { field } else { default }
}

/// A doubled mod becomes a `MORE` mod plus a limited multiplier so it applies once.
///
/// Lua writes the multiplier name into the shared `modNameList` entry when the name
/// is a list; here the entry is a copy, so later lines are unaffected.
fn apply_doubled(s: &mut Shape) {
    let name_string;
    match &mut s.name {
        Value::Table(names) => {
            name_string = names.seq.first().cloned().unwrap_or_default();
            let multiplier = cat!("Multiplier:", name_string.clone(), "Doubled");
            let mut name = Value::Table(names.clone());
            crate::lua::set(&mut name, 2, multiplier);
            s.name = name;
        }
        name => {
            name_string = name.clone();
            if truthy(name) {
                *name = list![
                    name.clone(),
                    cat!("Multiplier:", name_string.clone(), "Doubled")
                ];
            }
        }
    }
    if !truthy(&s.name) {
        return;
    }
    s.ty = list!["MORE", "OVERRIDE"];
    s.value = list![100, 1];
    let tag = tbl! {
        type = "Multiplier",
        var = cat!(name_string.clone(), "Doubled"),
        globalLimit = 100,
        globalLimitKey = cat!(name_string, "DoubledLimit"),
    };
    s.extra_tags = mixed(
        vec![tbl! { tag = tag }],
        vec![(Value::from("tag"), Value::Bool(true))],
    );
}

fn build_mods(shape: Shape, parts: &Parts) -> Value {
    let mut flags = 0u64;
    let mut keyword_flags = 0u64;
    let mut tag_list: Vec<Value> = Vec::new();
    let mut per_mod_tags: Option<Vec<Vec<Value>>> = None;
    let mut misc = Table::new();
    let sources = [
        &shape.name,
        &parts.pre_flag,
        &parts.mod_flag,
        &parts.mod_tag,
        &parts.mod_tag2,
        &parts.skill_tag,
        &shape.extra_tags,
    ];
    for data in sources {
        let Value::Table(d) = data else { continue };
        flags |= flag_bits(d.map.get("flags"));
        keyword_flags |= flag_bits(d.map.get("keywordFlags"));
        let first = d.seq.first().cloned().unwrap_or_default();
        if d.map.get("tag").is_some_and(Value::truthy) {
            if truthy(&first) && truthy(&index(&first, "tag")) {
                let lists = ipairs(data)
                    .into_iter()
                    .map(|(_, e)| nonnil(index(&e, "tag")).into_iter().collect());
                per_mod_tags = Some(lists.collect());
            } else {
                tag_list.push(d.map["tag"].clone());
            }
        } else if let Some(tags) = d.map.get("tagList").filter(|x| x.truthy()) {
            if truthy(&first) && truthy(&index(&first, "tagList")) {
                let lists = ipairs(data).into_iter().map(|(_, e)| {
                    ipairs(&index(&e, "tagList"))
                        .into_iter()
                        .map(|(_, x)| x)
                        .collect()
                });
                per_mod_tags = Some(lists.collect());
            } else {
                tag_list.extend(ipairs(tags).into_iter().map(|(_, x)| x));
            }
        }
        for (k, x) in &d.map {
            misc.set(k.clone(), x.clone());
        }
    }

    let names: Vec<Value> = match &shape.name {
        Value::Table(_) => ipairs(&shape.name).into_iter().map(|(_, x)| x).collect(),
        other => vec![other.clone()],
    };
    let suffix = [&shape.suffix, misc.get("modSuffix").unwrap_or(&Value::Nil)]
        .into_iter()
        .find(|x| x.truthy())
        .cloned()
        .unwrap_or_else(|| Value::from(""));
    let mut mods: Vec<Mod> = names
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let mut tags: Vec<Value> = tag_list.clone();
            if let Some(extra) = per_mod_tags.as_ref().and_then(|p| p.get(i)) {
                assert!(extra.len() == 1, "table.insert with {} values", extra.len());
                tags.extend(extra.iter().cloned());
            }
            Mod {
                name: coerce_str(&cat!(name, suffix.clone())),
                ty: mod_type(&per_index(&shape.ty, i)),
                value: per_index(&shape.value, i),
                flags,
                keyword_flags,
                source: None,
                tags: tags.into_iter().map(to_tag).collect(),
                parsed_line: None,
                source_slot: None,
                source_slot_num: None,
            }
        })
        .collect();
    if !mods.is_empty() {
        wrap_mods(&mut mods, &misc);
    }
    seq(mods.into_iter().map(Value::from).collect())
}

/// Wraps the mods for minions, enemies, auras or skills as `misc` asks.
fn wrap_mods(mods: &mut [Mod], misc: &Table) {
    let has = |k: &str| misc.get(k).is_some_and(Value::truthy);
    let get = |k: &str| misc.get(k).cloned().unwrap_or_default();
    let tag_list_of = |keys: &[&str]| {
        let mut tags = Vec::new();
        for k in keys {
            if has(k) {
                tags.push(get(k));
            }
        }
        if has("playerTagList") {
            tags.extend(ipairs(&get("playerTagList")).into_iter().map(|(_, x)| x));
        }
        tags
    };
    for m in mods.iter_mut() {
        let effect = std::mem::replace(m, Mod::flag(""));
        *m = if has("addToAura") {
            let mut args = Vec::new();
            if has("onlyAddToBanners") {
                args.push(tbl! { type = "SkillType", skillType = st(SkillType::Banner) });
            }
            wrapper("ExtraAuraEffect", tbl! { mod = effect }, args)
        } else if has("newAura") {
            let mut effect = effect;
            let tags = std::mem::take(&mut effect.tags)
                .iter()
                .map(crate::create::tag_value)
                .collect();
            wrapper(
                "ExtraAura",
                tbl! { mod = effect, onlyAllies = get("newAuraOnlyAllies") },
                tags,
            )
        } else if has("addToMinion") {
            wrapper(
                "MinionModifier",
                tbl! { mod = effect },
                tag_list_of(&["playerTag", "addToMinionTag"]),
            )
        } else if has("addToSkill") {
            wrapper(
                "ExtraSkillMod",
                tbl! { mod = effect },
                vec![get("addToSkill")],
            )
        } else if has("applyToEnemy") {
            let mut effect = effect;
            if !effect.tags.is_empty() && has("actorEnemy") {
                effect.tags[0].set("actor", "enemy");
            }
            wrapper(
                "EnemyModifier",
                tbl! { mod = effect },
                tag_list_of(&["playerTag"]),
            )
        } else {
            effect
        };
    }
}

fn wrapper(name: &str, value: Value, args: Vec<Value>) -> Mod {
    crate::create::build_mod(Value::from(name), Value::from("LIST"), value, args)
}

fn flag_bits(x: Option<&Value>) -> u64 {
    match x {
        None | Some(Value::Nil) | Some(Value::Bool(false)) => 0,
        Some(Value::Num(n)) => *n as u64,
        Some(other) => panic!(
            "bad argument to 'bor' ({} given)",
            crate::lua::type_name(other)
        ),
    }
}

fn nonnil(x: Value) -> Option<Value> {
    (!x.is_nil()).then_some(x)
}

/// `type(x) == "table" and x[i] or x`, for 0-based `i`.
fn per_index(x: &Value, i: usize) -> Value {
    match x {
        Value::Table(_) => index(x, (i + 1) as f64),
        other => other.clone(),
    }
}

fn set_cap(caps: &mut Vec<Value>, i: usize, x: Value) {
    if caps.len() <= i {
        caps.resize(i + 1, Value::Nil);
    }
    caps[i] = x;
}

fn lookup(l: &PatternList, key: &Value) -> Value {
    let Value::Str(k) = key else {
        return Value::Nil;
    };
    l.get(k)
        .and_then(|e| e.as_static())
        .cloned()
        .unwrap_or_default()
}

fn static_value(m: Option<ScanMatch<'_>>) -> Value {
    m.map(|m| m.entry.call(&[])).unwrap_or_default()
}

fn scan_value(line: &str, l: &PatternList, plain: bool) -> (Value, String) {
    let (m, rest) = scan(line, l, plain);
    (static_value(m), rest)
}

/// Calls a `modTagList` function with its first capture as a number when it holds
/// digits, otherwise as text.
fn call_tag(m: Option<ScanMatch<'_>>) -> Value {
    let Some(m) = m else { return Value::Nil };
    if m.entry.as_static().is_some() {
        return m.entry.call(&[]);
    }
    let cap1 = arg(&m.caps, 0);
    let Value::Str(text) = &cap1 else {
        panic!("attempt to index a {} value", crate::lua::type_name(&cap1));
    };
    let first = if lp::find(text, "%d+", 1, false).is_some() {
        tonumber(cap1.clone())
    } else {
        cap1.clone()
    };
    let mut args = vec![first];
    args.extend(m.caps.iter().cloned());
    m.entry.call(&args)
}
