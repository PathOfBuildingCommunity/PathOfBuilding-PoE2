//! The Skills tab's own undo history (`SkillsTab:CreateUndoState` / `RestoreUndoState`):
//! every skill set, the main socket group and the Calcs tab's socket group.

use pob_build::skills::SkillsTab as DocSkills;

use pob_engine::doc_sync::load_active_set;
use crate::build::state::BuildState;

const MAX_UNDO: usize = 100;
const SKILL_NUMBER: &str = "skill_number";

#[derive(Clone)]
struct Snapshot {
    skills: DocSkills,
    main_socket_group: usize,
    /// `activeSocketGroup2`: `calcsTab.input.skill_number`.
    calcs_skill_number: Option<pob_core::Value>,
}

/// The skills before an edit made outside the tab (a character import).
pub struct SkillsUndo(Snapshot);

impl SkillsUndo {
    pub fn capture(build: &BuildState) -> Self {
        Self(snapshot(build))
    }
}

#[derive(Default)]
pub struct Undo {
    /// The last entry is the current state.
    history: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

impl Undo {
    /// `ResetUndo`: forgets the history, starting from the build as it is.
    pub fn reset(&mut self, build: &BuildState) {
        self.history = vec![snapshot(build)];
        self.redo.clear();
    }

    /// `AddUndoState`, after an edit has been written into the document.
    pub fn add(&mut self, build: &BuildState) {
        if self.history.is_empty() {
            self.reset(build);
            return;
        }
        self.history.push(snapshot(build));
        if self.history.len() > MAX_UNDO {
            self.history.remove(0);
        }
        self.redo.clear();
    }

    /// `AddUndoState` after an edit made outside the tab; `before` starts the history when
    /// the tab has none yet, so the edit can still be undone.
    pub fn record(&mut self, before: SkillsUndo, build: &BuildState) {
        if self.history.is_empty() {
            self.history.push(before.0);
        }
        self.add(build);
    }

    pub fn is_empty(&self) -> bool {
        self.history.is_empty()
    }

    /// The number of states kept (`#undo`).
    #[cfg(test)]
    pub fn depth(&self) -> usize {
        self.history.len()
    }

    pub fn undo(&mut self, build: &mut BuildState) -> bool {
        if self.history.len() < 2 {
            return false;
        }
        let current = self.history.pop().expect("history entry");
        self.redo.push(current);
        restore(build, self.history.last().expect("history entry"));
        true
    }

    pub fn redo(&mut self, build: &mut BuildState) -> bool {
        let Some(state) = self.redo.pop() else { return false };
        restore(build, &state);
        self.history.push(state);
        true
    }
}

fn snapshot(build: &BuildState) -> Snapshot {
    Snapshot {
        skills: build.doc.skills.clone(),
        main_socket_group: build.calc.main_socket_group.get(),
        calcs_skill_number: build.calc.calcs_input.borrow().get(SKILL_NUMBER).cloned(),
    }
}

fn restore(build: &mut BuildState, state: &Snapshot) {
    build.doc.skills = state.skills.clone();
    load_active_set(&mut build.skills_link, &build.calc, &build.doc);
    build.calc.main_socket_group.set(state.main_socket_group);
    build.doc.build.main_socket_group = state.main_socket_group as f64;
    restore_calcs_skill_number(build, state.calcs_skill_number.clone());
    build.modified();
}

fn restore_calcs_skill_number(build: &mut BuildState, value: Option<pob_core::Value>) {
    let Some(value) = value else {
        build.calc.calcs_input.borrow_mut().map.remove(SKILL_NUMBER);
        build.doc.calcs.input.remove(SKILL_NUMBER);
        return;
    };
    crate::tabs::calcs::selectors::set_input(build, SKILL_NUMBER, value);
}
