//! Drawing the Options popup: two sections of labelled controls, side by side when the window
//! is short and wide (as Lua's two-column layout), else one scrolled column.

use eframe::egui::{self, Color32, FontId, Ui};

use super::{Check, DPI_SCALES, Edit, NODE_POWER_THEMES, OptionsPopup, Outcome, PROTOCOLS, PROXY_SCHEMES};
use crate::format::colored_job;
use crate::settings::Settings;

const COLUMN_WIDTH: f32 = 600.0;
const LABEL_WIDTH: f32 = COLUMN_WIDTH * 0.45;
const ONE_COLUMN_HEIGHT: f32 = 850.0;

/// A number field: label, tooltip, current text, character limit and the edit it makes.
type NumberField<'a> = (&'static str, &'static str, &'a String, usize, fn(String) -> Edit);

const APP_CHECKS: [(Check, &str, &str); 6] = [
    (Check::BetaTest, "Opt-in to weekly beta test builds:", "The update check also offers pre-releases."),
    (Check::EdgeSearchHighlight, "Show search circles at viewport edge", ""),
    (Check::ShowFlavourText, "Styled Tooltips with Flavour Text:", "If updating while inside a build, please re-load the build after saving."),
    (Check::ShowAnimations, "Show Animations:", ""),
    (Check::ShowAllItemAffixes, "Show all item affixes sliders:", "Display all item affix slots as a stacked list instead of hiding them in dropdowns."),
    (
        Check::DisableScrollControlInteraction,
        "Disable control scroll interaction:",
        "Disable changing the values in controls such as dropdowns or numeric inputs when using the scroll wheel.",
    ),
];

const BUILD_CHECKS: [(Check, &str, &str); 5] = [
    (Check::ShowWarnings, "Show build warnings:", ""),
    (
        Check::SlotOnlyTooltips,
        "Show tooltips only for affected slots:",
        "Shows comparisons in tooltips only for the slot you are currently placing the item in, instead of all slots.",
    ),
    (
        Check::MigrateAugments,
        "Copy augments onto display item:",
        "Apply augments and anoints from current gear when comparing new gear, given they are possible to add to the new item.",
    ),
    (Check::NotSupportedModTooltips, "Show tooltip for unsupported mods :", "Show ^8(Not supported in PoB yet) ^7next to unsupported mods\nRequires PoB to restart for it to take effect"),
    (Check::InvertSliderScrollDirection, "Invert slider scroll direction:", "Default scroll direction is:\nScroll Up = Move right\nScroll Down = Move left"),
];

impl OptionsPopup {
    /// Draws the popup and applies its edits to `settings`.
    pub fn show(&mut self, ctx: &egui::Context, settings: &mut Settings, default_build_path: &str) -> Outcome {
        let screen = ctx.content_rect().size();
        let two_columns = screen.y < ONE_COLUMN_HEIGHT && screen.x >= COLUMN_WIDTH * 2.0;
        let mut edits = Vec::new();
        let mut outcome = Outcome::Open;
        crate::widgets::popup::modal(ctx, "Options", |ui| {
            let body = |ui: &mut Ui, edits: &mut Vec<Edit>| {
                if two_columns {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| self.app_section(ui, settings, default_build_path, edits));
                        ui.vertical(|ui| self.build_section(ui, settings, edits));
                    });
                } else {
                    self.app_section(ui, settings, default_build_path, edits);
                    self.build_section(ui, settings, edits);
                }
            };
            egui::ScrollArea::vertical().max_height(screen.y - 110.0).show(ui, |ui| body(ui, &mut edits));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 170.0) / 2.0);
                if ui.add_sized([80.0, 20.0], egui::Button::new("Save")).clicked() || crate::widgets::popup::enter(ui) {
                    outcome = Outcome::Saved;
                }
                if ui.add_sized([80.0, 20.0], egui::Button::new("Cancel")).clicked() || crate::widgets::popup::escape(ui) {
                    outcome = Outcome::Cancelled;
                }
            });
        });
        for edit in edits {
            self.edit(settings, edit);
        }
        outcome
    }

    fn app_section(&self, ui: &mut Ui, settings: &Settings, default_build_path: &str, edits: &mut Vec<Edit>) {
        section_header(ui, "Application options");
        row(ui, "Connection Protocol:", "Changes which protocol is used when downloading updates and importing builds.", |ui| {
            let current = PROTOCOLS.iter().find(|(_, p)| *p == self.protocol).map_or("Auto", |(l, _)| l);
            let labels: Vec<&str> = PROTOCOLS.iter().map(|(l, _)| *l).collect();
            let selected = PROTOCOLS.iter().position(|(_, p)| *p == self.protocol);
            if let Some(i) = crate::widgets::dropdown::Dropdown::new("options_protocol").width(100.0).selected_text(current).show(ui, selected, &labels).chosen {
                edits.push(Edit::Protocol(PROTOCOLS[i].1));
            }
        });
        row(ui, "Proxy server:", "", |ui| {
            let labels: Vec<&str> = PROXY_SCHEMES.iter().map(|(l, _)| *l).collect();
            if let Some(i) = crate::widgets::dropdown::Dropdown::new("options_proxy_type").width(80.0).show(ui, Some(self.proxy_scheme), &labels).chosen {
                edits.push(Edit::ProxyScheme(i));
            }
            let mut host = self.proxy_host.clone();
            if ui.add(crate::widgets::edit::Edit::singleline(&mut host).width(206.0)).changed() {
                edits.push(Edit::ProxyHost(host));
            }
        });
        let dpi_tip = "Overrides Windows DPI scaling inside Path of Building.\nChoose a percentage between 100% and 250% or revert to the system default.";
        row(ui, "UI scaling override:", dpi_tip, |ui| {
            let current = DPI_SCALES.iter().find(|(_, p)| *p == settings.dpi_scale_override_percent).map_or("Use system default", |(l, _)| l);
            let labels: Vec<&str> = DPI_SCALES.iter().map(|(l, _)| *l).collect();
            let selected = DPI_SCALES.iter().position(|(_, p)| *p == settings.dpi_scale_override_percent);
            if let Some(i) = crate::widgets::dropdown::Dropdown::new("options_dpi").width(150.0).selected_text(current).show(ui, selected, &labels).chosen {
                edits.push(Edit::DpiScale(DPI_SCALES[i].1));
            }
        });
        let path_tip = format!("Overrides the default save location for builds.\nThe default location is: '{default_build_path}'");
        row(ui, "Build save path:", &path_tip, |ui| {
            let mut path = self.build_path.clone();
            if ui.add(crate::widgets::edit::Edit::singleline(&mut path).width(290.0)).changed() {
                edits.push(Edit::BuildPath(path));
            }
        });
        row(ui, "Node Power colours:", "Changes the colour scheme used for the node power display on the passive tree.", |ui| {
            let current = NODE_POWER_THEMES.iter().find(|(_, t)| *t == settings.node_power_theme).map_or("", |(l, _)| l);
            let labels: Vec<&str> = NODE_POWER_THEMES.iter().map(|(l, _)| *l).collect();
            let selected = NODE_POWER_THEMES.iter().position(|(_, t)| *t == settings.node_power_theme);
            if let Some(i) = crate::widgets::dropdown::Dropdown::new("options_node_power").width(100.0).selected_text(current).show(ui, selected, &labels).chosen {
                edits.push(Edit::NodePowerTheme(NODE_POWER_THEMES[i].1));
            }
        });
        let colors = [
            ("Hex colour for positive values:", "positive values in breakdowns", "0x33FF77"),
            ("Hex colour for negative values:", "negative values in breakdowns", "0xDD0022"),
            ("Hex colour for highlight nodes:", "highlighting nodes in passive tree search", "0xFF0000"),
        ];
        for (slot, (label, what, default)) in colors.into_iter().enumerate() {
            let tip = format!(
                "Overrides the default hex colour for {what}. \nExpected format is 0x000000. The default value is {default}.\nIf updating while inside a build, please re-load the build after saving."
            );
            row(ui, label, &tip, |ui| {
                let mut text = self.colors[slot].clone();
                if ui.add(crate::widgets::edit::Edit::singleline(&mut text).width(100.0).limit(8)).changed() {
                    edits.push(Edit::Color(slot, text));
                }
            });
        }
        for (check, label, tip) in APP_CHECKS {
            check_row(ui, settings, check, label, tip, edits);
        }
    }

    fn build_section(&self, ui: &mut Ui, settings: &Settings, edits: &mut Vec<Edit>) {
        section_header(ui, "Build-related options");
        check_row(ui, settings, Check::ShowThousandsSeparators, "Show thousands separators:", "", edits);
        let fmt = &settings.number_format;
        row(ui, "Thousands separator:", "", |ui| {
            let mut text = fmt.thousands_separator.clone();
            if ui.add(crate::widgets::edit::Edit::singleline(&mut text).width(30.0).limit(1)).changed() {
                edits.push(Edit::ThousandsSeparator(text));
            }
        });
        row(ui, "Decimal separator:", "", |ui| {
            let mut text = fmt.decimal_separator.clone();
            if ui.add(crate::widgets::edit::Edit::singleline(&mut text).width(30.0).limit(1)).changed() {
                edits.push(Edit::DecimalSeparator(text));
            }
        });
        check_row(ui, settings, Check::TitlebarName, "Show build name in window title:", "", edits);
        let numbers: [NumberField; 3] = [
            ("Default gem quality:", "Set the default quality that can be overwritten by build-related quality settings in the skill panel.", &self.gem_quality, 2, Edit::GemQuality),
            ("Default item quality:", "Set the default quality that will be applied to newly created or pasted items.", &self.item_quality, 2, Edit::ItemQuality),
            (
                "Default character level:",
                "Set the default level of your builds. If this is higher than 1, manual level mode will be enabled by default in new builds.",
                &self.char_level,
                3,
                Edit::CharLevel,
            ),
        ];
        for (label, tip, value, limit, make) in numbers {
            row(ui, label, tip, |ui| {
                let mut text = value.clone();
                if ui.add(crate::widgets::edit::Edit::number(&mut text, crate::widgets::edit::Filter::Digits).width(80.0).limit(limit)).changed() {
                    edits.push(make(text));
                }
            });
        }
        row(ui, "Default item affix quality:", "", |ui| {
            let mut value = settings.default_item_affix_quality;
            if crate::widgets::slider::Slider::new(&mut value).size(200.0, 20.0).show(ui).changed() {
                edits.push(Edit::AffixQuality(value));
            }
            ui.label(format!("{}%", pob_core::lua_fmt::num_to_string(settings.default_item_affix_quality * 100.0)));
        });
        for (check, label, tip) in BUILD_CHECKS {
            check_row(ui, settings, check, label, tip, edits);
        }
    }
}

fn section_header(ui: &mut Ui, title: &str) {
    egui::Frame::new().stroke(egui::Stroke::new(1.0, Color32::from_gray(153))).inner_margin(4.0).show(ui, |ui| {
        ui.set_width(COLUMN_WIDTH - 30.0);
        ui.vertical_centered(|ui| ui.label(colored_job(&format!("^7{title}"), FontId::proportional(16.0), Color32::WHITE)));
    });
    ui.add_space(6.0);
}

/// A right-aligned label at 45% of the column, then the control.
fn row(ui: &mut Ui, label: &str, tip: &str, add: impl FnOnce(&mut Ui)) {
    labeled_row(ui, label, tip, |ui, _| add(ui));
}

/// A row whose control also gets the label's response (a check box toggled by its label).
fn labeled_row(ui: &mut Ui, label: &str, tip: &str, add: impl FnOnce(&mut Ui, &egui::Response)) {
    ui.horizontal(|ui| {
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        let text = colored_job(&format!("^7{label}"), FontId::proportional(14.0), Color32::WHITE);
        let response = ui.allocate_ui_with_layout(egui::vec2(LABEL_WIDTH - 4.0, 20.0), layout, |ui| {
            ui.set_min_width(LABEL_WIDTH - 4.0);
            ui.add(egui::Label::new(text).sense(egui::Sense::click()))
        });
        let response = response.inner;
        let inner = ui.scope(|ui| add(ui, &response)).response;
        if !tip.is_empty() {
            let tip = colored_job(&format!("^7{tip}"), FontId::proportional(14.0), Color32::WHITE);
            response.on_hover_text(tip.clone());
            inner.on_hover_text(tip);
        }
    });
}

fn check_row(ui: &mut Ui, settings: &Settings, check: Check, label: &str, tip: &str, edits: &mut Vec<Edit>) {
    labeled_row(ui, label, tip, |ui, label| {
        let mut on = check.get(settings);
        let response = ui.add(egui::Checkbox::without_text(&mut on));
        if crate::widgets::check::label_toggles(label, response, &mut on).changed() {
            edits.push(Edit::Check(check, on));
        }
    });
}
