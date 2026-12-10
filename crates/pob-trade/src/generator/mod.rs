//! `Classes/TradeQueryGenerator.lua`: weighs every trade stat a slot can roll by putting it
//! alone on a blank test item and comparing the build's weighted stats, then builds a
//! weighted sum search from the best ones.
//!
//! The work is spread over frames ([`GeneratorJob::step`]) like the Lua coroutine, since
//! each stat is a full calculation and the calculator can't leave the UI thread.

mod calc;
mod mod_line;
mod query;

use std::collections::HashSet;
use std::time::{Duration, Instant};

use pob_items::{Item, ModLine};
use pob_lua_pattern as lp;
use serde_json::Value as Json;

pub use self::calc::{BuildCalc, TradeCalc};
pub use self::mod_line::{swap_inverse, test_mod_line};
pub use self::query::{ModWeight, TRADE_STATUSES, build_query, integral_numbers, sort_weights};
use crate::category::{SlotItem, trade_category};
use crate::data::{QueryMod, query_mods};
use crate::stats::{StatWeight, weighted_ratio_outputs};

/// `currencyTable`: the max price currencies, `None` being "Exalted Orb Equivalent".
pub const CURRENCIES: [(&str, Option<&str>); 11] = [
    ("Exalted Orb Equivalent", None),
    ("Exalted Orb", Some("exalted")),
    ("Chaos Orb", Some("chaos")),
    ("Divine Orb", Some("divine")),
    ("Orb of Augmentation", Some("aug")),
    ("Orb of Transmutation", Some("transmute")),
    ("Regal Orb", Some("regal")),
    ("Vaal Orb", Some("vaal")),
    ("Orb of Annulment", Some("annul")),
    ("Orb of Alchemy", Some("alch")),
    ("Mirror of Kalandra", Some("mirror")),
];

const RADIUS_TEST_ITEM: &str = "Rarity: RARE\nStat Tester\nTime-Lost Sapphire\nRadius: Small\nImplicits: 0";

/// The unique jewels of the "Other trades" rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialItem {
    Megalomaniac,
    HeartOfTheWell,
    AgainstTheDarkness,
}

impl SpecialItem {
    pub const ALL: [SpecialItem; 3] = [SpecialItem::Megalomaniac, SpecialItem::HeartOfTheWell, SpecialItem::AgainstTheDarkness];

    pub fn name(self) -> &'static str {
        match self {
            SpecialItem::Megalomaniac => "Megalomaniac",
            SpecialItem::HeartOfTheWell => "Heart of the Well",
            SpecialItem::AgainstTheDarkness => "Against the Darkness",
        }
    }

    pub fn base_type(self) -> &'static str {
        match self {
            SpecialItem::AgainstTheDarkness => "Time-Lost Diamond",
            _ => "Diamond",
        }
    }

    /// Megalomaniac rows search already corrupted jewels.
    pub fn already_corrupted(self) -> bool {
        self == SpecialItem::Megalomaniac
    }
}

/// A user-chosen stat filter (the required and blocked stat rows).
#[derive(Clone, Debug, PartialEq)]
pub struct ModFilter {
    pub trade_id: String,
    pub value: Option<f64>,
}

/// The query options popup's choices.
#[derive(Clone, Debug)]
pub struct QueryOptions {
    pub stat_weights: Vec<StatWeight>,
    pub include_corrupted: bool,
    pub include_mirrored: bool,
    /// Augment behaviour "Keep": augments are weighted too.
    pub include_runes: bool,
    /// `"Base"` or `"Radius"` for jewel sockets.
    pub jewel_type: Option<String>,
    pub special: Option<SpecialItem>,
    pub max_price: Option<f64>,
    /// The currency id; `None` is "Exalted Orb Equivalent".
    pub max_price_type: Option<String>,
    pub max_level: Option<f64>,
    pub sockets: Option<f64>,
    pub required_mods: Vec<ModFilter>,
    pub blocked_mods: Vec<ModFilter>,
    /// 1-based index into [`TRADE_STATUSES`].
    pub trade_type_index: usize,
    /// `main.defaultItemAffixQuality`.
    pub affix_quality: f64,
}

impl Default for QueryOptions {
    fn default() -> Self {
        Self {
            stat_weights: Vec::new(),
            include_corrupted: true,
            include_mirrored: true,
            include_runes: false,
            jewel_type: None,
            special: None,
            max_price: None,
            max_price_type: None,
            max_level: None,
            sockets: None,
            required_mods: Vec::new(),
            blocked_mods: Vec::new(),
            trade_type_index: 1,
            affix_quality: 0.5,
        }
    }
}

/// The slot a search is for, and the item it holds.
#[derive(Clone, Debug)]
pub struct QuerySlot {
    /// The calculator's slot name (`"Ring 1"`, `"Jewel 26725"`).
    pub slot_name: String,
    pub item: Option<Item>,
}

/// `FinishQuery`'s result: the query table, and the error Lua reports alongside it.
#[derive(Clone, Debug)]
pub struct GeneratedQuery {
    pub query: Json,
    pub error: Option<String>,
    /// Every weighted stat, best first, before the complexity limit cut the list.
    pub weights: Vec<ModWeight>,
}

enum Work {
    Mod(&'static QueryMod),
    /// An `AllocatesXEnchant` entry: the node id from the trade id, and the stat.
    Node(&'static str, &'static QueryMod),
}

/// A running `StartQuery` .. `FinishQuery`.
pub struct GeneratorJob {
    calc: Box<dyn TradeCalc>,
    slot: Option<QuerySlot>,
    options: QueryOptions,
    category: Option<String>,
    category_query: Option<&'static str>,
    test_item: Item,
    base_stat_value: f64,
    work: Vec<Work>,
    next: usize,
    weights: Vec<ModWeight>,
    weighted: HashSet<String>,
}

impl GeneratorJob {
    /// `StartQuery`: checks the slot is searchable and measures the blank test item.
    pub fn start(calc: Box<dyn TradeCalc>, slot: Option<QuerySlot>, options: QueryOptions) -> Result<Self, String> {
        let existing = slot.as_ref().and_then(|s| s.item.as_ref());
        let (category_query, category) = match options.special {
            Some(SpecialItem::Megalomaniac) => (None, None),
            Some(_) => (Some("jewel"), Some("AnyJewel".to_string())),
            None => slot_category(slot.as_ref(), existing, options.jewel_type.as_deref())?,
        };
        let raw = if options.jewel_type.as_deref() == Some("Radius") || options.special.is_some() {
            RADIUS_TEST_ITEM.to_string()
        } else {
            format!("Rarity: RARE\nStat Tester\n{}", existing.and_then(|i| i.base_name.as_deref()).unwrap_or("Diamond"))
        };
        let test_item = Item::new(calc.item_context(), &raw, None, false);
        let base_item_output = match &slot {
            Some(s) => calc.with_item(&s.slot_name, &test_item),
            None => calc.base_output().clone(),
        };
        let base_stat_value = weighted_ratio_outputs(calc.base_output(), &base_item_output, &options.stat_weights) * 1000.0;
        let work = work_list(&options, category.as_deref());
        Ok(Self { calc, slot, options, category, category_query, test_item, base_stat_value, work, next: 0, weights: Vec::new(), weighted: HashSet::new() })
    }

    /// (done, total) calculations.
    pub fn progress(&self) -> (usize, usize) {
        (self.next, self.work.len())
    }

    /// Weighs stats until `budget` runs out; returns the query once every stat is done.
    pub fn step(&mut self, budget: Duration) -> Option<GeneratedQuery> {
        let start = Instant::now();
        while self.next < self.work.len() {
            self.weigh(self.next);
            self.next += 1;
            if start.elapsed() >= budget {
                return None;
            }
        }
        Some(self.finish())
    }

    /// Runs the whole job at once.
    pub fn run(mut self) -> GeneratedQuery {
        loop {
            if let Some(done) = self.step(Duration::MAX) {
                return done;
            }
        }
    }

    fn weigh(&mut self, index: usize) {
        match self.work[index] {
            Work::Mod(entry) => self.weigh_mod(entry),
            Work::Node(node_id, entry) => self.weigh_node(node_id, entry),
        }
    }

    /// One `GenerateModWeights` iteration.
    fn weigh_mod(&mut self, entry: &'static QueryMod) {
        let Some(category) = self.category.as_deref() else { return };
        if self.weighted.contains(&entry.trade_mod.id) {
            return;
        }
        let Some((line, trade_value)) = test_mod_line(entry, category, self.options.affix_quality) else { return };
        let slot_name = self.slot.as_ref().map_or("", |s| s.slot_name.as_str()).to_string();
        set_first_explicit(&mut self.test_item, ModLine { custom: true, ..ModLine::new(line) });
        self.test_item.build_and_parse_raw(self.calc.item_context());
        let output = self.calc.with_item(&slot_name, &self.test_item);
        let mean_stat_diff = weighted_ratio_outputs(self.calc.base_output(), &output, &self.options.stat_weights) * 1000.0 - self.base_stat_value;
        if mean_stat_diff > 0.01 {
            self.weights.push(ModWeight { trade_mod_id: entry.trade_mod.id.clone(), weight: mean_stat_diff / trade_value, mean_stat_diff, invert: false });
        }
        self.weighted.insert(entry.trade_mod.id.clone());
    }

    /// One `GeneratePassiveNodeWeights` iteration.
    fn weigh_node(&mut self, node_id: &str, entry: &'static QueryMod) {
        if self.weighted.contains(&entry.trade_mod.id) {
            return;
        }
        let text = &entry.trade_mod.text;
        let output = node_id
            .parse()
            .ok()
            .and_then(|id| self.calc.with_node(id))
            .or_else(|| {
                let name = lp::matches(text, "1 Added Passive Skill is (.*)").or_else(|| lp::matches(text, "Allocates (.*)"))?.str(0).into_owned();
                self.calc.with_node(self.calc.notable(&name)?)
            });
        let Some(output) = output else { return };
        let mean_stat_diff = weighted_ratio_outputs(self.calc.base_output(), &output, &self.options.stat_weights) * 1000.0 - self.base_stat_value;
        if mean_stat_diff > 0.01 {
            self.weights.push(ModWeight { trade_mod_id: entry.trade_mod.id.clone(), weight: mean_stat_diff, mean_stat_diff, invert: false });
        }
        self.weighted.insert(entry.trade_mod.id.clone());
    }

    /// `FinishQuery`: the current item's value without its anoint and augments sets the
    /// minimum weighted sum.
    fn finish(&mut self) -> GeneratedQuery {
        let original = self.slot.as_ref().and_then(|s| s.item.as_ref().map(|i| (s.slot_name.clone(), i)));
        self.test_item.explicit_mod_lines = original.as_ref().map(|(_, i)| i.explicit_mod_lines.iter().chain(&i.implicit_mod_lines).cloned().collect()).unwrap_or_default();
        let slot_name = original.map(|(name, _)| name);
        self.test_item.build_and_parse_raw(self.calc.item_context());
        let original_output = match &slot_name {
            Some(slot_name) => self.calc.with_item(slot_name, &self.test_item),
            None => self.calc.base_output().clone(),
        };
        let current_stat_diff = weighted_ratio_outputs(self.calc.base_output(), &original_output, &self.options.stat_weights) * 1000.0 - self.base_stat_value;
        sort_weights(&mut self.weights);
        // This difference is higher than the weighted sum of the same item, since the stats
        // apply together and multiply off each other; halving it starts with small upgrades.
        let min_weight = current_stat_diff * 0.5;
        let (query, error) = build_query(&self.weights, min_weight, self.category_query, self.options.special, &self.options);
        GeneratedQuery { query, error, weights: std::mem::take(&mut self.weights) }
    }
}

/// The trade and mod categories of a regular slot.
fn slot_category(slot: Option<&QuerySlot>, existing: Option<&Item>, jewel_type: Option<&str>) -> Result<(Option<&'static str>, Option<String>), String> {
    let slot_name = slot.map(|s| s.slot_name.as_str()).unwrap_or("");
    let item = SlotItem {
        item_type: existing.and_then(|i| i.item_type.as_deref().or(i.base.map(|b| b.item_type.as_str()))),
        sub_type: existing.and_then(|i| i.base).and_then(|b| b.sub_type.as_deref()),
    };
    let unsupported = || format!("'{}' is not supported for weighted trade query generation", existing.and_then(|i| i.item_type.as_deref()).unwrap_or("n/a"));
    let Some((query, Some(category))) = trade_category(slot_name, item) else { return Err(unsupported()) };
    let category = if category == "Jewel" { format!("{}Jewel", jewel_type.unwrap_or("Base")) } else { category.to_string() };
    Ok((Some(query), Some(category)))
}

/// `ExecuteQuery`'s mod tables, reduced to the entries that roll in the category.
fn work_list(options: &QueryOptions, category: Option<&str>) -> Vec<Work> {
    let mods = query_mods();
    let table = |name: &str| mods.get(name).into_iter().flat_map(|t| t.values());
    let rolls = |m: &&QueryMod| category.is_some_and(|c| m.ranges.contains_key(c));
    let mut work = Vec::new();
    let mut add = |name: &str, filter: &dyn Fn(&QueryMod) -> bool| work.extend(table(name).filter(rolls).filter(|m| filter(m)).map(Work::Mod));
    let all = |_: &QueryMod| true;
    match options.special {
        Some(SpecialItem::Megalomaniac) => {
            return mods.get("AllocatesXEnchant").into_iter().flat_map(|t| t.iter()).map(|(id, m)| Work::Node(id.as_str(), m)).collect();
        }
        Some(special) => {
            add(if special == SpecialItem::HeartOfTheWell { "HeartOfTheWell" } else { "AgainstTheDarkness" }, &all);
            if options.include_corrupted {
                add("Corrupted", &all);
            }
            return work;
        }
        None => {}
    }
    // The trade site can't filter jewel kinds, so radius searches only weigh radius mods.
    if options.jewel_type.as_deref() == Some("Radius") {
        add("Explicit", &|m| m.ranges.contains_key("RadiusJewel"));
    } else {
        add("Explicit", &all);
    }
    add("Implicit", &all);
    if options.include_corrupted {
        add("Corrupted", &all);
    }
    if options.include_runes {
        add("Rune", &all);
    }
    work
}

/// `testItem.explicitModLines[1] = line`.
fn set_first_explicit(item: &mut Item, line: ModLine) {
    match item.explicit_mod_lines.first_mut() {
        Some(first) => *first = line,
        None => item.explicit_mod_lines.push(line),
    }
}
