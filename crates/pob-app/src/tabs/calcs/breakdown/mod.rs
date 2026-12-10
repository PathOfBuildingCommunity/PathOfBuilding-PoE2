//! The breakdown popup of a cell (`Classes/CalcBreakdownControl.lua`): the text, table and
//! radius sections built from the calculation breakdowns, and the modifier tables.

pub(crate) mod mods;
pub mod popup;
pub mod sidebar;
pub mod view;

use std::collections::BTreeMap;

use pob_calc::model::{ActorRef, Env, ItemRef};
use pob_core::lua_fmt::num_to_string;
use pob_core::{Table, Value};
use pob_tree::NodeId;

use super::query::check_flag;
use super::sections::{Cell, Entry};
use crate::format::color_code;

/// One block of the popup.
#[derive(Clone, Debug, PartialEq)]
pub enum PopupSection {
    Text(Vec<String>),
    Table(PopupTable),
    Radius(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub label: String,
    pub key: String,
    /// Right-aligned when the value is numeric.
    pub right: bool,
}

impl Column {
    fn new(label: &str, key: &str, right: bool) -> Self {
        Self { label: label.into(), key: key.into(), right }
    }
}

/// What hovering a cell shows.
#[derive(Clone, Debug, PartialEq)]
pub enum CellTip {
    /// Lines with their text size.
    Lines(Vec<(f32, String)>),
    Item(ItemTip),
    Node(NodeId),
}

/// An item, compared by identity, with the tree socket its tooltip shows (`Jewel <node>`).
#[derive(Clone)]
pub struct ItemTip(pub ItemRef, pub Option<String>);

impl PartialEq for ItemTip {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for ItemTip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.name)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopupRow {
    /// Column key -> the value as `tostring` shows it.
    pub cells: BTreeMap<String, String>,
    pub tips: BTreeMap<String, CellTip>,
}

impl PopupRow {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.cells.get(key).map(String::as_str)
    }

    fn set(&mut self, key: &str, value: String) {
        self.cells.insert(key.to_string(), value);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopupTable {
    pub label: Option<String>,
    pub footer: Option<String>,
    pub columns: Vec<Column>,
    pub rows: Vec<PopupRow>,
}

/// What the popup sections are built from.
pub struct PopupSource<'a> {
    pub env: &'a Env,
    pub actor: ActorRef,
}

/// `CalcBreakdownControl:SetBreakdownData`: the popup sections of a cell; empty when no
/// entry applies, in which case the popup isn't shown.
pub fn popup_sections(cell: &Cell, src: &PopupSource) -> Vec<PopupSection> {
    entry_sections(cell.entries.iter().map(|e| (e, e.breakdown)), src)
}

/// The popup sections of display entries, each with the breakdown key it shows (which the
/// side bar can rename from the entry's own).
pub fn entry_sections<'a>(entries: impl IntoIterator<Item = (&'a Entry, Option<&'a str>)>, src: &PopupSource) -> Vec<PopupSection> {
    let mut out = Vec::new();
    for (entry, breakdown) in entries {
        if !check_flag(&entry.cond, &src.actor, &src.env.player) {
            continue;
        }
        if let Some(name) = breakdown {
            breakdown_sections(entry, name, src, &mut out);
        } else if !entry.mod_name.names().is_empty() {
            mods::mod_section(entry, None, src, &mut out);
        }
    }
    out
}

/// `AddBreakdownSection`.
fn breakdown_sections(entry: &Entry, name: &str, src: &PopupSource, out: &mut Vec<PopupSection>) {
    let Some(value) = lookup_breakdown(&src.actor, name) else { return };
    let Some(table) = value.as_table() else { return };
    let lines: Vec<String> = table.seq.iter().map(lua_tostring).collect();
    if !lines.is_empty() {
        out.push(PopupSection::Text(lines));
    }
    if let Some(radius) = table.get("radius").and_then(Value::as_num) {
        out.push(PopupSection::Radius(radius));
    }
    if let Some(section) = row_list_table(table, &src.actor) {
        out.push(PopupSection::Table(section));
    }
    if let Some(rows) = non_empty_list(table, "reservations") {
        let columns = [
            ("Skill", "skillName"),
            ("Base", "base"),
            ("MCM", "mult"),
            ("More/less", "more"),
            ("Inc/red", "inc"),
            ("Efficiency", "efficiency"),
            ("Efficiency More/less", "efficiencyMore"),
            ("Count", "count"),
            ("Reservation", "total"),
        ];
        let columns = columns.iter().map(|(label, key)| Column::new(label, key, false)).collect();
        out.push(PopupSection::Table(PopupTable { label: None, footer: None, columns, rows: rows.iter().map(plain_row).collect() }));
    }
    if let Some(rows) = non_empty_list(table, "damageTypes") {
        let columns = vec![
            Column::new("From", "source", true),
            Column::new("Base", "base", false),
            Column::new("Inc/red", "inc", false),
            Column::new("More/less", "more", false),
            Column::new("Converted Damage", "convSrc", false),
            Column::new("Total", "total", false),
            Column::new("Conversion", "convDst", false),
        ];
        out.push(PopupSection::Table(PopupTable { label: None, footer: None, columns, rows: rows.iter().map(plain_row).collect() }));
    }
    if let Some(rows) = non_empty_list(table, "slots") {
        out.push(PopupSection::Table(slots_table(entry, &rows, &src.actor)));
    }
    if let Some(rows) = non_empty_list(table, "modList") {
        mods::mod_section(entry, Some(&rows), src, out);
    }
}

/// `actor.breakdown[name]`, or `actor.breakdown[ns][name]` for `ns.name`.
pub(crate) fn lookup_breakdown(actor: &ActorRef, name: &str) -> Option<Value> {
    let breakdown = actor.breakdown()?;
    let breakdown = breakdown.borrow();
    match name.split_once('.') {
        Some((ns, inner)) => match breakdown.child(ns) {
            Some(child) => child.borrow().get(inner).cloned(),
            None => breakdown.get(ns)?.as_table()?.get(inner).cloned(),
        },
        None => breakdown.get(name).cloned(),
    }
}

/// `t[key]` when it is a non-empty list.
fn non_empty_list(table: &Table, key: &str) -> Option<Vec<Value>> {
    let list = table.get(key)?.as_table()?;
    (!list.seq.is_empty()).then(|| list.seq.clone())
}

/// The generic `rowList`/`colList` table; rows are sorted by the first column (or `reqNum`)
/// when the breakdown names a `source`. A row naming a `sourceSlot` (the attribute
/// requirements' `sourceNameTooltip`) shows that slot's item on its source name.
fn row_list_table(table: &Table, actor: &ActorRef) -> Option<PopupTable> {
    let rows = non_empty_list(table, "rowList")?;
    let columns: Vec<Column> = table
        .get("colList")
        .and_then(Value::as_table)
        .map(|cols| {
            cols.seq
                .iter()
                .filter_map(Value::as_table)
                .map(|c| Column {
                    label: c.get("label").map(lua_tostring).unwrap_or_default(),
                    key: c.get("key").map(lua_tostring).unwrap_or_default(),
                    right: c.get("right").is_some_and(Value::truthy),
                })
                .collect()
        })
        .unwrap_or_default();
    let mut rows = rows;
    if table.get("source").is_some_and(Value::truthy) {
        let key = columns.first().map(|c| c.key.clone()).unwrap_or_default();
        sort_desc(&mut rows, |row| row.get("reqNum").filter(|v| v.truthy()).or_else(|| row.get(&key)).cloned().unwrap_or_default());
    }
    Some(PopupTable {
        label: table.get("label").map(lua_tostring),
        footer: table.get("footer").map(lua_tostring),
        columns,
        rows: rows.iter().map(|row| row_with_item_tip(row, actor)).collect(),
    })
}

fn row_with_item_tip(value: &Value, actor: &ActorRef) -> PopupRow {
    let mut row = plain_row(value);
    let item = value.as_table().and_then(|t| t.get("sourceSlot")).and_then(Value::as_str).and_then(|slot| actor.item(slot));
    if let Some(item) = item {
        row.tips.insert("sourceName".into(), CellTip::Item(ItemTip(item, None)));
    }
    row
}

/// The armour/evasion/energy shield slot table.
fn slots_table(entry: &Entry, rows: &[Value], actor: &ActorRef) -> PopupTable {
    let item_of = |row: &Table| row.get("item").filter(|v| v.truthy()).and_then(|_| actor.item(row.get("source")?.as_str()?));
    let mut rows: Vec<Value> = rows.to_vec();
    let columns = if entry.gear_only {
        rows.retain(|row| row.as_table().and_then(item_of).is_some_and(|item| item.armour_data.is_some()));
        vec![Column::new("Value", "base", true), Column::new("Source", "source", false), Column::new("Name", "sourceLabel", false)]
    } else {
        vec![
            Column::new("Base", "base", true),
            Column::new("Inc/red", "inc", false),
            Column::new("More/less", "more", false),
            Column::new("Total", "total", true),
            Column::new("Source", "source", false),
            Column::new("Name", "sourceLabel", false),
        ]
    };
    sort_desc(&mut rows, |row| row.get("base").cloned().unwrap_or_default());
    let rows = rows
        .iter()
        .map(|value| {
            let mut row = plain_row(value);
            let table = value.as_table();
            match table.and_then(item_of) {
                Some(item) => {
                    let colour = color_code(&item.rarity).unwrap_or("");
                    row.cells.insert("sourceLabel".into(), format!("{colour}{}", item.name));
                    row.tips.insert("sourceLabel".into(), CellTip::Item(ItemTip(item, None)));
                }
                None => {
                    if let Some(name) = table.and_then(|t| t.get("sourceName")).filter(|v| v.truthy()) {
                        row.cells.insert("sourceLabel".into(), lua_tostring(name));
                    }
                }
            }
            row
        })
        .collect();
    PopupTable { label: None, footer: None, columns, rows }
}

/// Sorts rows by a key, largest first, comparing like Lua's `>` on numbers or strings.
fn sort_desc(rows: &mut [Value], key: impl Fn(&Table) -> Value) {
    let key_of = |v: &Value| v.as_table().map(&key).unwrap_or_default();
    rows.sort_by(|a, b| compare_lua(&key_of(b), &key_of(a)));
}

fn compare_lua(a: &Value, b: &Value) -> std::cmp::Ordering {
    match (a, b) {
        (Value::Num(x), Value::Num(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
        (Value::Str(x), Value::Str(y)) => x.cmp(y),
        _ => std::cmp::Ordering::Equal,
    }
}

/// A breakdown row table as displayed strings; `false` and `nil` cells are absent.
fn plain_row(value: &Value) -> PopupRow {
    let mut row = PopupRow::default();
    let Some(table) = value.as_table() else { return row };
    for (key, value) in &table.map {
        if value.truthy() && !matches!(value, Value::Table(_) | Value::Mod(_)) {
            row.cells.insert(key.clone(), lua_tostring(value));
        }
    }
    row
}

/// `tostring(value)` for the scalar values breakdowns hold.
pub fn lua_tostring(value: &Value) -> String {
    match value {
        Value::Str(s) => s.clone(),
        Value::Num(n) => num_to_string(*n),
        Value::Bool(b) => b.to_string(),
        Value::Nil => "nil".into(),
        Value::Table(_) | Value::Mod(_) => "table".into(),
    }
}
