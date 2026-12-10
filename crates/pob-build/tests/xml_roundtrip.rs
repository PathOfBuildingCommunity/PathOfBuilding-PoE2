//! Build files written by Lua: the Rust model reads what Lua wrote, writes it back
//! unchanged, and Lua reads the Rust output to the same state.

mod common;

use common::{oracle, xml_diff};
use pob_build::BuildDocument;
use pob_build::config::ConfigValue;
use pob_build::xml::{self, XmlChild, XmlNode};
use pob_oracle::Oracle;

/// Builds a varied build through the Lua tabs and returns `build:SaveDB`.
const LUA_MAKE_BUILD: &str = r#"
newBuild()
build.characterLevel = 72
build.characterLevelAutoMode = false

local spec = build.spec
spec:SelectClass(__case.classId)
local picked = 0
local ids = { }
for id, node in pairs(spec.nodes) do
    if node.path and #node.path <= 6 and node.type == "Normal" then table.insert(ids, id) end
end
table.sort(ids)
for i = 1, #ids, math.max(1, math.floor(#ids / __case.nodes)) do
    spec:AllocNode(spec.nodes[ids[i]])
end
build.treeTab:SetActiveSpec(1)

local st = build.skillsTab
for _, text in ipairs(__case.groups) do st:PasteSocketGroup(text) end
st:NewSkillSet(2, "Swap set")

local items = build.itemsTab
for _, raw in ipairs(__case.items) do
    items:CreateDisplayItemFromRaw(raw, true)
    if items.displayItem then items:AddDisplayItem() end
end
items:NewItemSet(2, "Second")

local ct = build.configTab
for k, v in pairs(__case.config) do ct.input[k] = v end
ct.configSets[ct.activeConfigSetId].customModsList = { { title = "Extra", enabled = true, text = "10% increased Damage" } }
ct:NewConfigSet(2, "Boss")
ct:BuildModList()

build.notesTab.controls.edit:SetText(__case.notes)
build.partyTab.controls.editAuras:SetText("Aura text")
build.buildFlag = true
runCallback("OnFrame")
return build:SaveDB("x")
"#;

const LUA_RELOAD: &str = r#"
loadBuildFromXML(__xml_text)
return build:SaveDB("x")
"#;

#[test]
fn lua_builds_round_trip() {
    let oracle = oracle();
    for case in cases(&oracle) {
        // A build saved straight from the UI holds values no loader produces ("nil"
        // strings, unset defaults); Lua's own load and save settles them.
        let raw = lua_build(&oracle, &case);
        let settled = lua_reload(&oracle, &raw);
        let settled_root = root(&settled);

        let doc = BuildDocument::load(&raw).expect("Rust loads the Lua build");
        check_semantics(&oracle, &doc, &case);
        let diffs = xml_diff(&settled_root, &root(&doc.save()), 20);
        assert!(
            diffs.is_empty(),
            "{}: Rust reading the UI save differs from Lua (lua vs rust):\n  {}",
            case.name,
            diffs.join("\n  ")
        );

        let rust_xml = BuildDocument::load(&settled).expect("Rust loads the settled build").save();
        let diffs = xml_diff(&settled_root, &root(&rust_xml), 20);
        assert!(
            diffs.is_empty(),
            "{}: Rust save differs from Lua save (lua vs rust):\n  {}",
            case.name,
            diffs.join("\n  ")
        );

        let again = BuildDocument::load(&rust_xml).expect("Rust reloads its own save").save();
        assert_eq!(rust_xml, again, "{}: Rust save -> load -> save is not stable", case.name);

        let diffs = xml_diff(&settled_root, &root(&lua_reload(&oracle, &rust_xml)), 20);
        assert!(
            diffs.is_empty(),
            "{}: Lua state differs after loading the Rust save:\n  {}",
            case.name,
            diffs.join("\n  ")
        );
    }
}

fn lua_reload(oracle: &Oracle, xml_text: &str) -> String {
    oracle.lua().globals().set("__xml_text", xml_text).unwrap();
    oracle.lua().load(LUA_RELOAD).eval().expect("Lua loads the build")
}

#[test]
fn unknown_sections_and_codes_round_trip() {
    let mut doc = BuildDocument::new();
    let mut custom = XmlNode::new("FutureSection").with_attr("version", "2");
    custom.push(XmlNode::new("Entry").with_attr("id", "1"));
    custom.push_text("free text");
    doc.unknown_sections.push(custom.clone());
    doc.notes = "Line one\nLine <two> & \"three\"".into();
    doc.config.set_input("enemyIsBoss", Some(ConfigValue::from("Uber")));

    let saved = doc.save();
    let loaded = BuildDocument::load(&saved).unwrap();
    assert_eq!(loaded.unknown_sections.len(), 1);
    assert!(xml_diff(&loaded.unknown_sections[0], &custom, 5).is_empty());
    assert_eq!(loaded.notes, doc.notes);
    // Loading fills in defaults a fresh build leaves unset (set titles, timeless
    // search settings) and recomputes the enemy placeholders, so compare from there.
    let resaved = loaded.save();
    assert_eq!(BuildDocument::load(&resaved).unwrap().save(), resaved);

    let code = doc.to_code().unwrap();
    assert!(!code.contains('+') && !code.contains('/'), "codes use the URL-safe alphabet");
    let from_code = BuildDocument::from_code(&code).unwrap();
    assert_eq!(from_code.save(), resaved);
}

struct Case {
    name: String,
    class_id: u32,
    nodes: u32,
    groups: Vec<String>,
    items: Vec<String>,
    config: serde_json::Value,
    notes: String,
}

fn cases(oracle: &Oracle) -> Vec<Case> {
    let bases = oracle
        .eval_json(
            r#"
            local found, wanted = { }, { Ring = true, ["Body Armour"] = true, Helmet = true, Amulet = true, Belt = true }
            local names = { }
            for name, base in pairs(data.itemBases) do
                if wanted[base.type] and not base.hidden then table.insert(names, name) end
            end
            table.sort(names)
            for _, id in ipairs(names) do
                local base = data.itemBases[id]
                if not found[base.type] then found[base.type] = base.name or id end
            end
            return found
            "#,
        )
        .expect("item bases");
    let rare = |base: &str, mods: &str| format!("Rarity: RARE\nParity Piece\n{base}\nItem Level: 80\n--\n{mods}");
    let items: Vec<String> = bases
        .as_object()
        .unwrap()
        .values()
        .filter_map(|b| b.as_str())
        .map(|b| rare(b, "+20 to maximum Life\n+12% to Fire Resistance"))
        .collect();
    vec![
        Case {
            name: "witch".into(),
            class_id: 1,
            nodes: 12,
            groups: vec![
                "Label: Main\nFireball 20/0  1\nControlled Destruction 20/0  1".into(),
                "Frost Bolt 15/10  1".into(),
                "Raise Zombie 20/0  1".into(),
            ],
            items: items.clone(),
            config: serde_json::json!({
                "enemyIsBoss": "Uber", "conditionStationary": 3, "buffOnslaught": true,
                "presetBossSkills": "Atziri Flameblast", "enemyLevel": 84,
            }),
            notes: "Some notes\nwith two lines".into(),
        },
        Case {
            name: "empty".into(),
            class_id: 2,
            nodes: 3,
            groups: vec![],
            items: vec![],
            config: serde_json::json!({}),
            notes: String::new(),
        },
    ]
}

fn lua_build(oracle: &Oracle, case: &Case) -> String {
    let json = serde_json::json!({
        "classId": case.class_id, "nodes": case.nodes, "groups": case.groups, "items": case.items,
        "config": case.config, "notes": case.notes,
    });
    common::set_json(oracle, "__case", &json);
    oracle.lua().load(LUA_MAKE_BUILD).eval().expect("Lua builds and saves")
}

/// What the Rust model read matches the Lua build's live state.
fn check_semantics(oracle: &Oracle, doc: &BuildDocument, case: &Case) {
    let lua = oracle
        .eval_json(
            r#"
            local nodes = 0
            for id in pairs(build.spec.allocNodes) do nodes = nodes + 1 end
            local gems = { }
            for _, g in ipairs(build.skillsTab.socketGroupList) do
                for _, gem in ipairs(g.gemList) do table.insert(gems, gem.nameSpec .. "@" .. tostring(gem.level)) end
            end
            return {
                level = build.characterLevel, items = #build.itemsTab.itemOrderList, gems = gems,
                configSets = #build.configTab.configSetOrderList, skillSets = #build.skillsTab.skillSetOrderList,
                itemSets = #build.itemsTab.itemSetOrderList, notes = build.notesTab.controls.edit.buf,
                enemyIsBoss = build.configTab.input.enemyIsBoss,
            }
            "#,
        )
        .unwrap();
    let name = &case.name;
    // Guards against a case that silently built nothing.
    assert_eq!(doc.items.items.len(), case.items.len(), "{name}: every item was added");
    assert!(doc.skills.socket_groups().len() >= case.groups.len(), "{name}: every group was pasted");
    assert!(doc.tree.active().is_some_and(|s| !s.node_ids().is_empty()), "{name}: nodes were allocated");
    assert_eq!(lua["level"].as_f64(), Some(doc.build.character_level), "{name}: level");
    assert_eq!(lua["items"].as_u64(), Some(doc.items.items.len() as u64), "{name}: items");
    assert_eq!(lua["configSets"].as_u64(), Some(doc.config.config_set_order.len() as u64), "{name}: config sets");
    assert_eq!(lua["skillSets"].as_u64(), Some(doc.skills.skill_set_order.len() as u64), "{name}: skill sets");
    assert_eq!(lua["itemSets"].as_u64(), Some(doc.items.item_set_order.len() as u64), "{name}: item sets");
    assert_eq!(lua["notes"].as_str(), Some(doc.notes.as_str()), "{name}: notes");
    let rust_gems: Vec<String> = doc
        .skills
        .socket_groups()
        .iter()
        .flat_map(|g| &g.gem_list)
        .map(|g| format!("{}@{}", g.name_spec, g.level.map(pob_core::lua_fmt::num_to_string).unwrap_or("nil".into())))
        .collect();
    let lua_gems: Vec<String> = common::as_list(&lua["gems"]).iter().map(|g| g.as_str().unwrap().to_string()).collect();
    assert_eq!(lua_gems, rust_gems, "{name}: gems");
    let enemy_is_boss = doc.config.input("enemyIsBoss").map(ConfigValue::to_lua_string);
    assert_eq!(lua["enemyIsBoss"].as_str().map(str::to_string), enemy_is_boss, "{name}: enemyIsBoss");
}

fn root(text: &str) -> XmlNode {
    match xml::parse(text).expect("valid xml").into_iter().next() {
        Some(XmlChild::Node(root)) => root,
        _ => panic!("no root element"),
    }
}
