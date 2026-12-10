//! The Buy Similar league dropdown (`fetchLeaguesForRealm`): the realm's leagues fetched in
//! the background, challenge leagues first and the permanent ones last.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, Ui};
use pob_trade::requests::TradeRequests;
use pob_trade::transport::{HttpTransport, SystemClock};

const LOADING: &str = "Loading...";
const PERMANENT: [&str; 4] = ["Standard", "Hardcore", "Ruthless", "Hardcore Ruthless"];

/// The dropdown's entries, "Loading..." until the fetch ends.
pub struct Leagues {
    list: Vec<String>,
    /// 1-based, as `leagueDrop.selIndex`.
    selected: usize,
    pending: Option<Receiver<(Vec<String>, Option<String>)>>,
}

impl Leagues {
    pub fn fetch(ctx: &egui::Context, realm: &str) -> Self {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        let realm = realm.to_string();
        std::thread::spawn(move || {
            let result = match HttpTransport::new() {
                Ok(transport) => TradeRequests::new(Box::new(transport), Box::new(SystemClock)).fetch_leagues(&realm),
                Err(e) => (Vec::new(), Some(format!("{e:#}"))),
            };
            let _ = tx.send(result);
            ctx.request_repaint();
        });
        Self { list: vec![LOADING.into()], selected: 1, pending: Some(rx) }
    }

    /// The selected league.
    pub fn selected(&self) -> &str {
        self.list.get(self.selected - 1).map_or(LOADING, String::as_str)
    }

    /// Draws the dropdown. `last` is `M.lastLeagueIdx`: the index picked last, restored
    /// once the leagues arrive and updated by every selection change.
    pub fn ui(&mut self, ui: &mut Ui, last: &mut Option<usize>) {
        self.poll(last);
        let enabled = self.list.first().is_some_and(|l| l != LOADING);
        let chosen = ui.add_enabled_ui(enabled, |ui| crate::widgets::dropdown::Dropdown::new("buy_similar_league").width(160.0).show(ui, self.selected.checked_sub(1), &self.list).chosen.map(|i| i + 1)).inner;
        if let Some(index) = chosen {
            self.set_sel(index, last);
        }
    }

    fn poll(&mut self, last: &mut Option<usize>) {
        let Some(rx) = &self.pending else { return };
        let (leagues, error) = match rx.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => (Vec::new(), Some("League fetch failed".into())),
        };
        self.pending = None;
        if error.is_some() {
            self.list = vec!["Standard".into()];
            self.selected = 1;
            return;
        }
        let restore = *last;
        self.list = order_leagues(&leagues);
        self.selected = 1;
        if let Some(i) = self.list.iter().position(|l| !l.starts_with("HC")) {
            self.set_sel(i + 1, last);
        }
        if let Some(index) = restore {
            self.set_sel(index, last);
        }
    }

    /// `DropDownControl:SetSel`: clamped, and the change callback runs only on a change.
    fn set_sel(&mut self, index: usize, last: &mut Option<usize>) {
        let index = index.clamp(1, self.list.len().max(1));
        if index != self.selected {
            self.selected = index;
            *last = Some(index);
        }
    }
}

/// The fetched leagues without the permanent ones, softcore non-Ruthless leagues moved to
/// the front in reverse, then the permanent leagues.
pub fn order_leagues(leagues: &[String]) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for league in leagues.iter().filter(|l| !PERMANENT.contains(&l.as_str())) {
        if league.contains("Hardcore") || league.contains("Ruthless") {
            list.push(league.clone());
        } else {
            list.insert(0, league.clone());
        }
    }
    list.extend(PERMANENT.iter().map(|l| (*l).to_string()));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_leagues_lead_and_permanent_leagues_trail() {
        let fetched: Vec<String> = ["Standard", "Hardcore", "Dawn", "Hardcore Dawn", "Ruthless Dawn", "Dusk", "Ruthless", "Hardcore Ruthless"].map(String::from).to_vec();
        assert_eq!(order_leagues(&fetched), ["Dusk", "Dawn", "Hardcore Dawn", "Ruthless Dawn", "Standard", "Hardcore", "Ruthless", "Hardcore Ruthless"]);
    }

    #[test]
    fn a_failed_fetch_offers_standard() {
        let (tx, rx) = channel();
        let mut leagues = Leagues { list: vec![LOADING.into()], selected: 1, pending: Some(rx) };
        tx.send((Vec::new(), Some("down".into()))).expect("send");
        let mut last = None;
        leagues.poll(&mut last);
        assert_eq!(leagues.selected(), "Standard");
    }

    #[test]
    fn the_last_pick_is_restored() {
        let (tx, rx) = channel();
        let mut leagues = Leagues { list: vec![LOADING.into()], selected: 1, pending: Some(rx) };
        tx.send((vec!["Dawn".into()], None)).expect("send");
        let mut last = Some(3);
        leagues.poll(&mut last);
        assert_eq!(leagues.selected(), "Hardcore");
    }
}
