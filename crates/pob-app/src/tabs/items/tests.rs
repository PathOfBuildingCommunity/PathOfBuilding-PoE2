//! Item tooltips against `ItemsTab:AddItemTooltip`, and item and set edits against the
//! `<Items>` section Lua saves after the same edits.

use pob_build::BuildDocument;
use pob_build::xml::{self, XmlChild, XmlNode};
use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::db::{item_context, item_dbs_blocking};
use super::model::Model;
use super::sets;
use super::tooltip::{ItemOrigin, TipContext, item_tooltip};
use super::{env_flags, model::EnvFlags};
use crate::build::state::BuildState;
use crate::settings::Settings;

/// A build with a few rares, uniques, a flask, a charm and a jewel, added the way
/// "Add to build" does (auto-equipping each), then the tooltip of every item.
const LUA_MAKE_BUILD: &str = r#"
newBuild()
build.characterLevel = 80
build.characterLevelAutoMode = false
build.spec:SelectClass(__classId)
for _, text in ipairs(__groups) do build.skillsTab:PasteSocketGroup(text) end
local function firstBase(wanted)
    local names = { }
    for name, base in pairs(data.itemBases) do
        if base.type == wanted and not base.hidden then table.insert(names, name) end
    end
    table.sort(names)
    return names[1] and (data.itemBases[names[1]].name or names[1])
end
local raws = { }
local function rare(baseType, mods)
    local base = firstBase(baseType)
    if base then table.insert(raws, "Rarity: RARE\nParity Piece\n" .. base .. "\nItem Level: 80\nQuality: 10\n--\n" .. mods) end
end
rare("Body Armour", "+80 to maximum Life\n+30% to Fire Resistance\n+20 to Strength")
rare("Ring", "+40 to maximum Life\nAdds 3 to 6 Physical Damage to Attacks\n+25% to Cold Resistance")
rare("Ring", "+15% to all Elemental Resistances")
rare("Helmet", "+50 to maximum Energy Shield\n20% increased Rarity of Items found")
rare("Bow", "Adds 10 to 20 Physical Damage\n15% increased Attack Speed")
rare("Boots", "30% increased Movement Speed")
for _, kind in ipairs(__uniques) do
    local list = data.uniques[kind]
    if list and list[1] then table.insert(raws, list[1]) end
end
table.insert(raws, "Rarity: NORMAL\n" .. firstBase("Flask") .. "\nQuality: 20")
local charm = firstBase("Charm")
if charm then table.insert(raws, "Rarity: MAGIC\n" .. charm) end
rare("Jewel", "+10 to Strength\n8% increased maximum Life")
local items = build.itemsTab
for _, raw in ipairs(raws) do
    items:CreateDisplayItemFromRaw(raw, true)
    if items.displayItem then items:AddDisplayItem() end
end
build.buildFlag = true
runCallback("OnFrame")
local tips = { }
for _, id in ipairs(items.itemOrderList) do
    local tt = new("Tooltip"):Tooltip()
    items:AddItemTooltip(tt, items.items[id])
    local lines = { }
    for i, line in ipairs(tt.lines) do lines[i] = { size = line.size, text = line.text or false } end
    tips[tostring(id)] = lines
end
return { xml = build:SaveDB("x"), tips = tips, order = items.itemOrderList, raws = raws }
"#;

#[test]
fn item_tooltips_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    item_dbs_blocking();
    let cases: [(&str, u32, &[&str], &[&str]); 2] = [
        ("ranger bow", 7, &["Label: Main\nLightning Arrow 20/0  1"], &["amulet", "belt", "gloves"]),
        ("witch spells", 1, &["Label: Main\nFireball 20/0  1"], &["body", "ring", "jewel", "flask"]),
    ];
    for (name, class_id, groups, uniques) in cases {
        let globals = oracle.lua().globals();
        globals.set("__classId", class_id).unwrap();
        globals.set("__groups", groups.to_vec()).unwrap();
        globals.set("__uniques", uniques.to_vec()).unwrap();
        let lua = oracle.eval_json(LUA_MAKE_BUILD).unwrap_or_else(|e| panic!("{name}: {e}"));
        let doc = BuildDocument::load(lua["xml"].as_str().unwrap()).expect("Rust loads the Lua build");
        let build = BuildState::from_doc(doc, None, name.into(), String::new()).expect("build loads");
        let settings = Settings::default();
        let ctx = item_context(&settings);
        let model = Model::load(&ctx, &build.doc.items);
        let flags = env_flags(&build);
        let views = model.slot_views(&build.doc.items, &flags, Some(&build.spec()));
        let cx = TipContext {
            build: &build,
            settings: &settings,
            item_ctx: &ctx,
            model: &model,
            views: &views,
            flags,
            show_stat_differences: build.doc.items.show_stat_differences,
            in_items_tab: build.doc.build.view_mode == "ITEMS",
            shift: false,
        };
        let order: Vec<i64> = lua["order"].as_array().unwrap().iter().filter_map(Json::as_i64).collect();
        assert!(order.len() >= 10, "{name}: only {} items were added from {}", order.len(), lua["raws"]);
        assert_eq!(model.order(&build.doc.items), order, "{name}: item order");
        for id in order {
            let item = &model.items[&id];
            let rust = item_tooltip(&cx, item, ItemOrigin::Stored(id), None, false).flat();
            let lua_lines: Vec<(f32, Option<String>)> = lua["tips"][id.to_string()]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| (l["size"].as_f64().unwrap() as f32, l["text"].as_str().map(String::from)))
                .collect();
            assert_eq!(rust, lua_lines, "{name}: tooltip of {} ({id})", item.name);
        }
    }
}

/// Item and set edits in Lua, then `<Items>` of the save after Lua reloads it (a save
/// straight from the UI still holds unset values such as `useSecondWeaponSet="nil"`).
const LUA_EDIT_SETS: &str = r#"
newBuild()
build.spec:SelectClass(2)
local items = build.itemsTab
for _, raw in ipairs(__items) do
    items:CreateDisplayItemFromRaw(raw, true)
    if items.displayItem then items:AddDisplayItem() end
end
items:NewItemSet(nil, "Second")
items:CopyItemSet(1, "Copied")
items:SetActiveItemSet(items.itemSetOrderList[3])
local first = items.itemOrderList[1]
items:DeleteItem(items.items[items.itemOrderList[2]])
items.slots["Ring 2"]:SetSelItemId(first)
items:PopulateSlots()
items.activeItemSet.useSecondWeaponSet = true
items:RenameItemSet(items.itemSetOrderList[2], "Renamed")
build.buildFlag = true
runCallback("OnFrame")
loadBuildFromXML(build:SaveDB("x"))
return build:SaveDB("x")
"#;

#[test]
fn item_and_set_edits_save_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let raws = [
        "Rarity: RARE\nParity Ring\nEmerald Ring\n--\n+40 to maximum Life\n+25% to Cold Resistance",
        "Rarity: RARE\nParity Belt\nWide Belt\n--\n+60 to maximum Life",
        "Rarity: MAGIC\nSapphire Ring of the Test\n--\n+30% to Cold Resistance",
        "Rarity: RARE\nParity Coat\nLeather Vest\nQuality: 20\n--\n+70 to maximum Life\n+11% to Fire Resistance (10-15)",
    ];
    oracle.lua().globals().set("__items", raws.to_vec()).unwrap();
    let lua_xml = oracle.eval_json(&format!("return (function() {LUA_EDIT_SETS} end)()")).expect("Lua edits");

    let mut build = BuildState::from_doc(BuildDocument::new(), None, "edits".into(), String::new()).unwrap();
    build.spec_mut().select_class(2);
    let settings = Settings::default();
    let ctx = item_context(&settings);
    let mut model = Model::load(&ctx, &build.doc.items);
    let flags = EnvFlags::default();
    for raw in raws {
        let item = super::display::from_raw(&ctx, raw, true, &model, &build.doc.items, settings.migrate_augments).expect("item parses");
        let spec = build.calc.spec.clone();
        model.add_item(&mut build.doc.items, &ctx, item, None, Some((&flags, Some(&spec.borrow()))));
    }
    let doc = &mut build.doc.items;
    let second = sets::new_set(doc, "Second");
    let copied = sets::copy_set(doc, 1, "Copied").unwrap();
    sets::set_active(doc, copied);
    let order = model.order(doc);
    model.delete_item(doc, None, order[1]);
    super::model::set_selection(doc, "Ring 2", order[0]);
    model.populate(doc, &flags, None);
    doc.item_sets.get_mut(&copied).unwrap().use_second_weapon_set = true;
    sets::rename_set(doc, second, "Renamed");
    let spec = build.calc.spec.clone();
    sets::normalize_sets(&mut build.doc.items, Some(&spec.borrow()));

    let lua_items = items_node(lua_xml.as_str().unwrap());
    let rust_items = items_node(&build.doc.save());
    assert_eq!(xml::compose(&rust_items), xml::compose(&lua_items));
}

fn items_node(text: &str) -> XmlNode {
    let root = xml::parse(text)
        .unwrap()
        .into_iter()
        .find_map(|c| match c {
            XmlChild::Node(n) => Some(n),
            _ => None,
        })
        .unwrap();
    root.nodes().find(|n| n.elem == "Items").cloned().expect("Items section")
}

/// A rare amulet with custom modifiers as the display item, then an anointed amulet
/// equipped, then the first custom modifier's Remove button.
const LUA_REMOVE_CUSTOM_MOD: &str = r#"
newBuild()
build.spec:SelectClass(2)
local items = build.itemsTab
local amulet
for name, base in pairs(data.itemBases) do
    if base.type == "Amulet" and not base.hidden and (not amulet or name < amulet) then amulet = name end
end
amulet = data.itemBases[amulet].name or amulet
local names = { }
for _, node in pairs(build.spec.tree.nodes) do
    if node.isNotable and node.recipe and node.dn then table.insert(names, node.dn) end
end
table.sort(names)
items:CreateDisplayItemFromRaw("Rarity: RARE\nCustom Charm\n" .. amulet .. "\n--\n+20 to Strength\n{custom}+15 to Dexterity\n{custom}10% increased Rarity of Items found")
local before = items.displayItem:BuildRaw()
local anointed = new("Item"):Item("Rarity: RARE\nAnointed Thing\n" .. amulet .. "\n--\n+30 to maximum Life")
anointed.enchantModLines = { { line = "Allocates " .. names[1], enchant = true } }
anointed:BuildAndParseRaw()
items:AddItem(anointed)
items:PopulateSlots()
items:UpdateCustomControls()
items.controls.displayItemCustomModifierRemove1.onClick()
return { before = before, after = items.displayItem:BuildRaw(), xml = build:SaveDB("x") }
"#;

#[test]
fn custom_mod_remove_copies_the_anoint_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.eval_json(LUA_REMOVE_CUSTOM_MOD).expect("Lua remove");
    let after = lua["after"].as_str().unwrap();
    assert!(after.contains("{enchant}Allocates "), "Lua copies the equipped anoint: {after}");

    let build = BuildState::from_doc(BuildDocument::load(lua["xml"].as_str().unwrap()).unwrap(), None, "custom".into(), String::new()).unwrap();
    let settings = Settings::default();
    let ctx = item_context(&settings);
    let model = Model::load(&ctx, &build.doc.items);
    let item = pob_items::Item::new(&ctx, lua["before"].as_str().unwrap(), None, false);
    let index = item.explicit_mod_lines.iter().position(|l| l.custom).expect("a custom line");
    let mut removed = super::display::remove_custom_mod(&ctx, &item, index, &model, &build.doc.items, settings.migrate_augments);
    assert_eq!(removed.build_raw(&ctx), after);
}

/// An item opened as the display item, deleted from the build, then saved from the display
/// item; then another item added.
const LUA_SAVE_DELETED_DISPLAY_ITEM: &str = r#"
newBuild()
build.spec:SelectClass(2)
local items = build.itemsTab
items:CreateDisplayItemFromRaw(__items[1], true)
items:AddDisplayItem()
local stored = items.items[items.itemOrderList[1]]
local copy = new("Item"):Item(stored:BuildRaw())
copy.id = stored.id
items:SetDisplayItem(copy)
items:DeleteItem(stored)
items:AddDisplayItem()
items:CreateDisplayItemFromRaw(__items[2], true)
items:AddDisplayItem()
build.buildFlag = true
runCallback("OnFrame")
loadBuildFromXML(build:SaveDB("x"))
return build:SaveDB("x")
"#;

#[test]
fn saving_a_deleted_display_item_drops_it_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let raws = ["Rarity: RARE\nParity Ring\nEmerald Ring\n--\n+40 to maximum Life", "Rarity: RARE\nParity Belt\nWide Belt\n--\n+60 to maximum Life"];
    oracle.lua().globals().set("__items", raws.to_vec()).unwrap();
    let lua_xml = oracle.eval_json(LUA_SAVE_DELETED_DISPLAY_ITEM).expect("Lua edits");

    let mut build = BuildState::from_doc(BuildDocument::new(), None, "deleted".into(), String::new()).unwrap();
    build.spec_mut().select_class(2);
    let settings = Settings::default();
    let ctx = item_context(&settings);
    let mut model = Model::load(&ctx, &build.doc.items);
    let flags = EnvFlags::default();
    let apply = |build: &mut BuildState, model: &mut Model, action: super::actions::Action| {
        let views = model.slot_views(&build.doc.items, &flags, Some(&build.spec()));
        super::actions::apply(&mut super::actions::Edit { build, model, ctx: &ctx, flags, views: &views }, action)
    };
    let display = |model: &Model, build: &BuildState, raw: &str| {
        let item = super::display::from_raw(&ctx, raw, true, model, &build.doc.items, settings.migrate_augments).expect("item parses");
        super::actions::Action::SaveDisplayItem(Box::new(item))
    };
    let add = display(&model, &build, raws[0]);
    apply(&mut build, &mut model, add);
    let id = model.order(&build.doc.items)[0];
    let copy = super::display_copy(&ctx, &model.items[&id]);
    apply(&mut build, &mut model, super::actions::Action::DeleteItems(vec![id]));
    assert!(!apply(&mut build, &mut model, super::actions::Action::SaveDisplayItem(Box::new(copy))), "the stale item is dropped");
    let add = display(&model, &build, raws[1]);
    apply(&mut build, &mut model, add);
    let spec = build.calc.spec.clone();
    sets::normalize_sets(&mut build.doc.items, Some(&spec.borrow()));

    let lua_items = items_node(lua_xml.as_str().unwrap());
    let rust_items = items_node(&build.doc.save());
    assert_eq!(xml::compose(&rust_items), xml::compose(&lua_items));
}

/// A jewel's tooltip in the Lich's Phylactery socket, given 50% increased effect of the
/// socketed jewel (the tree's own stat line doesn't parse to that mod).
const LUA_PHYLACTERY_TOOLTIP: &str = r#"
newBuild()
build.spec:SelectClass(1)
build.spec.nodes[17788].modList:NewMod("SocketedJewelEffect", "INC", 50, "Test")
local items = build.itemsTab
items:CreateDisplayItemFromRaw("Rarity: RARE\nParity Jewel\nRuby\n--\n+10 to Strength\n8% increased maximum Life\nAdds 2 to 5 Fire Damage to Attacks", true)
items:AddDisplayItem()
local id = items.itemOrderList[1]
build.buildFlag = true
runCallback("OnFrame")
local tt = new("Tooltip"):Tooltip()
items:AddItemTooltip(tt, items.items[id], items.sockets[17788])
local lines = { }
for i, line in ipairs(tt.lines) do lines[i] = { size = line.size, text = line.text or false } end
return { xml = build:SaveDB("x"), id = id, lines = lines }
"#;

#[test]
fn phylactery_socket_scales_jewel_lines_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.eval_json(LUA_PHYLACTERY_TOOLTIP).expect("Lua tooltip");
    let build = BuildState::from_doc(BuildDocument::load(lua["xml"].as_str().unwrap()).unwrap(), None, "phylactery".into(), String::new()).unwrap();
    if let Some(node) = build.calc.spec.borrow_mut().nodes.get_mut(&17788) {
        node.content.mod_list.push(pob_core::Mod::new("SocketedJewelEffect", pob_core::ModType::Inc, 50.0));
    }
    let settings = Settings::default();
    let ctx = item_context(&settings);
    let model = Model::load(&ctx, &build.doc.items);
    let flags = env_flags(&build);
    let views = model.slot_views(&build.doc.items, &flags, Some(&build.spec()));
    let cx = TipContext {
        build: &build,
        settings: &settings,
        item_ctx: &ctx,
        model: &model,
        views: &views,
        flags,
        show_stat_differences: build.doc.items.show_stat_differences,
        in_items_tab: false,
        shift: false,
    };
    let slot = views.iter().find(|v| v.def.node_id == Some(17788)).expect("the Phylactery socket");
    let id = lua["id"].as_i64().unwrap();
    let rust = item_tooltip(&cx, &model.items[&id], ItemOrigin::Stored(id), Some(slot), false).flat();
    let lua_lines: Vec<(f32, Option<String>)> = lua["lines"].as_array().unwrap().iter().map(|l| (l["size"].as_f64().unwrap() as f32, l["text"].as_str().map(String::from))).collect();
    assert!(lua_lines.iter().any(|(_, t)| t.as_deref().is_some_and(|t| t.contains("Socketed Jewel Effect"))), "{lua_lines:?}");
    assert_eq!(rust, lua_lines);
}
