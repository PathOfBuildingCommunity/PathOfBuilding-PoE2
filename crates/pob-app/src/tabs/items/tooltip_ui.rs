//! Drawing item tooltips, and the cache that keeps their stat comparisons from being
//! recalculated every frame.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use eframe::egui::{self, Ui};
use pob_items::{Item, Section};

use super::model::SlotView;
use super::tooltip::{ItemOrigin, TipContext, Tooltip, item_tooltip};
use crate::widgets::tooltip::{self, Entry};

/// A dropdown entry's tooltip as (font size, text) lines.
pub type TipLines = Rc<Vec<(f32, String)>>;

/// Tooltips by item, slot and mode, and dropdown entry tooltips by key, dropped when the
/// build recalculates.
#[derive(Default)]
pub struct TooltipCache {
    revision: u64,
    entries: HashMap<u64, Rc<Tooltip>>,
    lines: HashMap<u64, TipLines>,
}

impl TooltipCache {
    pub fn get(&mut self, cx: &TipContext, item: &Item, origin: ItemOrigin, slot: Option<&SlotView>, db_mode: bool) -> Rc<Tooltip> {
        self.expire(cx);
        let mut hasher = DefaultHasher::new();
        (&item.raw, &item.name, item.variant, origin, slot.map(|s| &s.def.name), db_mode, cx.shift, cx.show_stat_differences).hash(&mut hasher);
        let key = hasher.finish();
        self.entries.entry(key).or_insert_with(|| Rc::new(item_tooltip(cx, item, origin, slot, db_mode))).clone()
    }

    /// The lines `make` builds for `key`, built once per build revision (`CheckForUpdate`).
    pub fn lines(&mut self, cx: &TipContext, key: impl Hash, make: impl FnOnce() -> Vec<(f32, String)>) -> TipLines {
        self.expire(cx);
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        self.lines.entry(hasher.finish()).or_insert_with(|| Rc::new(make())).clone()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.lines.clear();
    }

    fn expire(&mut self, cx: &TipContext) {
        if self.revision != cx.build.revision || self.entries.len() + self.lines.len() > 256 {
            self.revision = cx.build.revision;
            self.clear();
        }
    }
}

/// Shows `lines` as the hovered dropdown entry's tooltip.
pub fn show_lines(row: &egui::Response, lines: &[(f32, String)]) {
    row.show_tooltip_ui(|ui| {
        for (size, line) in lines {
            ui.label(crate::format::colored_job(line, egui::FontId::proportional(*size), egui::Color32::WHITE));
        }
    });
}

/// Draws the tooltip at the current position, its lines wrapping at `max_width`. Returns
/// the mod line clicked, if any, when `clickable`.
pub fn framed(ui: &mut Ui, tt: &Tooltip, max_width: f32, clickable: bool) -> Option<(Section, usize)> {
    let mut doc = tt.doc(max_width);
    if !clickable {
        for entry in &mut doc.entries {
            if let Entry::Text(line) = entry {
                line.clickable = false;
            }
        }
    }
    let clicked = tooltip::inline(ui, &doc)?;
    tt.mod_line_at(clicked)
}

/// Shows the tooltip beside a hovered response.
pub fn on_hover(response: &egui::Response, tt: &Tooltip) {
    if !tt.is_empty() {
        tooltip::hover(response, &tt.doc(600.0));
    }
}
