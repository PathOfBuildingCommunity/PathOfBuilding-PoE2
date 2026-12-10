//! `controls.specSelect.tooltipFunc`: the tooltip of a tree in the tree dropdown.

use std::cell::RefCell;
use std::rc::Rc;

use pob_calc::model::Override;
use pob_core::Value;
use pob_tree::{NodeType, PassiveSpec};

use crate::build::state::BuildState;
use crate::format::format_num_sep;
use crate::settings::Settings;
use crate::stats::{CompareContext, compare_lines};
use crate::widgets::tooltip::{Doc, Entry, Line};

/// The tooltips already built, by spec (1-based) for one calculation revision.
#[derive(Default)]
pub struct SpecTooltips {
    revision: u64,
    docs: Vec<(usize, Doc)>,
}

impl SpecTooltips {
    pub fn get(&mut self, build: &BuildState, settings: &Settings, index: usize) -> Option<&Doc> {
        if self.revision != build.revision {
            self.revision = build.revision;
            self.docs.clear();
        }
        if !self.docs.iter().any(|(i, _)| *i == index) {
            let doc = spec_tooltip(build, settings, index)?;
            self.docs.push((index, doc));
        }
        self.docs.iter().find(|(i, _)| *i == index).map(|(_, doc)| doc)
    }
}

/// The class, ascendancy, points and sockets of spec `index` (1-based); for another tree
/// than the active one also what switching to it changes and the gold its respec costs.
pub fn spec_tooltip(build: &BuildState, settings: &Settings, index: usize) -> Option<Doc> {
    let active = build.doc.tree.active_spec.max(1.0) as usize;
    if index == active {
        let (summary, version) = summary(&build.spec());
        return Some(doc(sized(16.0, summary).chain(sized(16.0, [version]))));
    }
    let other = Rc::new(RefCell::new(pob_engine::load_saved_spec(build.doc.tree.specs.get(index - 1)?).ok()?));
    let ((summary, version), respec) = {
        let (current, spec) = (build.spec(), other.borrow());
        let respec = if spec.cur_class_id == current.cur_class_id { respec_cost(build, &current, &spec, settings) } else { Vec::new() };
        (summary(&spec), respec)
    };
    let differences = switch_differences(build, settings, other);
    Some(doc(sized(16.0, summary).chain(sized(14.0, differences)).chain(sized(16.0, respec)).chain(sized(16.0, [version]))))
}

/// The class, ascendancy, points and sockets lines, and the game version line.
fn summary(spec: &PassiveSpec) -> (Vec<String>, String) {
    let counts = spec.count_alloc_nodes();
    let mut lines = vec![
        format!("Class: {}", spec.cur_class_name),
        format!("Ascendancy: {}", spec.cur_ascend_class_name),
        format!("Points used: {}", counts.used),
    ];
    if counts.sockets > 0 {
        lines.push(format!("Jewel sockets: {}", counts.sockets));
    }
    (lines, format!("^7Game Version: {}", spec.tree_version))
}

fn doc(lines: impl Iterator<Item = Line>) -> Doc {
    Doc { entries: lines.map(Entry::Text).collect(), ..Doc::default() }
}

fn sized(size: f32, lines: impl IntoIterator<Item = String>) -> impl Iterator<Item = Line> {
    lines.into_iter().map(move |l| Line::new(size, l))
}

/// `AddStatComparesToTooltip` for the build calculated with the other tree.
fn switch_differences(build: &BuildState, settings: &Settings, other: Rc<RefCell<PassiveSpec>>) -> Vec<String> {
    let over = Override { spec: Some(other), ..Default::default() };
    let (Some(base), Some(output)) = (build.compare_base(), build.compare(&over)) else { return Vec::new() };
    let ctx = CompareContext {
        player_flags: &build.stats.player.skill_flags,
        minion_flags: build.stats.minion.as_ref().map(|m| &m.skill_flags),
        fmt: &settings.number_format,
    };
    compare_lines(&ctx, &base, &output, "^7Switching to this tree will give you:", None)
}

/// The nodes of the active tree the other one lacks, and the gold refunding them costs;
/// ascendancy nodes cost five times as much.
fn respec_cost(build: &BuildState, current: &PassiveSpec, other: &PassiveSpec, settings: &Settings) -> Vec<String> {
    let (mut respec, mut ascendancy) = (0u32, 0u32);
    for id in &current.alloc_nodes {
        let Some(node) = current.node(*id) else { continue };
        if matches!(node.node_type(), NodeType::ClassStart | NodeType::AscendClassStart) || other.alloc_nodes.contains(id) || *id >= 65536 {
            continue;
        }
        let cluster = current.tree.cluster_node_map.contains_key(node.dn());
        if cluster && !node.base.is_keystone && !node.base.is_jewel_socket {
            continue;
        }
        if node.ascendancy_name().is_some() {
            ascendancy += 1;
        } else {
            respec += 1;
        }
    }
    if respec == 0 && ascendancy == 0 {
        return Vec::new();
    }
    let level = build.doc.build.character_level.max(1.0) as usize;
    let gold = pob_data::global().misc.get("goldRespecPrices").and_then(|p| p.idx(level).as_num()).unwrap_or(0.0);
    let total = f64::from(respec) * gold + f64::from(ascendancy) * gold * 5.0;
    let mut lines = vec![format!("^xFFD700{} Gold ^7required to switch to this tree.", format_num_sep(&Value::Num(total).to_lua_string(), &settings.number_format))];
    if respec > 0 {
        lines.push(format!("^7\t{respec} {}.", if respec == 1 { "Passive node to be refunded" } else { "Passive nodes to be refunded" }));
    }
    if ascendancy > 0 {
        lines.push(format!("^7\t{ascendancy} {}.", if ascendancy == 1 { "Ascendancy node to be refunded" } else { "Ascendancy nodes to be refunded" }));
    }
    lines
}

#[cfg(test)]
mod tests {
    use pob_oracle::Oracle;
    use serde_json::Value as Json;

    use super::spec_tooltip;
    use crate::settings::Settings;
    use crate::tabs::tree::power::test_build::{TestBuild, load_state};
    use crate::widgets::tooltip::Entry;

    /// A copy of the tree without its two highest allocated nodes, reloaded, then each
    /// tree's dropdown tooltip.
    const LUA_SPEC_TOOLTIPS: &str = r#"
build.treeTab:CopyTree(1, "Smaller")
local copy = build.treeTab.specList[2]
local ids = { }
for id, node in pairs(copy.allocNodes) do
    if node.type == "Normal" or node.type == "Notable" then table.insert(ids, id) end
end
table.sort(ids)
for i = #ids, #ids - 1, -1 do
    if copy.allocNodes[ids[i]] then copy:DeallocNode(copy.nodes[ids[i]]) end
end
copy:AddUndoState()
build.buildFlag = true
runCallback("OnFrame")
loadBuildFromXML(build:SaveDB("x"))
runCallback("OnFrame")
local out = { xml = build:SaveDB("x"), tips = { } }
for index = 1, 2 do
    local lines = { }
    local tip = { }
    function tip:Clear() end
    function tip:AddLine(size, text) lines[#lines + 1] = { size = size, text = text } end
    function tip:AddSeparator(size) lines[#lines + 1] = { size = size, text = "<sep>" } end
    build.treeTab.controls.specSelect.tooltipFunc(tip, "HOVER", index, nil)
    out.tips[index] = lines
end
return out
"#;

    #[test]
    fn spec_tooltips_match_lua() {
        let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
        let xml = TestBuild { class_id: 1, spread: 15, groups: &["Spark 20/0  1"], near_keystone: false }.make(&oracle);
        oracle.load_build_xml(&xml).expect("load build");
        let lua = oracle.eval_json(LUA_SPEC_TOOLTIPS).expect("Lua tooltipFunc");
        let build = load_state(lua["xml"].as_str().expect("xml"));
        let settings = Settings::default();
        for index in 1..=2 {
            let doc = spec_tooltip(&build, &settings, index).expect("tooltip");
            let got: Vec<String> = doc
                .entries
                .iter()
                .map(|e| match e {
                    Entry::Text(line) => format!("{}|{}", line.size, line.text),
                    _ => "<other>".into(),
                })
                .collect();
            let want: Vec<String> = lua["tips"][index - 1].as_array().into_iter().flatten().map(|l: &Json| format!("{}|{}", l["size"].as_f64().unwrap_or_default(), l["text"].as_str().unwrap_or_default())).collect();
            assert!(want.iter().any(|l| l.contains("Gold ^7required")) || index == 1, "{want:?}");
            assert_eq!(got, want, "spec {index}");
        }
    }
}
