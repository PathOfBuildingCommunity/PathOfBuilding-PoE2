//! Radius jewel functions run against passive nodes: `runRadiusJewelFunc`,
//! `defaultRadiusJewelFunc`, `refreshJewelStatCache` and the bodies of the
//! `jewelFuncList` / `ExtraJewelFunc` closures.

mod funcs;
mod stat_cache;

use std::rc::Rc;

use pob_core::{Mod, Value};
use pob_lua_pattern::{self as lp, Repl};
use pob_modparser::resolve_radius_func;
use pob_tree::{NodeType, SpecNode};

pub use stat_cache::{copy_cached_stats, refresh_jewel_stat_cache};

use crate::model::env::{JewelFunc, RadiusJewel};
use crate::mod_store::{ModStore, StoreRef};

/// The parts of a passive node a jewel function reads. The stat cache runs the
/// functions on stand-in nodes that have only a type.
#[derive(Clone, Copy)]
pub struct JewelNode<'a> {
    pub node_type: NodeType,
    pub is_attribute: bool,
    pub conquered: bool,
    /// `node.modList`.
    pub mod_list: &'a [Mod],
}

impl<'a> JewelNode<'a> {
    pub fn of(node: &'a SpecNode) -> Self {
        Self {
            node_type: node.node_type(),
            is_attribute: node.base.is_attribute,
            conquered: node.conquered_by.is_some(),
            mod_list: &node.content.mod_list,
        }
    }

    /// `{ type = ..., isAttribute = ... }`. The Lua stand-ins have no `modList`, so a
    /// function that iterates it raises an error there; here it sees no mods.
    pub fn stand_in(node_type: NodeType, is_attribute: bool) -> Self {
        Self { node_type, is_attribute, conquered: false, mod_list: &[] }
    }
}

/// The function a `JewelFunc` mod's descriptor names. Every `jewelFuncList` key resolves
/// (the modparser tests check it), so a failure is a bug rather than an unsupported line.
pub fn resolve_jewel_func(descriptor: &Value) -> JewelFunc {
    match resolve_radius_func(descriptor) {
        Ok(func) => JewelFunc::Radius(Rc::new(func)),
        Err(e) => panic!("{e}"),
    }
}

/// `runRadiusJewelFunc(rad, node, out, rad.data)`: runs the function and scales what it
/// added by the jewel's corrupted-effect multiplier.
pub fn run_radius_jewel_func(rad: &RadiusJewel, node: Option<JewelNode<'_>>, out: &StoreRef) {
    let Some(scale) = rad.effect_scale.filter(|s| *s != 1.0) else {
        run_func(rad, node, out);
        return;
    };
    let start = out.len();
    run_func(rad, node, out);
    if out.len() == start {
        return;
    }
    let added = out.split_off(start);
    let scaled = ModStore::new_list(None);
    scaled.scale_add_list(&added, scale, false);
    for m in scaled.mods() {
        out.add_mod(with_scaled_parsed_line(m));
    }
}

fn run_func(rad: &RadiusJewel, node: Option<JewelNode<'_>>, out: &StoreRef) {
    let mut data = rad.data.borrow_mut();
    match &rad.func {
        JewelFunc::DefaultTally => funcs::default_tally(node, out, &mut data),
        JewelFunc::Radius(func) => funcs::run(func, node, out, &mut data),
    }
}

/// Rewrites the first number of `parsedLine` with the scaled value.
fn with_scaled_parsed_line(m: Rc<Mod>) -> Rc<Mod> {
    let Some(line) = &m.parsed_line else { return m };
    let Some(value) = innermost_number(&m.value) else { return m };
    let text = pob_core::lua_fmt::num_to_string(value.abs());
    let (line, _) = lp::gsub(line, "%d*%.?%d+", Repl::Str(&text), Some(1));
    Rc::new(Mod { parsed_line: Some(line), ..(*m).clone() })
}

/// `value`, unwrapped through `value.mod.value` and a table's `value`.
fn innermost_number(value: &Value) -> Option<f64> {
    let mut value = value;
    while let Value::Mod(inner) = value.get("mod") {
        value = &inner.value;
    }
    if value.as_table().is_some() {
        return value.get("value").as_num();
    }
    value.as_num()
}
