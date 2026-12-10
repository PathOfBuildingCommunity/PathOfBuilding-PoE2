//! Socket group loading, gem resolution, display labels and the `<Skills>` save,
//! compared with the Lua SkillsTab on the same build file.

mod common;

use common::{as_list, oracle, xml_diff};
use pob_build::skills::SkillsTab;
use pob_build::xml::{self, XmlChild, XmlNode};
use serde_json::{Value as Json, json};

const LUA_DUMP_GROUPS: &str = r#"
local groups = { }
for i, g in ipairs(build.skillsTab.socketGroupList) do
    local gems = { }
    for j, gem in ipairs(g.gemList) do
        gems[j] = {
            nameSpec = gem.nameSpec, gemId = gem.gemId, skillId = gem.skillId,
            gemData = gem.gemData and gem.gemData.id,
            grantedEffect = gem.grantedEffect and gem.grantedEffect.id,
            level = gem.level, quality = gem.quality, color = gem.color, errMsg = gem.errMsg,
            reqLevel = gem.reqLevel, reqStr = gem.reqStr, reqDex = gem.reqDex, reqInt = gem.reqInt,
        }
    end
    groups[i] = { set1 = g.set1, set2 = g.set2, displayLabel = g.displayLabel, gems = gems }
end
return { groups = groups, xml = build:SaveDB("x") }
"#;

#[test]
fn gem_resolution_matches_lua() {
    check_build(resolution_groups(), false);
}

#[test]
fn display_labels_match_lua() {
    check_build(label_groups(), true);
}

/// Loads a build holding `groups` in both implementations and compares the
/// processed groups and the saved `<Skills>` section.
fn check_build(groups: Vec<XmlNode>, compare_labels: bool) {
    let text = build_xml(groups);
    let oracle = oracle();
    oracle.load_build_xml(&text).expect("Lua loads the build");
    let lua = oracle.eval_json(LUA_DUMP_GROUPS).expect("dump groups");
    let lua_groups = as_list(&lua["groups"]);

    let skills_node = section(&text, "Skills");
    let mut tab = SkillsTab::new();
    tab.load(&skills_node);
    let rust_groups = tab.socket_groups();
    assert_eq!(lua_groups.len(), rust_groups.len(), "group count");

    let mut mismatches = Vec::new();
    for (i, (lua, rust)) in lua_groups.iter().zip(rust_groups).enumerate() {
        let lua_label = lua["displayLabel"].as_str();
        let rust_label = rust.compute_display_label();
        if compare_labels && lua_label.is_some_and(|l| l != rust_label) {
            mismatches.push(format!("group {i} label: lua {lua_label:?} rust {rust_label:?}"));
        }
        if lua["set1"] != json!(rust.set1) || lua["set2"] != json!(rust.set2) {
            mismatches
                .push(format!("group {i} sets: lua {}/{} rust {}/{}", lua["set1"], lua["set2"], rust.set1, rust.set2));
        }
        for (j, (lg, rg)) in as_list(&lua["gems"]).iter().zip(&rust.gem_list).enumerate() {
            let rust_gem = json!({
                "nameSpec": rg.name_spec, "gemId": rg.gem_id, "skillId": rg.skill_id, "gemData": rg.gem_data,
                "grantedEffect": rg.effect().map(|e| e.id.clone()), "level": rg.level, "quality": rg.quality,
                "color": rg.color, "errMsg": rg.err_msg, "reqLevel": rg.req_level, "reqStr": rg.req_str,
                "reqDex": rg.req_dex, "reqInt": rg.req_int,
            });
            let lua_gem = lua_gem_json(lg);
            if norm_gem(&lua_gem) != norm_gem(&rust_gem) {
                mismatches.push(format!("group {i} gem {j}:\n  lua  {lua_gem}\n  rust {rust_gem}"));
            }
        }
    }

    let mut lua_saved = section(lua["xml"].as_str().expect("saved xml"), "Skills");
    if compare_labels {
        strip_calc_choices(&mut lua_saved);
    }
    let diffs = xml_diff(&lua_saved, &tab.save(), 20);
    if !diffs.is_empty() {
        mismatches.push(format!("saved Skills differ (lua vs rust):\n  {}", diffs.join("\n  ")));
    }
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(20)].join("\n")
    );
}

/// The calculations pick a default minion for enabled minion skills and store it on
/// the gem; nothing in the skills tab itself does.
fn strip_calc_choices(node: &mut XmlNode) {
    for key in ["skillMinion", "skillMinionCalcs", "skillMinionSkill", "skillMinionSkillCalcs"] {
        node.attrib.remove(key);
    }
    for child in &mut node.children {
        if let XmlChild::Node(n) = child {
            strip_calc_choices(n);
        }
    }
}

/// Lua's `grantedEffect` field is only set for gems resolved without gem data; the
/// Rust side reports the effect in use, so take it from the gem data when present.
fn lua_gem_json(lg: &Json) -> Json {
    let mut g = lg.clone();
    if let Some(gem_id) = g["gemData"].as_str() {
        let data = pob_data::global();
        g["grantedEffect"] = json!(data.gem(gem_id).and_then(|gem| data.gem_effect(gem)).map(|e| e.id.clone()));
    }
    g
}

/// Numbers as floats and absent fields as null. Ambiguity messages name the first
/// two matches in table iteration order, which differs between the two.
fn norm_gem(v: &Json) -> Json {
    let mut out = serde_json::Map::new();
    for key in ["nameSpec", "gemId", "skillId", "gemData", "grantedEffect", "level", "quality", "color", "errMsg"] {
        out.insert(key.into(), norm(&v[key]));
    }
    for key in ["reqLevel", "reqStr", "reqDex", "reqInt"] {
        out.insert(key.into(), norm(&v[key]));
    }
    if let Some(msg) = out["errMsg"].as_str().filter(|m| m.starts_with("Ambiguous gem name")) {
        let short = msg.split(": matches").next().unwrap_or_default().to_string();
        out.insert("errMsg".into(), json!(short));
    }
    Json::Object(out)
}

fn norm(v: &Json) -> Json {
    match v {
        Json::Number(n) => json!(n.as_f64().unwrap()),
        other => other.clone(),
    }
}

/// One group per gem by exact name, by game id (with and without variant), by
/// skill id, and by loose names; plus granted-effect-only skills, odd levels and
/// weapon-set handling. All but the first are disabled so the calculations ignore them.
fn resolution_groups() -> Vec<XmlNode> {
    let data = pob_data::global();
    let mut groups = Vec::new();
    for (i, gem) in data.gems.values().enumerate() {
        groups.push(group(&[gem_by_name(&gem.name, "20")], i == 0));
        let by_id = gem_by_name("", ["1", "5", "21", "0", "3.5"][i % 5])
            .with_attr("gemId", &gem.game_id)
            .with_attr("variantId", &gem.variant_id);
        groups.push(group(&[by_id], false));
        if i % 3 == 0 {
            groups.push(group(&[gem_by_name("", "1").with_attr("gemId", &gem.game_id)], false));
            groups.push(group(&[gem_by_name("", "10").with_attr("skillId", &gem.granted_effect_id)], false));
        }
        if i % 7 == 0 {
            let lower = gem.name.to_lowercase();
            let initials: String = gem.name.split(' ').filter_map(|w| w.chars().next()).collect();
            let squashed: String = gem.name.chars().filter(|c| !c.is_whitespace()).step_by(2).collect();
            for spec in [lower, initials, squashed] {
                groups.push(group(&[gem_by_name(&spec, "20")], false));
            }
        }
    }
    let mut effect_only: Vec<&String> = data.skills.keys().filter(|id| !data.gem_for_skill.contains_key(*id)).collect();
    effect_only.sort();
    for id in effect_only.into_iter().step_by(11) {
        groups.push(group(&[gem_by_name("", "1").with_attr("skillId", id)], false));
    }
    for spec in ["Zzzqqq", "", "   ", "Fire"] {
        groups.push(group(&[gem_by_name(spec, "20")], false));
    }
    groups.push(group(&[gem_by_name("", "1").with_attr("skillId", "NotASkill")], false));
    groups.push(group(&[gem_by_name("", "1").with_attr("gemId", "NotAGem")], false));
    // Groups with a `source` are dropped by the calculations unless an item still
    // grants them, so weapon set locking is covered by unit tests instead.
    for (slot, set1, set2) in [("Weapon 1", "false", "true"), ("Helmet", "false", "false"), ("Gloves", "true", "false")]
    {
        let g = group(&[gem_by_name("Fireball", "20")], false);
        groups.push(g.with_attr("slot", slot).with_attr("set1", set1).with_attr("set2", set2));
    }
    groups
}

/// Enabled groups of a few gems each, labelled and unlabelled.
fn label_groups() -> Vec<XmlNode> {
    let data = pob_data::global();
    let gems: Vec<_> = data.gems.values().collect();
    let mut groups = Vec::new();
    for (i, chunk) in gems.chunks(23).take(40).enumerate() {
        let picked: Vec<XmlNode> = chunk
            .iter()
            .step_by(6)
            .enumerate()
            .map(|(j, g)| {
                let gem = gem_by_name("", "1").with_attr("gemId", &g.game_id).with_attr("variantId", &g.variant_id);
                if j == 1 { gem.with_attr("enabled", "false") } else { gem }
            })
            .collect();
        let mut g = group(&picked, true);
        if i % 5 == 0 {
            g.set_attr("label", Some(["My Label", "  ", ""][i % 3]));
        }
        groups.push(g);
    }
    groups.push(group(&[], true));
    groups
}

fn group(gems: &[XmlNode], enabled: bool) -> XmlNode {
    let mut g = XmlNode::new("Skill")
        .with_attr("enabled", enabled.to_string())
        .with_attr("includeInFullDPS", "false")
        .with_attr("mainActiveSkill", "1")
        .with_attr("mainActiveSkillCalcs", "1");
    for gem in gems {
        g.push(gem.clone());
    }
    g
}

fn gem_by_name(name: &str, level: &str) -> XmlNode {
    XmlNode::new("Gem")
        .with_attr("nameSpec", name)
        .with_attr("level", level)
        .with_attr("quality", "0")
        .with_attr("enabled", "true")
        .with_attr("count", "1")
}

fn build_xml(groups: Vec<XmlNode>) -> String {
    let mut root = XmlNode::new("PathOfBuilding2");
    root.push(
        XmlNode::new("Build")
            .with_attr("level", "60")
            .with_attr("targetVersion", "0_1")
            .with_attr("mainSocketGroup", "1")
            .with_attr("className", "Witch")
            .with_attr("ascendClassName", "None"),
    );
    let mut skills = XmlNode::new("Skills").with_attr("activeSkillSet", "1");
    let mut set = XmlNode::new("SkillSet").with_attr("id", "1");
    for g in groups {
        set.push(g);
    }
    skills.push(set);
    root.push(skills);
    xml::compose(&root)
}

fn section(text: &str, elem: &str) -> XmlNode {
    let Some(XmlChild::Node(root)) = xml::parse(text).expect("valid xml").into_iter().next() else { panic!("no root") };
    root.nodes().find(|n| n.elem == elem).cloned().unwrap_or_else(|| panic!("no {elem} section"))
}
