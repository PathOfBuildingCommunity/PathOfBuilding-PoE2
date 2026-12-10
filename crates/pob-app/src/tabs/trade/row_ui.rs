//! A slot row (`TradeQuery:PriceItemRowDisplay`): "Find best", the trade URL and "Price
//! Item" before a search; the sorted listings, "Import Item" and the whisper button after.

use eframe::egui::{self, Color32, FontId, Ui, vec2};
use pob_trade::requests::url::is_valid_search_url;
use pob_trade::results::{purchase_url, whisper_label};

use super::options::OptionsPopup;
use super::rows::{Listing, unique_jewel_sockets};
use super::{TraderEvent, TraderHost, TraderWindow};
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job, plain_text};
use crate::tabs::item_tips;
use crate::links::open_url;
use crate::settings::Settings;
use crate::tabs::tree::preview::socket_viewer;
use crate::widgets::dropdown::{Dropdown, Entry};

const ROW_HEIGHT: f32 = 20.0;
/// Room kept below the rows for the total price, notice and Done.
const FOOTER_HEIGHT: f32 = 60.0;
/// `bestButton.onHover`: the passive tree box above "Find best" on a tree socket row.
const SOCKET_VIEWER_SIZE: f32 = 250.0;
const FIND_BEST_TIP: &str = "Creates a weighted search to find the highest Stat Value items for this slot.\nNote that even if you are authenticated, you can click this button again to show the search link.\nIf you have additional requirements that the trade tool doesn't cover (e.g. Adorned Magic jewels),\nyou can add them, copy the link here, and press \"Price Item\" to evaluate the items.";

impl TraderWindow {
    pub(super) fn row_list(&mut self, ui: &mut Ui, build: &BuildState, settings: &Settings, host: &dyn TraderHost, token: &Option<String>) {
        egui::ScrollArea::vertical().max_height((ui.available_height() - FOOTER_HEIGHT).max(ROW_HEIGHT)).auto_shrink([false, true]).show(ui, |ui| {
            for row in 0..self.rows.len() {
                if self.rows[row].special.is_some() && (row == 0 || self.rows[row - 1].special.is_none()) {
                    ui.add_space(ROW_HEIGHT);
                    ui.label(colored_job("^8Other trades:", FontId::proportional(13.0), Color32::WHITE));
                }
                ui.horizontal(|ui| self.row(ui, build, settings, host, token, row));
            }
        });
    }

    fn row(&mut self, ui: &mut Ui, build: &BuildState, settings: &Settings, host: &dyn TraderHost, token: &Option<String>, row: usize) {
        let name_color = if self.rows[row].special.is_some() { ColorCode::Unique.escape() } else { "^7" };
        let label = colored_job(&format!("{name_color}{}", self.rows[row].label), FontId::proportional(14.0), Color32::WHITE);
        ui.add_sized([135.0, ROW_HEIGHT], egui::Label::new(label).truncate());
        if self.states[row].results.is_some() {
            self.results_controls(ui, build, host, row);
        } else {
            self.search_controls(ui, build, settings, token, row);
        }
    }

    fn search_controls(&mut self, ui: &mut Ui, build: &BuildState, settings: &Settings, token: &Option<String>, row: usize) {
        let best_label = match self.generator_progress(row) {
            Some((done, total)) => format!("{done}/{total}"),
            None => "Find best".into(),
        };
        let can_generate = self.league.is_some() && self.generating.is_none() && self.options_popup.is_none();
        let best = ui.add_enabled(can_generate, egui::Button::new(best_label).min_size(vec2(80.0, ROW_HEIGHT))).on_hover_text(FIND_BEST_TIP);
        if let Some(node) = self.rows[row].jewel_node.filter(|_| best.hovered() && self.rows[row].special.is_none()) {
            let pos = egui::pos2(best.rect.center().x - SOCKET_VIEWER_SIZE / 2.0, best.rect.top() - SOCKET_VIEWER_SIZE - 4.0);
            socket_viewer(ui.ctx(), pos, SOCKET_VIEWER_SIZE, build, settings, node);
        }
        if best.clicked() {
            self.open_options(build, row);
        }
        let state = &mut self.states[row];
        let edit = ui.add(crate::widgets::edit::Edit::singleline(&mut state.url).hint("Paste trade URL here...").width(514.0));
        let valid = is_valid_search_url(&state.url);
        if valid && edit.clicked() && ui.input(|i| i.modifiers.ctrl) {
            open_url(&state.url);
        }
        if state.url.starts_with("https://www.pathofexile.com/trade2/search/") {
            edit.on_hover_text("Control + click to open in web-browser");
        }
        let jewel_ok = self.rows[row].special.is_none() || self.rows[row].jewel_node.is_some();
        let enabled = token.is_some() && valid && !state.searching && jewel_ok;
        let label = if state.searching { "Searching..." } else { "Price Item" };
        let mut price = ui.add_enabled(enabled, egui::Button::new(label).min_size(vec2(100.0, ROW_HEIGHT)));
        if token.is_none() {
            price = price.on_disabled_hover_text("You must log in to use the search feature");
        } else if !valid {
            price = price.on_disabled_hover_text("Enter a valid trade URL");
        } else if !jewel_ok {
            price = price.on_disabled_hover_text("Requires an active Jewel Socket");
        }
        if price.clicked() {
            self.search_url(row);
        }
    }

    fn open_options(&mut self, build: &BuildState, row: usize) {
        let slot_row = &self.rows[row];
        let item = slot_row.target_slot().and_then(|name| build.calc.items_tab.slot_item(&name));
        let item_types = item.map_or((None, None), |i| {
            let ctx = pob_items::ItemContext::new(&pob_engine::parse_item_line);
            let parsed = pob_items::Item::new(&ctx, &i.raw, None, false);
            (parsed.item_type.clone().or_else(|| parsed.base.map(|b| b.item_type.clone())), parsed.base.and_then(|b| b.sub_type.clone()))
        });
        let sockets = unique_jewel_sockets(&self.rows, build);
        self.options_popup = Some(OptionsPopup::new(row, slot_row, item_types, &self.remembered, sockets));
    }

    fn results_controls(&mut self, ui: &mut Ui, build: &BuildState, host: &dyn TraderHost, row: usize) {
        if ui.add(egui::Button::new("<< Search").min_size(vec2(80.0, ROW_HEIGHT))).clicked() {
            self.states[row].reset();
            return;
        }
        let slot_name = self.rows[row].target_slot();
        let slot_name = slot_name.as_deref();
        let state = &mut self.states[row];
        let Some(listings) = state.results.as_ref() else { return };
        let selected = state.order.get(state.selected).and_then(|i| listings.get(*i));
        let tooltip = |ui: &mut Ui, listing: &Listing| listing_tooltip(ui, build, host, slot_name, listing);
        let entries: Vec<Entry> = state.order.iter().map(|i| listing_entry(&listings[*i])).collect();
        let output = Dropdown::new(("trader_results", row)).width(351.0).fit_entries_up_to(600.0).show_with(ui, selected.map(|_| state.selected), &entries, |item, n| {
            item.show_tooltip_ui(|ui| tooltip(ui, &listings[state.order[n]]));
        });
        if let Some(listing) = selected {
            output.response.on_hover_ui(|ui| tooltip(ui, listing));
        }
        if let Some(n) = output.chosen {
            state.selected = n;
        }
        let Some(listing) = state.selected_listing() else { return };
        let import = ui.add(egui::Button::new("Import Item").min_size(vec2(100.0, ROW_HEIGHT))).on_hover_ui(|ui| {
            item_tooltip(ui, build, host, slot_name, &listing.trade.item_string, true);
        });
        if import.clicked() {
            self.events.push(TraderEvent::Import { raw: listing.trade.item_string.clone(), slot_name: self.rows[row].target_slot() });
        }
        let price = match (&listing.trade.amount, &listing.trade.currency) {
            (Some(a), Some(c)) => Some(format!("{} {c}", pob_core::lua_fmt::num_to_string(*a))),
            _ => None,
        };
        let whisper = whisper_label(&listing.trade, price.as_deref());
        let tip = if listing.trade.whisper.is_some() { "Copies the item purchase whisper to the clipboard" } else { "Opens the search page to show the item" };
        if !ui.add(egui::Button::new(whisper).min_size(vec2(155.0, ROW_HEIGHT))).on_hover_text(tip).clicked() {
            return;
        }
        if let Some(text) = listing.trade.whisper.as_ref().filter(|_| listing.trade.price_type.as_deref() != Some("~b/o")) {
            ui.ctx().copy_text(text.clone());
            return;
        }
        let league = self.league.clone().unwrap_or_default();
        let url = state.last_query.as_deref().and_then(|q| purchase_url(q, &listing.trade, None, &league));
        if let Some(url) = url {
            ui.ctx().copy_text(url.clone());
            open_url(&url);
        }
    }
}

/// A listing's dropdown entry: name and price, then the score change; struck through when
/// the item is worse than the current one.
/// A results dropdown row: the item and price, the score as detail, struck through when
/// the score is negative.
fn listing_entry(listing: &Listing) -> Entry {
    let rarity = pob_items::color::color_code(&listing.rarity).unwrap_or("^7");
    let amount = listing.trade.amount.map(pob_core::lua_fmt::num_to_string).unwrap_or_else(|| "nil".into());
    let currency = listing.trade.currency.as_deref().unwrap_or("nil");
    let label = format!("{rarity}{} {}({amount} {currency})", listing.name, ColorCode::Currency.escape());
    let score = listing.evaluation.as_ref().and_then(|e| e.score_percent());
    let detail = score.map(|score| {
        let color = if score >= 0.0 { ColorCode::Positive } else { ColorCode::Negative };
        format!("{}{:+.1}%", color.escape(), score)
    });
    Entry { detail, strikethrough: score.is_some_and(|s| s < 0.0), ..Entry::new(label) }
}

/// The item tooltip, the score breakdown and the price.
fn listing_tooltip(ui: &mut Ui, build: &BuildState, host: &dyn TraderHost, slot_name: Option<&str>, listing: &Listing) {
    item_tooltip(ui, build, host, slot_name, &listing.trade.item_string, false);
    ui.separator();
    if let Some(evaluation) = &listing.evaluation {
        ui.label("Score Breakdown:");
        for detail in &evaluation.details {
            let color = if detail.percent_change >= 0.0 { ColorCode::Positive } else { ColorCode::Negative };
            let line = format!("  {}{}: {:+.1}%^7 (weight: {:.2})", color.escape(), detail.label, detail.percent_change, detail.weight_mult);
            ui.label(colored_job(&line, FontId::proportional(13.0), Color32::WHITE));
        }
        if let Some(score) = evaluation.score_percent() {
            let color = if score >= 0.0 { ColorCode::Positive } else { ColorCode::Negative };
            ui.label(colored_job(&format!("  {}Overall: {score:+.1}%", color.escape()), FontId::proportional(13.0), Color32::WHITE));
        }
        ui.separator();
    }
    let amount = listing.trade.amount.map(pob_core::lua_fmt::num_to_string).unwrap_or_default();
    ui.label(plain_text(&format!("Price: {amount} {}", listing.trade.currency.as_deref().unwrap_or(""))));
}

/// The items tab's tooltip of a listing's item, or its text when the base is unknown.
fn item_tooltip(ui: &mut Ui, build: &BuildState, host: &dyn TraderHost, slot_name: Option<&str>, raw: &str, db_mode: bool) {
    match host.item_tooltip(build, raw, slot_name, db_mode) {
        Some(tooltip) => item_tips::draw(ui, &tooltip),
        None => {
            ui.label(raw);
        }
    }
}
