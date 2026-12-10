//! `buildMode:ReorderLoadout`: dragging a loadout in Manage Loadouts moves its tree in the
//! tree list, then the loadout that was active is activated again.

use pob_build::loadouts::Loadouts;
use pob_engine::LATEST_TREE_VERSION;

use super::set_active_loadout;
use crate::build::state::BuildState;

/// Moves the loadout at `old` so it ends up at `new` (1-based positions in `loadouts.specs`,
/// as `ListControl` reports them after the move). When every tree is a loadout the tree moves
/// directly; otherwise the loadout trees take each other's places and the trees that aren't
/// loadouts stay put.
pub fn reorder_loadout(state: &mut BuildState, loadouts: &Loadouts, old: usize, new: usize) {
    let count = state.doc.tree.specs.len();
    if old == new || old == 0 || new == 0 || old > count || new > count || old > loadouts.specs.len() || new > loadouts.specs.len() {
        return;
    }
    let mut moved = loadouts.specs.clone();
    let spec = moved.remove(old - 1);
    moved.insert(new - 1, spec);
    let order: Vec<usize> = if count == loadouts.specs.len() {
        moved
    } else {
        let mut next = moved.into_iter();
        (1..=count).map(|i| if loadouts.specs.contains(&i) { next.next().unwrap_or(i) } else { i }).collect()
    };
    state.sync_spec_to_doc();
    let active = state.doc.tree.active_spec as usize;
    let active_title = state.doc.tree.specs.get(active.wrapping_sub(1)).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into());
    let specs = std::mem::take(&mut state.doc.tree.specs);
    state.doc.tree.specs = order.iter().map(|i| specs[i - 1].clone()).collect();
    state.doc.tree.active_spec = order.iter().position(|i| *i == active).map_or(1, |p| p + 1) as f64;
    state.unsaved = true;
    state.reload();
    let synced = Loadouts::sync(&state.doc, LATEST_TREE_VERSION);
    if let Some(loadout) = synced.by_name(&state.doc, &active_title, LATEST_TREE_VERSION) {
        set_active_loadout(state, loadout);
    }
}
