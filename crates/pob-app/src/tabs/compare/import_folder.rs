//! "Import from Folder" (`OpenImportFolderPopup`): a build list of the builds folder with
//! its breadcrumb (`PathControl`), search and sort; a build is selected, then opened with
//! Open, Enter or a double click, and a folder opened that way is browsed into.

use std::path::Path;

use eframe::egui::{self, Color32, Context, FontId, Ui};

use super::import::{Imported, Outcome};
use crate::build_list::modal;
use crate::build_list::scan::{BuildEntry, SORT_MODES, filter_list, scan_folder, sort_list};
use crate::format::{ColorCode, color_code, colored_job};
use crate::settings::{self, SettingsChange};
use crate::widgets::list::List;

const LIST_HEIGHT: f32 = 355.0;

pub struct FolderPopup {
    search: String,
    sort: String,
    sub_path: String,
    index: Vec<BuildEntry>,
    selected: Option<BuildEntry>,
    error: Option<String>,
}

impl FolderPopup {
    pub fn new(build_path: &Path, sort: &str) -> Self {
        Self { search: String::new(), sort: sort.to_string(), sub_path: String::new(), index: scan_folder(build_path, ""), selected: None, error: None }
    }

    pub fn ui(&mut self, ctx: &Context, build_path: &Path) -> Outcome {
        let mut outcome = Outcome::Open;
        let mut open: Option<BuildEntry> = None;
        let mut sub_path: Option<String> = None;
        modal(ctx, "Import from Folder", |ui| {
            ui.set_width(670.0);
            self.search_row(ui);
            sub_path = self.path_bar(ui);
            open = self.list(ui);
            if let Some(e) = self.error.as_ref() {
                ui.colored_label(ColorCode::Negative.color(), e);
            }
            ui.horizontal(|ui| {
                ui.add_space(240.0);
                let open_clicked = ui.add_enabled(self.selected.is_some(), egui::Button::new("Open").min_size(egui::vec2(80.0, 20.0))).clicked();
                if open_clicked || (crate::widgets::popup::enter(ui) && open.is_none()) {
                    open = open.take().or_else(|| self.selected.clone());
                }
                ui.add_space(20.0);
                if ui.add(egui::Button::new("Close").min_size(egui::vec2(80.0, 20.0))).clicked() || crate::widgets::popup::escape(ui) {
                    outcome = Outcome::Close;
                }
            });
        });
        if let Some(path) = sub_path {
            self.set_sub_path(build_path, path);
        }
        let Some(entry) = open else { return outcome };
        self.load(build_path, &entry).unwrap_or(outcome)
    }

    fn search_row(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let edit = crate::widgets::edit::Edit::singleline(&mut self.search).prompt("Search").placeholder("(e.g. class:invoker myfilename)").width(450.0).limit(100).clearable();
            let response = ui.add(edit);
            if response.changed() {
                self.search.retain(|c| !c.is_control() && c != '(' && c != ')');
            }
            crate::widgets::popup::default_focus(&response);
            let labels: Vec<&str> = SORT_MODES.iter().map(|(_, l)| *l).collect();
            let selected = SORT_MODES.iter().position(|(m, _)| *m == self.sort);
            if let Some(i) = crate::widgets::dropdown::Dropdown::new("compare_folder_sort").width(210.0).show(ui, selected, &labels).chosen {
                self.sort = SORT_MODES[i].0.to_string();
                settings::request(ui.ctx(), SettingsChange::BuildSortMode(self.sort.clone()));
            }
        });
    }

    /// The breadcrumb: the builds folder and each sub-folder; returns the one clicked.
    fn path_bar(&self, ui: &mut Ui) -> Option<String> {
        let mut clicked = None;
        ui.horizontal(|ui| {
            for (i, (path, label)) in breadcrumb(&self.sub_path).into_iter().enumerate() {
                if i > 0 {
                    ui.add_space(4.0);
                }
                if ui.button(label).clicked() {
                    clicked = Some(path);
                }
            }
        });
        clicked
    }

    /// The build list; returns the entry opened by Enter or a double click.
    fn list(&mut self, ui: &mut Ui) -> Option<BuildEntry> {
        let mut rows = filter_list(&self.index, &self.sub_path, &self.search);
        sort_list(&mut rows, &self.sort);
        let rows: Vec<BuildEntry> = rows.into_iter().cloned().collect();
        let list = List::new(ui, "compare_folder_list");
        let selected_index = self.selected.as_ref().and_then(|s| rows.iter().position(|e| e == s));
        let keys = list.keys(ui, selected_index, rows.len());
        if let Some(index) = keys.select {
            self.selected = Some(rows[index].clone());
            list.scroll_to(ui.ctx(), index);
        }
        let mut open = keys.enter.then(|| self.selected.clone()).flatten();
        let frame = crate::widgets::list::frame(list.has_focus(ui.ctx()), false).show(ui, |ui| {
            let area = list.scroll_rows(ui, egui::ScrollArea::vertical().max_height(LIST_HEIGHT).auto_shrink([false, false]), "compare_folder_rows", 24.0, LIST_HEIGHT);
            area.id_salt("compare_folder_rows").show(ui, |ui| {
                for (index, entry) in rows.iter().enumerate() {
                    let selected = self.selected.as_ref() == Some(entry);
                    let response = ui
                        .horizontal(|ui| {
                            let button = egui::Button::selectable(selected, name_label(entry, &self.sub_path)).wrap_mode(egui::TextWrapMode::Truncate);
                            let response = ui.add_sized([480.0, 20.0], button);
                            ui.label(colored_job(&class_label(entry), FontId::proportional(14.0), Color32::WHITE));
                            response
                        })
                        .inner;
                    list.row(&response, index);
                    if response.clicked() {
                        self.selected = Some(entry.clone());
                    }
                    if response.double_clicked() {
                        open = Some(entry.clone());
                    }
                }
            });
        });
        list.finish(ui, frame.response.rect);
        open
    }

    /// `PathControl` `onChange`: rescans the folder and drops the selection.
    fn set_sub_path(&mut self, build_path: &Path, sub_path: String) {
        if sub_path == self.sub_path {
            return;
        }
        self.sub_path = sub_path;
        self.index = scan_folder(build_path, &self.sub_path);
        self.selected = None;
    }

    /// `LoadBuild`: a folder is browsed into, a build imported; `None` keeps the popup open.
    fn load(&mut self, build_path: &Path, entry: &BuildEntry) -> Option<Outcome> {
        if let Some(folder) = &entry.folder_name {
            self.set_sub_path(build_path, format!("{}{folder}/", entry.sub_path));
            return None;
        }
        let path = entry.full_path(build_path);
        match std::fs::read_to_string(&path) {
            Ok(xml) if !xml.is_empty() => Some(Outcome::Import(Imported { xml, label: entry.build_name.clone().unwrap_or_default() })),
            Ok(_) => {
                self.error = Some("Build file is empty or unreadable.".into());
                None
            }
            Err(_) => {
                self.error = Some(format!("Couldn't open '{}'.", path.display()));
                None
            }
        }
    }
}

/// `PathControl.folderList`: (sub path, label) from the builds folder down.
fn breadcrumb(sub_path: &str) -> Vec<(String, String)> {
    let mut folders = vec![(String::new(), "Builds".to_string())];
    let mut path = String::new();
    for part in sub_path.split('/').filter(|p| !p.is_empty()) {
        path.push_str(part);
        path.push('/');
        folders.push((path.clone(), part.to_string()));
    }
    folders
}

/// `GetRowValue` column 1: search results from sub-folders show their path.
fn name_label(entry: &BuildEntry, sub_path: &str) -> String {
    let prefix = entry.sub_path.strip_prefix(sub_path).unwrap_or(&entry.sub_path);
    match &entry.folder_name {
        Some(folder) => format!(">> {prefix}{folder}"),
        None => format!("{prefix}{}", entry.build_name.as_deref().unwrap_or("?")),
    }
}

/// `GetRowValue` column 2: level and class in the class colour.
fn class_label(entry: &BuildEntry) -> String {
    if entry.build_name.is_none() {
        return String::new();
    }
    let color = entry.class_name.as_deref().and_then(|c| color_code(&c.to_uppercase())).unwrap_or("^7");
    let class = entry.ascend_class_name.as_deref().filter(|a| *a != "None").or(entry.class_name.as_deref()).unwrap_or("?");
    format!("{color}Level {} {class}", entry.level.unwrap_or(1.0).trunc() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breadcrumb_lists_each_folder_with_its_path() {
        assert_eq!(breadcrumb(""), vec![(String::new(), "Builds".to_string())]);
        assert_eq!(
            breadcrumb("Act 1/Witch/"),
            vec![(String::new(), "Builds".to_string()), ("Act 1/".to_string(), "Act 1".to_string()), ("Act 1/Witch/".to_string(), "Witch".to_string())]
        );
    }

    #[test]
    fn rows_from_sub_folders_show_their_path() {
        let build = BuildEntry { build_name: Some("Spark".into()), sub_path: "Act 1/Witch/".into(), ..Default::default() };
        assert_eq!(name_label(&build, "Act 1/"), "Witch/Spark");
        let folder = BuildEntry { folder_name: Some("Witch".into()), sub_path: "Act 1/".into(), ..Default::default() };
        assert_eq!(name_label(&folder, "Act 1/"), ">> Witch");
    }
}
