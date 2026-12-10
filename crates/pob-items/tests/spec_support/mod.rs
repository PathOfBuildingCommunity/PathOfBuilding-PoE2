//! Setup shared by the ports of the `spec/System` item specs: items parsed with
//! the Rust mod parser and the unique database, as in the spec's headless session.

#![allow(dead_code)]

use std::sync::{Mutex, OnceLock};

use pob_calc::{ModCfg, ModStore};
use pob_core::{Mod, ModType};
use pob_items::{Item, ItemContext, ParsedMod, UniqueDb};
use pob_oracle::Oracle;

use crate::common::{boot, diff, lua_summary, rust_summary};

pub const DEFAULT_BASE: &str = "Arcane Raiment";

pub fn ctx() -> ItemContext<'static> {
    ItemContext::new(&parse_line).with_unique_db(unique_db())
}

/// `modLib.parseMod(line)`.
pub fn parse_line(line: &str) -> ParsedMod {
    pob_modparser::parse_mod(line, false)
}

/// `new("Item"):Item(raw)`.
pub fn item(raw: &str) -> Item {
    Item::new(&ctx(), raw, None, false)
}

/// The spec's `raw(s, base)`.
pub fn rare(lines: &str, base: &str) -> String {
    format!("Rarity: Rare\nName\n{base}\n{lines}")
}

/// `ModList:Sum(type, cfg, name)` over a plain mod list.
pub fn sum(mods: &[Mod], ty: ModType, cfg: Option<&ModCfg>, name: &str) -> f64 {
    let store = ModStore::new_list(None);
    store.add_mods(mods.iter().cloned());
    store.sum(ty, cfg, &[name])
}

/// Sum of the values of the `name` mods of type `ty` in `slotModList[1]`.
pub fn slot_total(item: &Item, name: &str, ty: ModType) -> f64 {
    let slots = item.slot_mod_list.as_ref().expect("slot mod list");
    slots[0]
        .iter()
        .filter(|m| m.name == name && m.ty == ty)
        .filter_map(|m| m.value.as_num())
        .sum()
}

/// The first `data.uniques[kind]` entry containing `name`.
pub fn unique_raw(kind: &str, name: &str) -> &'static str {
    pob_data::global().uniques[kind]
        .iter()
        .find(|raw| raw.contains(name))
        .unwrap_or_else(|| panic!("{name} not found"))
}

pub fn armour_value(item: &Item, name: &str) -> Option<f64> {
    item.armour_data.as_ref()?.get(name)?.as_num()
}

pub fn lines(list: &[pob_items::ModLine]) -> Vec<&str> {
    list.iter().map(|l| l.line.as_str()).collect()
}

/// Compares the Rust item parsed from `raw` with `new("Item"):Item(raw)` in Lua.
pub fn assert_matches_lua(raw: &str) {
    let ctx = ctx();
    let mut item = Item::new(&ctx, raw, None, false);
    let rust = rust_summary(&mut item, &ctx);
    let oracle = oracle().lock().unwrap_or_else(|e| e.into_inner());
    oracle.lua().globals().set("__raw", raw).unwrap();
    let lua = lua_summary(&oracle, "new(\"Item\"):Item(__raw)").expect("Lua item");
    let d = diff(&lua, &rust, 10);
    assert!(d.is_empty(), "Rust item differs from Lua:\n{}", d.join("\n"));
}

fn unique_db() -> &'static UniqueDb {
    static DB: OnceLock<UniqueDb> = OnceLock::new();
    DB.get_or_init(|| UniqueDb::load(&ItemContext::new(&parse_line)))
}

/// The booted Lua oracle, shared by the tests of one test binary.
pub fn oracle() -> &'static Mutex<Oracle> {
    static ORACLE: OnceLock<Mutex<Oracle>> = OnceLock::new();
    ORACLE.get_or_init(|| Mutex::new(boot()))
}
