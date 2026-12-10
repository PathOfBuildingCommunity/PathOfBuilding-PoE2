//! Port of `Classes/PassiveTree.lua` (tree data processing) and `Classes/PassiveSpec.lua`
//! (allocation, pathing, links and persistence), without rendering or asset handling.

pub mod base64;
pub mod legion;
pub mod node;
pub mod radius;
mod raw;
pub mod spec;
pub mod stats;
pub mod tree;

pub use node::{NodeContent, NodeId, NodeOption, NodeOptions, NodeType, StatLine, TreeNode};
pub use radius::{JewelRadii, JewelRadius};
pub use spec::{PassiveSpec, SpecContext, SpecNode};
pub use stats::{NoParser, StatParser};
pub use tree::{KeystoneRef, PassiveTree};
