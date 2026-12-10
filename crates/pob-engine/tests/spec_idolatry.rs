//! `spec/System/TestIdolatry_spec.lua`: the calculation cases run against the Rust
//! calculations (see `spec_harness`); the item-level cases edit a Rust item the way the
//! spec edits the Lua one and compare it with the Lua item.

mod spec_harness;

use pob_core::{Mod, ModType, Value};
use pob_items::{Item, ItemContext, ParsedMod};
use pob_oracle::Oracle;
use serde_json::Value as Json;

spec_harness::spec_cases! { "TestIdolatry_spec.lua";
    counts_idols_and_non_idol_augments_across_equipped_items: "TestIdolatry counts Idols and non-Idol augments across equipped items",
    does_not_count_empty_sockets_as_augments: "TestIdolatry does not count empty sockets as augments",
    enables_and_scales_bonded_modifiers_from_the_ascendancy_flag: "TestIdolatry enables and scales Bonded modifiers from the ascendancy flag",
    enables_only_idol_bonded_modifiers_from_fox_idol_locally: "TestIdolatry enables only Idol Bonded modifiers from Fox Idol locally",
}

const LUA_DISABLED_BONDED: &str = r#"
local item = new("Item"):Item("Test Body\nRusted Cuirass")
item.itemSocketCount = 1
item.runes = { "Lesser Body Rune" }
item:UpdateRunes()
for _, modLine in ipairs(item.runeModLines) do
    if modLine.line == "Bonded: +20 to maximum Life" then
        modLine.disabled = true
    end
end
item:BuildModList()
local life = { }
for _, mod in ipairs(item:GetActiveModListForSlotNum(nil, true)) do
    if mod.name == "Life" and mod.type == "BASE" then table.insert(life, mod.value) end
end
return life
"#;

#[test]
fn does_not_enable_disabled_bonded_modifiers() {
    let ctx = item_context();
    let mut item = socketed(&ctx, "Test Body\nRusted Cuirass", "Lesser Body Rune");
    let line = item.rune_mod_lines.iter_mut().find(|l| l.line == "Bonded: +20 to maximum Life").expect("the Bonded Life line");
    line.disabled = true;
    item.build_mod_list(&ctx);
    let life = base_values(item.get_active_mod_list_for_slot_num(&ctx, 1, true), "Life");
    assert!(!life.contains(&20.0), "{life:?}");
    assert_eq!(life, lua_numbers(LUA_DISABLED_BONDED));
}

const LUA_LOCAL_BONDED: &str = r#"
local item = new("Item"):Item("Test Mace\nMarauding Mace")
item.itemSocketCount = 1
item.runes = { "Legacy of Brynhand's Mark" }
item:UpdateRunes()
item:BuildModList()
local out = { item.weaponData[1].PhysicalMin, item.weaponData[1].PhysicalMax }
item:GetActiveModListForSlotNum(1, true)
table.insert(out, item.weaponData[1].PhysicalMin)
table.insert(out, item.weaponData[1].PhysicalMax)
item:GetActiveModListForSlotNum(1, false)
table.insert(out, item.weaponData[1].PhysicalMin)
table.insert(out, item.weaponData[1].PhysicalMax)
return out
"#;

#[test]
fn processes_active_bonded_modifiers_through_local_item_calculations() {
    let ctx = item_context();
    let mut item = socketed(&ctx, "Test Mace\nMarauding Mace", "Legacy of Brynhand's Mark");
    item.build_mod_list(&ctx);
    let (min, max) = physical(&item);
    let bonded = item.get_active_mod_list_for_slot_num(&ctx, 1, true).as_ptr();
    let (bonded_min, bonded_max) = physical(&item);
    assert_eq!((bonded_min, bonded_max), (min + 14.0, max + 20.0));
    assert_eq!(bonded, item.get_active_mod_list_for_slot_num(&ctx, 1, true).as_ptr(), "the Bonded list is kept until the state changes");
    item.get_active_mod_list_for_slot_num(&ctx, 1, false);
    assert_eq!(physical(&item), (min, max));
    assert_eq!(vec![min, max, bonded_min, bonded_max, min, max], lua_numbers(LUA_LOCAL_BONDED));
}

/// `item.itemSocketCount = 1; item.runes = { rune }; item:UpdateRunes()`.
fn socketed(ctx: &ItemContext, raw: &str, rune: &str) -> Item {
    let mut item = Item::new(ctx, raw, None, false);
    item.item_socket_count = 1;
    item.runes = vec![rune.to_string()];
    item.update_runes(ctx);
    item
}

fn physical(item: &Item) -> (f64, f64) {
    let data = &item.weapon_data.as_ref().expect("weapon data")[&1];
    let num = |key: &str| data.get(key).and_then(Value::as_num).expect(key);
    (num("PhysicalMin"), num("PhysicalMax"))
}

fn base_values(mods: &[Mod], name: &str) -> Vec<f64> {
    mods.iter().filter(|m| m.name == name && m.ty == ModType::Base).filter_map(|m| m.value.as_num()).collect()
}

fn item_context() -> ItemContext<'static> {
    ItemContext::new(&parse_line)
}

fn parse_line(line: &str) -> ParsedMod {
    pob_modparser::parse_mod(line, false)
}

/// The numbers the Lua case returns.
fn lua_numbers(code: &str) -> Vec<f64> {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    let result = oracle.eval_json(code).expect("Lua case");
    result.as_array().into_iter().flatten().filter_map(Json::as_f64).collect()
}
