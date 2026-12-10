//! The library's lists and figures against the Lua popup (`buildMode:OpenSpectreLibrary`).

use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::lists::{Library, SourceFilter, filter_list, minion_stats, sort_list, source_list};

/// Opens the popup, then reads its available list after each filter, search and sort.
const LUA_LISTS: &str = r#"
newBuild()
local out = { }
local function names(list)
    local n = { }
    for i, id in ipairs(list) do n[i] = build.data.minions[id].name end
    return n
end
for _, library in ipairs({ "spectre", "beast" }) do
    build:OpenSpectreLibrary(library)
    local controls = main.popups[1].controls
    local source = controls.source
    local result = { sorts = { }, searches = { } }
    for i = 1, 14 do
        source.controls.sortModeDropDown.selIndex = i
        source:sortSourceList()
        result.sorts[i] = names(source.list)
    end
    source.controls.sortModeDropDown.selIndex = 1
    for i, search in ipairs(__searches) do
        source:ListFilterChanged(search[1], search[2])
        source:sortSourceList()
        result.searches[i] = names(source.list)
    end
    source:ListFilterChanged("", 1)
    controls.sortMonsterCheckboxShowAll.changeFunc(true)
    result.showAll = names(source.list)
    if library == "spectre" then
        controls.sortMonsterCheckboxHumanoid.changeFunc(false)
        controls.sortMonsterCheckboxUndead.changeFunc(false)
        result.someCategories = names(source.list)
    end
    local stats = { }
    for i, id in ipairs(__stats) do
        controls.minionGemLevel.buf = tostring(id[2])
        source.selValue = id[1]
        source.OnSelect()
        stats[i] = {
            name = controls.minionNameLabel.labelText,
            life = controls.lifeLabel.lifeValue,
            es = controls.energyshieldLabel.energyShieldValue,
            armour = controls.armourLabel.armourValue,
            evasion = controls.evasionLabel.evasionValue,
            block = controls.blockLabel.blockValue,
            resists = controls.resistsLabel.resistsValue,
            movement = controls.movementSpeedLabel.movementSpeedValue,
        }
    end
    result.stats = stats
    out[library] = result
    main:ClosePopup()
end
return out
"#;

const SEARCHES: [(&str, usize); 5] = [("bear", 1), ("slam", 2), ("fire", 3), ("zzz", 1), ("(rat|cat)", 1)];

fn names(list: &[String]) -> Vec<String> {
    let minions = &pob_data::global().minions;
    list.iter().map(|id| minions[id].name.clone()).collect()
}

fn strings(json: &Json) -> Vec<String> {
    json.as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect()
}

/// The Lua sort is unstable among equal names, so lists compare as name sequences.
fn sorted(library: Library, filter: &SourceFilter, search: (&str, usize), mode: usize) -> Vec<String> {
    let mut list = filter_list(&source_list(library, filter), search.0, search.1 - 1);
    sort_list(&mut list, mode, library.companion());
    names(&list)
}

#[test]
fn library_lists_and_stats_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.lua();
    let searches = lua.create_table().unwrap();
    for (i, (text, mode)) in SEARCHES.iter().enumerate() {
        let entry = lua.create_table().unwrap();
        entry.set(1, *text).unwrap();
        entry.set(2, *mode).unwrap();
        searches.set(i + 1, entry).unwrap();
    }
    lua.globals().set("__searches", searches).unwrap();
    let mut stat_ids: Vec<&String> = pob_data::global().minions.iter().filter(|(_, m)| m.limit.as_deref() == Some("ActiveSpectreLimit")).map(|(id, _)| id).step_by(37).collect();
    stat_ids.truncate(12);
    let stats = lua.create_table().unwrap();
    for (i, id) in stat_ids.iter().enumerate() {
        let entry = lua.create_table().unwrap();
        entry.set(1, id.as_str()).unwrap();
        entry.set(2, (i * 7) % 21 + 1).unwrap();
        stats.set(i + 1, entry).unwrap();
    }
    lua.globals().set("__stats", stats).unwrap();
    let result = oracle.eval_json(LUA_LISTS).expect("Lua library");

    for (library, key) in [(Library::Spectre, "spectre"), (Library::Beast, "beast")] {
        let lua = &result[key];
        let filter = SourceFilter::default();
        for mode in 0..14 {
            assert_eq!(sorted(library, &filter, ("", 1), mode), strings(&lua["sorts"][mode]), "{key}: sort {mode}");
        }
        assert!(!strings(&lua["sorts"][0]).is_empty(), "{key}: the recommended list is empty");
        for (i, search) in SEARCHES.iter().enumerate() {
            assert_eq!(sorted(library, &filter, *search, 0), strings(&lua["searches"][i]), "{key}: search {search:?}");
        }
        let show_all = SourceFilter { show_all: true, ..filter };
        assert_eq!(sorted(library, &show_all, ("", 1), 0), strings(&lua["showAll"]), "{key}: show all");
        if library == Library::Spectre {
            let mut some = show_all;
            some.categories[1] = false;
            some.categories[5] = false;
            assert_eq!(sorted(library, &some, ("", 1), 0), strings(&lua["someCategories"]), "{key}: categories");
        }
        for (i, id) in stat_ids.iter().enumerate() {
            let want = &lua["stats"][i];
            let level = ((i * 7) % 21 + 1) as f64;
            let got = minion_stats(id, level, library.companion()).expect("stats");
            assert_eq!(format!("^7{}", got.name), want["name"].as_str().unwrap(), "{key}: {id}");
            for (field, value) in [("life", got.life), ("es", got.energy_shield), ("armour", got.armour), ("evasion", got.evasion), ("block", got.block)] {
                assert_eq!(Some(value), want[field].as_f64(), "{key}: {id} {field}");
            }
            assert_eq!(got.resists, want["resists"].as_str().unwrap(), "{key}: {id} resists");
            assert_eq!(got.movement_speed, want["movement"].as_str().unwrap(), "{key}: {id} movement");
        }
    }
}
