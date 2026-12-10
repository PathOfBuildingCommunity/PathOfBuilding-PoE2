//! The calculator the generator weighs mods with (`calcsTab:GetMiscCalculator()`).

use std::rc::Rc;

use pob_calc::calcs::MiscCalculator;
use pob_calc::model::{CalcBuild, Override};
use pob_items::{Item, ItemContext};
use pob_tree::NodeId;

use crate::stats::Stats;

/// `calcFunc` and `baseOutput`.
pub trait TradeCalc {
    fn base_output(&self) -> &Stats;
    /// `calcFunc({ repSlotName = slot, repItem = item })`.
    fn with_item(&self, slot_name: &str, item: &Item) -> Stats;
    /// `calcFunc({ addNodes = { [node] = true } })`; `None` when the build has no such node.
    fn with_node(&self, node_id: NodeId) -> Option<Stats>;
    /// `spec.tree.notableMap[name:lower()]`.
    fn notable(&self, name: &str) -> Option<NodeId>;
    fn item_context(&self) -> &ItemContext<'static>;
}

/// [`TradeCalc`] over a loaded build.
pub struct BuildCalc {
    build: Rc<CalcBuild>,
    misc: MiscCalculator,
    base: Stats,
    ctx: ItemContext<'static>,
}

impl BuildCalc {
    pub fn new(build: &Rc<CalcBuild>, ctx: ItemContext<'static>) -> Self {
        let misc = MiscCalculator::new(build);
        let base = Stats::from_output(&misc.base_output.borrow());
        Self { build: build.clone(), misc, base, ctx }
    }

    /// The item equipped in a slot, parsed from its text.
    pub fn slot_item(&self, slot_name: &str) -> Option<Item> {
        let item = self.build.items_tab.slot_item(slot_name)?;
        Some(Item::new(&self.ctx, &item.raw, None, false))
    }
}

impl TradeCalc for BuildCalc {
    fn base_output(&self) -> &Stats {
        &self.base
    }

    fn with_item(&self, slot_name: &str, item: &Item) -> Stats {
        let calc_item = pob_engine::items::calc_item(&self.ctx, item);
        let over = Override { rep_slot_name: Some(slot_name.to_string()), rep_item: Some(Rc::new(calc_item)), ..Default::default() };
        Stats::from_output(&self.misc.calc(&over, None).borrow())
    }

    fn with_node(&self, node_id: NodeId) -> Option<Stats> {
        let node = self.build.spec.borrow().node(node_id).cloned()?;
        let over = Override { add_nodes: vec![Rc::new(node)], ..Default::default() };
        Some(Stats::from_output(&self.misc.calc(&over, None).borrow()))
    }

    fn notable(&self, name: &str) -> Option<NodeId> {
        self.build.spec.borrow().tree.notable_map.get(&name.to_lowercase()).copied()
    }

    fn item_context(&self) -> &ItemContext<'static> {
        &self.ctx
    }
}
