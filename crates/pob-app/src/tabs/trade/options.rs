//! The "Query Options" popup of `TradeQueryGenerator:RequestQuery`: what the generated search
//! includes, its price and level limits, and up to five required and five blocked stats.

use eframe::egui::{self, Color32, FontId, Ui};
use pob_tree::NodeId;
use pob_trade::category::SlotItem;
use pob_trade::filters::{StatChoice, stat_choices};
use pob_trade::generator::{CURRENCIES, ModFilter};
use pob_trade::{QueryOptions, StatWeight};

use super::rows::SlotRow;
use crate::build_list::modal;
use crate::format::colored_job;
use crate::widgets::dropdown::Dropdown;

const BEHAVIOURS: [&str; 3] = ["Copy Current", "Keep", "Remove"];
const JEWEL_TYPES: [&str; 2] = ["Base", "Radius"];
const MAX_SELECTORS: usize = 5;
const AUGMENT_TIP: &str = "Controls how augments are used in the search.\n\nCopy Current: augments in weights are skipped and augments are replaced with the current augments when possible.\nUsually the best opinion as this ensures the augments makes sense for your build.\n\nKeep: augments will be included in weights and will not be changed on items.\nBest used when you value an augment greatly, and cannot add it yourself.\n\nRemove: augments are completely ignored, and removed from items.";
const ANOINT_TIP: &str = "Controls how anoints are used in the search.\n\nCopy Current: anoints are replaced with the current anoint when possible.\nUsually the best opinion as this ensures the anoint makes sense for your build.\n\nKeep: anoints will not be changed on items.\nBest used when you cannot add one yourself. Note that weights cannot be generated for anoints.\n\nRemove: anoints are completely ignored, and removed from items.";

/// How fetched items' augments or anoints are treated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Behaviour {
    #[default]
    CopyCurrent,
    Keep,
    Remove,
}

impl Behaviour {
    fn from_index(i: usize) -> Self {
        [Behaviour::CopyCurrent, Behaviour::Keep, Behaviour::Remove][i.min(2)]
    }
}

/// The choices the popup remembers between searches (`lastIncludeCorrupted` and so on).
#[derive(Clone, Debug)]
pub struct Remembered {
    pub include_corrupted: bool,
    pub include_mirrored: bool,
    pub augment: usize,
    pub anoint: usize,
    pub jewel_type: usize,
    pub max_price: String,
    pub max_price_type: usize,
    pub max_level: String,
    pub sockets: String,
}

impl Default for Remembered {
    fn default() -> Self {
        Self {
            include_corrupted: true,
            include_mirrored: true,
            augment: 0,
            anoint: 0,
            jewel_type: 0,
            max_price: String::new(),
            max_price_type: 0,
            max_level: String::new(),
            sockets: String::new(),
        }
    }
}

/// What Execute starts.
pub struct QueryRequest {
    pub row: usize,
    pub options: QueryOptions,
    /// The socket a unique jewel row searches for.
    pub jewel_node: Option<NodeId>,
    pub augment: Option<Behaviour>,
    pub anoint: Option<Behaviour>,
}

pub struct OptionsPopup {
    row: usize,
    slot_row: SlotRow,
    item: (Option<String>, Option<String>),
    values: Remembered,
    sockets_allowed: bool,
    augmentable: bool,
    amulet: bool,
    jewel_slot: bool,
    jewel_sockets: Vec<(NodeId, String)>,
    jewel_choice: Option<usize>,
    choices: Vec<StatChoice>,
    choices_jewel_type: Option<usize>,
    required: Vec<(usize, String)>,
    blocked: Vec<(usize, String)>,
}

pub enum OptionsOutcome {
    Open,
    Cancel,
    Execute(QueryRequest),
}

impl OptionsPopup {
    /// `item` is the slot item's type and sub type, which pick the stat category.
    pub fn new(row: usize, slot_row: &SlotRow, item: (Option<String>, Option<String>), remembered: &Remembered, jewel_sockets: Vec<(NodeId, String)>) -> Self {
        let name = slot_row.target_slot().unwrap_or_default();
        let is_jewel = name.contains("Jewel");
        let has = |s: &str| name.contains(s);
        let jewel_choice = jewel_sockets.iter().position(|(id, _)| Some(*id) == slot_row.jewel_node);
        let mut values = remembered.clone();
        if slot_row.special.is_some_and(|s| s.already_corrupted()) {
            values.include_corrupted = false;
        }
        Self {
            row,
            slot_row: slot_row.clone(),
            item,
            values,
            sockets_allowed: slot_row.slot_name.is_some() && !is_jewel && !["Flask", "Belt", "Ring", "Amulet", "Charm"].iter().any(|s| has(s)),
            augmentable: slot_row.slot_name.is_some() && ["Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots"].iter().any(|s| has(s)),
            amulet: slot_row.slot_name.is_some() && has("Amulet"),
            jewel_slot: is_jewel && slot_row.special.is_none(),
            jewel_sockets: if slot_row.special.is_some() { jewel_sockets } else { Vec::new() },
            jewel_choice,
            choices: Vec::new(),
            choices_jewel_type: None,
            required: Vec::new(),
            blocked: Vec::new(),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, weights: &[StatWeight], trade_type_index: usize, affix_quality: f64) -> (OptionsOutcome, Remembered) {
        let mut outcome = OptionsOutcome::Open;
        modal(ctx, "Query Options", |ui| {
            ui.set_width(480.0);
            egui::Grid::new("trade_query_options").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| self.grid(ui, weights));
            if self.slot_row.special.is_none() {
                self.stat_selectors(ui);
            }
            ui.separator();
            ui.horizontal(|ui| {
                let ready = self.slot_row.special.is_none() || self.jewel_choice.is_some();
                let execute = ui.add_enabled(ready, egui::Button::new("Execute"));
                if execute.on_disabled_hover_text("Requires an active Jewel Socket.").clicked() {
                    outcome = OptionsOutcome::Execute(self.request(weights, trade_type_index, affix_quality));
                }
                if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                    outcome = OptionsOutcome::Cancel;
                }
            });
        });
        (outcome, self.values.clone())
    }

    fn grid(&mut self, ui: &mut Ui, weights: &[StatWeight]) {
        let corrupted_fixed = self.slot_row.special.is_some_and(|s| s.already_corrupted());
        crate::widgets::check::labeled(ui, "Corrupted Mods:", &mut self.values.include_corrupted, !corrupted_fixed).on_hover_text(
            "Includes corruption implicit modifiers in the weighted sum.\nNote that there is a maximum search filter count which means this might cause other weights to not be included.",
        );
        ui.end_row();
        crate::widgets::check::labeled(ui, "Mirrored Items:", &mut self.values.include_mirrored, true);
        ui.end_row();
        if self.augmentable {
            ui.label("Rune Behaviour:");
            combo(ui, "trade_augment", &BEHAVIOURS, &mut self.values.augment).on_hover_text(AUGMENT_TIP);
            ui.end_row();
        }
        if self.amulet {
            ui.label("Anoint Behaviour:");
            combo(ui, "trade_anoint", &BEHAVIOURS, &mut self.values.anoint).on_hover_text(ANOINT_TIP);
            ui.end_row();
        }
        if self.slot_row.special.is_some() {
            ui.label("Jewel Slot:");
            let names: Vec<&str> = self.jewel_sockets.iter().map(|(_, l)| l.as_str()).collect();
            let mut index = self.jewel_choice.unwrap_or(usize::MAX);
            combo(ui, "trade_jewel_slot", &names, &mut index);
            self.jewel_choice = (index < names.len()).then_some(index);
            ui.end_row();
        }
        if self.jewel_slot {
            ui.label("Jewel Type:");
            combo(ui, "trade_jewel_type", &JEWEL_TYPES, &mut self.values.jewel_type);
            ui.end_row();
        }
        ui.label("Max Price:");
        ui.horizontal(|ui| {
            digits(ui, &mut self.values.max_price, 70.0);
            let names: Vec<&str> = CURRENCIES.iter().map(|(n, _)| *n).collect();
            combo(ui, "trade_max_price_type", &names, &mut self.values.max_price_type)
                .on_hover_text("The trade site will filter out listings with other currencies,\nif anything other than \"Exalted Orb Equivalent\" is chosen and a maximum is specified.");
        });
        ui.end_row();
        ui.label("Max Level:");
        digits(ui, &mut self.values.max_level, 100.0);
        ui.end_row();
        if self.sockets_allowed {
            ui.label("# of Empty Sockets:");
            digits(ui, &mut self.values.sockets, 70.0);
            ui.end_row();
        }
        ui.label("Stat to Sort By:");
        ui.vertical(|ui| {
            let limit = if weights.len() < 6 { 10 } else { 5 };
            for (i, stat) in weights.iter().enumerate() {
                if i + 1 >= limit {
                    let rest: Vec<String> = weights[4..].iter().map(|s| format!("{}: {:.2}", s.label, s.weight_mult)).collect();
                    ui.label(format!("+ {} Additional Stats", weights.len() - 4)).on_hover_text(rest.join("\n"));
                    break;
                }
                ui.label(format!("{:.2}: {}", stat.weight_mult, stat.label));
            }
        });
        ui.end_row();
    }

    fn stat_selectors(&mut self, ui: &mut Ui) {
        let jewel_type = self.jewel_slot.then_some(self.values.jewel_type);
        if self.choices.is_empty() || self.choices_jewel_type != jewel_type {
            let name = self.slot_row.target_slot().unwrap_or_default();
            let item = SlotItem { item_type: self.item.0.as_deref(), sub_type: self.item.1.as_deref() };
            self.choices = stat_choices(&name, item, jewel_type.map(|i| JEWEL_TYPES[i]));
            self.choices_jewel_type = jewel_type;
            self.required.clear();
            self.blocked.clear();
        }
        ui.separator();
        selector_list(ui, "required", "+ Add Required Stat", &self.choices, &mut self.required);
        selector_list(ui, "blocked", "+ Add Blocked Stat", &self.choices, &mut self.blocked);
    }

    fn request(&self, weights: &[StatWeight], trade_type_index: usize, affix_quality: f64) -> QueryRequest {
        let number = |s: &str| s.trim().parse::<f64>().ok();
        let filters = |list: &[(usize, String)]| -> Vec<ModFilter> { list.iter().map(|(i, v)| ModFilter { trade_id: self.choices[*i].trade_id.clone(), value: number(v) }).collect() };
        let augment = self.augmentable.then(|| Behaviour::from_index(self.values.augment));
        let options = QueryOptions {
            stat_weights: weights.to_vec(),
            include_corrupted: self.values.include_corrupted,
            include_mirrored: self.values.include_mirrored,
            include_runes: augment == Some(Behaviour::Keep),
            jewel_type: self.jewel_slot.then(|| JEWEL_TYPES[self.values.jewel_type].to_string()),
            special: self.slot_row.special,
            max_price: number(&self.values.max_price),
            max_price_type: CURRENCIES[self.values.max_price_type].1.map(str::to_string),
            max_level: number(&self.values.max_level),
            sockets: if self.sockets_allowed { number(&self.values.sockets) } else { None },
            required_mods: filters(&self.required),
            blocked_mods: filters(&self.blocked),
            trade_type_index,
            affix_quality,
        };
        QueryRequest {
            row: self.row,
            options,
            jewel_node: self.jewel_choice.map(|i| self.jewel_sockets[i].0).or(self.slot_row.jewel_node),
            augment,
            anoint: self.amulet.then(|| Behaviour::from_index(self.values.anoint)),
        }
    }
}

/// The chosen stats with their minimum boxes, and a dropdown adding another. The
/// dropdowns search with `ignoreSearchOrder`, as `TradeQueryGenerator`'s mod selectors do.
fn selector_list(ui: &mut Ui, id: &str, add_label: &str, choices: &[StatChoice], chosen: &mut Vec<(usize, String)>) {
    let mut remove = None;
    for (n, (index, value)) in chosen.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add_sized([330.0, 18.0], egui::Label::new(job(&choices[*index].label)).truncate());
            ui.add(crate::widgets::edit::Edit::singleline(value).hint("min").width(60.0));
            if ui.small_button("x").clicked() {
                remove = Some(n);
            }
        });
    }
    if let Some(n) = remove {
        chosen.remove(n);
    }
    if chosen.len() >= MAX_SELECTORS {
        return;
    }
    let labels: Vec<&str> = choices.iter().map(|c| c.label.as_str()).collect();
    let output = Dropdown::new(format!("trade_{id}_stat")).width(420.0).fit_entries().selected_text(add_label).ignore_search_order().show(ui, None, &labels);
    if let Some(i) = output.chosen {
        chosen.push((i, String::new()));
    }
}

fn combo(ui: &mut Ui, id: &str, names: &[&str], index: &mut usize) -> egui::Response {
    Dropdown::new(id).show_index(ui, index, names)
}

/// An edit box that keeps only digits (`"%D"`).
fn digits(ui: &mut Ui, text: &mut String, width: f32) {
    ui.add(crate::widgets::edit::Edit::number(text, crate::widgets::edit::Filter::Digits).width(width));
}

fn job(text: &str) -> egui::text::LayoutJob {
    colored_job(text, FontId::proportional(13.0), Color32::WHITE)
}
