//! Changes to the config sets: each goes into the build document, rebuilds the config mod
//! lists and recalculates, as the Lua controls do with `BuildModList` and `buildFlag`.
//! `ConfigUndo` is the tab's own `UndoHandler` (inputs and custom modifiers of the active set).

use std::collections::BTreeMap;

use pob_build::config::{ConfigTab, ConfigValue, CustomModBlock};

use crate::build::state::BuildState;

/// Rebuilds the config mod lists and recalculates the build after a config change.
pub fn commit(build: &mut BuildState) {
    build.doc.build_config_mod_list(None);
    build.unsaved = true;
    build.rebuild();
}

/// Sets (or clears) the active set's input for `var`.
pub fn set_input(build: &mut BuildState, undo: &mut ConfigUndo, var: &str, value: Option<ConfigValue>) {
    build.doc.config.set_input(var, value);
    undo.add(&build.doc.config);
    commit(build);
}

/// `SetActiveConfigSet` followed by `AddUndoState`.
pub fn switch_set(build: &mut BuildState, undo: &mut ConfigUndo, id: u32) {
    build.doc.config.set_active_config_set(Some(id));
    undo.add(&build.doc.config);
    commit(build);
}

/// `ConfigSetService:NewConfigSet`: the new set becomes the active one.
pub fn new_set(build: &mut BuildState, undo: &mut ConfigUndo, title: &str) {
    let id = build.doc.config.new_config_set(None, Some(title));
    switch_set(build, undo, id);
}

/// `ConfigSetService:CopyConfigSet`: the copy becomes the active set.
pub fn copy_set(build: &mut BuildState, undo: &mut ConfigUndo, source: u32, title: &str) {
    let Some(id) = build.doc.config.copy_config_set(source, Some(title)) else { return };
    switch_set(build, undo, id);
}

pub fn rename_set(build: &mut BuildState, undo: &mut ConfigUndo, id: u32, title: &str) {
    build.doc.config.rename_config_set(id, title);
    undo.add(&build.doc.config);
    build.unsaved = true;
}

/// `ConfigSetService:DeleteConfigSet`: deleting the active set activates the one before it.
pub fn delete_set(build: &mut BuildState, undo: &mut ConfigUndo, id: u32, order_index: usize) {
    let config = &mut build.doc.config;
    if config.config_set_order.len() <= 1 {
        return;
    }
    config.delete_config_set(id, order_index);
    if id == config.active_config_set_id {
        let next = config.config_set_order[order_index.saturating_sub(1)];
        config.set_active_config_set(Some(next));
    }
    undo.add(&build.doc.config);
    commit(build);
}

/// Moves a set within the display order (the list control's drag reordering).
pub fn move_set(build: &mut BuildState, from: usize, to: usize) {
    let order = &mut build.doc.config.config_set_order;
    if from >= order.len() || to >= order.len() || from == to {
        return;
    }
    let id = order.remove(from);
    order.insert(to, id);
    build.unsaved = true;
}

/// Applies `f` to the custom modifier blocks of the active set; an empty list gets the
/// "Default" block back, as the delete button does.
pub fn edit_custom_mods(build: &mut BuildState, undo: &mut ConfigUndo, f: impl FnOnce(&mut Vec<CustomModBlock>)) {
    let blocks = &mut build.doc.config.active_mut().custom_mods;
    f(blocks);
    if blocks.is_empty() {
        blocks.push(CustomModBlock { title: "Default".into(), enabled: true, text: String::new() });
    }
    undo.add(&build.doc.config);
    commit(build);
}

/// Appends a line to a block's text (`ConfigModBrowser`'s "Add").
pub fn append_line(text: &mut String, line: &str) {
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(line);
}

#[derive(Clone, Debug, PartialEq)]
struct Snapshot {
    input: BTreeMap<String, ConfigValue>,
    custom_mods: Vec<CustomModBlock>,
}

impl Snapshot {
    fn of(config: &ConfigTab) -> Self {
        let set = config.active();
        Self { input: set.input.clone(), custom_mods: set.custom_mods.clone() }
    }
}

/// `UndoHandler` over `CreateUndoState`/`RestoreUndoState`: the last entry of `undo` is the
/// current state.
pub struct ConfigUndo {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

const MAX_UNDO: usize = 100;

impl ConfigUndo {
    /// `ResetUndo`.
    pub fn new(config: &ConfigTab) -> Self {
        Self { undo: vec![Snapshot::of(config)], redo: Vec::new() }
    }

    /// `AddUndoState`, called after a change.
    pub fn add(&mut self, config: &ConfigTab) {
        self.undo.push(Snapshot::of(config));
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// The number of states kept (`#undo`).
    #[cfg(test)]
    pub fn depth(&self) -> usize {
        self.undo.len()
    }

    pub fn undo(&mut self, build: &mut BuildState) -> bool {
        if self.undo.len() < 2 {
            return false;
        }
        let current = self.undo.pop().expect("undo state");
        self.redo.push(current);
        self.restore(build, self.undo.last().cloned().expect("undo state"));
        true
    }

    pub fn redo(&mut self, build: &mut BuildState) -> bool {
        let Some(state) = self.redo.pop() else { return false };
        self.undo.push(state.clone());
        self.restore(build, state);
        true
    }

    fn restore(&self, build: &mut BuildState, state: Snapshot) {
        let set = build.doc.config.active_mut();
        set.input = state.input;
        set.custom_mods = state.custom_mods;
        commit(build);
    }
}
