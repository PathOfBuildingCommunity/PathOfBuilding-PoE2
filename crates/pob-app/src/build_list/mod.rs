//! The build list screen (`Modules/BuildList.lua`, `Classes/BuildListControl.lua`).

pub mod folders;
mod history;
pub mod scan;
pub mod transfer;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, FontId, Key, Modifiers, PointerButton, RichText, Ui};

use crate::format::{color_code, colored_job};
use crate::widgets::input::command_key;
use crate::widgets::list::{self, List, ListKeys, drag_text};
use crate::paths::join_sub_path;
use history::PathHistory;
use scan::{BuildEntry, SORT_MODES, filter_list, has_invalid_name_chars, scan_folder, sort_list};

/// What the list asks the app to do.
pub enum ListAction {
    NewBuild,
    OpenBuild { path: PathBuf, name: String, sub_path: String },
}

enum Popup {
    Rename { entry: BuildEntry, copy: bool, name: String },
    NewFolder { name: String },
    ConfirmDelete { entry: BuildEntry },
    /// `DeleteBuild` on a folder that holds files or folders.
    ConfirmFolderDelete { entry: BuildEntry },
    Message { title: String, text: String },
}

pub struct BuildListScreen {
    pub sub_path: String,
    index: Vec<BuildEntry>,
    indexed_path: PathBuf,
    selected: Option<BuildEntry>,
    popup: Option<Popup>,
    session: ListSession,
}

/// What Lua's `listMode` keeps while a build is open, as it is only initialised once: the
/// search text (`main.filterBuildList`), the folder history and the cut or copied entry.
pub struct ListSession {
    filter: String,
    history: PathHistory,
    /// `copyBuild` / `cutBuild`: the entry Ctrl+C or Ctrl+X took, and whether it was cut.
    clipboard: Option<(BuildEntry, bool)>,
}

impl ListSession {
    fn new(sub_path: &str) -> Self {
        Self { filter: String::new(), history: PathHistory::new(sub_path), clipboard: None }
    }
}

/// A build or folder dragged out of the build list (`GetDragValue` "Build").
#[derive(Clone)]
struct DragBuild(BuildEntry);

impl BuildListScreen {
    /// `listMode:Init`; a session from an earlier visit keeps its search, history and cut or
    /// copied entry, and the folder change joins its history.
    pub fn new(build_path: &Path, sub_path: &str, selected_name: Option<&str>, session: Option<ListSession>) -> Self {
        let session = match session {
            Some(mut session) => {
                session.history.visit(sub_path);
                session
            }
            None => ListSession::new(sub_path),
        };
        let mut screen = Self {
            sub_path: sub_path.to_string(),
            index: Vec::new(),
            indexed_path: build_path.to_path_buf(),
            selected: None,
            popup: None,
            session,
        };
        screen.rescan(build_path);
        screen.selected = selected_name.and_then(|name| screen.index.iter().find(|e| e.sub_path == sub_path && e.build_name.as_deref() == Some(name)).cloned());
        screen
    }

    /// What the next visit to the list starts from; this list carries on with a fresh one.
    pub fn take_session(&mut self) -> ListSession {
        std::mem::replace(&mut self.session, ListSession::new(&self.sub_path))
    }

    /// The selected build's name, for the `<Mode mode="LIST">` arguments.
    pub fn selected_build_name(&self) -> Option<&str> {
        self.selected.as_ref().and_then(|e| e.build_name.as_deref())
    }

    fn rescan(&mut self, build_path: &Path) {
        self.indexed_path = build_path.to_path_buf();
        self.index = scan_folder(build_path, "");
    }

    pub fn ui(&mut self, ui: &mut Ui, build_path: &Path, sort_mode: &mut String) -> Option<ListAction> {
        if self.indexed_path != build_path {
            self.rescan(build_path);
        }
        let mut action = self.shortcuts(ui);
        ui.vertical_centered(|ui| {
            ui.set_max_width(900.0);
            action = action.take().or(self.toolbar(ui, build_path, sort_mode));
            ui.add_space(4.0);
            ui.add(crate::widgets::edit::Edit::singleline(&mut self.session.filter).hint("Search (e.g. class:invoker myfilename)").width(f32::INFINITY).clearable());
            ui.add_space(4.0);
            self.path_bar(ui, build_path);
            ui.separator();
            action = action.take().or_else(|| self.list(ui, build_path, sort_mode));
        });
        if let Some(a) = self.popup_ui(ui.ctx(), build_path) {
            action = Some(a);
        }
        action
    }

    /// `listMode:OnFrame`: Ctrl+N starts a new build, the mouse back and forward buttons step
    /// through the folder history. A dialog takes the input instead.
    fn shortcuts(&mut self, ui: &mut Ui) -> Option<ListAction> {
        if self.popup.is_some() || ui.ctx().memory(|m| m.top_modal_layer().is_some()) {
            return None;
        }
        let (back, forward) = ui.input(|i| (i.pointer.button_pressed(PointerButton::Extra1), i.pointer.button_pressed(PointerButton::Extra2)));
        let step = match (back, forward) {
            (true, _) => self.session.history.undo(),
            (_, true) => self.session.history.redo(),
            _ => None,
        };
        if let Some(sub_path) = step {
            self.sub_path = sub_path;
            self.selected = None;
        }
        ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::N)).then_some(ListAction::NewBuild)
    }

    fn toolbar(&mut self, ui: &mut Ui, build_path: &Path, sort_mode: &mut String) -> Option<ListAction> {
        let mut action = None;
        let has_sel = self.selected.is_some();
        ui.horizontal(|ui| {
            if ui.button("New").clicked() {
                action = Some(ListAction::NewBuild);
            }
            if ui.button("New Folder").clicked() {
                self.popup = Some(Popup::NewFolder { name: String::new() });
            }
            if ui.add_enabled(has_sel, egui::Button::new("Open")).clicked() {
                action = self.selected.clone().and_then(|e| self.open(&e, build_path));
            }
            if ui.add_enabled(has_sel, egui::Button::new("Copy")).clicked() {
                self.start_rename(true);
            }
            if ui.add_enabled(has_sel, egui::Button::new("Rename")).clicked() {
                self.start_rename(false);
            }
            if ui.add_enabled(has_sel, egui::Button::new("Delete")).clicked() {
                self.request_delete(build_path);
            }
            let label = SORT_MODES.iter().find(|(m, _)| m == sort_mode).map_or("Sort by Name", |(_, l)| *l);
            let labels: Vec<&str> = SORT_MODES.iter().map(|(_, l)| *l).collect();
            let selected = SORT_MODES.iter().position(|(m, _)| m == sort_mode);
            if let Some(index) = crate::widgets::dropdown::Dropdown::new("build_sort").selected_text(label).show(ui, selected, &labels).chosen {
                *sort_mode = SORT_MODES[index].0.to_string();
            }
            if ui.button("Refresh").clicked() {
                self.rescan(build_path);
            }
        });
        action
    }

    /// The breadcrumb (`PathControl`): each folder opens on click, and takes a dragged build
    /// or folder (`controls.path:ReceiveDrag`), highlighted while it can.
    fn path_bar(&mut self, ui: &mut Ui, build_path: &Path) {
        let mut folders = vec![(String::new(), "Builds".to_string())];
        let mut acc = String::new();
        for part in self.sub_path.split('/').filter(|s| !s.is_empty()) {
            acc.push_str(part);
            acc.push('/');
            folders.push((acc.clone(), part.to_string()));
        }
        let dragged = egui::DragAndDrop::payload::<DragBuild>(ui.ctx());
        let mut open = None;
        let mut dropped = None;
        ui.horizontal(|ui| {
            for (i, (path, name)) in folders.iter().enumerate() {
                if i > 0 {
                    ui.label("/");
                }
                // A single folder can't take a drop (`#self.folderList > 1`).
                let target = folders.len() > 1 && dragged.as_ref().is_some_and(|d| transfer::can_move_to_sub_path(&d.0, path));
                let response = ui.selectable_label(*path == self.sub_path, name);
                if target {
                    ui.painter().rect_filled(response.rect, 2.0, Color32::from_rgba_unmultiplied(0, 255, 0, 48));
                }
                if response.clicked() {
                    open = Some(path.clone());
                }
                if target && let Some(drag) = response.dnd_release_payload::<DragBuild>() {
                    dropped = Some((drag.0.clone(), path.clone()));
                }
            }
        });
        if let Some(path) = open {
            self.set_sub_path(path);
        }
        if let Some((entry, path)) = dropped {
            self.move_into(&entry, &path, build_path);
        }
    }

    /// Drops `entry` into the folder `target` (`ReceiveDrag`).
    fn move_into(&mut self, entry: &BuildEntry, target: &str, build_path: &Path) {
        if !transfer::can_move_to_sub_path(entry, target) {
            return;
        }
        if let Err(e) = transfer::move_entry(entry, build_path, target) {
            self.popup = Some(message("Error", e));
        }
        self.rescan(build_path);
    }

    /// `listMode:OnFrame` Ctrl+V: pastes the cut or copied entry into the current folder.
    fn paste(&mut self, build_path: &Path) {
        let Some((entry, cut)) = self.session.clipboard.take() else { return };
        match transfer::paste(&entry, cut, build_path, &self.sub_path) {
            transfer::Paste::Done => self.rescan(build_path),
            transfer::Paste::CopyPrompt => {
                let name = entry.folder_name.clone().or_else(|| entry.build_name.clone()).unwrap_or_default();
                self.popup = Some(Popup::Rename { entry, copy: true, name });
            }
            transfer::Paste::Nothing => {}
            transfer::Paste::Error(text) => {
                self.popup = Some(message("Error", text));
                self.rescan(build_path);
            }
        }
    }

    /// `DeleteBuild`: builds and non-empty folders ask first; an empty folder goes at once.
    fn request_delete(&mut self, build_path: &Path) {
        let Some(entry) = self.selected.clone() else { return };
        if !entry.is_folder() {
            self.popup = Some(Popup::ConfirmDelete { entry });
        } else if transfer::folder_is_empty(&entry.full_path(build_path)) {
            self.popup = self.delete(&entry, build_path);
        } else {
            self.popup = Some(Popup::ConfirmFolderDelete { entry });
        }
    }

    /// `PathControl:SetSubPath`: the folder change becomes an undo state.
    fn set_sub_path(&mut self, sub_path: String) {
        self.session.history.visit(&sub_path);
        self.sub_path = sub_path;
        self.selected = None;
    }

    fn list(&mut self, ui: &mut Ui, build_path: &Path, sort_mode: &str) -> Option<ListAction> {
        let mut rows = filter_list(&self.index, &self.sub_path, &self.session.filter);
        sort_list(&mut rows, sort_mode);
        let rows: Vec<BuildEntry> = rows.into_iter().cloned().collect();
        let mut action = None;
        let list = List::new(ui, "build_list");
        // The list starts selected (`listMode:SelectControl(buildList)`).
        if self.popup.is_none() && ui.memory(|m| m.focused().is_none()) {
            list.focus(ui.ctx());
        }
        let selected_index = self.selected.as_ref().and_then(|s| rows.iter().position(|e| e == s));
        let keys = if self.popup.is_none() { list.keys(ui, selected_index, rows.len()) } else { ListKeys::default() };
        if let Some(index) = keys.select {
            self.selected = Some(rows[index].clone());
        }
        if let Some(sel) = self.selected.clone() {
            if keys.enter {
                action = self.open(&sel, build_path);
            }
            if keys.rename {
                self.start_rename(false);
            }
            if keys.delete {
                self.request_delete(build_path);
            }
            if keys.copy {
                self.session.clipboard = Some((sel.clone(), false));
            }
            if keys.cut {
                self.session.clipboard = Some((sel, true));
            }
        }
        // `listMode:OnFrame` takes Ctrl+V whichever control has focus.
        if self.popup.is_none() && !ui.ctx().text_edit_focused() && (keys.paste || command_key(ui, Key::V)) {
            self.paste(build_path);
        }
        if rows.is_empty() {
            ui.label(RichText::new("No builds found.").color(Color32::GRAY));
        }
        let dragged = egui::DragAndDrop::payload::<DragBuild>(ui.ctx());
        let mut dropped = None;
        // The list is its own drag target (`dragTargetList = { path, self }`).
        let frame = list::frame(list.has_focus(ui.ctx()), dragged.is_some()).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                for (index, entry) in rows.iter().enumerate() {
                    let selected = self.selected.as_ref() == Some(entry);
                    let target = entry.folder_name.as_ref().zip(dragged.as_ref()).filter(|(folder, d)| d.0 != *entry && transfer::can_move_to_sub_path(&d.0, &format!("{}{folder}/", entry.sub_path)));
                    let response = ui
                        .horizontal(|ui| {
                            let label = self.row_label(entry);
                            let button = egui::Button::selectable(selected, label).right_text("").wrap_mode(egui::TextWrapMode::Truncate).sense(egui::Sense::click_and_drag());
                            let label = ui.add_sized([560.0, 20.0], button);
                            ui.label(colored_job(&class_label(entry), FontId::proportional(14.0), Color32::WHITE));
                            label
                        })
                        .inner;
                    list.row(&response, index);
                    response.dnd_set_drag_payload(DragBuild(entry.clone()));
                    drag_text(&response, self.name_label(entry), None);
                    if let Some((folder, _)) = target {
                        ui.painter().rect_filled(response.rect, 0.0, Color32::from_rgba_unmultiplied(0, 51, 0, 96));
                        if let Some(drag) = response.dnd_release_payload::<DragBuild>() {
                            dropped = Some((drag.0.clone(), format!("{}{folder}/", entry.sub_path)));
                        }
                    }
                    if response.clicked() || response.drag_started() {
                        self.selected = Some(entry.clone());
                    }
                    if response.double_clicked() {
                        action = self.open(entry, build_path);
                    }
                }
            });
        });
        list.finish(ui, frame.response.rect);
        if let Some((entry, target)) = dropped {
            self.move_into(&entry, &target, build_path);
        }
        action
    }

    /// The name column; a cut entry is dimmed until pasted.
    fn row_label(&self, entry: &BuildEntry) -> egui::WidgetText {
        let label = self.name_label(entry);
        if self.session.clipboard.as_ref().is_some_and(|(cut, is_cut)| *is_cut && cut == entry) {
            return colored_job(&format!("^xC0B0B0{label}"), FontId::proportional(14.0), Color32::WHITE).into();
        }
        label.into()
    }

    fn name_label(&self, entry: &BuildEntry) -> String {
        let prefix = entry.sub_path.strip_prefix(self.sub_path.as_str()).unwrap_or(&entry.sub_path);
        match &entry.folder_name {
            Some(folder) => format!(">> {prefix}{folder}"),
            None => format!("{prefix}{}", entry.build_name.as_deref().unwrap_or("?")),
        }
    }

    fn open(&mut self, entry: &BuildEntry, build_path: &Path) -> Option<ListAction> {
        if let Some(folder) = &entry.folder_name {
            self.set_sub_path(format!("{}{folder}/", entry.sub_path));
            return None;
        }
        Some(ListAction::OpenBuild {
            path: entry.full_path(build_path),
            name: entry.build_name.clone().unwrap_or_default(),
            sub_path: entry.sub_path.clone(),
        })
    }

    fn start_rename(&mut self, copy: bool) {
        let Some(entry) = self.selected.clone() else { return };
        let name = entry.folder_name.clone().or_else(|| entry.build_name.clone()).unwrap_or_default();
        self.popup = Some(Popup::Rename { entry, copy, name });
    }

    fn popup_ui(&mut self, ctx: &egui::Context, build_path: &Path) -> Option<ListAction> {
        let popup = self.popup.take()?;
        let (keep, done) = match popup {
            Popup::Rename { entry, copy, mut name } => {
                let title = format!("{} {}", if copy { "Copy" } else { "Rename" }, if entry.is_folder() { "Folder" } else { "Build" });
                let valid = rename_valid(&entry, &name, build_path);
                let mut result = None;
                modal(ctx, &title, |ui| {
                    ui.label(format!("Enter the new name for this {}:", if entry.is_folder() { "folder" } else { "build" }));
                    let edit = ui.add(crate::widgets::edit::Edit::singleline(&mut name).width(350.0));
                    crate::widgets::popup::default_focus(&edit);
                    ui.horizontal(|ui| {
                        let save = ui.add_enabled(valid, egui::Button::new("Save")).clicked() || (valid && crate::widgets::popup::enter(ui));
                        if save {
                            result = Some(self.apply_rename(&entry, &name, copy, build_path));
                        }
                        if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                            result = Some(None);
                        }
                    });
                });
                match result {
                    None => (Some(Popup::Rename { entry, copy, name }), None),
                    Some(next) => (next, None),
                }
            }
            Popup::NewFolder { mut name } => {
                let valid = !name.trim().is_empty() && !has_invalid_name_chars(&name);
                let mut result = None;
                modal(ctx, "New Folder", |ui| {
                    ui.label("Enter folder name:");
                    crate::widgets::popup::default_focus(&ui.add(crate::widgets::edit::Edit::singleline(&mut name).width(350.0)));
                    ui.horizontal(|ui| {
                        if ui.add_enabled(valid, egui::Button::new("Create")).clicked() || (valid && crate::widgets::popup::enter(ui)) {
                            let dir = join_sub_path(build_path, &self.sub_path).join(name.trim());
                            result = Some(std::fs::create_dir_all(&dir).err().map(|e| message("Error", format!("Couldn't create '{}': {e}", dir.display()))));
                            self.rescan(build_path);
                        }
                        if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                            result = Some(None);
                        }
                    });
                });
                (result.unwrap_or(Some(Popup::NewFolder { name })), None)
            }
            Popup::ConfirmDelete { entry } => {
                let mut result = None;
                let what = if entry.is_folder() { "folder" } else { "build" };
                let name = entry.folder_name.clone().or_else(|| entry.build_name.clone()).unwrap_or_default();
                modal(ctx, "Confirm Delete", |ui| {
                    ui.label(format!("Are you sure you want to delete {what}:\n{name}\nThis cannot be undone."));
                    ui.horizontal(|ui| {
                        if ui.button("Delete").clicked() || crate::widgets::popup::enter(ui) {
                            result = Some(self.delete(&entry, build_path));
                        }
                        if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                            result = Some(None);
                        }
                    });
                });
                (result.unwrap_or(Some(Popup::ConfirmDelete { entry })), None)
            }
            Popup::ConfirmFolderDelete { entry } => {
                let mut result = None;
                let name = entry.folder_name.clone().unwrap_or_default();
                modal(ctx, "Confirm Folder Delete", |ui| {
                    ui.label(format!("The folder is not empty.\nAre you sure you want to delete folder:\n{name}\nThis cannot be undone."));
                    ui.horizontal(|ui| {
                        if ui.button("Delete").clicked() || crate::widgets::popup::enter(ui) {
                            result = Some(self.delete(&entry, build_path));
                        }
                        if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                            result = Some(None);
                        }
                    });
                });
                (result.unwrap_or(Some(Popup::ConfirmFolderDelete { entry })), None)
            }
            Popup::Message { title, text } => {
                let mut closed = false;
                modal(ctx, &title, |ui| {
                    ui.label(&text);
                    closed = ui.button("Ok").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
                });
                (if closed { None } else { Some(Popup::Message { title, text }) }, None)
            }
        };
        self.popup = keep;
        done
    }

    fn apply_rename(&mut self, entry: &BuildEntry, new_name: &str, copy: bool, build_path: &Path) -> Option<Popup> {
        let dir = join_sub_path(build_path, &entry.sub_path);
        let source = entry.full_path(build_path);
        let target = if entry.is_folder() { dir.join(new_name) } else { dir.join(format!("{new_name}.xml")) };
        let result = match (copy, entry.is_folder()) {
            (true, true) => transfer::copy_dir(&source, &target),
            (true, false) => std::fs::copy(&source, &target).map(|_| ()),
            (false, _) => std::fs::rename(&source, &target),
        };
        self.rescan(build_path);
        if let Err(e) = result {
            return Some(message("Error", format!("Couldn't {} '{}': {e}", if copy { "copy" } else { "rename" }, source.display())));
        }
        self.selected = self.index.iter().find(|e| e.full_path(build_path) == target).cloned();
        None
    }

    fn delete(&mut self, entry: &BuildEntry, build_path: &Path) -> Option<Popup> {
        let path = entry.full_path(build_path);
        let result = if entry.is_folder() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        self.selected = None;
        self.rescan(build_path);
        result.err().map(|e| message("Error", format!("Couldn't delete '{}': {e}", path.display())))
    }
}

/// `GetRowValue` column 2: "Level N Class" in the class colour.
fn class_label(entry: &BuildEntry) -> String {
    if entry.build_name.is_none() {
        return String::new();
    }
    let color = entry.class_name.as_deref().and_then(|c| color_code(&c.to_uppercase())).unwrap_or("^7");
    let class = entry.ascend_class_name.as_deref().filter(|a| *a != "None").or(entry.class_name.as_deref()).unwrap_or("?");
    format!("{color}Level {} {class}", entry.level.unwrap_or(1.0).trunc() as i64)
}

/// The rename/copy dialog's validity check: a non-blank name that doesn't clash with
/// another build (renaming to a different case of the same name is allowed).
fn rename_valid(entry: &BuildEntry, name: &str, build_path: &Path) -> bool {
    if name.trim().is_empty() || has_invalid_name_chars(name) {
        return false;
    }
    let Some(build_name) = &entry.build_name else { return true };
    if name.to_lowercase() != build_name.to_lowercase() {
        return !join_sub_path(build_path, &entry.sub_path).join(format!("{name}.xml")).exists();
    }
    name != build_name
}

/// `main.buildSortMode`, which the Save As folder list also sorts by.
#[derive(Clone)]
struct SortMode(String);

pub fn publish_sort_mode(ctx: &egui::Context, sort_mode: &str) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::NULL.with("build_sort_mode"), SortMode(sort_mode.to_string())));
}

pub fn sort_mode(ctx: &egui::Context) -> String {
    ctx.data(|d| d.get_temp::<SortMode>(egui::Id::NULL.with("build_sort_mode"))).map_or_else(|| "NAME".to_string(), |m| m.0)
}

fn message(title: &str, text: String) -> Popup {
    Popup::Message { title: title.to_string(), text }
}

/// A centred modal dialog (`PopupDialog`).
pub fn modal(ctx: &egui::Context, title: &str, add: impl FnOnce(&mut Ui)) {
    crate::widgets::popup::modal(ctx, title, add);
}
