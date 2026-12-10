//! The Skills tab (`Classes/SkillsTab.lua`): skill sets, the socket group list, gem
//! options and the editor of the displayed group.
//!
//! Edits change the live socket groups of the calculation model and are written into the
//! build document right away (see [`pob_engine::doc_sync`]).

mod clipboard;
mod context;
mod edit;
mod gem_dropdown;
mod gem_search;
mod gem_select;
mod gem_sort;
mod gem_tooltip;
mod group_detail;
mod group_list;
mod group_tooltip;
mod main_skill;
mod options;
mod sets;
mod tooltip;
mod undo;

#[cfg(test)]
mod spec_granted;
#[cfg(test)]
mod spec_minions;
#[cfg(test)]
mod spec_tests;
#[cfg(test)]
mod tests;

pub(crate) use self::context::{item_skill_tooltip, node_skill_tooltip};
pub(crate) use self::clipboard::group_weapon_set_label;
pub(crate) use self::main_skill::{main_skill_heading, main_skill_label, skill_dropdown};
pub(crate) use self::tooltip::Tip;
pub use self::undo::SkillsUndo;
pub(crate) use self::{context::ensure_display_skills, group_tooltip::group_tooltip, tooltip::hover_tip};

use std::rc::{Rc, Weak};

use eframe::egui::{self, Event, Key, Modifiers, Ui};
use pob_calc::model::CalcBuild;
use pob_engine::weapon_sets::Validate;

use super::{AppContext, Tab};
use crate::build::state::BuildState;
use crate::widgets::note_edit::{NoteEditor, NoteOutcome};
use edit::{GroupEdit, group_at};
use group_detail::{DetailAction, DetailState};
use group_list::{Confirm, ListAction};
use main_skill::{MainSkillState, MinionDrop};
use options::OptionsState;
use sets::SetsState;
use undo::Undo;

/// The gem note editor (Shift+right click on a gem name).
struct NoteEdit {
    group: usize,
    gem: usize,
    editor: NoteEditor,
}

#[derive(Default)]
pub struct SkillsTab {
    /// The displayed group (0-based).
    display: Option<usize>,
    /// The calculation model the view was built for; a reload replaces it.
    /// `None` until the tab first shows the build.
    seen_calc: Option<Weak<CalcBuild>>,
    detail: DetailState,
    sets: SetsState,
    options: OptionsState,
    undo: Undo,
    confirm: Option<Confirm>,
    note: Option<NoteEdit>,
    main_skill: MainSkillState,
}

impl Tab for SkillsTab {
    fn ui(&mut self, ui: &mut Ui, ctx: &AppContext, build: &mut BuildState) {
        self.track_calc(build);
        self.reconcile_display(build);
        self.shortcuts(ui, build);
        egui::Frame::NONE.inner_margin(8.0).show(ui, |ui| {
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                // `anchorGroupDetail`: below the Gem Options in a window taller than wide (`main.portraitMode`).
                let screen = ui.ctx().content_rect();
                if screen.height() > screen.width() {
                    ui.vertical(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(360.0);
                            self.left_column(ui, build);
                        });
                        ui.add_space(20.0);
                        self.right_column(ui, ctx, build);
                    });
                    return;
                }
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(360.0);
                        self.left_column(ui, build);
                    });
                    ui.add_space(20.0);
                    ui.vertical(|ui| self.right_column(ui, ctx, build));
                });
            });
        });
        self.popups(ui.ctx(), build);
    }
}

impl SkillsTab {
    /// The side bar's selectors for the main skill's stat set, stages, mines and minions.
    pub fn main_skill_ui(&mut self, ui: &mut Ui, build: &mut BuildState) -> Option<MinionDrop> {
        self.main_skill.ui(ui, build)
    }

    /// `AddUndoState` for skill edits made outside the tab, after they were made.
    pub fn record_outside_undo(&mut self, states: Vec<SkillsUndo>, build: &BuildState) {
        for before in states {
            self.undo.record(before, build);
        }
    }

    /// `SetDisplayGroup()` with the group list's selection cleared.
    pub fn clear_display(&mut self, build: &BuildState) {
        self.set_display(build, None);
    }

    /// After a reload the live groups are new objects: keep showing the same position.
    fn track_calc(&mut self, build: &BuildState) {
        if self.seen_calc.as_ref().and_then(Weak::upgrade).is_some_and(|c| Rc::ptr_eq(&c, &build.calc)) {
            return;
        }
        let first = self.seen_calc.is_none();
        self.seen_calc = Some(Rc::downgrade(&build.calc));
        if first {
            if self.undo.is_empty() {
                self.undo.reset(build);
            }
            self.display = (!build.calc.socket_groups().is_empty()).then_some(0);
        }
        self.set_display(build, self.display);
    }

    fn set_display(&mut self, build: &BuildState, index: Option<usize>) {
        let count = build.calc.socket_groups().len();
        self.display = index.filter(|i| *i < count);
        let group = self.display.and_then(|i| group_at(build, i));
        if let Some(group) = &group {
            context::ensure_display_skills(build, group);
        }
        self.detail.load(group.as_ref());
    }

    /// `SkillsTab:Draw`: settles which weapon sets the displayed group works in, and
    /// recalculates when that moved it.
    fn reconcile_display(&mut self, build: &mut BuildState) {
        let Some(group) = self.display.and_then(|i| group_at(build, i)) else { return };
        let Some(env) = build.env.clone() else { return };
        let calc = build.calc.clone();
        if !build.weapon_sets.needs_reconcile(&calc, &group, build.revision) {
            return;
        }
        if build.weapon_sets.reconcile(&calc, &env, build.revision, &Validate::Group(group.clone())) {
            self.undo.add(build);
            build.modified();
            self.detail.load(Some(&group));
        }
    }

    fn left_column(&mut self, ui: &mut Ui, build: &mut BuildState) {
        if let Some(action) = self.sets.selector(ui, build) {
            self.apply_set(build, action);
        }
        ui.add_space(8.0);
        if let Some(action) = group_list::show(ui, build, self.display) {
            self.list_action(build, action);
        }
        ui.add_space(8.0);
        ui.label(egui::RichText::new(options::USAGE_TIPS).size(13.0));
        ui.add_space(8.0);
        self.options.ui(ui, build);
    }

    fn right_column(&mut self, ui: &mut Ui, ctx: &AppContext, build: &mut BuildState) {
        let Some(group) = self.display.and_then(|i| group_at(build, i)) else { return };
        let Some(action) = self.detail.ui(ui, build, ctx.settings, &group) else { return };
        match action {
            DetailAction::Group(edit) => {
                let structural = !matches!(edit, GroupEdit::Label(_) | GroupEdit::Count(_));
                edit::edit_group(build, &group, edit);
                if structural {
                    self.detail.load(Some(&group));
                }
            }
            DetailAction::Gem(index, edit) => edit::edit_gem(build, &group, index, edit),
            DetailAction::GemChange(index, change) => {
                if !edit::change_gem(build, &group, index, change) {
                    return;
                }
            }
            DetailAction::EditNote(index) => self.open_note(build, index),
        }
        self.undo.add(build);
    }

    fn list_action(&mut self, build: &mut BuildState, action: ListAction) {
        match action {
            ListAction::Select(i) => {
                self.set_display(build, Some(i));
                return;
            }
            ListAction::New => {
                let index = edit::new_group(build);
                self.set_display(build, Some(index));
                if let Some(group) = group_at(build, index) {
                    self.detail.gem_select.focus_slot(build, &group, 0);
                }
            }
            ListAction::Delete(i) => {
                let Some(group) = group_at(build, i) else { return };
                let (source, empty, label) = {
                    let g = group.borrow();
                    (g.source.is_some(), g.gem_list.is_empty(), g.display_label.clone().unwrap_or_default())
                };
                if source {
                    self.confirm = Some(Confirm::Message("Delete Socket Group", "This socket group cannot be deleted as it is created by an equipped item."));
                    return;
                }
                if !empty {
                    self.confirm = Some(Confirm::Delete(i, label));
                    return;
                }
                self.delete_group(build, i);
            }
            ListAction::DeleteAll => {
                self.confirm = Some(Confirm::DeleteAll);
                return;
            }
            ListAction::ToggleEnabled(i) => edit::toggle_group_enabled(build, i),
            ListAction::ToggleFullDps(i) => edit::toggle_full_dps(build, i),
            ListAction::SetMain(i) => edit::set_main_group(build, i),
            ListAction::Move(from, to) => {
                edit::move_group(build, from, to);
                if self.display == Some(from) {
                    self.display = Some(to);
                }
            }
        }
        self.set_display(build, self.display);
        self.undo.add(build);
    }

    fn delete_group(&mut self, build: &mut BuildState, index: usize) {
        if !edit::delete_group(build, index) {
            return;
        }
        self.display = match self.display {
            Some(d) if d == index => None,
            Some(d) if d > index => Some(d - 1),
            other => other,
        };
    }

    fn apply_set(&mut self, build: &mut BuildState, action: sets::SetAction) {
        let Some(active_changed) = sets::apply(build, action) else { return };
        if active_changed {
            self.set_display(build, Some(0));
        }
        self.undo.add(build);
    }

    /// Undo (`undo`) or redo the last skill edit; false when there is nothing to step to.
    pub(crate) fn step_history(&mut self, build: &mut BuildState, undo: bool) -> bool {
        let stepped = if undo { self.undo.undo(build) } else { self.undo.redo(build) };
        if stepped {
            self.set_display(build, self.display);
        }
        stepped
    }

    /// Ctrl+Z / Ctrl+Y and copying or pasting groups, while no text field has focus.
    fn shortcuts(&mut self, ui: &mut Ui, build: &mut BuildState) {
        if ui.ctx().text_edit_focused() || self.confirm.is_some() || self.note.is_some() {
            return;
        }
        let undo = ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z));
        let redo = ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Y));
        if undo {
            self.step_history(build, true);
        } else if redo {
            self.step_history(build, false);
        }
        let events = ui.input(|i| i.events.clone());
        for event in events {
            match event {
                Event::Copy => self.copy(ui, build),
                Event::Paste(text) => self.paste(build, &text),
                _ => {}
            }
        }
    }

    fn copy(&self, ui: &Ui, build: &BuildState) {
        let Some(group) = self.display.and_then(|i| group_at(build, i)) else { return };
        let g = group.borrow();
        if g.source.is_none() {
            ui.ctx().copy_text(clipboard::copy_text(&g));
        }
    }

    /// `PasteSocketGroup`: adds the pasted group and shows it.
    fn paste(&mut self, build: &mut BuildState, text: &str) {
        let Some(pasted) = clipboard::parse_paste(text) else { return };
        let group = pob_calc::model::SocketGroup::new_ref(pasted.group);
        edit::process(build, &group);
        let position = {
            let mut tab = build.calc.skills_tab.borrow_mut();
            tab.socket_group_list.push(group.clone());
            tab.socket_group_list.len() - 1
        };
        let list_grew = add_new(&mut build.doc.build.spectres, pasted.spectres) | add_new(&mut build.doc.build.beasts, pasted.beasts);
        if list_grew {
            build.rebuild();
        } else {
            edit::commit(build);
        }
        // `displayGroup` is the pasted group itself: the calculation can merge a generated
        // group into it, moving it up the list. A rebuild makes new groups in the same places.
        let index = build.calc.skills_tab.borrow().index_of(&group).map_or(position, |i| i - 1);
        self.set_display(build, Some(index));
        self.undo.add(build);
    }

    fn open_note(&mut self, build: &BuildState, gem: usize) {
        let Some(group) = self.display else { return };
        let Some(instance) = group_at(build, group).and_then(|g| g.borrow().gem_list.get(gem).cloned()) else { return };
        let name = instance.borrow().name_spec.clone();
        let title = format!("Note: {}", if name.is_empty() { "Gem" } else { &name });
        let editor = NoteEditor::new(title, build.skills_link.note(&instance).unwrap_or_default(), None);
        self.note = Some(NoteEdit { group, gem, editor });
    }

    fn popups(&mut self, ctx: &egui::Context, build: &mut BuildState) {
        if let Some(action) = self.sets.popups(ctx, build) {
            self.apply_set(build, action);
        }
        match group_list::confirm_popup(ctx, &mut self.confirm) {
            Some(ListAction::Delete(i)) => {
                self.delete_group(build, i);
                self.set_display(build, self.display);
                self.undo.add(build);
            }
            Some(ListAction::DeleteAll) => {
                edit::delete_all_groups(build);
                self.set_display(build, None);
                self.undo.add(build);
            }
            _ => {}
        }
        self.note_popup(ctx, build);
    }

    /// `main:OpenNoteEditPopup` for the gem's build planner note.
    fn note_popup(&mut self, ctx: &egui::Context, build: &mut BuildState) {
        let Some(note) = &mut self.note else { return };
        let Some(outcome) = note.editor.show(ctx) else { return };
        let note = self.note.take().expect("open note");
        let NoteOutcome::Save(text) = outcome else { return };
        let Some(gem) = group_at(build, note.group).and_then(|g| g.borrow().gem_list.get(note.gem).cloned()) else { return };
        build.skills_link.set_note(&gem, text);
        build.skills_link.write_to_doc(&build.calc, &mut build.doc);
        build.unsaved = true;
    }
}

/// Appends the ids `list` lacks; returns whether any were added.
fn add_new(list: &mut Vec<String>, ids: Vec<String>) -> bool {
    let before = list.len();
    for id in ids {
        if !list.contains(&id) {
            list.push(id);
        }
    }
    list.len() > before
}
