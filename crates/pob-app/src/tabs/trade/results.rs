//! Fetched listings: kept when they parse and fit the slot (`FilterToSafeItems`), adjusted
//! for the augment and anoint choices, evaluated against the build and sorted
//! (`UpdateControlsWithItems`).

use pob_items::{Item, ItemContext};
use pob_trade::TradeItem;
use pob_trade::currency::to_divines;
use pob_trade::generator::BuildCalc;
use pob_trade::results::{MissingConversionRates, SortMode, evaluate, sort_results};

use super::options::Behaviour;
use super::replies::Behaviours;
use super::rows::Listing;
use super::{TraderHost, TraderWindow};
use crate::build::state::{BuildState, guarded};
use crate::format::ColorCode;

impl TraderWindow {
    pub(super) fn results_arrived(&mut self, build: &BuildState, host: &dyn TraderHost, row: usize, result: Result<Vec<TradeItem>, String>, query: Option<String>, from_url: bool) {
        let Some(state) = self.states.get_mut(row) else { return };
        state.searching = false;
        let items = match result {
            Ok(items) => items,
            Err(e) => {
                let prefix = if from_url { "Error: ".to_string() } else { ColorCode::Negative.escape().to_string() };
                self.set_notice(format!("{prefix}{e}"));
                return;
            }
        };
        self.notice.clear();
        if from_url {
            state.last_query = query;
        }
        let behaviours = state.behaviours;
        let slot_name = self.rows[row].target_slot();
        let ctx = ItemContext::new(&pob_engine::parse_item_line);
        let listings: Vec<Listing> = items.into_iter().filter_map(|trade| safe_listing(build, host, &ctx, slot_name.as_deref(), behaviours, trade)).collect();
        self.states[row].results = Some(listings);
        self.evaluate_row(build, row);
        self.resort(row);
    }

    /// Evaluates every listing again when the build or the weights changed.
    pub(super) fn refresh_evaluations(&mut self, build: &BuildState) {
        let key = (build.revision, self.weights.clone());
        if self.evaluated.as_ref() == Some(&key) {
            return;
        }
        self.evaluated = Some(key);
        for row in 0..self.states.len() {
            if self.states[row].results.is_some() {
                self.evaluate_row(build, row);
                self.resort(row);
            }
        }
    }

    fn evaluate_row(&mut self, build: &BuildState, row: usize) {
        if self.calc.as_ref().is_none_or(|(revision, _)| *revision != build.revision) {
            let calc = guarded(|| BuildCalc::new(&build.calc, ItemContext::new(&pob_engine::parse_item_line)));
            self.calc = calc.ok().map(|c| (build.revision, c));
        }
        let Some((_, calc)) = &self.calc else { return };
        let slot = match self.rows[row].special {
            Some(pob_trade::SpecialItem::Megalomaniac) => None,
            _ => self.rows[row].target_slot(),
        };
        let Some(listings) = self.states[row].results.as_mut() else { return };
        for listing in listings {
            listing.evaluation = guarded(|| evaluate(calc, slot.as_deref(), &listing.trade.item_string, &self.weights)).ok();
        }
    }

    pub(super) fn resort_all(&mut self) {
        for row in 0..self.states.len() {
            if self.states[row].results.is_some() {
                self.resort(row);
            }
        }
    }

    /// `UpdateControlsWithItems`: price sorts fall back to the stat value without currency
    /// rates.
    fn resort(&mut self, row: usize) {
        let rates = self.rates_for_league().cloned();
        let Some(listings) = self.states[row].results.as_ref() else { return };
        let weights: Vec<f64> = listings.iter().map(|l| l.evaluation.as_ref().map_or(0.0, |e| e.weight)).collect();
        let prices: Option<Vec<f64>> = listings.iter().map(|l| to_divines(rates.as_ref(), l.trade.currency.as_deref()?, l.trade.amount?)).collect();
        let order = match sort_results(self.sort, &weights, prices.as_deref()) {
            Ok(order) => order,
            Err(MissingConversionRates) => {
                self.set_notice("^4Currency rates unavailable. Falling back to Stat Value sort.");
                sort_results(SortMode::StatValue, &weights, None).unwrap_or_default()
            }
        };
        let state = &mut self.states[row];
        if order.is_empty() {
            state.reset();
            self.set_notice("^4No compatible items found for this slot.");
            return;
        }
        state.order = order;
        state.selected = 0;
    }
}

fn safe_listing(build: &BuildState, host: &dyn TraderHost, ctx: &ItemContext, slot_name: Option<&str>, behaviours: Behaviours, mut trade: TradeItem) -> Option<Listing> {
    let mut item = Item::new(ctx, &trade.item_string, None, false);
    item.base?;
    if slot_name.is_some_and(|slot| !host.is_item_valid_for_slot(build, &item, slot)) {
        return None;
    }
    let copy = behaviours.augment == Some(Behaviour::CopyCurrent) || behaviours.anoint == Some(Behaviour::CopyCurrent);
    let changed = if copy && item.item_type.is_some() {
        host.copy_anoints_and_augments(build, &mut item, slot_name.unwrap_or(""));
        true
    } else if behaviours.augment == Some(Behaviour::Remove) {
        host.remove_augments(build, &mut item);
        true
    } else if behaviours.anoint == Some(Behaviour::Remove) {
        item.enchant_mod_lines.clear();
        true
    } else {
        false
    };
    if changed {
        trade.item_string = item.build_raw(ctx);
    }
    Some(Listing { name: item.name.clone(), rarity: item.rarity.clone(), trade, evaluation: None })
}
