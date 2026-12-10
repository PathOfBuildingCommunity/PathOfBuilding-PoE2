//! Builds generated in the Lua UI and loaded on both sides, for the oracle tests of node power
//! and the Compare tab.

use pob_build::BuildDocument;
use pob_oracle::Oracle;
use serde_json::Value as Json;

use crate::build::state::BuildState;

pub struct TestBuild {
    pub class_id: u32,
    /// Every n-th reachable normal or notable node within six points is allocated.
    pub spread: u32,
    pub groups: &'static [&'static str],
    /// Allocates the way to the nearest keystone and notable, leaving them one point away.
    pub near_keystone: bool,
}

const LUA_MAKE_BUILD: &str = r#"
newBuild()
build.characterLevel = 90
build.characterLevelAutoMode = false
local spec = build.spec
spec:SelectClass(__case.classId)
local ids = { }
for id, node in pairs(spec.nodes) do
    if node.path and #node.path <= 6 and (node.type == "Normal" or node.type == "Notable") then table.insert(ids, id) end
end
table.sort(ids)
for i = 1, #ids, math.max(1, math.floor(#ids / __case.spread)) do
    spec:AllocNode(spec.nodes[ids[i]])
end
if __case.nearKeystone then
    for _, kind in ipairs({ "Keystone", "Notable" }) do
        local best
        for id, node in pairs(spec.nodes) do
            if node.type == kind and node.path and not node.alloc and not node.ascendancyName and #node.path >= 2 then
                if not best or #node.path < #best.path or (#node.path == #best.path and id < best.id) then best = node end
            end
        end
        if best then spec:AllocNode(best.path[2]) end
    end
end
build.treeTab:SetActiveSpec(1)
for _, text in ipairs(__case.groups) do build.skillsTab:PasteSocketGroup(text) end
build.buildFlag = true
runCallback("OnFrame")
local xml = build:SaveDB("x")
loadBuildFromXML(xml)
runCallback("OnFrame")
return build:SaveDB("x")
"#;

impl TestBuild {
    /// Generates the build in the oracle (which keeps it loaded) and returns its XML.
    pub fn make(&self, oracle: &Oracle) -> String {
        let lua = oracle.lua();
        let case = lua.create_table().unwrap();
        case.set("classId", self.class_id).unwrap();
        case.set("spread", self.spread).unwrap();
        case.set("groups", self.groups.to_vec()).unwrap();
        case.set("nearKeystone", self.near_keystone).unwrap();
        lua.globals().set("__case", case).unwrap();
        let xml: String = lua.load(LUA_MAKE_BUILD).eval().unwrap_or_else(|e| panic!("making the build: {e}"));
        xml
    }
}

pub fn load_state(xml: &str) -> BuildState {
    let doc = BuildDocument::load(xml).expect("parse build");
    BuildState::from_doc(doc, None, "Test".into(), String::new()).expect("load build")
}

/// Lua table dumps: `{ __inf = ±1 }` and `{ __nan = 1 }` stand for the numbers JSON lacks.
pub const LUA_NUM: &str = r#"
function __num(v)
    if type(v) ~= "number" then return v end
    if v ~= v then return { __nan = 1 } end
    if v == math.huge then return { __inf = 1 } end
    if v == -math.huge then return { __inf = -1 } end
    return v
end
"#;

pub fn num(json: &Json) -> Option<f64> {
    match json {
        Json::Number(n) => n.as_f64(),
        Json::Object(o) if o.contains_key("__nan") => Some(f64::NAN),
        Json::Object(o) if o.contains_key("__inf") => Some(f64::INFINITY * o["__inf"].as_f64().unwrap_or(1.0)),
        _ => None,
    }
}

/// Equal within a relative 1e-6, with NaN equal to NaN.
pub fn close(a: f64, b: f64) -> bool {
    if a.is_nan() || b.is_nan() {
        return a.is_nan() && b.is_nan();
    }
    if a.is_infinite() || b.is_infinite() {
        return a == b;
    }
    (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1.0)
}
