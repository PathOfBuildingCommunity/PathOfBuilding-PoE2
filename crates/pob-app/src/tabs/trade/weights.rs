//! The "Stat Weight Multipliers" popup (`TradeQuery:SetStatWeights` and
//! `TradeStatWeightMultiplierListControl`): every power stat with a multiplier, 0 being
//! disabled.

use eframe::egui::{self, Ui};
use pob_build::sections::TradeSearchWeight;
use pob_trade::StatWeight;
use pob_trade::stats::{default_weights, is_default_list, power_stats};

use crate::build_list::modal;
use crate::widgets::list::{self, List};

pub struct WeightsPopup {
    stats: Vec<StatWeight>,
    selected: usize,
    /// The list Cancel restores; Reset keeps the one from before it.
    previous: Vec<StatWeight>,
}

pub enum WeightsOutcome {
    Open,
    Save(Vec<StatWeight>),
    Cancel(Vec<StatWeight>),
    /// Reopen with the defaults, Cancel restoring the given list.
    Reset(Vec<StatWeight>),
}

impl WeightsPopup {
    pub fn new(current: &[StatWeight], previous: Vec<StatWeight>) -> Self {
        let stats = power_stats()
            .into_iter()
            .map(|p| {
                let weight_mult = current.iter().find(|w| w.stat == p.stat).map_or(0.0, |w| w.weight_mult);
                StatWeight { label: p.label, stat: p.stat, weight_mult, negate: p.negate }
            })
            .collect();
        Self { stats, selected: 0, previous }
    }

    pub fn show(&mut self, ctx: &egui::Context, current: &[StatWeight]) -> WeightsOutcome {
        let mut outcome = WeightsOutcome::Open;
        modal(ctx, "Stat Weight Multipliers", |ui| {
            ui.set_width(400.0);
            self.slider(ui);
            let list = List::new(ui, "trade_stat_weights");
            if let Some(index) = list.keys(ui, Some(self.selected), self.stats.len()).select {
                self.selected = index;
            }
            let frame = list::frame(list.has_focus(ui.ctx()), false).show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(400.0).auto_shrink([false, false]).show(ui, |ui| {
                    for (i, stat) in self.stats.iter().enumerate() {
                        let response = ui.selectable_label(i == self.selected, row_label(stat)).on_hover_text("Click to modify this stats weight multiplier.");
                        list.row(&response, i);
                        if response.clicked() {
                            self.selected = i;
                        }
                    }
                });
            });
            list.finish(ui, frame.response.rect);
            ui.horizontal(|ui| {
                if ui.button("Save").clicked() {
                    let chosen: Vec<StatWeight> = self.stats.iter().filter(|s| s.weight_mult > 0.0).cloned().collect();
                    outcome = WeightsOutcome::Save(if chosen.is_empty() { current.to_vec() } else { chosen });
                }
                if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                    let restore = if self.previous.is_empty() { current.to_vec() } else { self.previous.clone() };
                    outcome = WeightsOutcome::Cancel(restore);
                }
                if ui.button("Reset").clicked() {
                    let keep = if is_default_list(current) { self.previous.clone() } else { current.to_vec() };
                    outcome = WeightsOutcome::Reset(keep);
                }
            });
        });
        outcome
    }

    /// The selected stat's slider: 0 disables it, otherwise the multiplier runs 0.01 to 1.
    fn slider(&mut self, ui: &mut Ui) {
        let Some(stat) = self.stats.get_mut(self.selected) else { return };
        ui.horizontal(|ui| {
            ui.label(format!("{}:", stat.label));
            let mut value = if stat.weight_mult == 0.0 { 0.0 } else { ((stat.weight_mult - 0.01) / 0.99).clamp(0.0, 1.0) };
            if crate::widgets::slider::Slider::new(&mut value).size(150.0, 16.0).show(ui).changed() {
                stat.weight_mult = if value == 0.0 { 0.0 } else { 0.01 + value * 0.99 };
            }
            ui.label(if stat.weight_mult == 0.0 { "Disabled".to_string() } else { format!("{:.2}", stat.weight_mult) });
        });
    }
}

/// The list's `"%.2f :  label"`, or `"0      :  label"` when disabled.
fn row_label(stat: &StatWeight) -> String {
    if stat.weight_mult == 0.0 { format!("0      :  {}", stat.label) } else { format!("{:.2} :  {}", stat.weight_mult, stat.label) }
}

/// The build's saved weights, or the defaults when it has none.
pub fn from_doc(saved: &[TradeSearchWeight]) -> Vec<StatWeight> {
    let stats = power_stats();
    let list: Vec<StatWeight> = saved
        .iter()
        .filter_map(|w| {
            let p = stats.iter().find(|p| p.stat == w.stat)?;
            Some(StatWeight { label: w.label.clone().unwrap_or_else(|| p.label.clone()), stat: w.stat.clone(), weight_mult: w.weight_mult.unwrap_or(0.0), negate: p.negate })
        })
        .collect();
    if list.is_empty() { default_weights() } else { list }
}

pub fn to_doc(list: &[StatWeight]) -> Vec<TradeSearchWeight> {
    list.iter().map(|w| TradeSearchWeight { label: Some(w.label.clone()), stat: w.stat.clone(), weight_mult: Some(w.weight_mult) }).collect()
}
