//! Lua comparisons for the Items tab behaviours ported from `ItemsTab.lua`,
//! `ItemListControl.lua` and `SharedItemListControl.lua`.

use std::collections::BTreeSet;

use pob_build::BuildDocument;
use pob_calc::setup::WeaponFlagState;
use pob_build::xml::{self, XmlChild, XmlNode};
use pob_oracle::Oracle;

use super::actions::{Action, Edit, apply};
use super::db::item_context;
use super::model::{EnvFlags, Model};
use crate::build::state::BuildState;
use crate::settings::Settings;

/// Spec 1 socketing a jewel in the allocated socket nearest the class start, then a second
/// spec made active; then the jewel deleted.
const LUA_DELETE_SOCKETED_JEWEL: &str = r#"
newBuild()
build.spec:SelectClass(1)
local spec = build.spec
local best
for id, node in pairs(spec.nodes) do
    if node.type == "Socket" and not node.containJewelSocket and node.path and #node.path > 0 then
        if not best or #node.path < #spec.nodes[best].path or (#node.path == #spec.nodes[best].path and id < best) then best = id end
    end
end
spec:AllocNode(spec.nodes[best])
local items = build.itemsTab
items:CreateDisplayItemFromRaw("Rarity: RARE\nParity Jewel\nRuby\n--\n+10 to Strength", true)
items:AddDisplayItem()
local id = items.itemOrderList[1]
items.sockets[best]:SetSelItemId(id)
items:PopulateSlots()
local newSpec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
newSpec.title = "Second"
newSpec:SelectClass(spec.curClassId)
table.insert(build.treeTab.specList, newSpec)
build.treeTab:SetActiveSpec(2)
build.buildFlag = true
runCallback("OnFrame")
local before = build:SaveDB("x")
items:DeleteItem(items.items[id])
build.buildFlag = true
runCallback("OnFrame")
return { before = before, after = build:SaveDB("x"), id = id, socket = best }
"#;

#[test]
fn deleting_a_jewel_unallocates_its_socket_in_other_trees_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.eval_json(LUA_DELETE_SOCKETED_JEWEL).expect("Lua delete");
    let socket = lua["socket"].as_i64().unwrap().to_string();
    let lua_before = first_spec(lua["before"].as_str().unwrap());
    assert!(node_set(&lua_before).contains(&socket), "the socket starts allocated");
    let lua_after = first_spec(lua["after"].as_str().unwrap());
    assert!(!node_set(&lua_after).contains(&socket), "Lua unallocates the socket");

    let mut build = BuildState::from_doc(BuildDocument::load(lua["before"].as_str().unwrap()).unwrap(), None, "delete".into(), String::new()).unwrap();
    let settings = Settings::default();
    let ctx = item_context(&settings);
    let mut model = Model::load(&ctx, &build.doc.items);
    let views = model.slot_views(&build.doc.items, &EnvFlags::default(), Some(&build.spec()));
    let id = lua["id"].as_i64().unwrap();
    apply(&mut Edit { build: &mut build, model: &mut model, ctx: &ctx, flags: EnvFlags::default(), views: &views }, Action::DeleteItems(vec![id]));
    let rust_after = first_spec(&build.doc.save());
    assert_eq!(node_set(&rust_after), node_set(&lua_after));
    assert_eq!(socket_items(&rust_after), socket_items(&lua_after));
}

/// Two two-handed weapons equipped together, then `ValidateWeaponSlots` without Giant's
/// Blood.
const LUA_VALIDATE_WEAPONS: &str = r#"
newBuild()
build.spec:SelectClass(1)
local items = build.itemsTab
local ids = { }
for _, raw in ipairs(__items) do
    items:CreateDisplayItemFromRaw(raw, true)
    items:AddDisplayItem()
    table.insert(ids, items.itemOrderList[#items.itemOrderList])
end
items.slots["Weapon 1"]:SetSelItemId(ids[1])
items.slots["Weapon 2"]:SetSelItemId(ids[2])
items:PopulateSlots()
local before = build:SaveDB("x")
local kept = items:ValidateWeaponSlots(__kept)
local changed = items:ValidateWeaponSlots(__changed)
return { before = before, after = build:SaveDB("x"), kept = kept, changed = changed }
"#;

/// Runs `LUA_VALIDATE_WEAPONS` with a weapon pair and the flags kept and then lost, and
/// checks the Rust `validate_weapon_slots` against it.
fn check_validate_weapons(raws: [&str; 2], kept: WeaponFlagState, changed: WeaponFlagState) {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua_flags = |f: WeaponFlagState| {
        let t = oracle.lua().create_table().unwrap();
        t.set("giantsBlood", f.giants_blood).unwrap();
        t.set("instrumentsOfPower", f.instruments_of_power).unwrap();
        t.set("lordOfTheWilds", f.lord_of_the_wilds).unwrap();
        t.set("arcaneArchery", f.arcane_archery).unwrap();
        t
    };
    let globals = oracle.lua().globals();
    globals.set("__items", raws.to_vec()).unwrap();
    globals.set("__kept", lua_flags(kept)).unwrap();
    globals.set("__changed", lua_flags(changed)).unwrap();
    let lua = oracle.eval_json(LUA_VALIDATE_WEAPONS).expect("Lua validate");
    let mut doc = BuildDocument::load(lua["before"].as_str().unwrap()).unwrap();
    assert_eq!(super::validate_weapon_slots(&mut doc.items, kept), lua["kept"].as_bool().unwrap());
    assert_eq!(super::validate_weapon_slots(&mut doc.items, changed), lua["changed"].as_bool().unwrap());
    assert_eq!(set_slots(&doc.save()), set_slots(lua["after"].as_str().unwrap()));
}

#[test]
fn losing_giants_blood_unequips_the_off_hand_like_lua() {
    let raws = ["Rarity: RARE\nParity Maul\nFelled Greatclub\n--\n+10 to Strength", "Rarity: RARE\nParity Hammer\nOak Greathammer\n--\n+10 to Dexterity"];
    let kept = WeaponFlagState { giants_blood: true, ..Default::default() };
    check_validate_weapons(raws, kept, WeaponFlagState::default());
}

#[test]
fn losing_arcane_archery_unequips_a_wand_beside_a_bow_like_lua() {
    let raws = ["Rarity: RARE\nParity Bow\nCrude Bow\n--\n+10 to Dexterity", "Rarity: RARE\nParity Wand\nDueling Wand\n--\n+10 to Intelligence"];
    let kept = WeaponFlagState { arcane_archery: true, ..Default::default() };
    check_validate_weapons(raws, kept, WeaponFlagState::default());
}

/// The Craft Item popup creating a rare of the first base with a variant list.
const LUA_CRAFT_VARIANT_BASE: &str = r#"
newBuild()
local items = build.itemsTab
local typeIndex, baseIndex
for t, typeName in ipairs(build.data.itemBaseTypeList) do
    for b, entry in ipairs(build.data.itemBaseLists[typeName]) do
        if not typeIndex and entry.base.variantList then typeIndex, baseIndex = t, b end
    end
end
items:CraftItem()
local controls = main.popups[1].controls
controls.rarity.selIndex = 3
controls.type:SetSel(typeIndex)
controls.base.selIndex = baseIndex
controls.save.onClick()
local base = build.data.itemBaseLists[build.data.itemBaseTypeList[typeIndex]][baseIndex]
return { raw = items.displayItem:BuildRaw(), name = base.name }
"#;

#[test]
fn crafting_a_variant_base_lists_its_variants_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.eval_json(LUA_CRAFT_VARIANT_BASE).expect("Lua craft");
    let settings = Settings::default();
    let ctx = item_context(&settings);
    let name = lua["name"].as_str().unwrap();
    let base_id = pob_data::global().item_bases.iter().find(|(_, b)| b.name == name).map(|(id, _)| id.clone()).expect("the base");
    let mut item = super::popups::make_item(&ctx, 2, "", &base_id).expect("the item");
    let raw = item.build_raw(&ctx);
    assert!(raw.contains("Selected Variant: 1"), "{raw}");
    assert_eq!(raw, lua["raw"].as_str().unwrap());
}

/// `SharedItemListControl:ReceiveDrag` of a database item: rebuilt from its text with
/// normalised quality.
const LUA_SHARED_RECEIVE: &str = r#"
local item = new("Item"):Item(__raw)
local newItem = new("Item"):Item(item:BuildRaw())
newItem:NormaliseQuality()
return newItem:BuildRaw()
"#;

#[test]
fn shared_list_receives_database_items_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let raw = "Rarity: RARE\nParity Coat\nLeather Vest\n--\n+70 to maximum Life";
    oracle.lua().globals().set("__raw", raw).unwrap();
    let lua = oracle.eval_json(LUA_SHARED_RECEIVE).expect("Lua receive");
    let settings = Settings::default();
    let ctx = item_context(&settings);
    assert_eq!(super::shared_list::normalised_raw(&ctx, raw), lua.as_str().unwrap());
}

/// The tier summary line of an affix dropdown entry's tooltip.
const LUA_TIER_LINE: &str = r#"
local out = { }
for _, pair in ipairs(__pairs) do
    local line, maxModLine = pair[1], pair[2]
    local minLine = line:gsub("%((%d[%d%.]*)%-(%d[%d%.]*)%)", "%1")
    local maxLine = maxModLine:gsub("%((%d[%d%.]*)%-(%d[%d%.]*)%)", "%2")
    if maxLine == maxModLine then
        table.insert(out, maxLine)
    else
        local start = 1
        table.insert(out, (minLine:gsub("%d[%d%.]*", function(min)
            local s, e, max = maxLine:find("(%d[%d%.]*)", start)
            start = e + 1
            if min == max then return min else return "("..min.."-"..max..")" end
        end)))
    end
end
return out
"#;

#[test]
fn affix_tier_lines_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let pairs = [
        ("+(10-19) to maximum Life", "+(120-149) to maximum Life"),
        ("Adds (1-2) to (3-4) Physical Damage", "Adds (20-25) to (30-40) Physical Damage"),
        ("(5-8)% increased Attack Speed", "(20-25)% increased Attack Speed"),
        ("+1 to Level of all Spell Skills", "+3 to Level of all Spell Skills"),
        ("+(1.5-2)% to Critical Hit Chance", "+(3.1-3.5)% to Critical Hit Chance"),
    ];
    let lua_pairs: Vec<Vec<&str>> = pairs.iter().map(|(a, b)| vec![*a, *b]).collect();
    oracle.lua().globals().set("__pairs", lua_pairs).unwrap();
    let lua = oracle.eval_json(LUA_TIER_LINE).expect("Lua tiers");
    let rust: Vec<String> = pairs.iter().map(|(min, max)| super::display_craft::tier_range_line(min, max)).collect();
    let lua: Vec<String> = lua.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(rust, lua);
}

/// Each item set's slot selections, without the attributes a UI save leaves unset.
fn set_slots(save: &str) -> Vec<(String, String, String)> {
    let items = section(save, "Items");
    let sets = items.nodes().filter(|n| n.elem == "ItemSet");
    let slot = |set: &XmlNode, s: &XmlNode| (set.attr("id").unwrap_or_default().to_string(), s.attr("name").unwrap_or_default().to_string(), s.attr("itemId").unwrap_or_default().to_string());
    sets.flat_map(|set| set.nodes().filter(|n| n.elem == "Slot").map(|s| slot(set, s)).collect::<Vec<_>>()).collect()
}

fn first_spec(save: &str) -> XmlNode {
    section(save, "Tree").nodes().find(|n| n.elem == "Spec").cloned().expect("a spec")
}

fn node_set(spec: &XmlNode) -> BTreeSet<String> {
    spec.attr("nodes").unwrap_or_default().split(',').filter(|n| !n.is_empty()).map(str::to_string).collect()
}

fn socket_items(spec: &XmlNode) -> Vec<(String, String)> {
    let Some(sockets) = spec.nodes().find(|n| n.elem == "Sockets") else { return Vec::new() };
    let mut out: Vec<(String, String)> =
        sockets.nodes().map(|s| (s.attr("nodeId").unwrap_or_default().to_string(), s.attr("itemId").unwrap_or_default().to_string())).collect();
    out.sort();
    out
}

fn section(text: &str, name: &str) -> XmlNode {
    let root = xml::parse(text)
        .unwrap()
        .into_iter()
        .find_map(|c| match c {
            XmlChild::Node(n) => Some(n),
            _ => None,
        })
        .unwrap();
    root.nodes().find(|n| n.elem == name).cloned().unwrap_or_else(|| panic!("{name} section"))
}
