//! Shared oracle plumbing: Lua `modLib.parseMod` as the Rust parse function, and item
//! summaries flattened to comparable `path -> text` maps.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use pob_core::lua_fmt::num_to_string;
use pob_core::modifier::format_source_mod;
use pob_core::{Mod, Table, Value};
use pob_items::{Affix, AffixList, Item, ModLine, ParsedMod, Range};
use pob_oracle::Oracle;
use serde_json::{Value as Json, json};

pub type Flat = BTreeMap<String, String>;

pub fn boot() -> Oracle {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("oracle boot");
    oracle
        .exec(
            r#"
            __dump = dofile("../crates/pob-oracle/lua/dump_data.lua")
            __summary = dofile("../crates/pob-items/tests/common/summary.lua")
            function __parseMod(line)
                local mods, extra = modLib.parseMod(line)
                return __dump.toJSON({ mods = mods, extra = extra })
            end
            function __summaryJSON(item)
                return __dump.toJSON(__summary.item(item))
            end
            "#,
        )
        .expect("oracle helpers");
    oracle
}

/// `modLib.parseMod` through the oracle, memoised.
pub struct LuaModParser<'a> {
    oracle: &'a Oracle,
    cache: RefCell<HashMap<String, ParsedMod>>,
}

impl<'a> LuaModParser<'a> {
    pub fn new(oracle: &'a Oracle) -> Self {
        Self {
            oracle,
            cache: RefCell::new(HashMap::new()),
        }
    }

    pub fn parse(&self, line: &str) -> ParsedMod {
        if let Some(hit) = self.cache.borrow().get(line) {
            return hit.clone();
        }
        let f: pob_oracle::mlua::Function = self.oracle.lua().globals().get("__parseMod").unwrap();
        let text: String = f
            .call(line)
            .unwrap_or_else(|e| panic!("parseMod({line:?}): {e}"));
        let value: Value = serde_json::from_str(&text).unwrap();
        let mods = match value.get("mods") {
            Value::Nil => None,
            v => Some(
                v.as_table()
                    .map(|t| t.seq.iter().filter_map(|m| m.as_mod().cloned()).collect())
                    .unwrap_or_default(),
            ),
        };
        let extra = value.get("extra").as_str().map(str::to_string);
        let result = (mods, extra);
        self.cache
            .borrow_mut()
            .insert(line.to_string(), result.clone());
        result
    }
}

/// Runs Lua `code` (which must evaluate to an item) and returns its flattened summary.
pub fn lua_summary(oracle: &Oracle, item_expr: &str) -> Result<Flat, String> {
    let text: String = oracle
        .lua()
        .load(format!("return __summaryJSON({item_expr})"))
        .eval()
        .map_err(|e| e.to_string())?;
    let json: Json = serde_json::from_str(&text).unwrap();
    Ok(flatten_root(&json))
}

pub fn rust_summary(item: &mut Item, ctx: &pob_items::ItemContext) -> Flat {
    let r = &item.requirements;
    let mut out = json!({
        "name": item.name, "baseName": item.base_name, "type": item.item_type, "rarity": item.rarity, "title": item.title,
        "baseId": item.base.map(|b| b.id.clone()), "quality": item.quality, "itemLevel": item.item_level,
        "variant": item.variant, "variantAlt": item.variant_alt.iter().map(|v| json!(v)).collect::<Vec<_>>(),
        "selectedBase": item.selected_base, "selectedVersion": item.selected_version,
        "corrupted": item.corrupted, "mirrored": item.mirrored, "crafted": item.crafted,
        "fractured": item.fractured, "desecrated": item.desecrated, "runicItem": item.runic_item,
        "spiritValue": item.spirit_value, "charmLimit": item.charm_limit, "limit": item.limit,
        "jewelRadiusIndex": item.jewel_radius_index.as_ref().map(value_json), "jewelRadiusLabel": item.jewel_radius_label,
        "classRestriction": item.class_restriction, "affixLimit": item.affix_limit,
        "socketCount": item.sockets.len(), "itemSocketCount": item.item_socket_count,
        "runes": item.runes, "catalyst": item.catalyst, "catalystQuality": item.catalyst_quality,
        "requirements": {
            "level": r.level, "naturalLevel": r.natural_level, "runeLevel": r.rune_level, "str": r.str, "dex": r.dex, "int": r.int,
            "strMod": r.str_mod, "dexMod": r.dex_mod, "intMod": r.int_mod,
        },
        "weaponData": item.weapon_data.as_ref().map(|w| w.values().map(table_json).collect::<Vec<_>>()),
        "armourData": item.armour_data.as_ref().map(table_json),
        "flaskData": item.flask_data.as_ref().map(table_json),
        "charmData": item.charm_data.as_ref().map(table_json),
        "jewelData": item.jewel_data.as_ref().map(table_json),
        "modList": item.mod_list.as_ref().map(|l| mods_json(l)),
        "slotModList": item.slot_mod_list.as_ref().map(|s| s.iter().map(|l| mods_json(l)).collect::<Vec<_>>()),
        "grantedSkills": item.granted_skills.iter().map(|s| json!({
            "skillId": value_json(&s.skill_id), "level": value_json(&s.level), "noSupports": value_json(&s.no_supports),
            "noReservation": s.no_reservation, "source": s.source, "triggered": value_json(&s.triggered),
            "triggerChance": value_json(&s.trigger_chance),
        })).collect::<Vec<_>>(),
        "socketedJewelEffectModifier": item.socketed_jewel_effect_modifier,
    });
    if item.crafted {
        out["prefixes"] = affixes_json(&item.prefixes);
        out["suffixes"] = affixes_json(&item.suffixes);
    }
    for (key, lines) in [
        ("enchantModLines", &item.enchant_mod_lines),
        ("runeModLines", &item.rune_mod_lines),
        (
            "classRequirementModLines",
            &item.class_requirement_mod_lines,
        ),
        ("implicitModLines", &item.implicit_mod_lines),
        ("explicitModLines", &item.explicit_mod_lines),
        ("buffModLines", &item.buff_mod_lines),
    ] {
        out[key] = Json::Array(lines.iter().map(line_json).collect());
    }
    out["baseLineNames"] = json!(
        item.base_lines
            .iter()
            .map(|(n, _)| n.clone())
            .collect::<Vec<_>>()
    );
    out["raw"] = json!(item.build_raw(ctx));
    flatten_root(&out)
}

fn line_json(l: &ModLine) -> Json {
    let flags: Vec<&str> = [
        (l.crafted, "crafted"),
        (l.custom, "custom"),
        (l.disabled, "disabled"),
        (l.enchant, "enchant"),
        (l.fractured, "fractured"),
        (l.implicit, "implicit"),
        (l.desecrated, "desecrated"),
        (l.mutated, "mutated"),
        (l.rune, "rune"),
        (l.unscalable, "unscalable"),
        (l.prefix, "prefix"),
        (l.suffix, "suffix"),
        (l.bonded, "bonded"),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect();
    json!({
        "line": l.line, "range": l.range, "valueScalar": l.value_scalar, "displayValueScalar": l.display_value_scalar,
        "corruptedRange": l.corrupted_range, "extra": l.extra, "modTags": l.mod_tags, "flags": flags,
        "variantList": l.variant_list, "versionList": l.version_list, "variantGroupList": l.variant_group_list,
        "baseVariantList": l.base_variant_list, "augmentType": l.augment_type,
        "modList": mods_json(&l.mod_list), "bondedModList": l.bonded_mod_list.as_ref().map(|m| mods_json(m)),
    })
}

fn affixes_json(a: &AffixList) -> Json {
    let list: Vec<Json> = a.list.iter().map(affix_json).collect();
    json!({ "limit": a.limit, "list": list })
}

fn affix_json(a: &Affix) -> Json {
    let range = match &a.range {
        Some(Range::Single(r)) => json!(r),
        Some(Range::Multi(l)) => json!(l),
        None => Json::Null,
    };
    json!({ "modId": a.mod_id, "range": range, "fractured": a.fractured })
}

/// Mods pre-formatted as `flatten` formats Lua's, since JSON can't hold infinite values.
fn mods_json(mods: &[Mod]) -> Json {
    Json::Array(
        mods.iter()
            .map(|m| Json::String(format_source_mod(m)))
            .collect(),
    )
}

fn table_json(t: &Table) -> Json {
    value_json(&Value::table(t.clone()))
}

fn value_json(v: &Value) -> Json {
    serde_json::to_value(v).unwrap()
}

/// Flattens a summary. `BuildRaw` writes base lines in Lua's `pairs` order, so those
/// lines are sorted among their own positions, and the base line names are sorted.
fn flatten_root(json: &Json) -> Flat {
    let mut json = json.clone();
    let mut names: Vec<String> =
        serde_json::from_value(json["baseLineNames"].take()).unwrap_or_default();
    names.sort();
    let raw = json["raw"].take();
    let mut lines: Vec<String> = raw
        .as_str()
        .unwrap_or("")
        .split('\n')
        .map(str::to_string)
        .collect();
    let is_base_line = |l: &str| names.iter().any(|n| strip_tags(l) == *n);
    let positions: Vec<usize> = (0..lines.len())
        .filter(|&i| is_base_line(&lines[i]))
        .collect();
    let mut base_lines: Vec<String> = positions.iter().map(|&i| lines[i].clone()).collect();
    base_lines.sort();
    for (i, line) in positions.into_iter().zip(base_lines) {
        lines[i] = line;
    }
    json["baseLineNames"] = json!(names);
    json["raw"] = json!(lines);
    let mut out = Flat::new();
    flatten(&json, String::new(), &mut out);
    out
}

fn strip_tags(line: &str) -> String {
    let mut s = line;
    while s.starts_with('{') {
        match s.find('}') {
            Some(end) => s = &s[end + 1..],
            None => break,
        }
    }
    s.to_string()
}

/// Flattens to `path -> text`. Nulls, empty tables and `false` are dropped (Lua's nil
/// and an absent flag are the same), mods are formatted with `formatSourceMod`, and
/// `"[]"` positional parts merge into their table.
fn flatten(json: &Json, path: String, out: &mut Flat) {
    match json {
        Json::Null | Json::Bool(false) => {}
        Json::Bool(true) => {
            out.insert(path, "true".into());
        }
        Json::Number(n) => {
            out.insert(path, num_to_string(n.as_f64().unwrap()));
        }
        Json::String(s) => {
            out.insert(path, s.clone());
        }
        Json::Array(list) => {
            for (i, v) in list.iter().enumerate() {
                flatten(v, format!("{path}[{}]", i + 1), out);
            }
        }
        Json::Object(map) => {
            if let Ok(Value::Mod(m)) = serde_json::from_value::<Value>(json.clone()) {
                out.insert(path, format_source_mod(&m));
                return;
            }
            for (k, v) in map {
                match k.as_str() {
                    "[]" => flatten(v, path.clone(), out),
                    _ => flatten(v, format!("{path}.{k}"), out),
                }
            }
        }
    }
}

/// Differences between two summaries, at most `limit` of them.
pub fn diff(lua: &Flat, rust: &Flat, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    let keys: std::collections::BTreeSet<&String> = lua.keys().chain(rust.keys()).collect();
    for k in keys {
        let (l, r) = (lua.get(k), rust.get(k));
        if l != r {
            out.push(format!("  {k}: lua={l:?} rust={r:?}"));
            if out.len() >= limit {
                break;
            }
        }
    }
    out
}

/// Small xorshift generator for reproducible random items.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    pub fn unit(&mut self) -> f64 {
        (self.next() % 1_000_000) as f64 / 1_000_000.0
    }
}
