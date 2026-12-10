//! The undo histories of the trees that aren't active. Lua keeps an `UndoHandler` on each
//! `PassiveSpec`, so switching trees and back keeps each tree's Ctrl+Z history. The live spec
//! is rebuilt from the document on every switch, so a history is found again by the saved
//! state of its tree, which follows the tree wherever the list moves it.

use pob_build::sections::TreeSpec;
use pob_tree::spec::SpecUndoState;

/// More trees than a build has in practice; the oldest history goes first.
const MAX_PARKED: usize = 64;

#[derive(Clone, Debug, Default)]
pub struct History {
    pub undo: Vec<SpecUndoState>,
    pub redo: Vec<SpecUndoState>,
}

impl History {
    fn is_empty(&self) -> bool {
        self.undo.is_empty() && self.redo.is_empty()
    }
}

#[derive(Default)]
pub struct ParkedHistories {
    entries: Vec<(TreeSpec, History)>,
}

impl ParkedHistories {
    /// Keeps the history of the tree saved as `saved`, which stops being the active one.
    pub fn park(&mut self, saved: TreeSpec, history: History) {
        self.entries.retain(|(spec, _)| *spec != saved);
        if history.is_empty() {
            return;
        }
        self.entries.push((saved, history));
        if self.entries.len() > MAX_PARKED {
            self.entries.remove(0);
        }
    }

    /// The history of the tree saved as `saved`, which becomes the active one; empty for a
    /// tree never edited while active.
    pub fn take(&mut self, saved: Option<&TreeSpec>) -> History {
        let Some(saved) = saved else { return History::default() };
        let Some(at) = self.entries.iter().position(|(spec, _)| spec == saved) else { return History::default() };
        self.entries.remove(at).1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(title: &str) -> TreeSpec {
        TreeSpec { title: Some(title.into()), ..TreeSpec::default() }
    }

    fn history(len: usize) -> History {
        History { undo: vec![SpecUndoState::default(); len], redo: Vec::new() }
    }

    #[test]
    fn histories_follow_their_tree() {
        let mut parked = ParkedHistories::default();
        parked.park(spec("A"), history(2));
        parked.park(spec("B"), history(1));
        assert_eq!(parked.take(Some(&spec("B"))).undo.len(), 1);
        assert!(parked.take(Some(&spec("B"))).is_empty(), "taken once");
        assert!(parked.take(Some(&spec("C"))).is_empty());
        assert_eq!(parked.take(Some(&spec("A"))).undo.len(), 2);
    }

    #[test]
    fn an_empty_history_drops_the_old_one() {
        let mut parked = ParkedHistories::default();
        parked.park(spec("A"), history(2));
        parked.park(spec("A"), History::default());
        assert!(parked.take(Some(&spec("A"))).is_empty());
    }
}
