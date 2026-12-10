//! The passive tree viewport (`Classes/PassiveTreeView.lua`): pan/zoom, hover, allocation
//! clicks and the per-frame hover state the painter uses.

use std::collections::HashSet;

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Response, Sense, Ui, Vec2, pos2};
use pob_tree::{NodeId, NodeType, PassiveSpec, SpecNode};

use super::TreeResources;
use super::overlay::item_raw;
use super::paint::{self, Overlays};
use super::search::{node_matches, prep_search};
use super::node_mods::inc_small_passive_skill_effect;
use super::tooltip::{TooltipInput, TooltipLine, node_tooltip};
use crate::build::state::BuildState;
use crate::settings::Settings;
use crate::tabs::item_tips::ItemTips;
use crate::tabs::items::tooltip::Tooltip as ItemTooltip;
use crate::widgets::note_edit::{NoteEditor, NoteOutcome};

/// Unseen Path: hovering it previews the nodes it unlocks.
pub const UNSEEN_PATH: NodeId = 5571;

pub struct TreeView {
    pub zoom_level: f64,
    pub zoom_x: f32,
    pub zoom_y: f32,
    pub search: String,
    pub show_stat_differences: bool,
    search_cache: Option<(String, u64)>,
    pub search_hits: HashSet<NodeId>,
    pub trace_path: Vec<NodeId>,
    pub trace_mode: bool,
    tooltip_cache: Option<(TooltipKey, Vec<TooltipLine>)>,
    /// Attribute node waiting for the "Choose Attribute" popup, and the allocation mode to
    /// allocate it with.
    pub attribute_popup: Option<(NodeId, u8)>,
    /// Cross-class ascendancy click waiting for confirmation: class, ascendancy, node.
    pub class_confirm: Option<(u32, usize, NodeId)>,
    pub hovered: Option<NodeId>,
    pub show_heat_map: bool,
    /// The socketed jewels' tooltips.
    item_tips: ItemTips,
    /// An allocated socket was right-clicked: the build screen opens the Items tab.
    pub open_items: Option<NodeId>,
    /// The compared build's jewel tooltips, for socket tooltips.
    compare_item_tips: ItemTips,
    /// The note editor of a Shift+right-clicked node.
    note_edit: Option<(NodeId, NoteEditor)>,
}

#[derive(Clone, PartialEq)]
struct TooltipKey {
    node: NodeId,
    revision: u64,
    show_diff: bool,
    trace: Vec<NodeId>,
    alloc_mode: u8,
    /// The compared socket's jewel text and the compared build's revision.
    compare_jewel: Option<(String, u64)>,
}

/// Tree-to-screen mapping for one frame.
#[derive(Clone, Copy)]
pub struct Transform {
    pub scale: f32,
    pub offset: Vec2,
}

impl Transform {
    pub fn to_screen(self, x: f32, y: f32) -> Pos2 {
        pos2(x * self.scale + self.offset.x, y * self.scale + self.offset.y)
    }

    pub fn to_tree(self, p: Pos2) -> Pos2 {
        pos2((p.x - self.offset.x) / self.scale, (p.y - self.offset.y) / self.scale)
    }
}

/// Everything the painter needs to know about the pointer this frame.
pub struct Hover {
    pub node: Option<NodeId>,
    pub path: Option<HashSet<NodeId>>,
    pub dep: Option<HashSet<NodeId>>,
    pub trace_mode: bool,
    pub trace_end: Option<NodeId>,
    pub trace: Vec<NodeId>,
}

impl Default for TreeView {
    fn default() -> Self {
        Self {
            zoom_level: 3.0,
            zoom_x: 0.0,
            zoom_y: 0.0,
            search: String::new(),
            show_stat_differences: true,
            search_cache: None,
            search_hits: HashSet::new(),
            trace_path: Vec::new(),
            trace_mode: false,
            tooltip_cache: None,
            attribute_popup: None,
            class_confirm: None,
            hovered: None,
            show_heat_map: false,
            item_tips: ItemTips::default(),
            open_items: None,
            compare_item_tips: ItemTips::default(),
            note_edit: None,
        }
    }
}

impl TreeView {
    pub fn zoom(&self) -> f32 {
        1.2f32.powf(self.zoom_level as f32)
    }

    pub fn show(&mut self, ui: &mut Ui, rect: Rect, build: &mut BuildState, res: &mut TreeResources, settings: &Settings, overlays: &Overlays) {
        let response = ui.interact(rect, ui.scope_id().with("passive_tree"), Sense::click_and_drag());
        let typing = ui.ctx().text_edit_focused();
        self.handle_input(ui, &response, rect, build, typing);
        let transform = self.transform(rect, build);
        let hover = self.hover_state(ui, &response, transform, build, res);
        self.hovered = hover.node;
        if !typing {
            self.handle_click(ui, &response, &hover, build);
        }
        self.refresh_search(build);
        let tooltip = self.tooltip(ui, &hover, build, settings, overlays);
        paint::paint(ui, rect, transform, &hover, self, build, res, settings, tooltip, overlays);
        self.note_popup(ui.ctx(), build);
    }

    fn handle_input(&mut self, ui: &Ui, response: &Response, rect: Rect, build: &mut BuildState, typing: bool) {
        let pointer = response.hover_pos();
        if pointer.is_some() {
            let wheel: Vec<(f32, Modifiers)> = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        Event::MouseWheel { delta, modifiers, .. } => Some((if delta.y != 0.0 { delta.y } else { delta.x }, *modifiers)),
                        _ => None,
                    })
                    .collect()
            });
            for (delta, modifiers) in wheel.into_iter().filter(|(d, _)| *d != 0.0) {
                if modifiers.alt {
                    let mode = build.spec().alloc_mode as i32 + if delta > 0.0 { 1 } else { -1 };
                    build.spec_mut().alloc_mode = mode.clamp(0, 2) as u8;
                    continue;
                }
                let step = if modifiers.shift { 3.0 } else { 1.0 };
                self.zoom_by(if delta > 0.0 { step } else { -step }, rect, pointer);
            }
        }
        if response.dragged_by(PointerButton::Primary) {
            let d = response.drag_delta();
            self.zoom_x += d.x;
            self.zoom_y += d.y;
        }
        if !typing {
            let shift = ui.input(|i| i.modifiers.shift);
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::PageUp) || i.consume_key(Modifiers::SHIFT, Key::PageUp)) {
                self.zoom_by(if shift { 3.0 } else { 1.0 }, rect, pointer);
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::PageDown) || i.consume_key(Modifiers::SHIFT, Key::PageDown)) {
                self.zoom_by(if shift { -3.0 } else { -1.0 }, rect, pointer);
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::D)) {
                self.show_stat_differences = !self.show_stat_differences;
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::P)) {
                self.show_heat_map = !self.show_heat_map;
            }
        }
        let clamp = self.zoom() * 2.0 / 3.0;
        self.zoom_x = self.zoom_x.clamp(-rect.width() * clamp, rect.width() * clamp);
        self.zoom_y = self.zoom_y.clamp(-rect.height() * clamp, rect.height() * clamp);
    }

    /// `PassiveTreeViewClass:Zoom`: keeps the tree point under the cursor in place.
    pub fn zoom_by(&mut self, level: f64, rect: Rect, cursor: Option<Pos2>) {
        let old = self.zoom();
        self.zoom_level = (self.zoom_level + level).clamp(0.0, 20.0);
        let factor = self.zoom() / old;
        let cursor = cursor.unwrap_or(rect.center());
        let rel = cursor - rect.center();
        self.zoom_x = rel.x + (self.zoom_x - rel.x) * factor;
        self.zoom_y = rel.y + (self.zoom_y - rel.y) * factor;
    }

    /// `PassiveTreeViewClass:Focus`.
    pub fn focus(&mut self, x: f32, y: f32, rect: Rect, build: &BuildState) {
        self.zoom_level = 20.0;
        let scale = rect.width().min(rect.height()) / build.spec().tree.size as f32 * self.zoom();
        self.zoom_x = -x * scale;
        self.zoom_y = -y * scale;
    }

    fn transform(&self, rect: Rect, build: &BuildState) -> Transform {
        let scale = rect.width().min(rect.height()) / build.spec().tree.size as f32 * self.zoom();
        Transform { scale, offset: Vec2::new(self.zoom_x, self.zoom_y) + rect.center().to_vec2() }
    }

    fn hover_state(&mut self, ui: &Ui, response: &Response, t: Transform, build: &BuildState, res: &TreeResources) -> Hover {
        self.trace_mode = ui.input(|i| i.modifiers.shift && !i.modifiers.command);
        if !self.trace_mode {
            self.trace_path.clear();
        }
        let spec = build.spec();
        let mut node = response.hover_pos().and_then(|p| find_hover_node(&spec, res, t.to_tree(p)));
        let mut hover = Hover { node: None, path: None, dep: None, trace_mode: self.trace_mode, trace_end: None, trace: Vec::new() };
        if self.trace_mode {
            if let Some(n) = node.and_then(|id| spec.node(id)) {
                node = self.extend_trace(n);
            }
            hover.path = Some(self.trace_path.iter().copied().collect());
            hover.trace_end = self.trace_path.last().copied();
            hover.trace = self.trace_path.clone();
        } else if let Some(n) = node.and_then(|id| spec.node(id)).filter(|n| n.path.is_some()) {
            let mut path = HashSet::new();
            if n.intuitive_leap_likes_affecting.is_empty() {
                let effective = if n.alloc {
                    n.path.clone().map(|nodes| (nodes, None))
                } else {
                    spec.get_effective_allocation_path(n.id(), None).map(|p| (p.nodes, p.root))
                };
                if let Some((nodes, root)) = effective {
                    path.extend(nodes);
                    path.extend(root);
                }
            }
            hover.path = Some(path);
            hover.dep = Some(n.depends.iter().copied().collect());
        }
        hover.node = node;
        hover
    }

    /// Path tracing (Shift held): starts with the hovered node's path, then extends one
    /// linked node at a time. Returns the hover node, cleared when it can't extend the trace.
    fn extend_trace(&mut self, n: &SpecNode) -> Option<NodeId> {
        let path = n.path.as_ref()?;
        let Some(&last) = self.trace_path.last() else {
            self.trace_path = path.iter().rev().copied().collect();
            return Some(n.id());
        };
        if n.id() == last {
            return Some(n.id());
        }
        if !n.linked.contains(&last) {
            return None;
        }
        self.trace_path.retain(|id| *id != n.id());
        self.trace_path.push(n.id());
        Some(n.id())
    }

    fn handle_click(&mut self, ui: &Ui, response: &Response, hover: &Hover, build: &mut BuildState) {
        let left = response.clicked_by(PointerButton::Primary);
        let right = response.clicked_by(PointerButton::Secondary);
        if !left && !right {
            return;
        }
        let shift = ui.input(|i| i.modifiers.shift);
        // Ctrl + Shift + LMB/RMB allocates into weapon set 1 / 2 as a left click.
        let mut click_alloc_mode = None;
        if ui.input(|i| i.modifiers.command) {
            if !shift {
                self.zoom_by(if right { -2.0 } else { 2.0 }, response.rect, response.hover_pos());
                return;
            }
            click_alloc_mode = Some(if right { 2 } else { 1 });
        }
        let Some(id) = hover.node else { return };
        if click_alloc_mode.is_none() && right && shift {
            self.open_note(id, build);
            return;
        }
        let hotkey = attribute_hotkey(ui);
        // Ascendancy nodes are always global.
        let prev_alloc_mode = build.spec().alloc_mode;
        if let Some(mode) = click_alloc_mode.filter(|_| build.spec().node(id).is_some_and(|n| n.ascendancy_name().is_none())) {
            build.spec_mut().alloc_mode = mode;
        }
        if left || click_alloc_mode.is_some() {
            self.left_click(id, hotkey, build);
        } else {
            self.right_click(id, hotkey, build);
        }
        build.spec_mut().alloc_mode = prev_alloc_mode;
    }

    fn left_click(&mut self, id: NodeId, hotkey: Option<usize>, build: &mut BuildState) {
        let Some(node) = build.spec().node(id).cloned() else { return };
        if node.alloc && !blocks_global_dealloc(&build.spec(), &node) {
            build.push_undo();
            {
                let mut spec = build.spec_mut();
                match (node.base.is_attribute, hotkey) {
                    (true, Some(index)) => {
                        spec.attribute_index = Some(index);
                        spec.switch_attribute_node(id, index);
                        spec.build_all_depends_and_paths();
                    }
                    (true, None) => {
                        spec.hash_overrides.remove(&id);
                        spec.dealloc_node(id);
                    }
                    _ => spec.dealloc_node(id),
                }
            }
            build.modified();
            return;
        }
        if node.alloc {
            return;
        }
        if node.ascendancy_name().is_some() && !self.switch_ascendancy(&node, build) {
            return;
        }
        let Some(node) = build.spec().node(id).cloned() else { return };
        if node.path.is_none() || blocks_global_alloc(&build.spec(), &node) {
            return;
        }
        if node.base.is_attribute && hotkey.is_none() {
            self.attribute_popup = Some((id, build.spec().alloc_mode));
            return;
        }
        build.push_undo();
        {
            let mut spec = build.spec_mut();
            if let Some(index) = hotkey {
                spec.attribute_index = Some(index);
                if node.base.is_attribute {
                    spec.switch_attribute_node(id, index);
                }
            }
            let trace = self.trace_path.last().filter(|last| **last == id).map(|_| self.trace_path.clone());
            spec.alloc_node(id, trace.as_deref());
        }
        build.modified();
    }

    /// Clicking a node of another ascendancy switches to it; returns whether to go on and
    /// allocate the node.
    fn switch_ascendancy(&mut self, node: &SpecNode, build: &mut BuildState) -> bool {
        let target = node.ascendancy_name().unwrap_or_default().to_string();
        let (tree, class_id, ascend_id, base_name) = {
            let spec = build.spec();
            let base = spec.cur_ascend_class_base_name.clone().unwrap_or_else(|| spec.cur_ascend_class_name.clone());
            (spec.tree.clone(), spec.cur_class_id, spec.cur_ascend_class_id.unwrap_or(0), base)
        };
        if ascend_id != 0 && target == base_name {
            return true;
        }
        let ascend_index = |c: &pob_tree::tree::TreeClass| c.ascendancies.iter().position(|a| a.id.as_deref() == Some(target.as_str()));
        if let Some(i) = class_id.and_then(|c| tree.class(c)).and_then(ascend_index) {
            build.push_undo();
            build.spec_mut().select_ascend_class(i);
            build.modified();
            return true;
        }
        let Some((target_class, i)) = tree.classes.iter().find_map(|(id, c)| ascend_index(c).map(|i| (*id, i))) else { return true };
        let used = build.spec().count_alloc_nodes().used;
        if used == 0 || build.spec_mut().is_class_connected(target_class) {
            change_class_and_ascendancy(build, target_class, i, node.id());
        } else {
            self.class_confirm = Some((target_class, i, node.id()));
        }
        false
    }

    fn right_click(&mut self, id: NodeId, hotkey: Option<usize>, build: &mut BuildState) {
        let Some(node) = build.spec().node(id).cloned() else { return };
        if node.alloc && (node.node_type() == NodeType::Socket || node.base.contain_jewel_socket) {
            self.open_items = Some(id);
            return;
        }
        build.push_undo();
        {
            let mut spec = build.spec_mut();
            if let Some(index) = hotkey {
                spec.attribute_index = Some(index);
                if node.base.is_attribute {
                    spec.switch_attribute_node(id, index);
                }
            } else if node.base.is_attribute {
                let index = match node.dn() {
                    "Intelligence" => Some(1),
                    "Dexterity" => Some(3),
                    "Strength" => Some(2),
                    _ => spec.attribute_index,
                };
                spec.attribute_index = index;
                spec.switch_attribute_node(id, index.unwrap_or(1));
            }
            let trace = self.trace_path.last().filter(|last| **last == id).map(|_| self.trace_path.clone());
            spec.alloc_node(id, trace.as_deref());
        }
        build.modified();
    }

    fn refresh_search(&mut self, build: &BuildState) {
        let key = (self.search.clone(), build.revision);
        if self.search_cache.as_ref() == Some(&key) {
            return;
        }
        self.search_cache = Some(key);
        let words = prep_search(&self.search);
        let spec = build.spec();
        self.search_hits = spec.nodes.values().filter(|n| node_matches(&spec, n, &words)).map(SpecNode::id).collect();
    }

    fn tooltip(&mut self, ui: &Ui, hover: &Hover, build: &BuildState, settings: &Settings, overlays: &Overlays) -> Option<(NodeId, Vec<TooltipLine>)> {
        let id = hover.node?;
        let hidden = ui.input(|i| i.modifiers.command || (i.modifiers.shift && build.spec().node(id).is_some_and(|n| n.node_type() == NodeType::Socket)));
        let (node, alloc_mode) = {
            let spec = build.spec();
            let node = spec.node(id)?.clone();
            if hidden || !unlocked(&spec, &node) {
                return None;
            }
            (node, spec.alloc_mode)
        };
        let compare = compare_jewel_id(build, id, overlays);
        let compare_jewel = compare.as_ref().map(|(_, raw, cbuild)| (raw.clone(), cbuild.revision));
        let key = TooltipKey { node: id, revision: build.revision, show_diff: self.show_stat_differences, trace: hover.trace.clone(), alloc_mode, compare_jewel };
        if let Some((cached, lines)) = &self.tooltip_cache
            && *cached == key
        {
            return Some((id, lines.clone()));
        }
        let trace = (!hover.trace.is_empty()).then_some(hover.trace.as_slice());
        let jewel = self.jewel_tooltip(build, settings, &node);
        let own_raw = build.spec().jewels.get(&id).and_then(|item| item_raw(&build.doc, *item));
        let compare_jewel_differs = own_raw != compare.as_ref().map(|(_, raw, _)| raw.clone());
        let compare_jewel = compare.and_then(|(item, _, cbuild)| {
            let tips = if overlays.compare_build.is_some() { &mut self.compare_item_tips } else { &mut self.item_tips };
            tips.tooltip(cbuild, settings, i64::from(item), Some(&format!("Jewel {id}")), false)
        });
        let inc_small_passive = inc_small_passive_skill_effect(&build.spec());
        let input = TooltipInput {
            node: &node,
            show_stat_differences: self.show_stat_differences,
            trace_path: trace,
            settings,
            jewel,
            inc_small_passive,
            compare_jewel,
            compare_jewel_differs,
        };
        let lines = node_tooltip(build, &input);
        self.tooltip_cache = Some((key, lines.clone()));
        Some((id, lines))
    }
}

impl TreeView {
    /// `GetSocketAndJewelForNodeID` and `AddItemTooltip`: the jewel in an allocated socket.
    fn jewel_tooltip(&mut self, build: &BuildState, settings: &Settings, node: &SpecNode) -> Option<std::rc::Rc<ItemTooltip>> {
        if !node.alloc || !(node.node_type() == NodeType::Socket || node.base.contain_jewel_socket) {
            return None;
        }
        let item = *build.spec().jewels.get(&node.id())?;
        self.item_tips.tooltip(build, settings, i64::from(item), Some(&format!("Jewel {}", node.id())), false)
    }
}

impl TreeView {
    /// Shift+right-click: `OpenNoteEditPopup` for the node's build planner note.
    fn open_note(&mut self, id: NodeId, build: &BuildState) {
        let spec = build.spec();
        let Some(node) = spec.node(id) else { return };
        let title = format!("Note: {}", node.dn());
        let note = spec.node_notes.get(&id).cloned().unwrap_or_default();
        self.note_edit = Some((id, NoteEditor::new(title, &note, None)));
    }

    fn note_popup(&mut self, ctx: &egui::Context, build: &mut BuildState) {
        let Some((id, editor)) = &mut self.note_edit else { return };
        let id = *id;
        let Some(outcome) = editor.show(ctx) else { return };
        self.note_edit = None;
        let NoteOutcome::Save(text) = outcome else { return };
        {
            let mut spec = build.spec_mut();
            match text {
                Some(text) => spec.node_notes.insert(id, text),
                None => spec.node_notes.remove(&id),
            };
        }
        self.tooltip_cache = None;
        build.unsaved = true;
    }
}

/// `GetCompareJewel` for an allocated node of the compared spec: the jewel the compared build
/// (this one unless `overlays.compare_build` says otherwise) has in the socket, its text, and
/// that build.
fn compare_jewel_id<'a>(build: &'a BuildState, id: NodeId, overlays: &Overlays<'a>) -> Option<(u32, String, &'a BuildState)> {
    let compare = overlays.compare?;
    if !compare.nodes.get(&id).is_some_and(|n| n.alloc) {
        return None;
    }
    let cbuild = overlays.compare_build.unwrap_or(build);
    let item = *cbuild.spec().jewels.get(&id)?;
    Some((item, item_raw(&cbuild.doc, item)?, cbuild))
}

pub fn change_class_and_ascendancy(build: &mut BuildState, class_id: u32, ascend_id: usize, node: NodeId) {
    build.push_undo();
    {
        let mut spec = build.spec_mut();
        spec.select_class(class_id);
        spec.select_ascend_class(ascend_id);
        if spec.node(node).is_some_and(|n| !n.alloc) {
            spec.alloc_node(node, None);
        }
    }
    build.modified();
}

/// Hover hit test: nodes with artwork, outside proxy groups, except ascendancy starts.
fn find_hover_node(spec: &PassiveSpec, res: &TreeResources, p: Pos2) -> Option<NodeId> {
    spec.nodes.values().find_map(|node| {
        let art = res.art.nodes.get(&node.id())?;
        let rsq = art.rsq?;
        let group_proxy = node.base.group.is_none_or(|g| spec.tree.group_is_proxy(g));
        if node.base.is_proxy || group_proxy || node.base.is_ascendancy_start {
            return None;
        }
        let (dx, dy) = (p.x - art.x, p.y - art.y);
        (dx * dx + dy * dy <= rsq).then_some(node.id())
    })
}

/// `checkUnlockConstraints` without the Unseen Path hover preview.
pub fn unlocked(spec: &PassiveSpec, node: &SpecNode) -> bool {
    node.base.unlock_constraint.as_ref().is_none_or(|c| c.nodes.iter().all(|id| spec.is_allocated(*id)))
}

/// 1/I = Intelligence, 2/S = Strength, 3/D = Dexterity (attribute indices 3, 1, 2).
fn attribute_hotkey(ui: &Ui) -> Option<usize> {
    ui.input(|i| {
        if i.key_down(Key::Num2) || i.key_down(Key::S) {
            Some(1)
        } else if i.key_down(Key::Num3) || i.key_down(Key::D) {
            Some(2)
        } else if i.key_down(Key::Num1) || i.key_down(Key::I) {
            Some(3)
        } else {
            None
        }
    })
}

fn is_global(node: &SpecNode) -> bool {
    matches!(node.node_type(), NodeType::Keystone | NodeType::Socket) || node.base.contain_jewel_socket
}

/// Keystones and sockets are allocated from the main tree only, away from weapon set nodes.
fn blocks_global_alloc(spec: &PassiveSpec, node: &SpecNode) -> bool {
    if !is_global(node) || node.alloc || node.path.is_none() {
        return false;
    }
    spec.alloc_mode > 0 || is_connected_to_weapon_set_nodes(spec, node)
}

fn blocks_global_dealloc(spec: &PassiveSpec, node: &SpecNode) -> bool {
    is_global(node) && node.alloc && node.alloc_mode == 0 && spec.alloc_mode > 0
}

/// `PassiveTreeViewClass:IsConnectedToWeaponSetNodes`.
pub fn is_connected_to_weapon_set_nodes(spec: &PassiveSpec, node: &SpecNode) -> bool {
    let weapon_set = |id: &NodeId| spec.node(*id).is_some_and(|n| n.alloc && n.alloc_mode > 0);
    node.path.as_ref().is_some_and(|p| p.iter().skip(1).any(weapon_set)) || node.linked.iter().any(weapon_set)
}
