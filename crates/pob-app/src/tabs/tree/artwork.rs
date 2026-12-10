//! Tree artwork per version, shared by every tree view of the window: the Tree tab, the
//! Compare tab's trees and the small previews of the Calcs and Compare tabs.

use std::sync::{Arc, Mutex};

use eframe::egui::{self, Id};
use pob_tree::{NodeId, PassiveTree};

use super::TreeResources;

#[derive(Clone, Default)]
pub struct Artwork(Arc<Mutex<Vec<TreeResources>>>);

impl Artwork {
    /// The window's artwork store, created on first use.
    pub fn of(ctx: &egui::Context) -> Self {
        ctx.data_mut(|d| d.get_temp_mut_or_default::<Self>(Id::unique("pob_tree_artwork")).clone())
    }

    /// Runs `f` with the artwork of `tree`'s version, loading it the first time.
    pub fn with<R>(&self, ctx: &egui::Context, tree: &PassiveTree, f: impl FnOnce(&mut TreeResources) -> R) -> R {
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let index = match all.iter().position(|r| r.version == tree.tree_version) {
            Some(i) => i,
            None => {
                all.push(TreeResources::load(ctx, tree));
                all.len() - 1
            }
        };
        f(&mut all[index])
    }

    /// Where the artwork places a node, in tree units.
    pub fn node_position(&self, ctx: &egui::Context, tree: &PassiveTree, id: NodeId) -> Option<(f32, f32)> {
        self.with(ctx, tree, |res| res.art.nodes.get(&id).map(|a| (a.x, a.y)))
    }
}
