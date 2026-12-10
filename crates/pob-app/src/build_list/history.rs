//! `PathControl`'s folder history (`UndoHandler`): every folder change is an undo state, and
//! the mouse back/forward buttons step through them (`listMode:OnFrame` MOUSE4 / MOUSE5).

/// `undo[102] = nil`: the current folder plus 100 earlier ones.
const MAX_UNDO: usize = 101;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathHistory {
    /// Newest first; the first entry is the current folder.
    undo: Vec<String>,
    /// Newest first.
    redo: Vec<String>,
}

impl PathHistory {
    /// `ResetUndo` on the folder the control starts in.
    pub fn new(sub_path: &str) -> Self {
        Self { undo: vec![sub_path.to_string()], redo: Vec::new() }
    }

    /// `SetSubPath`: moving to another folder adds an undo state and clears the redo states.
    pub fn visit(&mut self, sub_path: &str) {
        if self.current() == Some(sub_path) {
            return;
        }
        self.push(sub_path.to_string());
        self.redo.clear();
    }

    /// `Undo`: the folder to go back to, when there is one.
    pub fn undo(&mut self) -> Option<String> {
        if self.undo.len() < 2 {
            return None;
        }
        let current = self.undo.remove(0);
        self.redo.insert(0, current);
        let state = self.undo.remove(0);
        self.push(state.clone());
        Some(state)
    }

    /// `Redo`: the folder an undo left, when there is one.
    pub fn redo(&mut self) -> Option<String> {
        if self.redo.is_empty() {
            return None;
        }
        let state = self.redo.remove(0);
        self.push(state.clone());
        Some(state)
    }

    fn current(&self) -> Option<&str> {
        self.undo.first().map(String::as_str)
    }

    /// `AddUndoState(true)`: the folder as the newest undo state.
    fn push(&mut self, sub_path: String) {
        self.undo.insert(0, sub_path);
        self.undo.truncate(MAX_UNDO);
    }

    #[cfg(test)]
    pub fn states(&self) -> (&[String], &[String]) {
        (&self.undo, &self.redo)
    }
}
