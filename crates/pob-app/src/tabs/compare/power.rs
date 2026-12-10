//! `CompareTab:ComparePowerBuilder`: what each difference of the compared build would do to
//! the open build. Tree nodes and items are measured with the open build's calculator;
//! socket groups, support gems and config options by recalculating an edited copy of its
//! document. Worked through a few entries per frame, as the Lua coroutine does.

use std::rc::Rc;
use std::time::{Duration, Instant};

use pob_build::BuildDocument;
use pob_build::config::{ConfigOption, config_options};
use pob_build::skills::{GemInstance, SocketGroup};
use pob_calc::calcs::{MiscCalculator, wipe_global_cache};
use pob_calc::model::Override;
use pob_core::lua_format::lua_format;
use pob_core::{Table, Value};
use pob_items::{Item, ItemContext};
use pob_tree::{NodeId, NodeType};

use super::config_values::{format_config_value, normalize};
use super::items::slots::{has_ring3, socket_label};
use crate::build::state::{BuildState, guarded, snapshot};
use crate::format::{ColorCode, NumberFormat, color_code, format_num_sep, plain_text};
use crate::tabs::tree::power::{PowerStat, StatFormat, add_nodes, calculate_power_stat, get_from_output};

/// Node ids from here on belong to cluster jewel subgraphs.
const CLUSTER_NODE_OFFSET: NodeId = 65536;
const ITEM_SLOTS: [&str; 15] = ["Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1", "Ring 2", "Belt", "Flask 1", "Flask 2", "Charm 1", "Charm 2", "Charm 3"];
/// `colorCodes.FRACTURED`.
const CONFIG_COLOR: &str = "^xA29160";
const FRAME_BUDGET: Duration = Duration::from_millis(40);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Categories {
    pub tree: bool,
    pub items: bool,
    pub skill_gems: bool,
    pub support_gems: bool,
    pub config: bool,
}

impl Default for Categories {
    fn default() -> Self {
        Self { tree: true, items: true, skill_gems: true, support_gems: true, config: true }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompareRow {
    pub category: &'static str,
    pub category_color: String,
    pub name_color: String,
    pub name: String,
    pub node_id: Option<NodeId>,
    /// The raw text of a compared item, for its tooltip.
    pub item_raw: Option<String>,
    /// Scaled like the displayed value (percentages ×100).
    pub impact: f64,
    pub impact_str: String,
    pub combined_impact_str: String,
    pub path_dist: Option<u32>,
    pub per_point: Option<f64>,
    pub per_point_str: Option<String>,
}

/// One compared item: slot, raw text, name and rarity.
#[derive(Clone)]
struct CompareItem {
    slot: String,
    label: String,
    raw: String,
    name: String,
    rarity: String,
}

enum Work {
    Node(NodeId),
    Item(CompareItem),
    /// A tree jewel whose socket the open build hasn't allocated: tried in every socket.
    Jewel(CompareItem),
    Group(SocketGroup),
    Support(GemInstance),
    Config(&'static ConfigOption),
}

pub struct ComparePowerJob {
    pub stat: PowerStat,
    pub categories: Categories,
    pub revisions: (u64, u64),
    misc: Option<MiscCalculator>,
    base: Table,
    base_stat: f64,
    format: StatFormat,
    primary_text: String,
    compare_doc: BuildDocument,
    work: Vec<Work>,
    cursor: usize,
    pub results: Vec<CompareRow>,
    pub done: bool,
}

impl ComparePowerJob {
    pub fn new(primary: &mut BuildState, compare: &mut BuildState, stat: &PowerStat, categories: Categories) -> Self {
        primary.sync_spec_to_doc();
        compare.sync_spec_to_doc();
        let calc = primary.calc.clone();
        let misc = guarded(|| MiscCalculator::new(&calc)).ok();
        let base = misc.as_ref().map(|m| snapshot(&m.base_output.borrow())).unwrap_or_default();
        let compare_doc = BuildDocument::load(&compare.doc.save()).unwrap_or_else(|_| BuildDocument::new());
        let work = work_list(primary, compare, &compare_doc, categories);
        let done = work.is_empty() || misc.is_none();
        Self {
            stat: stat.clone(),
            categories,
            revisions: (primary.revision, compare.revision),
            base_stat: get_from_output(&base, stat, false),
            misc,
            base,
            format: StatFormat::for_stat(stat.stat().unwrap_or_default()),
            primary_text: primary.doc.save(),
            compare_doc,
            work,
            cursor: 0,
            results: Vec::new(),
            done,
        }
    }

    pub fn percent(&self) -> usize {
        if self.work.is_empty() { 100 } else { self.cursor * 100 / self.work.len() }
    }

    /// Measures entries until `budget` runs out; returns whether the job finished.
    pub fn step(&mut self, primary: &BuildState, num: &NumberFormat, budget: Duration) -> bool {
        let start = Instant::now();
        while !self.done && self.cursor < self.work.len() {
            if let Some(row) = self.measure(self.cursor, primary, num) {
                self.results.push(row);
            }
            self.cursor += 1;
            if start.elapsed() > budget {
                break;
            }
        }
        self.done |= self.cursor >= self.work.len();
        self.done
    }

    pub fn step_frame(&mut self, primary: &BuildState, num: &NumberFormat) -> bool {
        self.step(primary, num, FRAME_BUDGET)
    }

    fn measure(&self, index: usize, primary: &BuildState, num: &NumberFormat) -> Option<CompareRow> {
        match &self.work[index] {
            Work::Node(id) => self.node(*id, primary, num),
            Work::Item(item) => {
                let output = self.calc(&Override { rep_slot_name: Some(item.slot.clone()), rep_item: Some(rep_item(&item.raw)), ..Default::default() });
                self.item_row(item, &item.label, self.impact(&output), num)
            }
            Work::Jewel(item) => self.best_socket(item, primary, num),
            Work::Group(group) => {
                let output = self.edited(|doc| doc.skills.active_mut().socket_groups.push(group.clone()))?;
                let label = group_label(group);
                self.row("Skill gem", ColorCode::Gem.escape(), ColorCode::Gem.escape(), label, self.impact(&output), num)
            }
            Work::Support(gem) => {
                let main = primary.main_socket_group();
                let output = self.edited(|doc| {
                    if let Some(g) = doc.skills.active_mut().socket_groups.get_mut(main.saturating_sub(1)) {
                        g.gem_list.push(gem.clone());
                    }
                })?;
                let name = gem_name(gem);
                self.row("Support gem", ColorCode::Gem.escape(), ColorCode::Gem.escape(), name, self.impact(&output), num)
            }
            Work::Config(option) => self.config(option, num),
        }
    }

    fn calc(&self, over: &Override) -> Table {
        let Some(misc) = &self.misc else { return Table::new() };
        let full_dps = self.stat.stat() == Some("FullDPS");
        guarded(|| snapshot(&misc.calc(over, Some(full_dps)).borrow())).unwrap_or_default()
    }

    fn impact(&self, output: &Table) -> f64 {
        calculate_power_stat(&self.stat, output, &self.base)
    }

    /// The base output of the open build's document after `edit`.
    fn edited(&self, edit: impl FnOnce(&mut BuildDocument)) -> Option<Table> {
        let mut doc = BuildDocument::load(&self.primary_text).ok()?;
        edit(&mut doc);
        doc.build_config_mod_list(None);
        let text = doc.save();
        wipe_global_cache();
        let output = guarded(|| {
            let calc = pob_engine::load_build(&text).ok()?;
            let misc = MiscCalculator::new(&calc);
            Some(snapshot(&misc.base_output.borrow()))
        });
        wipe_global_cache();
        output.ok().flatten()
    }

    fn node(&self, id: NodeId, primary: &BuildState, num: &NumberFormat) -> Option<CompareRow> {
        let spec = primary.spec();
        let node = spec.node(id)?;
        let output = self.calc(&add_nodes(&spec, &[id]));
        let impact = self.impact(&output);
        let mut dist = node.path_dist;
        if dist == 0 {
            dist = node.path.as_ref().map_or(0, |p| p.len() as u32).max(1);
        }
        let per_point = impact / f64::from(dist);
        let mut row = self.row("Tree", "^7", "^7", node.dn().to_string(), impact, num)?;
        row.node_id = Some(id);
        row.path_dist = Some(dist);
        row.per_point = Some(per_point * self.format.scale);
        row.per_point_str = Some(self.format_impact(per_point, num).0);
        Some(row)
    }

    fn best_socket(&self, item: &CompareItem, primary: &BuildState, num: &NumberFormat) -> Option<CompareRow> {
        let spec = primary.spec();
        let mut best: Option<f64> = None;
        for slot in primary.calc.items_tab.ordered_slots.iter() {
            let Some(node) = slot.node_id.and_then(|id| spec.node(id)) else { continue };
            let mut over = Override { rep_slot_name: Some(slot.slot_name.clone()), rep_item: Some(rep_item(&item.raw)), ..Default::default() };
            if !node.alloc {
                over.add_nodes = vec![Rc::new(node.clone())];
            }
            let impact = self.impact(&self.calc(&over));
            if best.is_none_or(|b| impact > b) {
                best = Some(impact);
            }
        }
        self.item_row(item, &format!("{} (best socket)", item.label), best?, num)
    }

    fn item_row(&self, item: &CompareItem, label: &str, impact: f64, num: &NumberFormat) -> Option<CompareRow> {
        let color = color_code(&item.rarity).unwrap_or(ColorCode::Normal.escape());
        let mut row = self.row("Item", color, color, format!("{}, {label}", item.name), impact, num)?;
        row.item_raw = Some(item.raw.clone());
        Some(row)
    }

    fn config(&self, option: &'static ConfigOption, num: &NumberFormat) -> Option<CompareRow> {
        let var = option.var.as_deref()?;
        let compare_value = self.compare_doc.config.input(var).cloned();
        let primary_doc = BuildDocument::load(&self.primary_text).ok()?;
        let primary_value = primary_doc.config.input(var).cloned();
        let output = self.edited(|doc| doc.config.set_input(var, compare_value.clone()))?;
        let label = option.label.clone().unwrap_or_else(|| var.to_string());
        let label = label.strip_suffix(':').unwrap_or(&label);
        let from = plain_text(&format_config_value(option, primary_value.as_ref()));
        let to = plain_text(&format_config_value(option, compare_value.as_ref()));
        self.row("Config", CONFIG_COLOR, "^7", format!("{label}  ({from} -> {to})"), self.impact(&output), num)
    }

    /// A result row, or `None` when the impact rounds to zero at the display precision.
    fn row(&self, category: &'static str, category_color: &str, name_color: &str, name: String, impact: f64, num: &NumberFormat) -> Option<CompareRow> {
        let (impact_str, display, combined, zero) = self.format_impact(impact, num);
        if zero {
            return None;
        }
        Some(CompareRow {
            category,
            category_color: category_color.to_string(),
            name_color: name_color.to_string(),
            name,
            node_id: None,
            item_raw: None,
            impact: display,
            impact_str,
            combined_impact_str: combined,
            path_dist: None,
            per_point: None,
            per_point_str: None,
        })
    }

    /// `formatImpact`: (coloured value, scaled value, value with percentage, rounds to zero).
    fn format_impact(&self, impact: f64, num: &NumberFormat) -> (String, f64, String, bool) {
        let display = impact * self.format.scale;
        let raw = lua_format(&format!("%{}", self.format.fmt), &[Value::Num(display)]).unwrap_or_default();
        let zero = raw.trim().parse::<f64>().is_ok_and(|v| v == 0.0);
        let lower = self.format.lower_is_better;
        let positive = (display > 0.0 && !lower) || (display < 0.0 && lower);
        let negative = (display < 0.0 && !lower) || (display > 0.0 && lower);
        let color = if positive {
            ColorCode::Positive.escape()
        } else if negative {
            ColorCode::Negative.escape()
        } else {
            "^7"
        };
        let sign = if display > 0.0 { "+" } else { "" };
        let text = format!("{color}{sign}{}", format_num_sep(&raw, num));
        let percent = if self.base_stat != 0.0 { impact / self.base_stat.abs() * 100.0 } else { 0.0 };
        let combined = if percent != 0.0 {
            format!("{text} ^7({color}{}^7)", lua_format("%+.1f%%", &[Value::Num(percent)]).unwrap_or_default())
        } else {
            text.clone()
        };
        (text, display, combined, zero)
    }
}

fn work_list(primary: &BuildState, compare: &BuildState, compare_doc: &BuildDocument, categories: Categories) -> Vec<Work> {
    let mut work = Vec::new();
    if categories.tree {
        let (pspec, cspec) = (primary.spec(), compare.spec());
        for node in cspec.nodes.values().filter(|n| n.alloc && n.id() < CLUSTER_NODE_OFFSET) {
            let Some(p) = pspec.node(node.id()) else { continue };
            if p.alloc || !matches!(p.node_type(), NodeType::Normal | NodeType::Notable | NodeType::Keystone) || p.ascendancy_name().is_some() || p.content.mod_key.is_empty() {
                continue;
            }
            work.push(Work::Node(node.id()));
        }
    }
    if categories.items {
        let ring3 = has_ring3(primary) || has_ring3(compare);
        for slot in ITEM_SLOTS.iter().take(9).chain(ring3.then_some(&"Ring 3")).chain(ITEM_SLOTS.iter().skip(9)) {
            let Some(c) = compare.calc.items_tab.slot_item(slot) else { continue };
            if primary.calc.items_tab.slot_item(slot).is_some_and(|p| p.name == c.name) {
                continue;
            }
            work.push(Work::Item(CompareItem { slot: slot.to_string(), label: slot.to_string(), raw: c.raw.clone(), name: c.name.clone(), rarity: c.rarity.clone() }));
        }
        work.extend(jewel_work(primary, compare));
    }
    if categories.skill_gems {
        let have: std::collections::HashSet<String> = primary.doc.skills.active().socket_groups.iter().map(group_signature).collect();
        for group in &compare_doc.skills.active().socket_groups {
            let sig = group_signature(group);
            if !sig.is_empty() && !have.contains(&sig) {
                work.push(Work::Group(group.clone()));
            }
        }
    }
    if categories.support_gems {
        let groups = |b: &BuildState| b.doc.skills.active().socket_groups.get(b.main_socket_group().saturating_sub(1)).cloned();
        let main_group = compare_doc.skills.active().socket_groups.get(compare.main_socket_group().saturating_sub(1));
        if let (Some(c), Some(p)) = (main_group, groups(primary)) {
            let have: std::collections::HashSet<String> = p.gem_list.iter().filter(|g| is_support(g)).map(gem_name).collect();
            for gem in c.gem_list.iter().filter(|g| is_support(g) && !have.contains(&gem_name(g))) {
                work.push(Work::Support(gem.clone()));
            }
        }
    }
    if categories.config {
        for option in config_options().iter().filter(|o| o.apply.is_some() && o.kind != Some(pob_build::config::OptionKind::Text)) {
            let Some(var) = option.var.as_deref() else { continue };
            if normalize(option, primary.doc.config.input(var)) != normalize(option, compare_doc.config.input(var)) {
                work.push(Work::Config(option));
            }
        }
    }
    work
}

/// `GetJewelComparisonSlots` entries holding a compared jewel the open build lacks.
fn jewel_work(primary: &BuildState, compare: &BuildState) -> Vec<Work> {
    let (pspec, cspec) = (primary.spec(), compare.spec());
    let mut sockets: Vec<NodeId> = pspec.jewels.keys().chain(cspec.jewels.keys()).copied().collect();
    sockets.sort_unstable();
    sockets.dedup();
    let mut work = Vec::new();
    for socket in sockets {
        let item_of = |b: &BuildState, spec: &pob_tree::PassiveSpec| spec.jewels.get(&socket).and_then(|id| b.calc.items_tab.item(i64::from(*id)));
        let Some(c) = item_of(compare, &cspec) else { continue };
        if item_of(primary, &pspec).is_some_and(|p| p.name == c.name) {
            continue;
        }
        let slot = format!("Jewel {socket}");
        let label = socket_label(&pspec, socket).or_else(|| socket_label(&cspec, socket)).unwrap_or_else(|| slot.clone());
        let item = CompareItem { slot, label, raw: c.raw.clone(), name: c.name.clone(), rarity: c.rarity.clone() };
        work.push(if pspec.node(socket).is_some_and(|n| n.alloc) { Work::Item(item) } else { Work::Jewel(item) });
    }
    work
}

fn rep_item(raw: &str) -> pob_calc::model::ItemRef {
    let ctx = ItemContext::new(&pob_engine::parse_item_line);
    let mut item = Item::new(&ctx, raw, None, false);
    item.normalise_quality(&ctx);
    item.build_mod_list(&ctx);
    Rc::new(pob_engine::items::calc_item(&ctx, &item))
}

/// `GetSocketGroupSignature`: the sorted gem names.
pub fn group_signature(group: &SocketGroup) -> String {
    let mut names: Vec<String> = group.gem_list.iter().map(gem_name).filter(|n| !n.is_empty()).collect();
    names.sort();
    names.join("+")
}

/// `GetSocketGroupLabel`: the active skills of the group, or all gems.
pub fn group_label(group: &SocketGroup) -> String {
    let actives: Vec<String> = group.gem_list.iter().filter(|g| !is_support(g)).map(gem_name).filter(|n| !n.is_empty()).collect();
    let names = if actives.is_empty() { group.gem_list.iter().map(gem_name).filter(|n| !n.is_empty()).collect() } else { actives };
    if names.is_empty() { "(empty group)".into() } else { names.join(" + ") }
}

/// `gem.grantedEffect.name or gem.nameSpec`: only gemless skills carry their own effect.
pub fn gem_name(gem: &GemInstance) -> String {
    gem.granted_effect.as_deref().and_then(|id| pob_data::global().skill(id)).map_or_else(|| gem.name_spec.clone(), |e| e.name.clone())
}

/// `GetGemGrantedEffect(gem).support`.
pub fn is_support(gem: &GemInstance) -> bool {
    let data = pob_data::global();
    let effect = gem.gem_data.as_deref().and_then(|id| data.gems.get(id)).and_then(|g| data.gem_effect(g)).or_else(|| gem.granted_effect.as_deref().and_then(|id| data.skill(id)));
    effect.is_some_and(|e| e.support)
}
