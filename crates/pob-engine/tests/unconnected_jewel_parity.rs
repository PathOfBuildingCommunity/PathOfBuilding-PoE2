//! Jewels that let passives be allocated without a connection to the tree: Controlled
//! Metamorphosis (`intuitiveLeapLike`) and From Nothing (`fromNothingKeystone`). The Lua
//! UI allocates notables in their radius without a path; loading the saved build must
//! keep them allocated in both implementations.

use std::collections::BTreeSet;

use pob_oracle::Oracle;

const LUA_MAKE_BUILD: &str = r#"
newBuild()
local spec = build.spec
local items = build.itemsTab
spec:SelectClass(7)
local function uniqueRaw(title)
    for _, item in pairs(main.uniqueDB.list) do
        if item.title == title then return item:BuildRaw() end
    end
    error("no unique " .. title)
end
local sockets = { }
for id, node in pairs(spec.nodes) do
    if node.type == "Socket" and node.path and not node.expansionJewel then table.insert(sockets, id) end
end
table.sort(sockets, function(a, b)
    local pa, pb = #spec.nodes[a].path, #spec.nodes[b].path
    if pa ~= pb then return pa < pb end
    return a < b
end)
local function socket(index, title)
    local nodeId = sockets[index]
    spec:AllocNode(spec.nodes[nodeId])
    items:CreateDisplayItemFromRaw(uniqueRaw(title), true)
    local jewel = items.displayItem
    items:AddDisplayItem(true)
    items.sockets[nodeId]:SetSelItemId(jewel.id)
    spec:BuildAllDependsAndPaths()
    return nodeId, jewel
end
-- The first two unallocated, unconnected notables in `radius`.
local function allocUnconnected(radius)
    local ids = { }
    for id, n in pairs(radius) do
        if n.type == "Notable" and not n.ascendancyName then table.insert(ids, id) end
    end
    table.sort(ids)
    local count = 0
    for _, id in ipairs(ids) do
        local n = spec.nodes[id]
        if count < 2 and not n.alloc and #n.intuitiveLeapLikesAffecting > 0 and #n.path > 1 then
            spec:AllocNode(n)
            table.insert(__unconnected, id)
            count = count + 1
        end
    end
end
__unconnected = { }
local leapSocket, leap = socket(1, "Controlled Metamorphosis")
allocUnconnected(spec.nodes[leapSocket].nodesInRadius[leap.jewelRadiusIndex])
local _, fromNothing = socket(2, "From Nothing")
local keystone = build.spec.tree.keystoneMap["Eldritch Battery"]
allocUnconnected(keystone.nodesInRadius[fromNothing.jewelRadiusIndex])
build.buildFlag = true
runCallback("OnFrame")
local xml = build:SaveDB("x")
loadBuildFromXML(xml)
runCallback("OnFrame")
return build:SaveDB("x")
"#;

const LUA_ALLOC_NODES: &str = r#"
local out = { alloc = { }, unconnected = __unconnected }
for id in pairs(build.spec.allocNodes) do table.insert(out.alloc, id) end
return out
"#;

#[test]
fn unconnected_jewel_nodes_stay_allocated() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    let xml: String = oracle.lua().load(LUA_MAKE_BUILD).eval().expect("Lua builds the case");
    let lua = oracle.eval_json(LUA_ALLOC_NODES).expect("Lua allocated nodes");
    let ids = |key: &str| -> BTreeSet<u32> { lua[key].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect() };
    let (lua_alloc, unconnected) = (ids("alloc"), ids("unconnected"));
    assert_eq!(unconnected.len(), 4, "two notables for each jewel: {unconnected:?}");
    assert!(unconnected.is_subset(&lua_alloc), "Lua keeps the unconnected notables");

    let build = pob_engine::load_build(&xml).expect("Rust loads the build");
    let rust_alloc = build.spec.borrow().alloc_nodes.clone();
    assert_eq!(rust_alloc, lua_alloc);
}
