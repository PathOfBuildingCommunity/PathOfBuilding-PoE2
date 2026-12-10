//! The "Gem Options" section: DPS sorting and the defaults new gems take.

use eframe::egui::{self, Ui};
use pob_build::skills::{DEFAULT_GEM_LEVEL_LIST, SHOW_SUPPORT_GEM_TYPE_LIST, SORT_GEM_TYPE_LIST};

use crate::build::state::BuildState;

const LEVEL_DESCRIPTIONS: [&str; 3] = [
    "All gems default to their highest valid non-corrupted gem level.",
    "Normal gems default to their highest valid corrupted gem level.\nAwakened gems default to their highest valid non-corrupted gem level.",
    "All gems default to their highest valid non-corrupted gem level that your character meets the level requirement for.\nThis hides gems with a minimum level requirement above your character level, preventing them from showing up in the dropdown list.",
];

pub const USAGE_TIPS: &str = "Usage Tips:\n- You can copy/paste socket groups using Ctrl+C and Ctrl+V.\n- Ctrl + Click to enable/disable socket groups.\n- Ctrl + Right click to include/exclude in FullDPS calculations.\n- Right click to set as the Main skill group.";

#[derive(Default)]
pub struct OptionsState {
    quality_text: Option<String>,
}

impl OptionsState {
    pub fn ui(&mut self, ui: &mut Ui, build: &mut BuildState) {
        let skills = &mut build.doc.skills;
        let before = (skills.sort_gems_by_dps, skills.sort_gems_by_dps_field.clone(), skills.default_gem_level.clone(), skills.default_gem_quality, skills.show_support_gem_types.clone(), skills.show_legacy_gems);
        ui.group(|ui| {
            ui.set_width(340.0);
            ui.strong("Gem Options");
            egui::Grid::new("gem_options").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                let label = ui.add(egui::Label::new("Sort gems by DPS:").sense(egui::Sense::click()));
                ui.horizontal(|ui| {
                    let response = ui.add(egui::Checkbox::without_text(&mut skills.sort_gems_by_dps));
                    crate::widgets::check::label_toggles(&label, response, &mut skills.sort_gems_by_dps);
                    combo(ui, "sort_gems_field", &SORT_GEM_TYPE_LIST, &mut skills.sort_gems_by_dps_field, 140.0, None);
                });
                ui.end_row();
                ui.label("Default gem level:");
                combo(ui, "default_gem_level", &DEFAULT_GEM_LEVEL_LIST, &mut skills.default_gem_level, 170.0, Some(&LEVEL_DESCRIPTIONS));
                ui.end_row();
                ui.label("Default gem quality:");
                let text = self.quality_text.get_or_insert_with(|| pob_core::lua_fmt::num_to_string(skills.default_gem_quality));
                let response = ui.add(crate::widgets::edit::Edit::number(text, crate::widgets::edit::Filter::Digits).width(60.0).limit(2));
                if response.changed() {
                    skills.default_gem_quality = text.parse::<f64>().unwrap_or(0.0).min(23.0);
                }
                ui.end_row();
                ui.label("Show support gems:");
                combo(ui, "show_support_gems", &SHOW_SUPPORT_GEM_TYPE_LIST, &mut skills.show_support_gem_types, 170.0, None);
                ui.end_row();
                crate::widgets::check::labeled(ui, "Show legacy gems:", &mut skills.show_legacy_gems, true);
                ui.end_row();
            });
        });
        let after = (skills.sort_gems_by_dps, skills.sort_gems_by_dps_field.clone(), skills.default_gem_level.clone(), skills.default_gem_quality, skills.show_support_gem_types.clone(), skills.show_legacy_gems);
        if before != after {
            build.unsaved = true;
        }
    }
}

fn combo(ui: &mut Ui, id: &str, list: &[(&str, &str)], value: &mut String, width: f32, descriptions: Option<&[&str]>) {
    let labels: Vec<&str> = list.iter().map(|(_, l)| *l).collect();
    let selected = Some(list.iter().position(|(v, _)| v == value).unwrap_or(0));
    let output = crate::widgets::dropdown::Dropdown::new(id).width(width).show_with(ui, selected, &labels, |row, i| {
        if let Some(text) = descriptions.and_then(|d| d.get(i)) {
            row.show_tooltip_text(*text);
        }
    });
    if let Some(i) = output.chosen {
        *value = list[i].0.to_string();
    }
    if let Some(text) = descriptions.zip(selected).and_then(|(d, i)| d.get(i)) {
        output.response.on_hover_text(*text);
    }
}
