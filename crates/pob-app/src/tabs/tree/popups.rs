//! The Tree tab's bottom bar and dialogs: tree selection and management, import/export
//! links, reset, the attribute choice and the cross-class ascendancy confirmation.

use eframe::egui::{self, Rect, RichText, Ui};

use super::TreeTab;
use super::convert;
use super::manage_specs::ManageSpecs;
use super::view::{TreeView, change_class_and_ascendancy};
use crate::build::state::BuildState;
use crate::build_list::modal;
use crate::format::{ColorCode, colored_job};
use crate::settings::Settings;

pub enum Popup {
    Import { name: String, link: String, error: Option<String> },
    Export { link: String },
    ConfirmReset,
    ManageSpecs(Box<ManageSpecs>),
    ConvertVersion { version: &'static str },
    ConvertAll,
    Message { title: String, text: String },
}

/// The last entry of the spec dropdowns (`specSelect` and `compareSelect` share the list).
pub const MANAGE_TREES: &str = "Manage trees... (ctrl-m)";
const SEARCH_TIP: &str = "Search for node names, stats or types. Each word must match; words are Lua patterns \
(e.g. \"life|mana\" or \"(fire|cold) damage\"). Quote phrases to match them as a whole. \
Start with \"oil:\" to search anointment recipes.";

pub fn bottom_bar(ui: &mut Ui, tab: &mut TreeTab, build: &mut BuildState, settings: &Settings, tree_rect: Rect) {
    spec_select(ui, tab, build, settings);
    if ui.button("Import Tree").clicked() {
        tab.popup = Some(Popup::Import { name: String::new(), link: String::new(), error: None });
    }
    if ui.button("Export Tree").clicked() {
        tab.popup = Some(Popup::Export { link: build.spec().encode_url("") });
    }
    if ui.button("Reset Tree").clicked() {
        tab.popup = Some(Popup::ConfirmReset);
    }
    ui.label("Version:");
    if let Some(version) = convert::version_select(ui, "tree_version_select", build, Some(1000.0)) {
        tab.popup = Some(Popup::ConvertVersion { version });
    }
    ui.separator();
    ui.label("Search:");
    let search = ui.add(crate::widgets::edit::Edit::singleline(&mut tab.view.search).width(220.0).clearable()).on_hover_text(SEARCH_TIP);
    if search.changed() && tab.view.search != build.doc.tree_view.search_str {
        build.unsaved = true;
    }
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
        search.request_focus();
    }
    if search.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        tab.view.search.clear();
    }
    let hits = tab.view.search_hits.len();
    if !tab.view.search.trim().is_empty() {
        ui.label(format!("{hits} found"));
        if hits == 1
            && ui.small_button("Focus").clicked()
            && let Some(id) = tab.view.search_hits.iter().next().copied()
            && let Some((x, y)) = super::Artwork::of(ui.ctx()).node_position(ui.ctx(), &build.spec().tree.clone(), id)
        {
            tab.view.focus(x, y, tree_rect, build);
        }
    }
    ui.separator();
    ui.checkbox(&mut tab.view.show_stat_differences, "Show stat differences").on_hover_text("Ctrl+D");
}

/// `GetSpecList`'s entry: the title, prefixed with the version for trees older than the latest.
pub fn spec_title(build: &BuildState, index: usize) -> String {
    let spec = &build.doc.tree.specs[index];
    let title = spec.title.clone().unwrap_or_else(|| "Default".into());
    match spec.tree_version.as_deref() {
        Some(v) if v != pob_engine::LATEST_TREE_VERSION => format!("[{v}] {title}"),
        _ => title,
    }
}

fn spec_select(ui: &mut Ui, tab: &mut TreeTab, build: &mut BuildState, settings: &Settings) {
    let active = build.doc.tree.active_spec.max(1.0) as usize;
    let count = build.doc.tree.specs.len();
    let labels: Vec<String> = (0..count).map(|i| spec_title(build, i)).chain([MANAGE_TREES.to_string()]).collect();
    let mut dropdown = crate::widgets::dropdown::Dropdown::new("tree_spec_select").width(190.0).fit_entries_up_to(1000.0);
    if active > count {
        dropdown = dropdown.selected_text("Default");
    }
    let tips = &mut tab.spec_tips;
    let output = dropdown.show_with(ui, Some(active - 1).filter(|i| *i < count), &labels, |row, i| {
        if let Some(doc) = tips.get(build, settings, i + 1) {
            crate::widgets::tooltip::hover(row, doc);
        }
    });
    if output.response.hovered()
        && let Some(doc) = tab.spec_tips.get(build, settings, active)
    {
        crate::widgets::tooltip::hover(&output.response, doc);
    }
    match output.chosen {
        Some(i) if i == count => tab.popup = Some(Popup::ManageSpecs(Box::default())),
        Some(i) if i + 1 != active => build.switch_spec(i + 1),
        _ => {}
    }
}

pub fn show(ctx: &egui::Context, tab: &mut TreeTab, build: &mut BuildState) {
    let Some(popup) = tab.popup.take() else { return };
    tab.popup = match popup {
        Popup::Import { name, link, error } => import(ctx, build, name, link, error),
        Popup::Export { link } => export(ctx, link),
        Popup::ConfirmReset => confirm_reset(ctx, build),
        Popup::ManageSpecs(mut manage) => manage.show(ctx, build).then_some(Popup::ManageSpecs(manage)),
        Popup::ConvertVersion { version } => after(convert::convert_popup(ctx, build, version), Popup::ConvertVersion { version }),
        Popup::ConvertAll => after(convert::convert_all_popup(ctx, build), Popup::ConvertAll),
        Popup::Message { title, text } => message(ctx, title, text),
    };
}

/// The popup to keep after a convert popup's frame.
fn after(step: convert::Step, open: Popup) -> Option<Popup> {
    match step {
        convert::Step::Open => Some(open),
        convert::Step::Closed => None,
        convert::Step::Message { title, text } => Some(Popup::Message { title, text }),
    }
}

/// `main:OpenMessagePopup`.
fn message(ctx: &egui::Context, title: String, text: String) -> Option<Popup> {
    let mut close = false;
    modal(ctx, &title, |ui| {
        ui.label(&text);
        close = ui.button("Ok").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
    });
    (!close).then_some(Popup::Message { title, text })
}

fn import(ctx: &egui::Context, build: &mut BuildState, mut name: String, mut link: String, mut error: Option<String>) -> Option<Popup> {
    let mut close = false;
    let mut submit = false;
    modal(ctx, "Import Tree", |ui| {
        ui.label("Enter name for this passive tree:");
        let name_edit = ui.text_edit_singleline(&mut name);
        crate::widgets::popup::default_focus(&name_edit);
        if name_edit.changed() {
            error = None;
        }
        ui.label("Enter passive tree link:");
        if ui.text_edit_singleline(&mut link).changed() {
            error = None;
        }
        if let Some(e) = &error {
            ui.label(RichText::new(e).color(ColorCode::Negative.color()));
        }
        ui.horizontal(|ui| {
            let ready = !name.trim().is_empty() && !link.trim().is_empty();
            submit = ui.add_enabled(ready, egui::Button::new("Import")).clicked() || (ready && crate::widgets::popup::enter(ui));
            close = ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui);
        });
    });
    if close {
        return None;
    }
    if !submit {
        return Some(Popup::Import { name, link, error });
    }
    match super::import_link::import_tree(build, &name, &link) {
        Ok(()) => None,
        Err(e) => Some(Popup::Import { name, link, error: Some(e) }),
    }
}

fn export(ctx: &egui::Context, mut link: String) -> Option<Popup> {
    let mut close = false;
    modal(ctx, "Export Tree", |ui| {
        ui.label("Passive tree link:");
        let edit = ui.add(crate::widgets::edit::Edit::singleline(&mut link).width(350.0));
        crate::widgets::popup::default_focus(&edit);
        ui.horizontal(|ui| {
            if ui.button("Copy").clicked() {
                ui.ctx().copy_text(link.clone());
            }
            close = ui.button("Done").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
        });
    });
    (!close).then_some(Popup::Export { link })
}

fn confirm_reset(ctx: &egui::Context, build: &mut BuildState) -> Option<Popup> {
    let mut answer = None;
    modal(ctx, "Reset Tree", |ui| {
        ui.label("Are you sure you want to reset your passive tree?");
        ui.horizontal(|ui| {
            if ui.button("Reset").clicked() {
                answer = Some(true);
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                answer = Some(false);
            }
        });
    });
    match answer {
        None => Some(Popup::ConfirmReset),
        Some(false) => None,
        Some(true) => {
            build.push_undo();
            {
                let mut spec = build.spec_mut();
                spec.hash_overrides.clear();
                spec.reset_nodes();
                spec.build_all_depends_and_paths();
            }
            build.modified();
            None
        }
    }
}

/// `TreeTabClass:ModifyAttributePopup`: picks the attribute an attribute node grants.
pub fn attribute(ctx: &egui::Context, view: &mut TreeView, build: &mut BuildState) {
    let Some((id, alloc_mode)) = view.attribute_popup else { return };
    let choice_id = egui::Id::NULL.with("attribute_popup_choice");
    let mut choice: usize = ctx.data(|d| d.get_temp(choice_id)).unwrap_or(0);
    let mut allocate = false;
    let mut cancel = false;
    modal(ctx, "Choose Attribute", |ui| {
        ui.set_width(530.0);
        ui.horizontal(|ui| {
            ui.add_space(205.0);
            crate::widgets::dropdown::Dropdown::new("attribute_popup_select").width(100.0).show_index(ui, &mut choice, &ATTRIBUTES);
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(175.0);
            allocate = ui.add_sized([80.0, 20.0], egui::Button::new("Allocate")).clicked() || crate::widgets::popup::enter(ui);
            ui.add_space(20.0);
            cancel = ui.add_sized([80.0, 20.0], egui::Button::new("Cancel")).clicked() || crate::widgets::popup::escape(ui);
        });
        ui.add_space(8.0);
        ui.vertical_centered(|ui| ui.label(colored_job(&attribute_hotkey_hint(), egui::FontId::proportional(14.0), egui::Color32::WHITE)));
    });
    if !allocate && !cancel {
        ctx.data_mut(|d| d.insert_temp(choice_id, choice));
        return;
    }
    ctx.data_mut(|d| d.remove::<usize>(choice_id));
    view.attribute_popup = None;
    if cancel {
        return;
    }
    let index = choice + 1;
    let trace = view.trace_path.last().filter(|last| **last == id).map(|_| view.trace_path.clone());
    build.push_undo();
    {
        let mut spec = build.spec_mut();
        spec.switch_attribute_node(id, index);
        spec.attribute_index = Some(index);
        let prev_alloc_mode = spec.alloc_mode;
        spec.alloc_mode = alloc_mode;
        spec.alloc_node(id, trace.as_deref());
        spec.alloc_mode = prev_alloc_mode;
    }
    build.modified();
}

const ATTRIBUTES: [&str; 3] = ["Strength", "Dexterity", "Intelligence"];

/// `controls.hotkeyTooltip`.
fn attribute_hotkey_hint() -> String {
    format!(
        "^8You can switch attributes quicker by holding hotkeys while allocating:\n{}\"1\" or \"I\" for Intelligence, {}\"2\" or \"S\" for Strength, {}\"3\" or \"D\" for Dexterity\n\n{}Right-click ^8an allocated node to toggle attribute types or to set an\nunallocated node to your last used attribute",
        ColorCode::Intelligence.escape(),
        ColorCode::Strength.escape(),
        ColorCode::Dexterity.escape(),
        ColorCode::Rare.escape()
    )
}

pub fn class_confirm(ctx: &egui::Context, view: &mut TreeView, build: &mut BuildState) {
    let Some((class_id, ascend_id, node)) = view.class_confirm else { return };
    let name = build.spec().tree.class(class_id).map(|c| c.name.clone()).unwrap_or_default();
    let mut done = false;
    modal(ctx, "Class Change", |ui| {
        ui.label(format!(
            "Changing class to {name} will reset your passive tree.\nThis can be avoided by connecting one of the {name} starting nodes to your tree."
        ));
        ui.horizontal(|ui| {
            if ui.button("Continue").clicked() || crate::widgets::popup::enter(ui) {
                change_class_and_ascendancy(build, class_id, ascend_id, node);
                done = true;
            }
            if ui.button("Connect Path").clicked() {
                if build.spec_mut().connect_to_class(class_id) {
                    change_class_and_ascendancy(build, class_id, ascend_id, node);
                }
                done = true;
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                done = true;
            }
        });
    });
    if done {
        view.class_confirm = None;
    }
}
