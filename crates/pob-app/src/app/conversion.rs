//! `buildMode:OpenConversionPopup`: a build made for another game version (`targetVersion`)
//! opens only once converted to the live one.

use eframe::egui::{self, Color32, FontId};
use pob_build::sections::LIVE_TARGET_VERSION;

use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};

pub enum Answer {
    Convert,
    Cancel,
}

/// Whether the build must be converted before it opens.
pub fn needs_conversion(state: &BuildState) -> bool {
    state.doc.build.target_version != LIVE_TARGET_VERSION
}

/// Converting changes only the version the build is saved for; the build isn't marked
/// unsaved, as Lua reloads it.
pub fn convert(state: &mut BuildState) {
    state.doc.build.target_version = LIVE_TARGET_VERSION.to_string();
}

/// The "Game Version" popup.
pub fn show(ctx: &egui::Context) -> Option<Answer> {
    let tip = ColorCode::Tip.escape();
    let warning = ColorCode::Warning.escape();
    let note = format!(
        "{tip}Info:^7 You are trying to load a build created for a version of Path of Exile that is\nnot supported by us. You will have to convert it to the current game version to load it.\nTo use a build newer than the current supported game version, you may have to update.\nTo use a build older than the current supported game version, we recommend loading it\nin an older version of Path of Building Community instead."
    );
    let label = format!(
        "{warning}Warning:^7 Converting a build to a different game version may have side effects.\nFor example, if the passive tree has changed, then some passives may be deallocated.\nYou should create a backup copy of the build before proceeding."
    );
    let mut answer = None;
    crate::widgets::popup::modal(ctx, "Game Version", |ui| {
        ui.set_width(580.0);
        ui.vertical_centered(|ui| {
            ui.label(colored_job(&note, FontId::proportional(14.0), Color32::WHITE));
            ui.add_space(10.0);
            ui.label(colored_job(&label, FontId::proportional(14.0), Color32::WHITE));
            ui.add_space(10.0);
        });
        ui.horizontal(|ui| {
            let convert = format!("Convert to {}", pob_engine::LATEST_TREE_VERSION);
            if ui.button(convert).clicked() || crate::widgets::popup::enter(ui) {
                answer = Some(Answer::Convert);
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                answer = Some(Answer::Cancel);
            }
        });
    });
    answer
}
