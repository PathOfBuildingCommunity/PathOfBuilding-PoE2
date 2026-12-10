//! Tree versions (`TreeTab`): the version dropdown, the banner shown for trees older than
//! the latest with its convert buttons, the convert confirmations and `ConvertToVersion` /
//! `ConvertAllToVersion`.

use eframe::egui::{self, Color32, Rect, RichText, Ui, pos2, vec2};
use pob_engine::{LATEST_TREE_VERSION, TREE_VERSION_LIST};
use pob_tree::PassiveSpec;

use super::popups::Popup;
use crate::build::state::BuildState;
use crate::build_list::modal;
use crate::format::{ColorCode, colored_job};

/// The banner's height, its white line included.
pub const BANNER_HEIGHT: f32 = 32.0;
const WARNING: &str = "^7Warning: some or all of the passives may be de-allocated due to changes in the tree.";

/// Where a convert popup stands after a frame.
pub enum Step {
    Open,
    Closed,
    /// Closed, with a message to show instead.
    Message { title: String, text: String },
}

/// `showConvert`: the active tree predates the latest version.
pub fn shows_banner(build: &BuildState) -> bool {
    !build.spec().tree_version.starts_with(LATEST_TREE_VERSION)
}

/// The banner over the bottom bar: the notice and the two convert buttons. "Convert to"
/// converts into a copy at once; "Convert all" asks first.
pub fn banner(ui: &mut Ui, rect: Rect, build: &mut BuildState) -> Option<Popup> {
    let painter = ui.painter_at(rect);
    painter.rect_filled(Rect::from_min_size(rect.min, vec2(rect.width(), 4.0)), 0.0, Color32::from_gray(217));
    painter.rect_filled(Rect::from_min_max(pos2(rect.min.x, rect.min.y + 4.0), rect.max), 0.0, Color32::from_gray(13));
    let row = Rect::from_min_max(pos2(rect.min.x + 4.0, rect.min.y + 6.0), pos2(rect.max.x - 4.0, rect.max.y - 2.0));
    let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center)));
    bar.label(colored_job(
        "^7This is an older tree version, which may not be fully compatible with the current game version.",
        egui::FontId::proportional(14.0),
        Color32::WHITE,
    ));
    let green = |text: String| RichText::new(text).color(ColorCode::Positive.color());
    if bar.button(green(format!("Convert to {LATEST_TREE_VERSION}"))).clicked() {
        return match convert_or_report(build, LATEST_TREE_VERSION, false, true) {
            Step::Message { title, text } => Some(Popup::Message { title, text }),
            _ => None,
        };
    }
    if bar.button(green(format!("Convert all trees to {LATEST_TREE_VERSION}"))).clicked() {
        return Some(Popup::ConvertAll);
    }
    None
}

/// The dropdown of tree versions, its list fitting the entries up to `fit_up_to`; returns
/// another version when one is picked.
pub fn version_select(ui: &mut Ui, id: &str, build: &BuildState, fit_up_to: Option<f32>) -> Option<&'static str> {
    let current = build.spec().tree_version.clone();
    let selected = TREE_VERSION_LIST.iter().position(|v| *v == current);
    let mut dropdown = crate::widgets::dropdown::Dropdown::new(id).width(60.0).selected_text(current.as_str());
    if let Some(max) = fit_up_to {
        dropdown = dropdown.fit_entries_up_to(max);
    }
    dropdown.show(ui, selected, &TREE_VERSION_LIST).chosen.map(|i| TREE_VERSION_LIST[i]).filter(|v| *v != current)
}

/// `OpenVersionConvertPopup`: Convert replaces the tree, Copy + Convert keeps it.
pub fn convert_popup(ctx: &egui::Context, build: &mut BuildState, version: &str) -> Step {
    let mut choice = None;
    modal(ctx, &format!("Convert to Version {version}"), |ui| {
        ui.label(colored_job(&format!("{WARNING}\n\nConvert will replace your current tree.\nCopy + Convert will backup your current tree."), egui::FontId::proportional(14.0), Color32::WHITE));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Convert").clicked() || crate::widgets::popup::enter(ui) {
                choice = Some(Some(true));
            }
            if ui.button("Copy + Convert").clicked() {
                choice = Some(Some(false));
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                choice = Some(None);
            }
        });
    });
    match choice {
        None => Step::Open,
        Some(None) => Step::Closed,
        Some(Some(replace)) => convert_or_report(build, version, replace, false),
    }
}

/// `OpenVersionConvertAllPopup`.
pub fn convert_all_popup(ctx: &egui::Context, build: &mut BuildState) -> Step {
    let mut choice = None;
    modal(ctx, &format!("Convert all to Version {LATEST_TREE_VERSION}"), |ui| {
        let text = format!("{WARNING}\n\nConvert will replace all trees that are not Version {LATEST_TREE_VERSION}.\nThis action cannot be undone.");
        ui.label(colored_job(&text, egui::FontId::proportional(14.0), Color32::WHITE));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Convert").clicked() || crate::widgets::popup::enter(ui) {
                choice = Some(true);
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                choice = Some(false);
            }
        });
    });
    match choice {
        None => Step::Open,
        Some(false) => Step::Closed,
        Some(true) => convert_all(build, LATEST_TREE_VERSION).map_or_else(|text| Step::Message { title: "Error".into(), text }, |()| Step::Closed),
    }
}

fn convert_or_report(build: &mut BuildState, version: &str, replace: bool, success: bool) -> Step {
    match convert_to_version(build, version, replace) {
        Err(text) => Step::Message { title: "Error".into(), text },
        Ok(()) if success => Step::Message {
            title: "Tree Converted".into(),
            text: format!(
                "The tree has been converted to {version}.\nNote that some or all of the passives may have been de-allocated due to changes in the tree.\n\nYou can switch back to the old tree using the tree selector at the bottom left."
            ),
        },
        Ok(()) => Step::Closed,
    }
}

/// `TreeTab:ConvertToVersion`: a spec of `version` restoring the active spec's allocations,
/// placed after it, or in its place with `replace`.
pub fn convert_to_version(build: &mut BuildState, version: &str, replace: bool) -> Result<(), String> {
    let tree = pob_engine::passive_tree(version).map_err(|e| format!("{e:#}"))?;
    let converted = {
        let old = build.spec();
        let mut spec = PassiveSpec::new(tree, old.ctx.clone());
        spec.title = old.title.clone();
        spec.jewels = old.jewels.clone();
        spec.restore_undo_state(&old.create_undo_state(), Some(version));
        spec.build_cluster_jewel_graphs();
        spec
    };
    if replace {
        build.replace_active_spec(&converted);
    } else {
        let next = build.doc.tree.active_spec.max(1.0) as usize + 1;
        build.insert_spec(next, &converted);
    }
    Ok(())
}

/// `TreeTab:ConvertAllToVersion`: every tree of another version is replaced by its
/// conversion, then the tree that was active is selected again.
pub fn convert_all(build: &mut BuildState, version: &str) -> Result<(), String> {
    let active = build.doc.tree.active_spec.max(1.0) as usize;
    let versions: Vec<Option<String>> = build.doc.tree.specs.iter().map(|s| s.tree_version.clone()).collect();
    for (i, spec_version) in versions.iter().enumerate() {
        if spec_version.as_deref().unwrap_or(LATEST_TREE_VERSION) == version {
            continue;
        }
        build.switch_spec(i + 1);
        convert_to_version(build, version, true)?;
    }
    build.switch_spec(active);
    Ok(())
}
