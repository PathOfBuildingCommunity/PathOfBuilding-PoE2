//! The Tree tab (`Classes/TreeTab.lua`): the passive tree view plus the bottom bar with tree
//! (spec) selection and comparison, import/export, reset, search and node power.

mod artwork;
pub mod convert;
pub(crate) mod assets;
mod compare_spec;
pub(crate) mod dds;
mod draw;
pub(crate) mod history;
mod import_link;
pub mod manage_specs;
mod node_mods;
pub mod notable_db;
pub mod overlay;
mod paint;
pub(crate) mod popups;
pub mod power;
pub mod preview;
mod render_data;
mod spec_tooltip;
pub(crate) mod search;
#[cfg(test)]
mod spec_tests;
mod tooltip;
mod view;

use eframe::egui::{self, Key, Modifiers, Ui};
use pob_tree::PassiveTree;

use super::{AppContext, Tab};
use crate::build::state::BuildState;
use crate::settings::Settings;
pub use artwork::Artwork;
use assets::{Catalog, TextureCache};
use compare_spec::SpecCompare;
use overlay::CompareSpec;
pub use paint::Overlays;
use popups::Popup;
use power::PowerPanel;
use render_data::TreeArt;
use spec_tooltip::SpecTooltips;
pub use view::TreeView;

/// Two rows of controls under the tree.
const BAR_HEIGHT: f32 = 56.0;

pub struct TreeTab {
    view: TreeView,
    popup: Option<Popup>,
    power: PowerPanel,
    compare: SpecCompare,
    spec_tips: SpecTooltips,
}

impl TreeTab {
    /// The allocated jewel socket right-clicked since the last call, whose slot the Items tab
    /// opens on.
    pub fn take_open_items(&mut self) -> Option<pob_tree::NodeId> {
        std::mem::take(&mut self.view.open_items)
    }

    pub fn new(build: &BuildState) -> Self {
        let saved = &build.doc.tree_view;
        let mut view = TreeView::default();
        view.zoom_level = saved.zoom_level;
        view.zoom_x = saved.zoom_x as f32;
        view.zoom_y = saved.zoom_y as f32;
        view.search = saved.search_str.clone();
        view.show_stat_differences = saved.show_stat_differences;
        Self { view, popup: None, power: PowerPanel::default(), compare: SpecCompare::default(), spec_tips: SpecTooltips::default() }
    }

    /// Copies the view position and search into the document (`PassiveTreeView:Save`).
    pub fn store_view(&self, build: &mut BuildState) {
        let saved = &mut build.doc.tree_view;
        saved.zoom_level = self.view.zoom_level;
        saved.zoom_x = self.view.zoom_x as f64;
        saved.zoom_y = self.view.zoom_y as f64;
        saved.search_str = self.view.search.clone();
        saved.show_stat_differences = self.view.show_stat_differences;
    }

    fn shortcuts(&mut self, ui: &Ui, build: &mut BuildState) {
        if ui.ctx().text_edit_focused() {
            return;
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
            build.undo();
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Y)) {
            build.redo();
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::M)) {
            self.popup = Some(Popup::ManageSpecs(Box::default()));
        }
        self.step_spec(ui, build);
        if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::C))
            && let Some(id) = self.view.hovered
            && let Some(node) = build.spec().node(id)
            && node.node_type() != pob_tree::NodeType::Socket
        {
            let text: String = std::iter::once(format!("# {}\n", node.dn())).chain(node.sd().iter().map(|l| format!("{l}\n"))).collect();
            ui.ctx().copy_text(text);
        }
        if crate::links::wiki_key_released(ui.ctx())
            && let Some(id) = self.view.hovered
            && let Some(node) = build.spec().node(id)
        {
            crate::links::open_wiki(&node.dn());
        }
    }
}

impl TreeTab {
    /// Up / Down: the previous or next tree, unless a dialog or dropdown has the keys.
    fn step_spec(&mut self, ui: &Ui, build: &mut BuildState) {
        if self.popup.is_some() || crate::widgets::popup::dropdown_open(ui.ctx()) {
            return;
        }
        let up = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp));
        let down = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
        let active = build.doc.tree.active_spec.max(1.0) as usize;
        let target = match (up, down) {
            (true, false) => active.checked_sub(1),
            (false, true) => Some(active + 1),
            _ => None,
        };
        if let Some(index) = target.filter(|i| (1..=build.doc.tree.specs.len()).contains(i)) {
            build.switch_spec(index);
        }
    }
}

impl Tab for TreeTab {
    fn ui(&mut self, ui: &mut Ui, ctx: &AppContext, build: &mut BuildState) {
        self.shortcuts(ui, build);
        let full = ui.available_rect_before_wrap();
        let drawer = if self.power.show_report { power::REPORT_HEIGHT } else { 0.0 };
        let banner = if convert::shows_banner(build) { convert::BANNER_HEIGHT } else { 0.0 };
        let tree_rect = egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, full.max.y - BAR_HEIGHT - drawer - banner));
        let banner_rect = egui::Rect::from_min_max(egui::pos2(full.min.x, tree_rect.max.y), egui::pos2(full.max.x, tree_rect.max.y + banner));
        let bar_rect = egui::Rect::from_min_max(egui::pos2(full.min.x, banner_rect.max.y), egui::pos2(full.max.x, banner_rect.max.y + BAR_HEIGHT));
        let drawer_rect = egui::Rect::from_min_max(egui::pos2(full.min.x, bar_rect.max.y), full.max);
        self.power.update(build, self.view.show_heat_map, &ctx.settings.number_format);
        let mut compare = std::mem::take(&mut self.compare);
        self.show_primary(ui, tree_rect, build, ctx.settings, compare.spec(build));
        self.compare = compare;
        if banner > 0.0
            && let Some(popup) = convert::banner(ui, banner_rect, build)
        {
            self.popup = Some(popup);
        }
        let rows = bar_rect.shrink2(egui::vec2(4.0, 3.0));
        let (top, bottom) = rows.split_top_bottom_at_fraction(0.5);
        let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(top).layout(egui::Layout::left_to_right(egui::Align::Center)));
        popups::bottom_bar(&mut bar, self, build, ctx.settings, tree_rect);
        let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(bottom).layout(egui::Layout::left_to_right(egui::Align::Center)));
        if self.compare.controls(&mut bar, build, |i| popups::spec_title(build, i)) {
            self.popup = Some(Popup::ManageSpecs(Box::default()));
        }
        bar.separator();
        self.power.controls(&mut bar, &mut self.view, &ctx.settings.node_power_theme);
        if self.power.show_report
            && let Some(id) = self.power.report_ui(ui, drawer_rect, build)
        {
            self.focus_node(&ui.ctx().clone(), id, tree_rect, build);
        }
        if self.power.busy() {
            ui.ctx().request_repaint();
        }
        popups::show(ui.ctx(), self, build);
        if self.view.class_confirm.is_some() {
            popups::class_confirm(ui.ctx(), &mut self.view, build);
        }
        if self.view.attribute_popup.is_some() {
            popups::attribute(ui.ctx(), &mut self.view, build);
        }
        ui.allocate_rect(full, egui::Sense::hover());
    }
}

impl TreeTab {
    /// The build's tree in this tab's view, with the heat map when on and `compare`, another
    /// spec of the same build, drawn over it.
    pub fn show_primary(&mut self, ui: &mut Ui, rect: egui::Rect, build: &mut BuildState, settings: &Settings, compare: Option<&CompareSpec>) {
        self.show_primary_compared(ui, rect, build, settings, compare, None);
    }

    /// [`Self::show_primary`] with `compare` taken from `compare_build` (the Compare tab's
    /// overlay mode shares this view, as the Lua does).
    pub fn show_primary_compared(&mut self, ui: &mut Ui, rect: egui::Rect, build: &mut BuildState, settings: &Settings, compare: Option<&CompareSpec>, compare_build: Option<&BuildState>) {
        let tree = build.spec().tree.clone();
        let overlays = Overlays {
            compare,
            heat: self.view.show_heat_map.then(|| self.power.heat_map(&settings.node_power_theme)).flatten(),
            jewels: own_jewels(build, compare.is_some()),
            compare_build,
        };
        let ctx = ui.ctx().clone();
        Artwork::of(&ctx).with(&ctx, &tree, |res| self.view.show(ui, rect, build, res, settings, &overlays));
    }

    /// Another build's tree in its own view, sharing this tab's artwork.
    pub fn show_other(&mut self, ui: &mut Ui, rect: egui::Rect, view: &mut TreeView, build: &mut BuildState, settings: &Settings) {
        let tree = build.spec().tree.clone();
        let ctx = ui.ctx().clone();
        Artwork::of(&ctx).with(&ctx, &tree, |res| view.show(ui, rect, build, res, settings, &Overlays::default()));
    }

    pub fn set_node_power(&mut self, on: bool) {
        self.view.show_heat_map = on;
    }

    /// The view's search text, which the Compare tab's tree search boxes edit.
    pub fn search_mut(&mut self) -> &mut String {
        &mut self.view.search
    }

    fn focus_node(&mut self, ctx: &egui::Context, id: pob_tree::NodeId, tree_rect: egui::Rect, build: &BuildState) {
        let tree = build.spec().tree.clone();
        let Some((x, y)) = Artwork::of(ctx).node_position(ctx, &tree, id) else { return };
        self.view.focus(x, y, tree_rect, build);
    }
}

/// `viewer:AddNodeTooltip` for a node listed outside the tree (the Compare tab's power
/// report): its tooltip with stat differences, and no traced path.
pub fn node_tooltip_doc(ctx: &egui::Context, build: &BuildState, settings: &Settings, id: pob_tree::NodeId, show_stat_differences: bool) -> Option<crate::widgets::tooltip::Doc> {
    let spec = build.spec();
    let node = spec.node(id)?.clone();
    let inc_small_passive = node_mods::inc_small_passive_skill_effect(&spec);
    drop(spec);
    let input = tooltip::TooltipInput { node: &node, show_stat_differences, trace_path: None, settings, jewel: None, inc_small_passive, compare_jewel: None, compare_jewel_differs: false };
    let lines = tooltip::node_tooltip(build, &input);
    Some(lines_doc(ctx, build, &lines))
}

/// `NotableDBControl:AddValueTooltip`: the notable's name, stat lines and reminder text,
/// then `extra` (the anoint comparison).
pub fn notable_tooltip_doc(ctx: &egui::Context, build: &BuildState, settings: &Settings, id: pob_tree::NodeId, extra: &[String]) -> Option<crate::widgets::tooltip::Doc> {
    let node = build.spec().node(id)?.clone();
    let mut lines = tooltip::notable_value_tooltip(build, settings, &node);
    let extra = extra.iter().flat_map(|text| text.split('\n'));
    lines.extend(extra.map(|text| tooltip::TooltipLine::Text { size: 14.0, text: text.to_string(), centered: false, font: crate::widgets::tooltip::Font::Var }));
    Some(lines_doc(ctx, build, &lines))
}

/// The tooltip lines as a doc, with the recipe's oil art from the tree's sprites.
fn lines_doc(ctx: &egui::Context, build: &BuildState, lines: &[tooltip::TooltipLine]) -> crate::widgets::tooltip::Doc {
    let tree = build.spec().tree.clone();
    Artwork::of(ctx).with(ctx, &tree, |res| {
        tooltip::node_doc(lines, |name| {
            let sprite = *res.catalog.get(name)?;
            Some(crate::widgets::tooltip::Image { texture: res.textures.texture(&res.catalog, &sprite)?, uv: sprite.uv })
        })
    })
}

/// The raw jewel text per socket of the build's spec, which the comparison needs.
fn own_jewels(build: &BuildState, comparing: bool) -> std::collections::HashMap<pob_tree::NodeId, String> {
    if !comparing {
        return Default::default();
    }
    let spec = build.spec();
    spec.jewels.iter().filter_map(|(socket, item)| overlay::item_raw(&build.doc, *item).map(|raw| (*socket, raw))).collect()
}

/// Artwork for one tree version.
pub struct TreeResources {
    version: String,
    catalog: Catalog,
    art: TreeArt,
    textures: TextureCache,
}

impl TreeResources {
    fn load(ctx: &egui::Context, tree: &PassiveTree) -> Self {
        let tree_dir = pob_data::paths::tree_art_dir(&tree.tree_version);
        let json = PassiveTree::read_tree_data(&PassiveTree::default_tree_data_path(&tree.tree_version)).unwrap_or_default();
        let catalog = Catalog::load(&json, &tree_dir, pob_data::paths::asset_root());
        let art = TreeArt::build(tree, &json, &catalog);
        Self { version: tree.tree_version.clone(), catalog, art, textures: TextureCache::new(ctx) }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, PointerButton, Pos2, RawInput, Rect, pos2, vec2};
    use pob_tree::NodeType;

    use super::tooltip::{TooltipInput, TooltipLine, node_tooltip};
    use super::*;
    use crate::settings::Settings;

    const SCREEN: Rect = Rect { min: Pos2::ZERO, max: pos2(1200.0, 800.0) };

    struct Harness {
        ctx: egui::Context,
        tab: TreeTab,
        build: BuildState,
        settings: Settings,
    }

    impl Harness {
        fn frame(&mut self, events: Vec<Event>) {
            let input = RawInput { screen_rect: Some(SCREEN), events, ..Default::default() };
            let Self { ctx, tab, build, settings } = self;
            ctx.run_ui(input, |ui| tab.ui(ui, &AppContext { settings }, build)).drop_without_applying_deltas();
        }

        /// Where the tree view draws a node: the view fills the screen above the bottom bar.
        fn screen_pos(&self, id: pob_tree::NodeId) -> Pos2 {
            let (x, y) = self.position(id);
            let rect = Rect::from_min_max(SCREEN.min, pos2(SCREEN.max.x, SCREEN.max.y - BAR_HEIGHT));
            let scale = rect.width().min(rect.height()) / self.build.spec().tree.size as f32 * self.tab.view.zoom();
            rect.center() + vec2(self.tab.view.zoom_x, self.tab.view.zoom_y) + vec2(x, y) * scale
        }

        fn position(&self, id: pob_tree::NodeId) -> (f32, f32) {
            let tree = self.build.spec().tree.clone();
            Artwork::of(&self.ctx).node_position(&self.ctx, &tree, id).expect("node art")
        }
    }

    #[test]
    fn hover_shows_node_and_click_allocates() {
        let build = BuildState::new_build(Some(20.0), 0.0).unwrap();
        let mut h = Harness { ctx: egui::Context::default(), tab: TreeTab::new(&build), build, settings: Settings::default() };
        h.tab.view.zoom_level = 12.0;
        h.frame(Vec::new());
        let tree = h.build.spec().tree.clone();
        let target = Artwork::of(&h.ctx).with(&h.ctx, &tree, |res| {
            let spec = h.build.spec();
            let mut ids: Vec<_> = spec
                .nodes
                .values()
                .filter(|n| !n.alloc && n.path.as_ref().is_some_and(|p| p.len() == 1) && n.node_type() == NodeType::Normal && !n.base.is_attribute)
                .filter(|n| res.art.nodes.get(&n.id()).is_some_and(|a| a.rsq.is_some()))
                .map(|n| n.id())
                .collect();
            ids.sort();
            ids[0]
        });
        let (x, y) = h.position(target);
        h.tab.view.focus(x, y, Rect::from_min_max(SCREEN.min, pos2(SCREEN.max.x, SCREEN.max.y - BAR_HEIGHT)), &h.build);
        let pos = h.screen_pos(target);
        h.frame(vec![Event::PointerMoved(pos)]);
        h.frame(vec![Event::PointerMoved(pos)]);
        assert_eq!(h.tab.view.hovered, Some(target));

        let node = h.build.spec().node(target).unwrap().clone();
        let lines = node_tooltip(&h.build, &TooltipInput { node: &node, show_stat_differences: true, trace_path: None, settings: &h.settings, jewel: None, inc_small_passive: 0.0, compare_jewel: None, compare_jewel_differs: false });
        let texts: Vec<&str> = lines.iter().filter_map(|l| if let TooltipLine::Text { text, .. } = l { Some(text.as_str()) } else { None }).collect();
        assert!(texts.iter().any(|t| t.contains(node.dn())), "tooltip {texts:?}");
        assert!(texts.iter().any(|t| t.contains("Allocating this node will give you")), "tooltip {texts:?}");

        let press = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
        h.frame(vec![press(true)]);
        h.frame(vec![press(false)]);
        h.frame(Vec::new());
        assert!(h.build.spec().node(target).unwrap().alloc, "clicking allocates the node");
        assert!(h.build.unsaved);

        h.frame(vec![press(true)]);
        h.frame(vec![press(false)]);
        h.frame(Vec::new());
        assert!(!h.build.spec().node(target).unwrap().alloc, "clicking again deallocates it");
        h.build.undo();
        assert!(h.build.spec().node(target).unwrap().alloc, "undo restores the allocation");
    }
}
