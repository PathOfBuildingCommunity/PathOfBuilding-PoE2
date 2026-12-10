//! The Party tab (`Classes/PartyTab.lua`): buffs, curses and stats exported by other builds
//! ("Export Support"), imported here and applied to this build's calculation.

mod import;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use anyhow::{Context as _, Result};
use eframe::egui::{self, Color32, FontId, Id, ScrollArea, Ui};
use pob_build::BuildDocument;
use pob_build::sections::PARTY_DESTINATIONS;
use pob_engine::party::parse::BuffKind;
use pob_engine::party::{self, Summaries};

use super::import::code::{CodeInput, CodeState, classify, normalised_text};
use super::import::sites::{SITES, connection, download_build};
use super::import::task::Task;
use super::{AppContext, Tab};
use crate::build::state::BuildState;
use crate::format::colored_job;
use crate::widgets::zoom::Zoom;

const DESCRIPTION: &str = "^7To import a build it must be exported with \"Export support\" enabled in the import/export tab\n\
Auras with the highest effect will take priority, your curses will take priority over a support's\n\n\
All of these effects can be found in the Calcs tab";

const SIMPLE_ENEMY_CONDITIONS: &str = "^7---------------------------\n";

/// `bufferHeightSmall`: an advanced box's height while another box of its column is the
/// one shown large.
const SMALL_BOX_HEIGHT: f32 = 106.0;
const LINE_HEIGHT: f32 = 14.0;

/// A box of the tab: its `ImportedBuffs` name, heading and summary when collapsed.
struct BoxView {
    name: &'static str,
    heading: &'static str,
    summary: Summary,
    /// The box of its column shown large while no other box of the column has focus.
    large_by_default: bool,
}

enum Summary {
    None,
    Buffs(BuffKind),
    EnemyConditions,
    EnemyMods,
}

const LEFT_BOXES: [BoxView; 3] = [
    BoxView { name: "Aura", heading: "Auras", summary: Summary::Buffs(BuffKind::Aura), large_by_default: true },
    BoxView { name: "Warcry Skills", heading: "Warcry Skills", summary: Summary::Buffs(BuffKind::Warcry), large_by_default: false },
    BoxView { name: "Link Skills", heading: "Link Skills", summary: Summary::Buffs(BuffKind::Link), large_by_default: false },
];

const RIGHT_BOXES: [BoxView; 4] = [
    BoxView { name: "PartyMemberStats", heading: "Party Member Stats", summary: Summary::None, large_by_default: false },
    BoxView { name: "EnemyConditions", heading: "Enemy Conditions", summary: Summary::EnemyConditions, large_by_default: false },
    BoxView { name: "EnemyMods", heading: "Enemy Modifiers", summary: Summary::EnemyMods, large_by_default: false },
    BoxView { name: "Curse", heading: "Curses", summary: Summary::Buffs(BuffKind::Curse), large_by_default: true },
];

#[derive(Default)]
pub struct PartyTab {
    /// Labels from the last parse; `None` until the tab first parses the document.
    summaries: Option<Summaries>,
    code: String,
    code_state: CodeState,
    download: Option<Task<String>>,
    /// Each advanced box's text size (`allowZoom`).
    zooms: BTreeMap<&'static str, Zoom>,
}

impl PartyTab {
    pub fn new() -> Self {
        Self::default()
    }

    /// "Rebuild All": reparses every box into the calculation.
    fn rebuild_all(&mut self, build: &mut BuildState) {
        let effects = party::parse_all(&build.doc.party);
        party::install(&build.calc, effects.members, effects.enemy_mods);
        self.summaries = Some(effects.summaries);
        build.recalc();
    }

    fn start_import(&mut self, ui: &Ui, build: &mut BuildState) {
        match self.code_state.input.clone() {
            CodeInput::Site { site, url } => {
                let site = &SITES[site];
                let connection = connection();
                self.download = Some(Task::spawn(ui.ctx(), move || download_build(&url, Some(site), &connection)));
            }
            CodeInput::Xml(xml) => self.finish_import(&xml, build),
            _ => {}
        }
    }

    fn poll_download(&mut self, build: &mut BuildState) {
        let Some(result) = self.download.as_ref().and_then(Task::poll) else { return };
        self.download = None;
        match result {
            Ok(code) => {
                self.code_state = classify(&code, false);
                if let CodeInput::Xml(xml) = self.code_state.input.clone() {
                    self.finish_import(&xml, build);
                }
            }
            Err(e) => self.code_state = CodeState { input: CodeInput::Invalid, detail: format!("^1{e:#}") },
        }
    }

    fn finish_import(&mut self, xml: &str, build: &mut BuildState) {
        match exported_buffs(xml) {
            Ok(exported) => {
                import::merge(&mut build.doc.party, &exported);
                build.unsaved = true;
                self.rebuild_all(build);
            }
            Err(e) => self.code_state.detail = format!("^1{e:#}"),
        }
    }

    fn controls(&mut self, ui: &mut Ui, build: &mut BuildState) {
        label(ui, DESCRIPTION);
        ui.add_space(12.0);
        label(ui, "^7Enter a build code/URL below:");
        ui.horizontal(|ui| {
            let response = ui.add(crate::widgets::edit::Edit::singleline(&mut self.code).width(328.0));
            if response.changed() {
                self.code_state = classify(&self.code, false);
                if let Some(url) = normalised_text(&self.code_state) {
                    self.code = url.to_string();
                }
            }
            label(ui, &self.code_state.detail);
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && self.can_import() {
                self.start_import(ui, build);
            }
        });
        ui.horizontal(|ui| {
            let party = &mut build.doc.party;
            let selected = PARTY_DESTINATIONS.iter().position(|d| *d == party.destination);
            let output = crate::widgets::dropdown::Dropdown::new("party_destination").width(160.0).selected_text(party.destination.as_str()).show(ui, selected, &PARTY_DESTINATIONS);
            if let Some(i) = output.chosen {
                party.destination = PARTY_DESTINATIONS[i].to_string();
                build.unsaved = true;
            }
            output.response.on_hover_text("Destination for Import/clear\nCurrently Links Skills do not export");
            let label = if self.download.is_some() { "Retrieving paste.." } else { "Import" };
            if ui.add_enabled(self.can_import(), egui::Button::new(label).min_size([160.0, 20.0].into())).clicked() {
                self.start_import(ui, build);
            }
            let append = ui.checkbox(&mut build.doc.party.append, "Append").on_hover_text(
                "This sets the import button to append to the current party lists instead of replacing them (curses will still replace)",
            );
            if append.changed() {
                build.unsaved = true;
            }
            if ui.add(egui::Button::new("Clear").min_size([160.0, 20.0].into())).on_hover_text("Clears all the party tab imported data").clicked() {
                import::clear(&mut build.doc.party);
                build.unsaved = true;
                self.rebuild_all(build);
            }
        });
        ui.horizontal(|ui| {
            let advanced = ui.checkbox(&mut build.doc.party.show_advanced_tools, "Show Advanced Info").on_hover_text(
                "This shows the advanced info like what stats each aura/curse etc are adding, as well as enables the ability to edit them without a re-export\n\
                 Do not edit any boxes unless you know what you are doing, use copy/paste or import instead",
            );
            if advanced.changed() {
                build.unsaved = true;
            }
            let disable = ui.add(egui::Button::new("Disable Party Effects").min_size([160.0, 20.0].into())).on_hover_text(
                "Removes the effects of the supports, without removing the data\nUse \"rebuild all\" to apply the effects again",
            );
            if disable.clicked() {
                party::install(&build.calc, Default::default(), Vec::new());
                build.recalc();
            }
            let rebuild = ui.add(egui::Button::new("Rebuild All").min_size([160.0, 20.0].into())).on_hover_text(
                "Reparse all the inputs in case they have been disabled or they have changed since loading the build or importing",
            );
            if rebuild.clicked() {
                self.rebuild_all(build);
            }
        });
    }

    fn can_import(&self) -> bool {
        self.code_state.input.is_valid() && self.download.is_none()
    }

    /// The boxes of a column. In the advanced view the focused box grows to the column's
    /// free height and the others shrink, as the Lua boxes' `height` functions do.
    fn boxes(&mut self, ui: &mut Ui, build: &mut BuildState, boxes: &[BoxView], view_height: f32) {
        let advanced = build.doc.party.show_advanced_tools;
        let summaries = self.summaries.clone().unwrap_or_default();
        let any_focused = LEFT_BOXES.iter().chain(&RIGHT_BOXES).any(|b| ui.memory(|m| m.has_focus(box_id(b))));
        let focused = boxes.iter().position(|b| ui.memory(|m| m.has_focus(box_id(b))));
        let large = focused.or_else(|| boxes.iter().position(|b| b.large_by_default));
        let label_height = ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y * 2.0 + 8.0;
        let used = ui.cursor().top() - ui.min_rect().top();
        let large_height = (view_height - used - label_height * boxes.len() as f32 - SMALL_BOX_HEIGHT * (boxes.len() as f32 - 1.0)).max(SMALL_BOX_HEIGHT);
        for (index, view) in boxes.iter().enumerate() {
            label(ui, &format!("^7{}", view.heading));
            if advanced {
                let id = box_id(view);
                let zoom = self.zooms.entry(view.name).or_insert(Zoom::new(LINE_HEIGHT));
                let font = FontId::monospace(zoom.line_height() - 2.0);
                let height = if Some(index) == large { large_height } else { SMALL_BOX_HEIGHT };
                let rows = ((height - 4.0) / ui.fonts_mut(|f| f.row_height(&font))).floor().max(1.0) as usize;
                let text = build.doc.party.imported_buffs.entry(view.name.to_string()).or_default();
                let response = ui.add(crate::widgets::edit::Edit::multiline(text, rows).id(id).font(font).width(f32::INFINITY));
                if response.changed() {
                    build.unsaved = true;
                }
                let has_focus = response.has_focus();
                zoom.update(ui, has_focus, has_focus || (response.hovered() && !any_focused));
            } else {
                match view.summary {
                    Summary::None => {}
                    Summary::Buffs(kind) => label(ui, summaries.get(kind)),
                    Summary::EnemyConditions => label(ui, SIMPLE_ENEMY_CONDITIONS),
                    Summary::EnemyMods => label(ui, &summaries.enemy_mods),
                }
            }
            ui.add_space(8.0);
        }
    }
}

impl Tab for PartyTab {
    fn ui(&mut self, ui: &mut Ui, _ctx: &AppContext, build: &mut BuildState) {
        if self.summaries.is_none() {
            self.summaries = Some(party::parse_all(&build.doc.party).summaries);
        }
        self.poll_download(build);
        let view_height = ui.available_height() - 16.0;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            egui::Frame::NONE.inner_margin(8.0).show(ui, |ui| {
                ui.columns(2, |columns| {
                    self.controls(&mut columns[0], build);
                    columns[0].add_space(16.0);
                    self.boxes(&mut columns[0], build, &LEFT_BOXES, view_height);
                    self.boxes(&mut columns[1], build, &RIGHT_BOXES, view_height);
                });
            });
        });
    }
}

/// The `ExportedBuffs` of a build's XML.
fn exported_buffs(xml: &str) -> Result<Vec<(String, String)>> {
    let doc = BuildDocument::load(xml).context("Error loading the imported build")?;
    Ok(doc.party.exported_buffs)
}

fn box_id(view: &BoxView) -> Id {
    Id::unique(("party_box", view.name))
}

fn label(ui: &mut Ui, text: &str) {
    ui.label(colored_job(text, FontId::proportional(14.0), Color32::WHITE));
}
