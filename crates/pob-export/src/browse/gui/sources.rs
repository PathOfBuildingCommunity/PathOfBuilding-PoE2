//! "Manage GGPK versions" (`main:OpenPathPopup` with `GGPKSourceListControl`): the
//! sources with their spec files, New / Delete, and double-click to edit one.

use eframe::egui::{self, Ui};

use crate::browse::model::Browser;
use crate::browse::sources::DatSource;

pub struct SourcesPopup {
    sel: Option<usize>,
    /// The source being edited: its index (`None` for a new one) and the edit boxes.
    editing: Option<(Option<usize>, DatSource)>,
}

impl SourcesPopup {
    pub fn new(browser: &Browser) -> Self {
        Self { sel: browser.settings.current_index(), editing: None }
    }

    /// Returns false once the popup is closed.
    pub fn show(&mut self, ctx: &egui::Context, browser: &mut Browser) -> bool {
        if self.editing.is_some() {
            self.edit_dialog(ctx, browser);
            return true;
        }
        let mut open = true;
        egui::Modal::new(egui::Id::unique("dat_sources")).show(ctx, |ui| {
            ui.set_width(370.0);
            ui.heading("Manage GGPK versions");
            ui.horizontal(|ui| {
                if ui.button("New").clicked() {
                    let source = DatSource { label: String::new(), ggpk_path: String::new(), dat_file_path: String::new(), spec: "spec.lua".into() };
                    self.editing = Some((None, source));
                }
                let can_delete = self.sel.is_some() && browser.settings.sources.len() > 1;
                if ui.add_enabled(can_delete, egui::Button::new("Delete")).clicked() && browser.settings.delete(self.sel.unwrap()) {
                    self.sel = None;
                }
            });
            self.list(ui, browser);
            ui.label(egui::RichText::new("Double-click a source to edit it.").weak());
            if ui.button("Done").clicked() {
                open = false;
            }
        });
        open
    }

    fn list(&mut self, ui: &mut Ui, browser: &Browser) {
        egui::Grid::new("dat_source_list").striped(true).num_columns(2).min_col_width(80.0).show(ui, |ui| {
            ui.strong("Name");
            ui.strong("Spec File Path");
            ui.end_row();
            for (i, source) in browser.settings.sources.iter().enumerate() {
                let resp = ui.selectable_label(self.sel == Some(i), &source.label);
                ui.label(&source.spec);
                ui.end_row();
                if resp.clicked() {
                    self.sel = Some(i);
                }
                if resp.double_clicked() {
                    self.editing = Some((Some(i), source.clone()));
                }
            }
        });
    }

    /// `EditDATSource`: either a game path or an extracted-files folder, plus the spec file.
    fn edit_dialog(&mut self, ctx: &egui::Context, browser: &mut Browser) {
        let Some((index, source)) = &mut self.editing else { return };
        let mut close = false;
        let mut save = false;
        let title = if index.is_some() { "Edit DAT Source" } else { "New DAT Source" };
        egui::Modal::new(egui::Id::unique("dat_source_edit")).show(ctx, |ui| {
            ui.set_width(370.0);
            ui.heading(title);
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut source.label);
            });
            ui.label("Source from GGPK/Steam PoE path:");
            let ggpk_enabled = source.dat_file_path.trim().is_empty();
            ui.add_enabled(ggpk_enabled, egui::TextEdit::singleline(&mut source.ggpk_path).desired_width(350.0));
            ui.label("Source from DAT files:");
            let dat_enabled = source.ggpk_path.trim().is_empty();
            ui.add_enabled(dat_enabled, egui::TextEdit::singleline(&mut source.dat_file_path).desired_width(350.0));
            ui.label("Spec File location:");
            ui.add(egui::TextEdit::singleline(&mut source.spec).desired_width(350.0));
            ui.horizontal(|ui| {
                save = ui.add_enabled(source.is_complete(), egui::Button::new("Save")).clicked();
                close = ui.button("Cancel").clicked();
            });
        });
        if save {
            let (index, source) = self.editing.take().unwrap();
            let reload = match index {
                Some(i) => {
                    let was_current = browser.settings.current_index() == Some(i);
                    browser.settings.sources[i] = source;
                    was_current.then_some(i)
                }
                None => {
                    browser.settings.sources.push(source);
                    self.sel = Some(browser.settings.sources.len() - 1);
                    None
                }
            };
            if let Some(i) = reload {
                browser.load_source(i);
            }
        } else if close {
            self.editing = None;
        }
    }
}
