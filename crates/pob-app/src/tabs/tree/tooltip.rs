//! Node tooltips (`PassiveTreeViewClass:AddNodeTooltip` / `AddNodeName`).

use std::collections::BTreeSet;
use std::rc::Rc;

use pob_calc::model::Override;
use pob_core::{ModType, Value};
use pob_tree::{NodeId, NodeType, PassiveSpec, SpecNode};

use super::node_mods::node_mod_lines;
use super::view::is_connected_to_weapon_set_nodes;
use crate::build::state::BuildState;
use crate::format::{ColorCode, NumberFormat, format_num_sep, planner_note_lines};
use crate::settings::Settings;
use crate::stats::{CompareContext, compare_lines};
use crate::tabs::items::tooltip::Tooltip as ItemTooltip;
use crate::widgets::tooltip::{Doc, Entry, Font, Image, Line, Oil};

#[derive(Clone, Debug, PartialEq)]
pub enum TooltipLine {
    /// `tooltipHeader` and the anoint recipe (`SetRecipe(node.infoRecipe)`), set before the name.
    Header { kind: String, recipe: Vec<String> },
    Text { size: f32, text: String, centered: bool, font: Font },
    Separator,
    /// The socketed jewel's item tooltip.
    Item(Rc<ItemTooltip>),
    /// `skillTooltip`: the gem tooltip of a skill the node grants, drawn beside this one.
    Skill(Box<Doc>),
}

pub struct TooltipInput<'a> {
    pub node: &'a SpecNode,
    pub show_stat_differences: bool,
    pub trace_path: Option<&'a [NodeId]>,
    pub settings: &'a Settings,
    /// The tooltip of the jewel socketed in the node, when it is an allocated socket.
    pub jewel: Option<Rc<ItemTooltip>>,
    /// `incSmallPassiveSkillEffect`.
    pub inc_small_passive: f64,
    /// `GetCompareJewel`: the compared build's jewel in this socket, when the compared spec
    /// allocates the node.
    pub compare_jewel: Option<Rc<ItemTooltip>>,
    /// `not compareJewelsEqual(jewel, cJewel)`: the compared socket holds another jewel.
    pub compare_jewel_differs: bool,
}

pub fn node_tooltip(build: &BuildState, input: &TooltipInput) -> Vec<TooltipLine> {
    let spec = build.spec();
    let node = input.node;
    let mut t = Lines(Vec::new());
    let big = if input.settings.show_flavour_text { 18.0 } else { 16.0 };
    let is_socket = node.node_type() == NodeType::Socket || node.base.contain_jewel_socket;
    if is_socket && node.alloc {
        match &input.jewel {
            Some(jewel) => {
                t.0.push(TooltipLine::Item(jewel.clone()));
                if input.compare_jewel_differs {
                    add_compare_jewel_section(&mut t, input, true);
                }
                if node.distance_to_class_start > 0 {
                    t.sep();
                    t.line(16.0, format!("^7Distance to start: {}", node.distance_to_class_start));
                }
            }
            None => {
                if !add_compare_jewel_section(&mut t, input, false) {
                    add_node_name(&mut t, build, &spec, node, input.settings);
                }
            }
        }
        t.sep();
        t.line(14.0, format!("{}Tip: Right click this socket to go to the items page and choose the jewel for this socket.", ColorCode::Tip.escape()));
        add_global_node_warnings(&mut t, &spec, node);
        t.line(14.0, format!("{}Tip: Hold Shift or Ctrl to hide this tooltip.", ColorCode::Tip.escape()));
        return t.0;
    }
    if node.node_type() == NodeType::Socket && add_compare_jewel_section(&mut t, input, false) {
        t.line(14.0, format!("{}Tip: Hold Shift or Ctrl to hide this tooltip.", ColorCode::Tip.escape()));
        return t.0;
    }
    add_node_name(&mut t, build, &spec, node, input.settings);
    if !node.sd().is_empty() && !node.all_mastery_options {
        t.line(16.0, String::new());
        let env = build.env.as_deref();
        for line in node_mod_lines(&spec, env, node, input.inc_small_passive) {
            if line.unsupported {
                let suffix = if input.settings.not_supported_mod_tooltips { " ^8(Not supported in PoB yet)" } else { "" };
                t.styled(big, format!("{}{}{suffix}", ColorCode::Unsupported.escape(), line.text), Font::FontinSc);
            } else {
                t.styled(big, format!("{}{}", ColorCode::Magic.escape(), line.text), Font::FontinSc);
            }
        }
        for skill in granted_skill_ids(build, node) {
            if let Some(tip) = crate::tabs::skills::node_skill_tooltip(build, input.settings, &skill) {
                t.0.push(TooltipLine::Skill(Box::new(tip.doc())));
            }
        }
    }
    if !node.content.reminder_text.is_empty() {
        t.sep();
        for line in &node.content.reminder_text {
            t.line(14.0, format!("^xA0A080{line}"));
        }
    }
    if let Some(flavour) = node.base.flavour_text.as_ref().filter(|_| input.settings.show_flavour_text) {
        t.sep();
        t.styled(big, format!("{}{flavour}", ColorCode::Unique.escape()), Font::FontinItalic);
    }
    t.sep();
    if input.show_stat_differences {
        stat_differences(&mut t, build, &spec, input);
        t.line(14.0, format!("{}Tip: Press Ctrl+D to disable the display of stat differences.", ColorCode::Tip.escape()));
    } else {
        t.line(14.0, format!("{}Tip: Press Ctrl+D to enable the display of stat differences.", ColorCode::Tip.escape()));
    }
    path_and_cost(&mut t, build, &spec, input);
    add_global_node_warnings(&mut t, &spec, node);
    unlock_requirements(&mut t, &spec, node);
    if node.node_type() == NodeType::Socket {
        t.line(14.0, format!("{}Tip: Hold Shift or Ctrl to hide this tooltip.", ColorCode::Tip.escape()));
    } else {
        t.line(14.0, format!("{}Tip: Hold Ctrl to hide this tooltip.", ColorCode::Tip.escape()));
        t.line(14.0, format!("{}Tip: Press Ctrl+C to copy this node's text.", ColorCode::Tip.escape()));
    }
    t.sep();
    t.line(14.0, format!("{}Shift + Right-Click to add a build note (PoE2 .build export)", ColorCode::Tip.escape()));
    if let Some(note) = spec.node_notes.get(&node.id()).filter(|n| !n.is_empty()) {
        for line in planner_note_lines(14.0, note, "^7Note: ") {
            t.styled(line.size, line.text, line.font);
        }
    }
    t.0
}

/// `NotableDBControl:AddValueTooltip` before its anoint comparison: the name, the stat
/// lines coloured by whether they are supported, then the reminder text.
pub fn notable_value_tooltip(build: &BuildState, settings: &Settings, node: &SpecNode) -> Vec<TooltipLine> {
    let spec = build.spec();
    let mut t = Lines(Vec::new());
    add_node_name(&mut t, build, &spec, node, settings);
    if !node.sd().is_empty() {
        t.line(16.0, String::new());
        for line in node_mod_lines(&spec, build.env.as_deref(), node, 0.0) {
            let text = if line.unsupported {
                let suffix = if settings.not_supported_mod_tooltips { " ^8(Not supported in PoB yet)" } else { "" };
                format!("{}{}{suffix}", ColorCode::Unsupported.escape(), line.text)
            } else {
                format!("{}{}", ColorCode::Magic.escape(), line.text)
            };
            t.line(16.0, text);
        }
    }
    if !node.content.reminder_text.is_empty() {
        t.sep();
        for line in &node.content.reminder_text {
            t.line(14.0, format!("^xA0A080{line}"));
        }
    }
    t.sep();
    t.0
}

/// `addCompareJewelSection`: the compared build's jewel, under a "Compared build:" label
/// when it follows this build's jewel. Returns whether there was one.
fn add_compare_jewel_section(t: &mut Lines, input: &TooltipInput, with_label: bool) -> bool {
    let Some(jewel) = &input.compare_jewel else { return false };
    if with_label {
        t.sep();
        t.line(14.0, format!("{}Compared build:", ColorCode::Dexterity.escape()));
    }
    t.0.push(TooltipLine::Item(jewel.clone()));
    true
}

/// The skills the node's `ExtraSkill` mods grant, from its final mod list when the
/// calculation made one.
fn granted_skill_ids(build: &BuildState, node: &SpecNode) -> Vec<String> {
    let skill_id = |value: &Value| value.get("skillId").as_str().map(str::to_string);
    let final_list = build.env.as_ref().and_then(|env| env.node_final_mod_lists.borrow().get(&node.id()).cloned());
    match final_list {
        Some(list) => list.list(None, &["ExtraSkill"]).iter().filter_map(skill_id).collect(),
        None => node.content.mod_list.iter().filter(|m| m.name == "ExtraSkill").filter_map(|m| skill_id(&m.value)).collect(),
    }
}

/// The tooltip to draw; `oil_image` finds the art of a recipe's oils.
pub fn node_doc(lines: &[TooltipLine], mut oil_image: impl FnMut(&str) -> Option<Image>) -> Doc {
    let mut doc = Doc { max_width: Some(800.0), ..Doc::default() };
    for line in lines {
        match line {
            TooltipLine::Header { kind, recipe } => {
                doc.header = Some(kind.clone());
                doc.recipe = recipe.iter().map(|name| Oil { name: name.clone(), image: oil_image(name) }).collect();
            }
            TooltipLine::Text { size, text, centered, font } => doc.entries.push(Entry::Text(Line { font: *font, centered: *centered, ..Line::new(*size, text.clone()) })),
            TooltipLine::Separator => doc.entries.push(Entry::Separator(10.0)),
            TooltipLine::Skill(skill) => doc.children.push((**skill).clone()),
            TooltipLine::Item(item) => {
                let item = item.doc(800.0);
                doc.header = item.header;
                doc.runic = item.runic;
                doc.influence = item.influence;
                doc.color = item.color;
                doc.entries.extend(item.entries);
                doc.children.extend(item.children);
            }
        }
    }
    doc
}

struct Lines(Vec<TooltipLine>);

impl Lines {
    fn line(&mut self, size: f32, text: String) {
        self.styled(size, text, Font::Var);
    }
    fn styled(&mut self, size: f32, text: String, font: Font) {
        self.0.push(TooltipLine::Text { size, text, centered: false, font });
    }
    fn sep(&mut self) {
        self.0.push(TooltipLine::Separator);
    }
}

/// `AddNodeName`: the header and recipe, the name, then for jewel sockets the attribute
/// thresholds their radius can support and the distance to the class start.
fn add_node_name(t: &mut Lines, build: &BuildState, spec: &PassiveSpec, node: &SpecNode, settings: &Settings) {
    t.0.push(TooltipLine::Header { kind: header_kind(node), recipe: node.base.recipe.clone() });
    let name = if settings.show_flavour_text { format!("^xF8E6CA{}", node.dn()) } else { node.dn().to_string() };
    t.0.push(TooltipLine::Text { size: 24.0, text: name, centered: true, font: Font::Fontin });
    if node.node_type() != NodeType::Socket {
        return;
    }
    let big = if settings.show_flavour_text { 18.0 } else { 16.0 };
    if let Some(in_radius) = node.base.nodes_in_radius(2) {
        let totals = ["Str", "Dex", "Int"].map(|attrib| in_radius.iter().map(|id| final_base_sum(build, spec, *id, attrib)).sum::<f64>());
        for ((total, colour), name) in totals.into_iter().zip([ColorCode::Strength, ColorCode::Dexterity, ColorCode::Intelligence]).zip(["Strength", "Dexterity", "Intelligence"]) {
            if total >= 40.0 {
                t.styled(big, format!("^7Can support {}{name} ^7threshold jewels", colour.escape()), Font::FontinSc);
            }
        }
    }
    if node.alloc && node.distance_to_class_start > 0 {
        t.sep();
        t.line(16.0, format!("^7Distance to start: {}", node.distance_to_class_start));
    }
}

/// The `tooltipHeader` of a node: its kind, ascendancy nodes as `ASCENDANCY`, and the
/// oracle variant for nodes with an unlock constraint.
fn header_kind(node: &SpecNode) -> String {
    let kind = match node.node_type() {
        NodeType::Notable | NodeType::Normal if node.ascendancy_name().is_some() => "ASCENDANCY",
        NodeType::Normal => "PASSIVE",
        NodeType::Notable => "NOTABLE",
        NodeType::Socket => "JEWEL",
        NodeType::Keystone => "KEYSTONE",
        _ => "UNKNOWN",
    };
    if node.base.unlock_constraint.is_some() { format!("ORACLE_{kind}") } else { kind.to_string() }
}

/// `node.finalModList:Sum("BASE", nil, attrib)`; nodes the calculation skipped use their own
/// modifiers, as `CalcsTab:BuildOutput` defaults them.
fn final_base_sum(build: &BuildState, spec: &PassiveSpec, id: NodeId, attrib: &str) -> f64 {
    if let Some(list) = build.env.as_ref().and_then(|env| env.node_final_mod_lists.borrow().get(&id).cloned()) {
        return list.sum(ModType::Base, None, &[attrib]);
    }
    spec.node(id).map_or(0.0, |n| pob_calc::setup::nodes::node_mod_sum(n, ModType::Base, attrib))
}

/// The calculated stat changes from (de)allocating the node and its path.
fn stat_differences(t: &mut Lines, build: &BuildState, spec: &PassiveSpec, input: &TooltipInput) {
    let node = input.node;
    let path: Vec<NodeId> = if node.alloc {
        node.depends.clone()
    } else {
        input.trace_path.map(<[NodeId]>::to_vec).or_else(|| node.path.clone()).unwrap_or_default()
    };
    let granted = build.env.as_ref().is_some_and(|e| e.granted_passives.borrow().contains(&node.id()));
    let (node_over, path_over) = if node.alloc || granted {
        let remove = |ids: &[NodeId]| Override { remove_nodes: ids.iter().copied().collect::<BTreeSet<_>>(), ..Default::default() };
        (remove(&[node.id()]), (path.len() > 1 && !granted).then(|| remove(&path)))
    } else {
        let add = |ids: &[NodeId]| Override { add_nodes: ids.iter().filter_map(|id| spec.node(*id)).map(|n| Rc::new(n.clone())).collect(), ..Default::default() };
        (add(&[node.id()]), (path.len() > 1).then(|| add(&path)))
    };
    let Some(base) = build.compare_base() else { return };
    let ctx = CompareContext {
        player_flags: &build.stats.player.skill_flags,
        minion_flags: build.stats.minion.as_ref().map(|m| &m.skill_flags),
        fmt: &input.settings.number_format,
    };
    let header = if node.alloc {
        "^7Unallocating this node will give you:"
    } else if granted {
        "^7This node is granted by an item. Removing it will give you:"
    } else {
        "^7Allocating this node will give you:"
    };
    let mut count = 0;
    if let Some(output) = build.compare(&node_over) {
        let lines = compare_lines(&ctx, &base, &output, header, None);
        count += lines.len();
        lines.into_iter().for_each(|l| t.line(14.0, l));
    }
    let leap_free = node.intuitive_leap_likes_affecting.is_empty() || node.alloc;
    if let Some(over) = path_over.filter(|_| leap_free)
        && let Some(output) = build.compare(&over)
    {
        let header = if node.alloc {
            "^7Unallocating this node and all nodes depending on it will give you:"
        } else {
            "^7Allocating this node and all nodes leading to it will give you:"
        };
        let lines = compare_lines(&ctx, &base, &output, header, Some(path.len() as f64));
        count += lines.len();
        lines.into_iter().for_each(|l| t.line(14.0, l));
    }
    if count > 0 {
        return;
    }
    if granted {
        t.line(14.0, "^7This node is granted by an item. Removing it will cause no changes".into());
        return;
    }
    // No Intuitive Leap suffix: the Lua condition for it compares a table with 0 and never holds.
    t.line(14.0, format!("^7No changes from {} this node.", if node.alloc { "unallocating" } else { "allocating" }));
}

fn path_and_cost(t: &mut Lines, build: &BuildState, spec: &PassiveSpec, input: &TooltipInput) {
    let node = input.node;
    t.sep();
    if let Some(path) = node.path.as_ref().filter(|p| !p.is_empty()) {
        match input.trace_path.filter(|tp| tp.contains(&node.id())) {
            Some(trace) => {
                t.line(14.0, format!("^7{} nodes in trace path", trace.len()));
            }
            None => {
                let leap = if node.intuitive_leap_likes_affecting.is_empty() { "" } else { " ^8(Can be allocated without pathing to it)" };
                t.line(14.0, format!("^7{} points to node{leap}", node.path_dist));
                if path.len() > 1 {
                    t.line(14.0, "Tip: To reach this node by a different path, hold Shift, then trace the path and click this node".into());
                }
            }
        }
    }
    let level = build.doc.build.character_level.max(1.0) as usize;
    let prices = pob_data::global().misc.get("goldRespecPrices").cloned().unwrap_or_default();
    let mut gold = prices.idx(level).as_num().unwrap_or(0.0);
    if node.ascendancy_name().is_some() {
        gold *= 5.0;
    }
    let fmt = &input.settings.number_format;
    if node.depends.len() > 1 {
        let count = dependent_count(spec, node);
        if count > 0 {
            t.sep();
            t.line(14.0, format!("^7{count} points gained from unallocating these nodes"));
            t.line(14.0, format!("^xFFD700{} Gold ^7required to unallocate these nodes", gold_text(count as f64 * gold, fmt)));
        }
    } else if node.alloc {
        t.line(14.0, format!("^xFFD700{} Gold ^7required to unallocate this node", gold_text(node.depends.len() as f64 * gold, fmt)));
    }
}

/// Dependent nodes, minus those held by an unlock constraint that unallocating releases anyway.
fn dependent_count(spec: &PassiveSpec, node: &SpecNode) -> usize {
    let mut count = node.depends.len();
    for dep in node.depends.iter().filter_map(|id| spec.node(*id)) {
        let Some(constraint) = &dep.base.unlock_constraint else { continue };
        for req in &constraint.nodes {
            let req_node = spec.node(*req);
            if (*req == node.id() && !dep.alloc) || req_node.is_some_and(|r| !r.alloc) {
                count -= 1;
                break;
            }
        }
    }
    count
}

fn gold_text(value: f64, fmt: &NumberFormat) -> String {
    format_num_sep(&Value::Num(value).to_lua_string(), fmt)
}

/// `AddGlobalNodeWarningsToTooltip`.
fn add_global_node_warnings(t: &mut Lines, spec: &PassiveSpec, node: &SpecNode) {
    let global = matches!(node.node_type(), NodeType::Keystone | NodeType::Socket) || node.base.contain_jewel_socket;
    if !global {
        return;
    }
    let kind = if node.node_type() == NodeType::Keystone { "keystones" } else { "jewel sockets" };
    let mode = spec.alloc_mode;
    let (warning, tip) = if !node.alloc && node.path.is_some() {
        if mode > 0 {
            (format!("Cannot allocate {kind} while weapon set {mode} is selected"), format!("Tip: Switch to main tree (Alt+scroll) to allocate {kind}"))
        } else if is_connected_to_weapon_set_nodes(spec, node) {
            (format!("Cannot allocate {kind} - connected to weapon set nodes"), "Tip: Deallocate weapon set nodes in the connection path to allow allocation".into())
        } else {
            return;
        }
    } else if node.alloc && node.alloc_mode == 0 && mode > 0 {
        (format!("Cannot deallocate global {kind} from weapon set {mode}"), format!("Tip: Switch to main tree (Alt+scroll) to deallocate {kind}"))
    } else {
        return;
    };
    t.sep();
    t.line(14.0, format!("{}{warning}", ColorCode::Warning.escape()));
    t.line(14.0, format!("{}{tip}", ColorCode::Tip.escape()));
}

fn unlock_requirements(t: &mut Lines, spec: &PassiveSpec, node: &SpecNode) {
    let Some(constraint) = &node.base.unlock_constraint else { return };
    let missing: Vec<&SpecNode> = constraint.nodes.iter().filter_map(|id| spec.node(*id)).filter(|n| !n.alloc).collect();
    if missing.is_empty() {
        return;
    }
    t.sep();
    for req in missing {
        t.line(14.0, format!("{}Requires allocation of node: {}", ColorCode::Warning.escape(), req.dn()));
    }
    t.sep();
}
