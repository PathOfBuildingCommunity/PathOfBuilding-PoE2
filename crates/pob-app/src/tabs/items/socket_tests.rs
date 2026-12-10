//! Right-clicking an allocated tree jewel socket (`PassiveTreeView`'s `RIGHTBUTTON` branch):
//! the Items tab focuses the socket's slot when the slot is enabled (`#items > 1`, a jewel
//! fits it), against `build.itemsTab.sockets[nodeId]:IsEnabled()` and its `slotName`.

use pob_oracle::Oracle;
use pob_tree::NodeId;
use serde_json::Value as Json;

use super::ItemsTab;
use super::db::item_dbs_blocking;
use crate::settings::Settings;
use crate::tabs::tree::power::test_build::load_state;

const LUA_SOCKETS: &str = r#"
newBuild()
build.spec:SelectClass(1)
local function firstBase(wanted)
    local names = { }
    for name, base in pairs(data.itemBases) do
        if base.type == wanted and not base.hidden then table.insert(names, name) end
    end
    table.sort(names)
    return names[1] and (data.itemBases[names[1]].name or names[1])
end
local kinds = {
    rare = "Rarity: RARE\nSocket Gem\n" .. firstBase("Jewel") .. "\n--\n+10 to Strength",
    unique = data.uniques.jewel[1],
    ring = "Rarity: RARE\nTest Ring\n" .. firstBase("Ring") .. "\n--\n+10 to Strength",
}
local raws = { }
for _, kind in ipairs(__items) do table.insert(raws, kinds[kind]) end
local items = build.itemsTab
for _, raw in ipairs(raws) do
    items:CreateDisplayItemFromRaw(raw, true)
    if items.displayItem then items:AddDisplayItem(true) end
end
build.buildFlag = true
runCallback("OnFrame")
local sockets = { }
for nodeId, slot in pairs(items.sockets) do
    slot:Populate()
    table.insert(sockets, { node = nodeId, enabled = slot:IsEnabled() and true or false, slot = slot.slotName })
end
table.sort(sockets, function(a, b) return a.node < b.node end)
return { xml = build:SaveDB("x"), sockets = sockets, items = #items.itemOrderList }
"#;

#[test]
fn socket_right_click_focuses_the_slot_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    item_dbs_blocking();
    let settings = Settings::default();
    // No items and only a ring leave every socket disabled; jewels enable the ones they fit.
    let cases: [&[&str]; 4] = [&[], &["ring"], &["unique"], &["rare", "unique", "ring"]];
    for items in cases {
        oracle.lua().globals().set("__items", items.to_vec()).unwrap();
        let lua = oracle.eval_json(LUA_SOCKETS).expect("Lua sockets");
        assert_eq!(lua["items"].as_u64(), Some(items.len() as u64));
        let state = load_state(lua["xml"].as_str().expect("xml"));
        let sockets = lua["sockets"].as_array().expect("sockets");
        assert!(sockets.len() > 10, "the tree has jewel sockets");
        let enabled = sockets.iter().filter(|s| s["enabled"] == Json::Bool(true)).count();
        let has_jewel = items.iter().any(|k| *k != "ring");
        assert_eq!(enabled > 0, has_jewel, "{items:?}: {enabled} of {} sockets enabled", sockets.len());
        for socket in sockets {
            let node = socket["node"].as_u64().expect("node id") as NodeId;
            let mut tab = ItemsTab::new();
            let focused = tab.focus_socket(&settings, &state, node);
            assert_eq!(focused, socket["enabled"] == Json::Bool(true), "socket {node} with {items:?}");
            let want_slot = focused.then(|| socket["slot"].as_str().expect("slot name").to_string());
            assert_eq!(tab.focus_slot, want_slot, "socket {node}'s slot");
        }
    }
}
