//! Node stat lines against `PassiveTreeViewClass:AddNodeTooltip` on builds generated in the
//! Lua UI: Hulking Form's small passive effect and a socketed Time-Lost jewel's effect and
//! added lines.

use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::{inc_small_passive_skill_effect, node_mod_lines};
use crate::tabs::tree::power::test_build::load_state;

const TIME_LOST: &str = "Rarity: MAGIC\nPotent Time-Lost Ruby of Potency\nTime-Lost Ruby\nRadius: Large\n--\n20% increased Effect of Small Passive Skills in Radius\nSmall Passive Skills in Radius also grant 2% increased Accuracy Rating";
const TIME_LOST_NOTABLE: &str = "Rarity: MAGIC\nTime-Lost Emerald of Supremacy\nTime-Lost Emerald\nRadius: Large\n--\n25% increased Effect of Notable Passive Skills in Radius";

const LUA_MAKE: &str = r#"
newBuild()
build.characterLevel = 90
build.characterLevelAutoMode = false
local spec = build.spec
local hulk = spec.nodes[30115]
for classId, class in pairs(spec.tree.classes) do
    for ascendId, asc in pairs(class.classes) do
        if asc.id == hulk.ascendancyName then
            spec:SelectClass(classId)
            spec:SelectAscendClass(ascendId)
        end
    end
end
if __case.hulking then spec:AllocNode(spec.nodes[30115]) end
local socket
for id, node in pairs(spec.nodes) do
    if node.type == "Socket" and node.path and (not socket or #node.path < #socket.path or (#node.path == #socket.path and id < socket.id)) then socket = node end
end
spec:AllocNode(socket)
local ids = { }
for id, node in pairs(spec.nodes) do
    if node.path and #node.path <= 6 and (node.type == "Normal" or node.type == "Notable") and not node.ascendancyName then table.insert(ids, id) end
end
table.sort(ids)
for i = 1, #ids, 3 do spec:AllocNode(spec.nodes[ids[i]]) end
build.treeTab:SetActiveSpec(1)
if __case.jewel then
    local item = new("Item"):Item(__case.jewel)
    item:NormaliseQuality()
    build.itemsTab:AddItem(item, true)
    build.itemsTab.sockets[build.spec.nodes[socket.id].id]:SetSelItemId(item.id)
    build.itemsTab:PopulateSlots()
end
build.buildFlag = true
runCallback("OnFrame")
loadBuildFromXML(build:SaveDB("x"))
runCallback("OnFrame")
return build:SaveDB("x")
"#;

/// The stat lines of every reachable or in-radius normal and notable node, as the tooltip
/// shows them.
const LUA_LINES: &str = r#"
main.notSupportedModTooltips = false
local spec = build.spec
local viewer = build.treeTab.viewer
viewer.showStatDifferences = false
local inc = 0
for _, node in pairs(spec.allocNodes) do
    inc = inc + node.modList:Sum("INC", nil, "SmallPassiveSkillEffect")
end
local magic, unsupported = colorCodes.MAGIC, colorCodes.UNSUPPORTED
local result = { }
local ids = { }
for id, node in pairs(spec.nodes) do
    if node.path and #node.path <= 8 and (node.type == "Normal" or node.type == "Notable") and not node.ascendancyName and node.x then table.insert(ids, id) end
end
table.sort(ids)
for _, id in ipairs(ids) do
    local node = spec.nodes[id]
    local tt = new("Tooltip"):Tooltip()
    viewer:AddNodeTooltip(tt, node, build, inc)
    local lines, started = { }, false
    for _, line in ipairs(tt.lines) do
        -- Lines wrapped to the tooltip width end in "^7" after a colour code.
        local text = line.text and line.text:gsub("%^7$", "")
        if not started then
            started = text == ""
        elseif text and text:sub(1, #magic) == magic then
            table.insert(lines, { text = text:sub(#magic + 1), unsupported = false })
        elseif text and text:sub(1, #unsupported) == unsupported then
            table.insert(lines, { text = text:sub(#unsupported + 1), unsupported = true })
        else
            break
        end
    end
    table.insert(result, { id = id, lines = lines })
end
return { inc = inc, nodes = result }
"#;

#[test]
fn node_stat_lines_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let cases = [("hulking form", true, None), ("time-lost", false, Some(TIME_LOST)), ("hulking form and time-lost", true, Some(TIME_LOST)), ("time-lost notable", false, Some(TIME_LOST_NOTABLE))];
    for (name, hulking, jewel) in cases {
        let lua = oracle.lua();
        let case = lua.create_table().unwrap();
        case.set("hulking", hulking).unwrap();
        case.set("jewel", jewel).unwrap();
        lua.globals().set("__case", case).unwrap();
        let xml: String = lua.load(LUA_MAKE).eval().unwrap_or_else(|e| panic!("{name}: making the build: {e}"));
        let want = oracle.eval_json(LUA_LINES).unwrap_or_else(|e| panic!("{name}: {e}"));
        let build = load_state(&xml);
        let spec = build.spec();
        let inc = inc_small_passive_skill_effect(&spec);
        assert_eq!(inc, want["inc"].as_f64().unwrap(), "{name}: small passive effect");
        let nodes = want["nodes"].as_array().unwrap();
        assert!(!nodes.is_empty(), "{name}: no nodes");
        let mut scaled = 0;
        for entry in nodes {
            let id = entry["id"].as_u64().unwrap() as u32;
            let node = spec.node(id).unwrap_or_else(|| panic!("{name}: node {id} missing"));
            let got: Vec<(String, bool)> = node_mod_lines(&spec, build.env.as_deref(), node, inc).into_iter().map(|l| (l.text, l.unsupported)).collect();
            let want: Vec<(String, bool)> = entry["lines"].as_array().into_iter().flatten().map(line).collect();
            if got.iter().map(|(text, _)| text).ne(node.sd().iter()) {
                scaled += 1;
            }
            assert_eq!(got, want, "{name}: node {id} ({})", node.dn());
        }
        assert!(scaled > 0, "{name}: no node's lines were scaled or added to");
        eprintln!("{name}: {} nodes match, {scaled} with scaled or added lines", nodes.len());
    }
}

fn line(json: &Json) -> (String, bool) {
    (json["text"].as_str().unwrap_or_default().to_string(), json["unsupported"].as_bool().unwrap_or(false))
}

/// Writes builds for smoke screenshots: `POB_SMOKE_DIR=<dir> cargo test -p pob-app --bin pob
/// write_jewel_smoke_builds -- --ignored`. `Jewel.xml` opens on the tree with its Time-Lost
/// socket at the centre of the view (hover the view's centre), `Calcs.xml` on the Calcs tab
/// and `Old.xml` is the same build on the 0_1 tree.
#[test]
#[ignore]
fn write_jewel_smoke_builds() {
    use eframe::egui::{self, pos2};

    use crate::tabs::tree::{Artwork, TreeTab};

    let dir = std::path::PathBuf::from(std::env::var("POB_SMOKE_DIR").expect("POB_SMOKE_DIR"));
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.lua();
    let case = lua.create_table().unwrap();
    case.set("hulking", true).unwrap();
    case.set("jewel", TIME_LOST).unwrap();
    lua.globals().set("__case", case).unwrap();
    let xml: String = lua.load(LUA_MAKE).eval().unwrap();
    let mut build = load_state(&xml);
    let socket = *build.spec().jewels.keys().next().expect("socketed jewel");
    let ctx = egui::Context::default();
    let tree = build.spec().tree.clone();
    let (x, y) = Artwork::of(&ctx).node_position(&ctx, &tree, socket).expect("socket art");
    let mut tab = TreeTab::new(&build);
    tab.view.zoom_level = 4.0;
    // The tree view of a 1600x900 window: right of the side bar, between the top bar and
    // the bottom bar.
    let view = egui::Rect::from_min_max(pos2(312.0, 32.0), pos2(1600.0, 900.0 - 56.0));
    tab.view.focus(x, y, view, &build);
    tab.store_view(&mut build);
    build.save_to(&dir.join("Jewel.xml")).unwrap();
    eprintln!("socket {socket} is drawn at {:?}", view.center());
    build.doc.build.view_mode = "CALCS".into();
    build.save_to(&dir.join("Calcs.xml")).unwrap();
    let old = xml.replace("treeVersion=\"0_5\"", "treeVersion=\"0_1\"");
    assert_ne!(old, xml, "the spec names its tree version");
    std::fs::write(dir.join("Old.xml"), old).unwrap();
}
