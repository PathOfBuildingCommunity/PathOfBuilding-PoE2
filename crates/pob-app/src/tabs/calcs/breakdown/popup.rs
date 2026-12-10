//! A breakdown popup on screen: its sections, their measured layout and scroll offset, and the
//! item and passive node tooltips of its cells.

use std::cell::RefCell;

use eframe::egui::{self, Color32, Context, Id, Rect, Sense, Ui, vec2};

use super::view::{self, NODE_VIEWER, PopupLayout, measure};
use super::{CellTip, PopupSection};
use crate::build::state::BuildState;
use crate::settings::Settings;
use crate::tabs::item_tips::{self, ItemTips};
use crate::tabs::tree::preview;

pub struct Popup {
    pub sections: Vec<PopupSection>,
    layout: Option<PopupLayout>,
    scroll: f32,
}

impl Popup {
    pub fn new(sections: Vec<PopupSection>) -> Self {
        Self { sections, layout: None, scroll: 0.0 }
    }

    /// Draws the popup beside `anchor` within `view`; returns its rectangle.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, ctx: &Context, id: Id, anchor: Rect, view: Rect, border: Color32, settings: &Settings, build: &BuildState, item_tips: &RefCell<ItemTips>) -> Rect {
        let num = &settings.number_format;
        let sections = &self.sections;
        let layout = self.layout.get_or_insert_with(|| {
            let mut layout = None;
            egui::Area::new(id.with("measure")).show(ctx, |ui| {
                ui.set_invisible();
                layout = Some(measure(ui, sections, num));
            });
            layout.expect("measured")
        });
        let rich_tip = |ui: &mut Ui, tip: &CellTip| match tip {
            CellTip::Item(item) => {
                let shift = ui.input(|i| i.modifiers.shift);
                if let Some(tt) = item_tips.borrow_mut().tooltip(build, settings, item.0.id, item.1.as_deref(), shift) {
                    item_tips::draw(ui, &tt);
                }
            }
            CellTip::Node(id) => node_viewer(ui, build, settings, *id),
            CellTip::Lines(_) => {}
        };
        view::show(ctx, id, sections, layout, anchor, view, border, &mut self.scroll, num, &rich_tip)
    }
}

/// `CalcBreakdownControl`'s node viewer: the tree around the node at zoom 20 in a white
/// frame, the node ringed in red.
fn node_viewer(ui: &mut Ui, build: &BuildState, settings: &Settings, id: pob_tree::NodeId) {
    let (frame, _) = ui.allocate_exact_size(vec2(NODE_VIEWER, NODE_VIEWER), Sense::hover());
    ui.painter().rect_filled(frame, 0.0, Color32::WHITE);
    preview::show(ui, frame.shrink(2.0), build, settings, id, preview::BREAKDOWN_ZOOM, preview::Mark::HighlightRing);
}
