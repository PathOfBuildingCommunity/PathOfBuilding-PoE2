//! The anoint notable list, the corruption enchant lists and the unique database sort
//! against the Lua popups and `ItemDBControl`, by name and by stat.

use pob_build::BuildDocument;
use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::db::{item_context, item_dbs_blocking};
use super::db_sort::{SortJob, name_cmp, sort_options};
use super::env_flags;
use super::model::Model;
use super::popups::anoint::{Anoint, update_list};
use super::popups::corrupt::{Corrupt, enchant_order};
use super::stat_sort::mod_sort_options;
use super::tooltip::TipContext;
use crate::build::state::BuildState;
use crate::settings::Settings;

/// Runs each list builder to its end, the way `Draw` resumes it frame after frame.
const LUA_SORTS: &str = r#"
newBuild()
build.characterLevel = 80
build.characterLevelAutoMode = false
build.spec:SelectClass(1)
build.skillsTab:PasteSocketGroup("Label: Main\nFireball 20/0  1")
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
    table.insert(raws, "Rarity: RARE\nSort Piece\n" .. firstBase(baseType) .. "\nItem Level: 80\n--\n" .. mods)
end
rare("Amulet", "+40 to maximum Life\n+20 to Intelligence\n+25% to Fire Resistance")
rare("Body Armour", "+80 to maximum Life\n+50 to maximum Energy Shield")
rare("Helmet", "+50 to maximum Energy Shield\n+30% to Cold Resistance")
rare("Ring", "+15% to all Elemental Resistances")
for _, raw in ipairs(data.uniques.helmet) do
    if raw:find("Glimpse of Chaos", 1, true) then table.insert(raws, raw) end
end
table.insert(raws, data.uniques.amulet[1])
local items = build.itemsTab
for _, raw in ipairs(raws) do
    items:CreateDisplayItemFromRaw(raw, true)
    if items.displayItem then items:AddDisplayItem() end
end
build.buildFlag = true
runCallback("OnFrame")

local function finish(control, field)
    local co = coroutine.create(control.ListBuilder)
    repeat
        local ok, err = coroutine.resume(co, control)
        assert(ok, err)
    until coroutine.status(co) == "dead"
    local names = { }
    for i, entry in ipairs(control.list) do names[i] = entry[field] end
    return names
end
local out = { xml = build:SaveDB("x"), order = items.itemOrderList, anoint = { }, corrupt = { }, db = { } }

items:SetDisplayItem(items.items[items.itemOrderList[1]])
items:AnointDisplayItem(1)
local notable = main.popups[1].controls.notableDB
notable.emotionsAvailable.Ire = false
for i, case in ipairs(__anoint) do
    notable.controls.search.buf = case[1]
    notable.controls.sort:SetSel(case[2])
    out.anoint[i] = finish(notable, "dn")
end
main:ClosePopup()

for i, id in ipairs(items.itemOrderList) do
    items:SetDisplayItem(items.items[id])
    items:CorruptDisplayItem()
    local c = main.popups[1].controls
    local entry = { sources = { }, rolls = { } }
    for s = 1, #c.source.list do
        c.source:SetSel(s)
        local sorts = { }
        for k, sortIndex in ipairs(__corruptSorts) do
            c.sort:SetSel(sortIndex)
            local labels = { }
            for j = 2, #c.enchant1.list do labels[j - 1] = c.enchant1.list[j].label end
            sorts[k] = labels
        end
        c.sort:SetSel(1)
        entry.sources[s] = sorts
    end
    for j = 1, #items.displayItem.explicitModLines do
        if c["rollRangeValue" .. j] then table.insert(entry.rolls, j) end
    end
    out.corrupt[i] = entry
    main:ClosePopup()
end

local db = items.controls.uniqueDB
db.controls.slot:SelByValue("Amulet")
db.controls.obtainable:SetSel(2)
for i, sortIndex in ipairs(__dbSorts) do
    db.controls.sort:SetSel(sortIndex)
    out.db[i] = finish(db, "name")
end
return out
"#;

/// (search, sort label) of each anoint list.
const ANOINT_CASES: [(&str, &str); 3] = [("", "Name"), ("life", "Life"), ("damage", "Full DPS")];
const CORRUPT_SORTS: [&str; 2] = ["Default", "Energy Shield"];
const DB_SORTS: [&str; 3] = ["Name", "Life", "Intelligence"];

fn strings(json: &Json) -> Vec<String> {
    json.as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect()
}

/// The 0-based index of a label in `sort_options()`.
fn item_sort(label: &str) -> usize {
    sort_options().position(|s| s.label == label).unwrap_or_else(|| panic!("no sort {label}"))
}

fn mod_sort(label: &str) -> usize {
    mod_sort_options().iter().position(|s| s.map_or("Default", |s| s.label.as_str()) == label).unwrap_or_else(|| panic!("no sort {label}"))
}

#[test]
fn stat_sorted_lists_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let dbs = item_dbs_blocking();
    let lua = oracle.lua();
    let anoint_cases = lua.create_table().unwrap();
    for (i, (search, sort)) in ANOINT_CASES.iter().enumerate() {
        let case = lua.create_table().unwrap();
        case.set(1, *search).unwrap();
        case.set(2, item_sort(sort) + 1).unwrap();
        anoint_cases.set(i + 1, case).unwrap();
    }
    let globals = lua.globals();
    globals.set("__anoint", anoint_cases).unwrap();
    globals.set("__corruptSorts", CORRUPT_SORTS.map(|s| mod_sort(s) + 1).to_vec()).unwrap();
    globals.set("__dbSorts", DB_SORTS.map(|s| item_sort(s) + 1).to_vec()).unwrap();
    let result = oracle.eval_json(LUA_SORTS).expect("Lua sorts");

    let doc = BuildDocument::load(result["xml"].as_str().unwrap()).expect("Rust loads the Lua build");
    let build = BuildState::from_doc(doc, None, "sorts".into(), String::new()).expect("build loads");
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
        show_stat_differences: true,
        in_items_tab: true,
        shift: false,
    };
    let order: Vec<i64> = result["order"].as_array().unwrap().iter().filter_map(Json::as_i64).collect();
    assert_eq!(order.len(), 6, "every test item was added");

    let amulet = &model.items[&order[0]];
    let tree = build.spec().tree.clone();
    for (i, (search, sort)) in ANOINT_CASES.iter().enumerate() {
        let mut state = Anoint::new(1);
        state.db.emotions[0] = false;
        state.db.search = (*search).to_string();
        state.db.sort = item_sort(sort);
        update_list(&cx, &mut state, amulet, &tree);
        while state.db.status().is_some_and(|s| s.starts_with("^7Sorting")) {
            update_list(&cx, &mut state, amulet, &tree);
        }
        let names: Vec<String> = state.db.list.iter().map(|e| e.name.clone()).collect();
        assert!(!names.is_empty(), "anoint {search:?}: empty list");
        assert_eq!(names, strings(&result["anoint"][i]), "anoint {search:?} by {sort}");
    }

    for (i, id) in order.iter().enumerate() {
        let item = &model.items[id];
        let lua = &result["corrupt"][i];
        let mut state = Corrupt::new(item, &ctx, settings.default_item_affix_quality);
        for (s, source) in state.sources.clone().into_iter().enumerate() {
            state.source = source;
            for (k, sort) in CORRUPT_SORTS.iter().enumerate() {
                state.sort = mod_sort(sort);
                let labels: Vec<String> = enchant_order(&cx, item, &mut state).into_iter().map(|j| state.list()[j].label()).collect();
                assert_eq!(labels, strings(&lua["sources"][s][k]), "corrupt {}: source {s} by {sort}", item.name);
            }
        }
        let rolls: Vec<i64> = state.rolls.iter().map(|(j, _)| *j as i64 + 1).collect();
        let lua_rolls: Vec<i64> = lua["rolls"].as_array().into_iter().flatten().filter_map(Json::as_i64).collect();
        assert_eq!(rolls, lua_rolls, "corrupt {}: roll range lines", item.name);
    }

    let amulets: Vec<&pob_items::Item> = dbs.unique_list.iter().filter_map(|name| dbs.uniques.list.get(name)).filter(|item| item.get_primary_slot() == "Amulet").collect();
    for (i, sort) in DB_SORTS.iter().enumerate() {
        let mut list: Vec<usize> = (0..amulets.len()).collect();
        list.sort_by(|a, b| name_cmp(amulets[*a], amulets[*b]));
        if let Some(stat) = sort_options().nth(item_sort(sort)).filter(|s| s.stat.is_some()) {
            let mut job = SortJob::new(list, stat);
            list = loop {
                if let Some(sorted) = job.step(&cx, &amulets) {
                    break sorted;
                }
            };
        }
        let names: Vec<String> = list.iter().map(|j| amulets[*j].name.clone()).collect();
        assert_eq!(names, strings(&result["db"][i]), "unique amulets by {sort}");
    }
}
