//! `pob-export browse`: the window of the Lua tool's table view (`Export/Main.lua`). The
//! left side holds the source picker, the league label and the table list; the right
//! side shows the selected table's rows, with the spec column editor above them.

mod grid;
mod smoke;
mod sources;
mod spec_editor;

use std::path::PathBuf;
use std::thread::JoinHandle;

use anyhow::Result;
use eframe::egui::{self, Color32, Key, RichText, Ui};

use super::model::{self, Browser};
use super::rows::ColKind;
pub use smoke::Smoke;
use spec_editor::ColEdit;

/// Launch options: where the settings live, plus the state a screenshot run starts in.
#[derive(Default)]
pub struct Options {
    pub root: PathBuf,
    pub settings: PathBuf,
    pub smoke: Option<Smoke>,
    pub search: Option<String>,
    pub table: Option<String>,
    pub filter: Option<String>,
    /// Column label to sort by (`#` for the row number).
    pub sort: Option<String>,
    pub sort_desc: bool,
    pub edit_spec: bool,
    /// Spec column to select, by name.
    pub col: Option<String>,
    /// Show cells as raw hex, as holding ALT does.
    pub raw: bool,
    pub sources: bool,
}

pub fn run(options: Options) -> Result<()> {
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1600.0, 900.0]).with_min_inner_size([900.0, 500.0]).with_title("Dat View (PoE2)"),
        ..Default::default()
    };
    eframe::run_native("Dat View (PoE2)", native, Box::new(move |cc| Ok(Box::new(BrowseApp::new(cc, options))))).map_err(|e| anyhow::anyhow!("{e}"))
}

struct BrowseApp {
    browser: Browser,
    /// The filter box's text; applied on Enter.
    filter_buf: String,
    col_edit: ColEdit,
    sources_popup: Option<sources::SourcesPopup>,
    extracting: Option<JoinHandle<Result<usize>>>,
    grid: grid::Grid,
    force_raw: bool,
    focus_search: bool,
    /// Scroll the table list to the current table on the next frame.
    reveal_table: bool,
    smoke: Option<Smoke>,
}

impl BrowseApp {
    fn new(cc: &eframe::CreationContext<'_>, options: Options) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let mut browser = Browser::open(&options.root, &options.settings);
        browser.search = options.search.unwrap_or_default();
        browser.edit_spec = options.edit_spec;
        if let Some(name) = &options.table {
            let index = browser.store.as_ref().and_then(|s| s.try_dat(name)).map(|t| t.index());
            browser.select_table(index);
        }
        if let Some(filter) = &options.filter {
            browser.apply_filter(filter);
        }
        if let Some(label) = &options.sort {
            let col = browser.columns().into_iter().find(|c| column_label(&browser, *c) == *label);
            if let Some(col) = col {
                browser.sort_by(col, options.raw);
                if options.sort_desc {
                    browser.sort_by(col, options.raw);
                }
            }
        }
        if let Some(name) = &options.col {
            let index = browser.spec_cols().iter().position(|c| c.name == *name);
            browser.select_col(index);
        }
        let filter_buf = browser.view.as_ref().map(|v| v.filter.clone()).unwrap_or_default();
        let sources_popup = options.sources.then(|| sources::SourcesPopup::new(&browser));
        Self { browser, filter_buf, col_edit: ColEdit::default(), sources_popup, extracting: None, grid: grid::Grid::default(), force_raw: options.raw, focus_search: false, reveal_table: true, smoke: options.smoke }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        let (ctrl_f, escape, ctrl_f5) = ctx.input(|i| (i.modifiers.command && i.key_pressed(Key::F), i.key_pressed(Key::Escape), i.modifiers.command && i.key_pressed(Key::F5)));
        if ctrl_f {
            self.focus_search = true;
        }
        if escape && self.sources_popup.is_none() && ctx.memory(|m| m.focused().is_none()) {
            self.browser.select_table(None);
        }
        if ctrl_f5 {
            self.start_extract();
        }
    }

    fn start_extract(&mut self) {
        let Some(source) = self.browser.current_source().cloned() else { return };
        if self.extracting.is_some() {
            return;
        }
        let root = self.browser.root().to_path_buf();
        self.extracting = Some(std::thread::spawn(move || model::reextract(&root, &source)));
    }

    fn poll_extract(&mut self, ctx: &egui::Context) {
        let Some(handle) = &self.extracting else { return };
        if !handle.is_finished() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
            return;
        }
        let result = self.extracting.take().unwrap().join();
        let index = self.browser.settings.current_index().unwrap_or(0);
        self.browser.load_source(index);
        self.browser.status = Some(match result {
            Ok(Ok(n)) => format!("Extracted {n} files"),
            Ok(Err(e)) => format!("Extraction failed: {e:#}"),
            Err(_) => "Extraction panicked".into(),
        });
    }

    fn side_panel(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Data from:");
            ui.label(RichText::new(self.browser.league.as_deref().unwrap_or("Unknown")).strong());
        });
        ui.horizontal(|ui| {
            if ui.button("Edit Sources...").clicked() {
                self.sources_popup = Some(sources::SourcesPopup::new(&self.browser));
            }
            let can_extract = self.extracting.is_none() && self.browser.current_source().is_some_and(|s| !s.ggpk_path.trim().is_empty());
            let label = if self.extracting.is_some() { "Extracting..." } else { "Re-extract" };
            ui.add_enabled(can_extract, egui::Button::new(label)).on_hover_text("Delete the extracted tables and extract them again from the game (Ctrl+F5)").clicked().then(|| self.start_extract());
        });
        self.source_dropdown(ui);
        let search = ui.add(egui::TextEdit::singleline(&mut self.browser.search).hint_text("Search").desired_width(f32::INFINITY));
        if std::mem::take(&mut self.focus_search) {
            search.request_focus();
        }
        ui.horizontal(|ui| {
            let save = ui.add_enabled(self.browser.spec_dirty, egui::Button::new("Save spec"));
            if save.on_hover_text(self.browser.spec_path.display().to_string()).clicked()
                && let Err(e) = self.browser.save_spec()
            {
                self.browser.status = Some(format!("{e:#}"));
            }
            if self.browser.spec_dirty {
                ui.colored_label(Color32::YELLOW, "spec edited");
            }
        });
        if let Some(status) = &self.browser.status {
            ui.label(RichText::new(status).small().color(Color32::LIGHT_RED));
        }
        ui.separator();
        self.table_list(ui);
    }

    fn source_dropdown(&mut self, ui: &mut Ui) {
        let current = self.browser.settings.current_index();
        let text = current.map(|i| self.browser.settings.sources[i].label.clone()).unwrap_or_default();
        let mut chosen = None;
        egui::ComboBox::from_id_salt("dat_source").width(ui.available_width() - 8.0).selected_text(text).show_ui(ui, |ui| {
            for (i, source) in self.browser.settings.sources.iter().enumerate() {
                if ui.selectable_label(Some(i) == current, &source.label).clicked() {
                    chosen = Some(i);
                }
            }
        });
        if let Some(i) = chosen {
            self.browser.load_source(i);
            self.filter_buf.clear();
        }
    }

    /// `DatListControl`: the filtered table names; a letter typed while no text box has
    /// focus jumps to the next table starting with it.
    fn table_list(&mut self, ui: &mut Ui) {
        let tables = self.browser.table_list();
        let Some(store) = self.browser.store.clone() else { return };
        let current = self.browser.view.as_ref().map(|v| v.table);
        let mut chosen = None;
        let row_h = 18.0;
        let mut area = egui::ScrollArea::vertical().auto_shrink(false);
        if std::mem::take(&mut self.reveal_table)
            && let Some(pos) = current.and_then(|c| tables.iter().position(|&t| t == c))
        {
            area = area.vertical_scroll_offset((pos as f32 - 10.0).max(0.0) * (row_h + ui.spacing().item_spacing.y));
        }
        area.show_rows(ui, row_h, tables.len(), |ui, range| {
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                for &t in &tables[range] {
                    if ui.selectable_label(Some(t) == current, &store.tables[t].name).clicked() {
                        chosen = Some(t);
                    }
                }
            });
        });
        if chosen.is_none()
            && let Some(letter) = self.typed_letter(ui.ctx())
        {
            chosen = next_starting_with(&tables, current, letter, |t| &store.tables[t].name);
        }
        if let Some(t) = chosen {
            self.select_table(Some(t));
        }
    }

    /// A letter typed while no text box has focus.
    fn typed_letter(&self, ctx: &egui::Context) -> Option<char> {
        if ctx.memory(|m| m.focused().is_some()) || self.sources_popup.is_some() {
            return None;
        }
        ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Text(t) if i.modifiers.is_none() => t.chars().next().filter(char::is_ascii_alphabetic),
                _ => None,
            })
        })
    }

    fn select_table(&mut self, table: Option<usize>) {
        self.browser.select_table(table);
        self.filter_buf = self.browser.view.as_ref().map(|v| v.filter.clone()).unwrap_or_default();
        self.grid.sel_row = None;
    }

    fn main_panel(&mut self, ui: &mut Ui) {
        if self.browser.view.is_none() {
            self.overview(ui);
            return;
        }
        let raw = self.force_raw || ui.input(|i| i.modifiers.alt);
        ui.horizontal(|ui| {
            let label = if self.browser.edit_spec { "Done <<" } else { "Edit >>" };
            if ui.button(label).clicked() {
                self.browser.edit_spec = !self.browser.edit_spec;
                if self.browser.edit_spec && self.browser.selected_col().is_none() {
                    self.browser.select_col(Some(0));
                }
            }
            if self.browser.edit_spec {
                ui.add_enabled(self.browser.can_add_col(), egui::Button::new("Add")).clicked().then(|| self.browser.add_col());
            }
            let name = self.browser.table_name().unwrap_or_default().to_string();
            let t = &self.browser.store.as_ref().unwrap().tables[self.browser.view.as_ref().unwrap().table];
            ui.label(RichText::new(format!("{name}: {} rows of {} bytes, spec covers {}", t.row_count, t.row_size, t.spec_size)).weak());
        });
        if self.browser.edit_spec {
            spec_editor::show(ui, &mut self.browser, &mut self.col_edit);
        }
        self.filter_bar(ui);
        match self.grid.show(ui, &self.browser, raw) {
            Some(grid::Action::Sort(col)) => self.browser.sort_by(col, raw),
            Some(grid::Action::Resize(col, width)) => self.browser.resize_col(col, width),
            None => {}
        }
    }

    /// `controls.filter` with its error label and the ALT hint.
    fn filter_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let edit = egui::TextEdit::singleline(&mut self.filter_buf).hint_text("Filter").desired_width(800.0).font(egui::TextStyle::Monospace);
            let resp = ui.add(edit).on_hover_text("Takes a Lua expression that returns true or false for a row.\nE.g. `Id:match(\"test\")` or for a key column, `Col and Col.Id:match(\"test\")`");
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                let filter = self.filter_buf.clone();
                self.browser.apply_filter(&filter);
                self.grid.sel_row = None;
            }
            let view = self.browser.view.as_ref().unwrap();
            match &view.filter_error {
                Some(error) => ui.colored_label(Color32::LIGHT_RED, error),
                None => ui.label(RichText::new(format!("{} rows", view.rows.len())).weak()),
            };
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label("Hold ALT to show raw data."));
        });
    }

    fn overview(&self, ui: &mut Ui) {
        ui.heading("Dat View");
        match &self.browser.store {
            Some(store) => ui.label(format!("{} tables loaded. Pick one on the left (Ctrl+F searches); Escape closes it.", store.tables.len())),
            None => ui.label("No tables loaded. Use Edit Sources... to point at an extraction, or run `pob-export extract`."),
        };
        ui.label(format!("Spec: {}", self.browser.spec_path.display()));
    }
}

impl eframe::App for BrowseApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.keys(&ctx);
        self.poll_extract(&ctx);
        egui::Panel::left("dat_side").exact_size(260.0).resizable(false).show(ui, |ui| self.side_panel(ui));
        egui::CentralPanel::default().show(ui, |ui| self.main_panel(ui));
        if let Some(popup) = &mut self.sources_popup
            && !popup.show(&ctx, &mut self.browser)
        {
            self.sources_popup = None;
        }
        if let Some(smoke) = &mut self.smoke {
            smoke.frame(&ctx);
        }
    }

    fn on_exit(&mut self) {
        if self.smoke.is_some() {
            return;
        }
        if let Err(e) = self.browser.save_settings() {
            eprintln!("saving settings: {e:#}");
        }
        if self.browser.spec_dirty
            && let Err(e) = self.browser.save_spec()
        {
            eprintln!("saving spec: {e:#}");
        }
    }
}

/// `DatListClass:OnAnyKeyDown`: the next table after the current one whose name starts
/// with `letter`, wrapping around.
fn next_starting_with<'a>(tables: &[usize], current: Option<usize>, letter: char, name: impl Fn(usize) -> &'a str) -> Option<usize> {
    let start = current.and_then(|c| tables.iter().position(|&t| t == c)).map_or(0, |p| p + 1);
    let letter = letter.to_ascii_lowercase();
    (0..tables.len()).map(|i| tables[(start + i) % tables.len()]).find(|&t| name(t).starts_with(letter))
}

/// A grid column's header text (`#`, the spec column's name, or blank for the trailing bytes).
fn column_label(browser: &Browser, col: ColKind) -> String {
    match col {
        ColKind::RowNumber => "#".into(),
        ColKind::Spec(i) => browser.spec_cols().get(i).map(|c| c.name.clone()).unwrap_or_default(),
        ColKind::Trailing => String::new(),
    }
}

/// Mouse wheel steps this frame, up positive, as SimpleGraphic's WHEELUP / WHEELDOWN keys.
fn wheel_notches(ui: &Ui) -> i64 {
    ui.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                egui::Event::MouseWheel { delta, .. } if delta.y != 0.0 => Some(delta.y.signum() as i64),
                _ => None,
            })
            .sum()
    })
}
