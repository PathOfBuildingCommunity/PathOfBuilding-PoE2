//! `CalcBreakdownControl:AddModSection`: the table of modifiers behind a stat, with their
//! sources, skill type flags and condition notes.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use pob_calc::mod_store::ModCfg;
use pob_core::lua_fmt::{format_g, num_to_string};
use pob_core::modifier::{ModTag, TagType};
use pob_core::{KeywordFlag, Mod, ModFlag, ModType, SkillType, Value};
use pob_lua_pattern::{matches, replace};

use super::{CellTip, Column, PopupRow, PopupSection, PopupSource, PopupTable, lua_tostring};
use crate::format::color_code;
use crate::tabs::calcs::query::{entry_store, skill_cfg};
use crate::tabs::calcs::sections::{Entry, ModName};

struct ModRow {
    value: Value,
    m: Mod,
}

/// Adds the modifier table of `entry`: the given `modList` breakdown rows, or the matching
/// modifiers of the entry's store.
pub(super) fn mod_section(entry: &Entry, mod_list: Option<&[Value]>, src: &PopupSource, out: &mut Vec<PopupSection>) {
    let actor = &src.actor;
    let mut cfg = entry.cfg.zip(actor.main_skill()).and_then(|(name, skill)| skill_cfg(&skill, name)).unwrap_or_default();
    cfg.source = entry.mod_source.map(String::from);
    cfg.ignore_source_in_check_conditions = true;
    cfg.actor = entry.actor.map(String::from);
    let store = entry_store(entry, actor);
    let mut rows: Vec<ModRow> = match (mod_list, &store) {
        (Some(list), _) => list.iter().filter_map(list_row).collect(),
        (None, Some(store)) => entry
            .mod_name
            .names()
            .iter()
            .flat_map(|name| store.tabulate(entry.mod_type, Some(&cfg), &[name]))
            .map(|t| ModRow { value: t.value, m: (*t.m).clone() })
            .collect(),
        (None, None) => Vec::new(),
    };
    if rows.is_empty() {
        return;
    }
    if mod_list.is_none() && entry.mod_type.is_none() {
        rows.sort_by(|a, b| order(a, b, |a, b| a.m.ty.as_str() < b.m.ty.as_str() && a.m.ty != b.m.ty, true));
    } else {
        rows.sort_by(|a, b| order(a, b, |_, _| false, false));
    }
    let source_totals = match (mod_list, entry.mod_source, &store) {
        (None, None, Some(store)) => source_totals(entry, &rows, &mut cfg, store),
        _ => BTreeMap::new(),
    };
    let mut columns = vec![
        Column::new("Value", "displayValue", false),
        Column::new("Stat", "name", false),
        Column::new("Skill types", "flags", false),
        Column::new("Notes", "tags", false),
        Column::new("Source", "source", false),
        Column::new("Source Name", "sourceName", false),
    ];
    if entry.mod_type.is_some() {
        columns[0].right = true;
    }
    let named = mod_list.is_some() || matches!(entry.mod_name, ModName::List(_));
    let rows = rows.iter().map(|row| display_row(row, entry, named, &source_totals, src)).collect();
    out.push(PopupSection::Table(PopupTable { label: entry.label.map(String::from), footer: None, columns, rows }));
}

/// A `{ mod = mod, value = value }` row of a `modList` breakdown.
fn list_row(value: &Value) -> Option<ModRow> {
    let table = value.as_table()?;
    let m = table.get("mod")?.as_mod()?.clone();
    Some(ModRow { value: table.get("value").cloned().unwrap_or_default(), m })
}

/// The Lua sort comparators: `primary` decides between different mod types when `by_type`,
/// then names sort descending and equal names by numeric value descending.
fn order(a: &ModRow, b: &ModRow, primary: impl Fn(&ModRow, &ModRow) -> bool, by_type: bool) -> Ordering {
    let less = |a: &ModRow, b: &ModRow| {
        if by_type && a.m.ty != b.m.ty {
            return primary(a, b);
        }
        a.m.name > b.m.name || (a.m.name == b.m.name && matches!((&a.value, &b.value), (Value::Num(x), Value::Num(y)) if x > y))
    };
    if less(a, b) {
        Ordering::Less
    } else if less(b, a) {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

/// The source tooltip lines: each source type's combined total per modifier type (and per
/// stat when the entry lists several).
fn source_totals(entry: &Entry, rows: &[ModRow], cfg: &mut ModCfg, store: &pob_calc::mod_store::StoreRef) -> BTreeMap<String, Vec<String>> {
    let mut types: Vec<ModType> = Vec::new();
    let mut totals: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in rows {
        if !types.contains(&row.m.ty) {
            types.push(row.m.ty);
        }
        totals.entry(source_type(&row.m)).or_default();
    }
    for (source, lines) in totals.iter_mut() {
        cfg.source = Some(source.clone());
        for ty in &types {
            let names: Vec<&str> = entry.mod_name.names().to_vec();
            let per_name = matches!(entry.mod_name, ModName::List(_));
            let queries: Vec<Vec<&str>> = if per_name { names.iter().map(|n| vec![*n]).collect() } else { vec![names.clone()] };
            for query in queries {
                let mut total = store.combine(*ty, Some(cfg), &query);
                if *ty == ModType::More {
                    total = Value::Num(pob_core::common::round((total.num_or(1.0) - 1.0) * 100.0));
                }
                if !total.truthy() || total.as_num() == Some(0.0) {
                    continue;
                }
                let text = format_mod_value(&total, *ty);
                lines.push(if per_name { format!("{text} {}", replace(query[0], "(%l)(%u)", "%1 %2")) } else { text });
            }
        }
    }
    totals
}

fn display_row(row: &ModRow, entry: &Entry, named: bool, source_totals: &BTreeMap<String, Vec<String>>, src: &PopupSource) -> PopupRow {
    let mut out = PopupRow::default();
    let display = match entry.mod_type {
        None => format_mod_value(&row.value, row.m.ty),
        Some(_) => num_to_string(pob_core::common::format_round(row.value.num_or(0.0), 2)),
    };
    out.set("displayValue", display);
    if named {
        out.set("name", format_mod_name(&row.m.name));
    }
    let source = source_type(&row.m);
    out.set("source", source.clone());
    if let Some(name) = source_name(&row.m, &source, src) {
        out.set("sourceName", name);
    }
    if row.m.flags != 0 || row.m.keyword_flags != 0 {
        out.set("flags", flag_names(&row.m));
    }
    if let Some(tags) = tag_notes(&row.m) {
        out.set("tags", tags);
    }
    if let Some(lines) = source_totals.get(&source) {
        let mut tip = vec![(16.0, format!("Total from {source}:"))];
        tip.extend(lines.iter().map(|l| (14.0, l.clone())));
        out.tips.insert("source".into(), CellTip::Lines(tip));
    }
    if source == "Item" {
        if let Some(item) = item_of(&row.m, src) {
            out.tips.insert("sourceName".into(), CellTip::Item(super::ItemTip(item, socket_slot(&row.m, src))));
        }
    } else if source == "Tree"
        && let Some(id) = tree_node_id(&row.m, src)
    {
        out.tips.insert("sourceName".into(), CellTip::Node(id));
    }
    out
}

/// `mod.source:match("[^:]+")`.
pub(crate) fn source_type(m: &Mod) -> String {
    m.source.as_deref().and_then(|s| s.split(':').find(|p| !p.is_empty())).unwrap_or("").to_string()
}

/// The source's display name: the item, passive node, skill or the text after the type.
pub(crate) fn source_name(m: &Mod, source: &str, src: &PopupSource) -> Option<String> {
    let full = m.source.as_deref()?;
    let rest = |prefix: &str| matches(full, &format!("{prefix}:(.+)")).map(|c| c.str(0).into_owned());
    match source {
        "Item" => item_of(m, src).map(|item| format!("{}{}", color_code(&item.rarity).unwrap_or(""), item.name)),
        "Tree" => {
            let id = tree_node_id(m, src)?;
            let spec = src.env.spec.borrow();
            spec.node(id).map(|n| n.dn().to_string()).or_else(|| spec.tree.node(id).map(|n| n.dn().to_string()))
        }
        "Many Sources" | "Pantheon" | "Spectre" | "Quest" | "Custom" | "Rune" => rest(source),
        "Skill" => rest("Skill").and_then(|id| pob_data::global().skill(&id)).map(|s| s.name.clone()),
        _ => None,
    }
}

fn item_of(m: &Mod, src: &PopupSource) -> Option<pob_calc::model::ItemRef> {
    let id = matches(m.source.as_deref()?, "Item:(%d+):.+")?.str(0).parse().ok()?;
    src.env.build.items_tab.item(id)
}

/// The tree socket a jewel mod came through (`mod.sourceSlotNum`) when its node contains a
/// socket: the slot whose radius and socket effect the item tooltip shows. Other slots
/// (`mod.sourceSlot` names) don't change Lua's `AddItemTooltip`, which reads a slot
/// control's `slotNum` and `nodeId`.
fn socket_slot(m: &Mod, src: &PopupSource) -> Option<String> {
    if m.source_slot.as_deref() != Some("Jewel") {
        return None;
    }
    let num = m.source_slot_num?;
    let spec = src.env.spec.borrow();
    spec.nodes.get(&u32::try_from(num).ok()?).filter(|n| n.base.contain_jewel_socket)?;
    Some(format!("Jewel {num}"))
}

/// The node of a `Tree:<id>` source; switchable nodes are sourced by their chosen option's id.
fn tree_node_id(m: &Mod, src: &PopupSource) -> Option<pob_tree::NodeId> {
    let id = matches(m.source.as_deref()?, "Tree:(%d+)")?.str(0).parse().ok()?;
    let spec = src.env.spec.borrow();
    Some(if spec.node(id).is_some() { id } else { spec.switchable_nodes.get(&id).copied().unwrap_or(id) })
}

/// The names of the mod's flags and keyword flags, sorted. Lua builds a table keyed by the
/// two flag values, so when they are equal only the keyword flag names are listed.
fn flag_names(m: &Mod) -> String {
    let mut names: Vec<&str> = Vec::new();
    if m.flags != m.keyword_flags {
        names.extend(ModFlag::NAMES.iter().filter(|(_, v)| m.flags & v == *v).map(|(n, _)| *n));
    }
    names.extend(KeywordFlag::NAMES.iter().filter(|(_, v)| m.keyword_flags & v == *v).map(|(n, _)| *n));
    names.sort_unstable();
    names.join(", ")
}

/// The "Notes" column: one description per tag.
fn tag_notes(m: &Mod) -> Option<String> {
    if m.tags.is_empty() {
        return None;
    }
    let mut base_val = m.value.as_num().map(|v| format!("{} ", format_mod_base(m, v)));
    let notes: Vec<String> = m.tags.iter().map(|tag| tag_note(m, tag, &mut base_val)).collect();
    Some(notes.join(", "))
}

fn tag_note(m: &Mod, tag: &ModTag, base_val: &mut Option<String>) -> String {
    let neg = if tag.flag("neg") { "Not " } else { "" };
    let actor = || tag.str("actor").map(|a| format!("{a} ")).unwrap_or_default();
    let mod_value = || num_to_string(m.value.num_or(0.0).abs());
    match &tag.ty {
        TagType::Condition | TagType::ActorCondition => {
            let cond = if tag.has("var") || tag.has("varList") { format!(": {neg}{}", var_name_or_list(tag, "var", "varList")) } else { String::new() };
            let actor = tag.str("actor").map(|a| format!("{}{} ", a[..1].to_uppercase(), &a[1..])).unwrap_or_default();
            format!("{actor}Condition{cond}")
        }
        TagType::Multiplier => {
            let base = match tag.num("base") {
                Some(b) => format!("{} + {} ", format_mod_base(m, b), mod_value()),
                None => base_val.take().unwrap_or_default(),
            };
            *base_val = Some(String::new());
            let div = tag.num("div").map(|d| format!("{} ", num_to_string(d))).unwrap_or_default();
            format!("{base}per {div}{}", var_name_or_list(tag, "var", "varList"))
        }
        TagType::PerStat => {
            let base = match tag.num("base") {
                Some(b) => format!("{} + {} ", format_mod_base(m, b), mod_value()),
                None => base_val.take().unwrap_or_default(),
            };
            *base_val = Some(String::new());
            let div = num_to_string(tag.num("div").unwrap_or(1.0));
            format!("{base}per {div} {}{}", actor(), var_name_or_list(tag, "stat", "statList"))
        }
        TagType::PercentStat => {
            let percent = m.value.num_or(0.0) * (tag.num("percent").unwrap_or(1.0) / 100.0) * 100.0;
            let base = match tag.num("base") {
                Some(b) => format!("{} + {} ", format_mod_base(m, b), num_to_string(percent.abs())),
                None => format_mod_base(m, percent),
            };
            *base_val = Some(String::new());
            let stat = if tag.has("percentVar") { format_mod_name(tag.str("percentVar").unwrap_or("")) } else { var_name_or_list(tag, "stat", "statList") };
            format!("{base}% of {}{stat}", actor())
        }
        TagType::MultiplierThreshold | TagType::StatThreshold => {
            let var = tag.str("var").or(tag.str("stat"));
            let list = if tag.has("varList") { tag.str_list("varList") } else { tag.str_list("statList") };
            let subject = format_mod_name(&var.map_or_else(|| list.join(" / "), String::from));
            let op = if tag.flag("upper") { " <= " } else { " >= " };
            let percent = tag.num("thresholdPercent").map(|p| format!("{}% ", num_to_string(p))).unwrap_or_default();
            let threshold = match tag.get("threshold") {
                Value::Nil | Value::Bool(false) => format_mod_name(tag.str("thresholdVar").or(tag.str("thresholdStat")).unwrap_or("")),
                other => lua_tostring(other),
            };
            format!("If {subject}{op}{percent}{threshold}")
        }
        TagType::SkillName => {
            let list = tag.str_list("skillNameList");
            let names = if tag.has("skillNameList") { list.join(" / ") } else { tag.str("skillName").unwrap_or("").to_string() };
            format!("Skill: {names}")
        }
        TagType::SkillId => {
            let name = tag.str("skillId").and_then(|id| pob_data::global().skill(id)).map(|s| s.name.clone()).unwrap_or_default();
            format!("Skill: {name}")
        }
        TagType::SkillType => {
            let type_name = |v: &Value| {
                let name = v.as_num().and_then(|n| SkillType(n as u16).name()).map(String::from).unwrap_or_else(|| lua_tostring(v));
                format_mod_name(&name)
            };
            let names = match tag.get("skillTypeList").as_table() {
                Some(list) => list.seq.iter().map(type_name).collect::<Vec<_>>().join(" / "),
                None => type_name(tag.get("skillType")),
            };
            format!("Skill type: {neg}{names}")
        }
        TagType::GemTag => format!("Gem tag: {neg}{}", var_name_or_list(tag, "gemTag", "gemTagList")),
        TagType::BaseFlag => format!("Base flag: {neg}{}", format_mod_name(&lua_tostring(tag.get("baseFlag")))),
        TagType::SlotNumber => format!("When in slot #{}", lua_tostring(tag.get("num"))),
        TagType::GlobalEffect => format_mod_name(tag.str("effectType").unwrap_or("")),
        TagType::Limit => {
            let limit_var = tag.str("limitVar").map(format_mod_name);
            let limit = tag.num("limit").unwrap_or(0.0);
            match (tag.flag("neg"), limit_var) {
                (true, Some(var)) => format!("Limited to -{var}"),
                (true, None) => format!("Limited to {}", format_mod_base(m, -limit)),
                (false, Some(var)) => format!("Limited to {var}"),
                (false, None) => format!("Limited to {}", format_mod_base(m, limit)),
            }
        }
        TagType::MonsterTag => {
            let names = if tag.has("monsterTagList") { tag.str_list("monsterTagList").join("/") } else { tag.str("monsterTag").unwrap_or("").to_string() };
            format!("Monster Tag: {names}")
        }
        other => format_mod_name(other.as_str()),
    }
}

/// `FormatModName`: spaces between words and before numbers.
pub fn format_mod_name(name: &str) -> String {
    replace(&replace(name, "([%l%d]:?)(%u)", "%1 %2"), "(%l)(%d)", "%1 %2")
}

/// `FormatVarNameOrList(tag[var], tag[list])`.
fn var_name_or_list(tag: &ModTag, var: &str, list: &str) -> String {
    match tag.str(var) {
        Some(name) => format_mod_name(name),
        None => format_mod_name(&tag.str_list(list).join(" / ")),
    }
}

/// `FormatModBase`: `+N` for base mods, `N%` otherwise.
fn format_mod_base(m: &Mod, base: f64) -> String {
    if m.ty == ModType::Base { format_g_signed(base.abs()) } else { format!("{}%", num_to_string(base.abs())) }
}

/// `FormatModValue`.
pub fn format_mod_value(value: &Value, ty: ModType) -> String {
    let num = value.num_or(0.0);
    match ty {
        ModType::Base => format!("{} base", format_g_signed(num)),
        ModType::Inc if num >= 0.0 => format!("{}% increased", num_to_string(num)),
        ModType::Inc => format!("{}% reduced", num_to_string(-num)),
        ModType::More if num >= 0.0 => format!("{}% more", num_to_string(num)),
        ModType::More => format!("{}% less", num_to_string(-num)),
        ModType::Override => format!("Override: {}", lua_tostring(value)),
        ModType::Flag => if value.truthy() { "True" } else { "False" }.to_string(),
        ModType::List => match value.as_table().and_then(|t| t.get("mod")).and_then(Value::as_mod) {
            Some(m) => format!("Modifier: {}", format_mod_name(&m.name)),
            None => "?".into(),
        },
        _ => lua_tostring(value),
    }
}

/// `string.format("%+g", v)`.
fn format_g_signed(v: f64) -> String {
    let text = format_g(v, 6);
    if v >= 0.0 && !text.starts_with('-') { format!("+{text}") } else { text }
}

#[cfg(test)]
mod tests {
    use pob_calc::calcs::build_output;
    use pob_calc::model::Mode;
    use pob_oracle::Oracle;

    use super::*;

    /// A Lich with a jewel in the Crystalline Phylactery (a node containing a socket) and a
    /// helmet: the Life mods' `sourceSlot`/`sourceSlotNum` and the `AddItemTooltip` slot
    /// `CalcBreakdownControl` picks for each.
    const LUA_SOURCE_SLOTS: &str = r#"
newBuild()
build.spec:SelectClass(1)
for id, ascend in pairs(build.spec.curClass.classes) do
    if ascend.name == "Lich" then build.spec:SelectAscendClass(id) end
end
build.spec:AllocNode(build.spec.nodes[17788])
local items = build.itemsTab
items:CreateDisplayItemFromRaw("Rarity: RARE\nSlot Jewel\nRuby\n--\n8% increased maximum Life", true)
items:AddDisplayItem()
items.sockets[17788]:SetSelItemId(items.itemOrderList[1])
items:CreateDisplayItemFromRaw("Rarity: RARE\nSlot Cap\nWrapped Cap\n--\n+20 to maximum Life", true)
items:AddDisplayItem()
build.buildFlag = true
runCallback("OnFrame")
local out = { }
for _, mod in ipairs(build.calcsTab.calcsEnv.player.modDB.mods.Life or { }) do
    if mod.source and mod.source:match("^Item") then
        local slot = mod.sourceSlot
        if mod.sourceSlot == "Jewel" and mod.sourceSlotNum ~= nil and build.spec.nodes[mod.sourceSlotNum] and build.spec.nodes[mod.sourceSlotNum].containJewelSocket then
            slot = items.sockets[mod.sourceSlotNum].slotName
        end
        out[#out + 1] = { type = mod.type, sourceSlot = mod.sourceSlot, sourceSlotNum = mod.sourceSlotNum or false, socket = slot }
    end
end
table.sort(out, function(a, b) return a.type < b.type end)
return { xml = build:SaveDB("x"), mods = out }
"#;

    /// `CalcBreakdownControl` item rows: a jewel mod in a socket-containing node shows the
    /// tooltip for that socket; other item mods name their slot only.
    #[test]
    fn item_mods_carry_their_source_slot_like_lua() {
        let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
        let lua = oracle.eval_json(LUA_SOURCE_SLOTS).expect("Lua source slots");
        let calc = pob_engine::load_build(lua["xml"].as_str().unwrap()).expect("load build");
        build_output(&calc, Mode::Main);
        let env = build_output(&calc, Mode::Calcs);
        let src = PopupSource { env: &env, actor: env.player.clone() };
        let mut rust: Vec<serde_json::Value> = env
            .player
            .mod_db()
            .mods_named("Life")
            .iter()
            .filter(|m| m.source.as_deref().is_some_and(|s| s.starts_with("Item")))
            .map(|m| {
                let socket = socket_slot(m, &src).or_else(|| m.source_slot.as_deref().map(String::from));
                serde_json::json!({
                    "type": m.ty.as_str(),
                    "sourceSlot": m.source_slot.as_deref(),
                    "sourceSlotNum": m.source_slot_num.map_or(serde_json::Value::Bool(false), |n| n.into()),
                    "socket": socket,
                })
            })
            .collect();
        rust.sort_by_key(|m| m["type"].as_str().unwrap_or_default().to_string());
        assert_eq!(serde_json::Value::Array(rust), lua["mods"]);
        assert!(lua["mods"].as_array().unwrap().iter().any(|m| m["socket"] == "Jewel 17788"), "{}", lua["mods"]);
    }

    #[test]
    fn mod_names_are_spaced() {
        assert_eq!(format_mod_name("PhysicalDamageGainAsFire"), "Physical Damage Gain As Fire");
        assert_eq!(format_mod_name("Multiplier:Rage"), "Multiplier: Rage");
        assert_eq!(format_mod_name("Level2Gems"), "Level 2 Gems");
    }

    #[test]
    fn mod_values_convey_type() {
        assert_eq!(format_mod_value(&Value::Num(12.0), ModType::Base), "+12 base");
        assert_eq!(format_mod_value(&Value::Num(-3.5), ModType::Base), "-3.5 base");
        assert_eq!(format_mod_value(&Value::Num(20.0), ModType::Inc), "20% increased");
        assert_eq!(format_mod_value(&Value::Num(-10.0), ModType::More), "10% less");
        assert_eq!(format_mod_value(&Value::Bool(true), ModType::Flag), "True");
    }
}
