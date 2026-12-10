//! The Compare tab's tree view (`DrawTree`, `LayoutTreeView`): the open build's tree with
//! the compared spec drawn over it, or both trees side by side; plus copying the compared
//! tree into the open build (`CopyCompareSpecToPrimary`).

use eframe::egui::{self, Rect, Ui, pos2, vec2};

use super::entry::CompareEntry;
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::settings::Settings;
use crate::tabs::tree::TreeTab;
use crate::tabs::tree::convert::{self, Step};
use crate::tabs::tree::overlay::{CompareSpec, item_raw};

const HEADER_HEIGHT: f32 = 74.0;
const FOOTER_HEIGHT: f32 = 30.0;

pub struct TreeCompare {
    pub overlay: bool,
    /// The compared spec, keyed by the compared build's revision.
    snapshot: Option<(u64, CompareSpec)>,
    /// The open convert popup: the side's build and the version picked.
    convert: Option<(Side, &'static str)>,
    message: Option<(String, String)>,
}

#[derive(Clone, Copy)]
enum Side {
    Primary,
    Compared,
}

impl Default for TreeCompare {
    fn default() -> Self {
        Self { overlay: true, snapshot: None, convert: None, message: None }
    }
}

impl TreeCompare {
    pub fn ui(&mut self, ui: &mut Ui, rect: Rect, settings: &Settings, primary: &mut BuildState, primary_name: &str, entry: &mut CompareEntry, tree_tab: &mut TreeTab) {
        let header = Rect::from_min_size(rect.min, vec2(rect.width(), HEADER_HEIGHT));
        ui.painter().rect_filled(header, 0.0, egui::Color32::from_gray(13));
        self.header(ui, header, primary, primary_name, entry);
        self.popups(ui.ctx(), primary, entry);
        let body = Rect::from_min_max(pos2(rect.min.x, header.max.y), pos2(rect.max.x, rect.max.y - FOOTER_HEIGHT));
        let footer = Rect::from_min_max(pos2(rect.min.x, body.max.y), rect.max);
        if self.overlay {
            let compare = self.compare_spec(entry);
            tree_tab.show_primary_compared(ui, body, primary, settings, Some(compare), Some(&entry.state));
            search_footer(ui, footer, "compare_overlay_search", 300.0, tree_tab.search_mut());
            return;
        }
        let half = (rect.width() / 2.0 - 2.0).floor();
        let left = Rect::from_min_size(body.min, vec2(half, body.height()));
        let right = Rect::from_min_size(pos2(body.min.x + half + 4.0, body.min.y), vec2(half, body.height()));
        ui.painter().rect_filled(Rect::from_min_max(pos2(left.max.x, body.min.y), pos2(right.min.x, rect.max.y)), 0.0, egui::Color32::GRAY);
        tree_tab.show_primary(ui, left, primary, settings, None);
        tree_tab.show_other(ui, right, &mut entry.tree_view, &mut entry.state, settings);
        search_footer(ui, Rect::from_min_max(footer.min, pos2(left.max.x, footer.max.y)), "compare_left_search", 200.0, tree_tab.search_mut());
        search_footer(ui, Rect::from_min_max(pos2(right.min.x, footer.min.y), pos2(right.max.x, footer.max.y)), "compare_right_search", 200.0, &mut entry.tree_view.search);
    }

    fn compare_spec(&mut self, entry: &CompareEntry) -> &CompareSpec {
        let revision = entry.state.revision;
        if self.snapshot.as_ref().is_none_or(|(r, _)| *r != revision) {
            let spec = CompareSpec::new(&entry.state.spec(), |id| item_raw(&entry.state.doc, id));
            self.snapshot = Some((revision, spec));
        }
        &self.snapshot.as_ref().expect("set above").1
    }

    fn header(&mut self, ui: &mut Ui, rect: Rect, primary: &mut BuildState, primary_name: &str, entry: &mut CompareEntry) {
        let half = rect.width() / 2.0;
        let font = egui::FontId::proportional(18.0);
        let mut left = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(rect.min + vec2(4.0, 2.0), vec2(half - 8.0, rect.height() - 4.0))));
        left.label(colored_job(&format!("{}{primary_name}", ColorCode::Positive.escape()), font.clone(), egui::Color32::WHITE));
        left.horizontal(|ui| {
            if let Some(i) = spec_select(ui, "compare_left_spec", primary) {
                primary.switch_spec(i);
            }
            if let Some(version) = convert::version_select(ui, "compare_left_version", primary, None) {
                self.convert = Some((Side::Primary, version));
            }
        });
        left.checkbox(&mut self.overlay, "Overlay comparison");
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(rect.min + vec2(half + 4.0, 2.0), vec2(half - 8.0, rect.height() - 4.0))));
        right.label(colored_job(&format!("{}{}", ColorCode::Warning.escape(), entry.label), font, egui::Color32::WHITE));
        right.horizontal(|ui| {
            if let Some(i) = spec_select(ui, "compare_right_spec", &entry.state) {
                entry.set_active_spec(i);
            }
            if let Some(version) = convert::version_select(ui, "compare_right_version", &entry.state, None) {
                self.convert = Some((Side::Compared, version));
            }
            if ui.button("Copy tree").on_hover_text("Copy the compared build's tree into your build").clicked() {
                copy_spec_to_primary(primary, entry, false);
            }
            if ui.button("Copy and use").on_hover_text("Copy the compared build's tree into your build and switch to it").clicked() {
                copy_spec_to_primary(primary, entry, true);
            }
        });
    }
}

impl TreeCompare {
    /// The version dropdowns' `OpenVersionConvertPopup` on either build, and its messages.
    fn popups(&mut self, ctx: &egui::Context, primary: &mut BuildState, entry: &mut CompareEntry) {
        if let Some((side, version)) = self.convert {
            let build = match side {
                Side::Primary => primary,
                Side::Compared => &mut entry.state,
            };
            match convert::convert_popup(ctx, build, version) {
                Step::Open => {}
                Step::Closed => self.convert = None,
                Step::Message { title, text } => {
                    self.convert = None;
                    self.message = Some((title, text));
                }
            }
        }
        let Some((title, text)) = &self.message else { return };
        let mut close = false;
        crate::build_list::modal(ctx, title, |ui| {
            ui.label(text);
            close = ui.button("Ok").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
        });
        if close {
            self.message = None;
        }
    }
}

/// `overlayTreeSearch` / `leftTreeSearch` / `rightTreeSearch`: a footer search box editing a
/// tree view's search, so the Tree tab's box shows the same text.
fn search_footer(ui: &mut Ui, rect: Rect, id: &str, width: f32, search: &mut String) {
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, egui::Color32::from_gray(13));
    painter.rect_filled(Rect::from_min_size(rect.min, vec2(rect.width(), 2.0)), 0.0, egui::Color32::from_gray(217));
    let field = Rect::from_min_size(rect.min + vec2(4.0, 5.0), vec2(width.min(rect.width() - 8.0), 20.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field));
    let edit = crate::widgets::edit::Edit::singleline(search).id(egui::Id::unique(id)).prompt("Search").limit(100).clearable().width(field.width());
    if child.add(edit).changed() {
        search.retain(|c| !c.is_control());
    }
}

/// A tree set dropdown; returns the chosen spec (1-based) when it changed.
pub fn spec_select(ui: &mut Ui, id: &str, build: &BuildState) -> Option<usize> {
    let specs = &build.doc.tree.specs;
    let active = build.doc.tree.active_spec.max(1.0) as usize;
    let title = |i: usize| specs.get(i).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into());
    let titles: Vec<String> = (0..specs.len()).map(title).collect();
    crate::widgets::dropdown::Dropdown::new(id).width(200.0).fit_entries_up_to(500.0).selected_text(title(active - 1)).show(ui, Some(active - 1), &titles).chosen.map(|i| i + 1).filter(|i| *i != active)
}

/// The compared build's active spec appended to the open build as "<title> (Compared)",
/// without jewels, whose items only exist in the compared build.
pub fn copy_spec_to_primary(primary: &mut BuildState, entry: &mut CompareEntry, and_use: bool) {
    entry.state.sync_spec_to_doc();
    let tree = &entry.state.doc.tree;
    let Some(mut spec) = tree.specs.get((tree.active_spec.max(1.0) as usize) - 1).cloned() else { return };
    spec.title = Some(format!("{} (Compared)", spec.title.clone().unwrap_or_else(|| "Default".into())));
    spec.sockets.clear();
    primary.sync_spec_to_doc();
    primary.doc.tree.specs.push(spec);
    primary.unsaved = true;
    if and_use {
        primary.switch_spec(primary.doc.tree.specs.len());
    }
}
