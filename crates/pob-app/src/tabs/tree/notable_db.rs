//! `NotableDBControl`: the anointable notables, filtered by search and by the emotions the
//! player has, sorted by name or by the power each anoint adds. The power of an anoint is
//! supplied by the caller (the item anoint popup), since it depends on the item anointed.

use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Rect, Response, Sense, Ui, vec2};
use pob_tree::{NodeId, PassiveTree, TreeNode};

use super::artwork::Artwork;
use super::power::list_ui::{Column, table};
use super::power::{PowerStat, power_stats};
use super::search::{escape_literal, match_or_pattern};
use crate::widgets::tooltip::Image;

pub const EMOTIONS: [&str; 13] = ["Ire", "Guilt", "Greed", "Paranoia", "Envy", "Disgust", "Despair", "Fear", "Suffering", "Isolation", "Contempt", "Ferocity", "Melancholy"];
const SEARCH_MODES: [&str; 3] = ["Anywhere", "Names", "Modifiers"];
/// The Lua list builder yields every 50 ms.
const FRAME_BUDGET: Duration = Duration::from_millis(50);

#[derive(Clone, Debug, PartialEq)]
pub struct NotableEntry {
    pub id: NodeId,
    pub name: String,
    pub measured_power: f64,
}

pub struct NotableDb {
    pub search: String,
    /// 0 Anywhere, 1 Names, 2 Modifiers.
    pub search_mode: usize,
    pub emotions: [bool; 13],
    /// Index into `sort_options()`.
    pub sort: usize,
    pub list: Vec<NotableEntry>,
    pub max_power: f64,
    pending: Option<Pending>,
    key: Option<(String, u64)>,
    selected: Option<usize>,
}

struct Pending {
    nodes: Vec<NotableEntry>,
    cursor: usize,
}

impl Default for NotableDb {
    fn default() -> Self {
        Self { search: String::new(), search_mode: 0, emotions: [true; 13], sort: 0, list: Vec::new(), max_power: 0.0, pending: None, key: None, selected: None }
    }
}

/// The "Sort by ..." entries: `powerStatList` without `ignoreForItems`.
pub fn sort_options() -> impl Iterator<Item = &'static PowerStat> {
    power_stats().iter().filter(|s| !s.ignore_for_items)
}

impl NotableDb {
    fn sort_stat(&self) -> Option<&'static PowerStat> {
        sort_options().nth(self.sort).filter(|s| s.stat.is_some())
    }

    /// `DoesNotableMatchFilters`.
    pub fn matches(&self, node: &TreeNode) -> bool {
        if node.recipe.is_empty() {
            return false;
        }
        if node.recipe.iter().any(|emo| !EMOTIONS.iter().position(|e| e == emo).is_some_and(|i| self.emotions[i])) {
            return false;
        }
        let search = escape_literal(&self.search.to_lowercase());
        if !search.chars().any(|c| !c.is_whitespace()) {
            return true;
        }
        let hit = |text: &str| match_or_pattern(&text.to_lowercase(), &search).unwrap_or(false);
        (self.search_mode != 2 && hit(&node.content.dn)) || (self.search_mode != 1 && node.content.sd.iter().any(|l| hit(l)))
    }

    /// Rebuilds the list when the filters or `revision` changed, then measures the next nodes
    /// with `power` (`calcFunc` with the anointed item, minus the unanointed base).
    pub fn update(&mut self, tree: &PassiveTree, revision: u64, mut power: impl FnMut(&TreeNode, &PowerStat) -> f64) {
        let key = (format!("{}|{}|{:?}|{}", self.search, self.search_mode, self.emotions, self.sort), revision);
        if self.key.as_ref() != Some(&key) {
            self.key = Some(key);
            let nodes = tree.nodes.values().filter(|n| self.matches(n)).map(|n| NotableEntry { id: n.id, name: n.content.dn.clone(), measured_power: 0.0 }).collect();
            self.list.clear();
            self.selected = None;
            self.pending = Some(Pending { nodes, cursor: 0 });
        }
        let sort_stat = self.sort_stat();
        let Some(pending) = self.pending.as_mut() else { return };
        if let Some(stat) = sort_stat {
            let start = Instant::now();
            while pending.cursor < pending.nodes.len() {
                let entry = &mut pending.nodes[pending.cursor];
                entry.measured_power = tree.nodes.get(&entry.id).filter(|n| !n.content.mod_key.is_empty()).map_or(0.0, |n| power(n, stat));
                pending.cursor += 1;
                if start.elapsed() > FRAME_BUDGET {
                    return;
                }
            }
        }
        let mut nodes = std::mem::take(&mut pending.nodes);
        self.pending = None;
        self.max_power = settle_infinites(&mut nodes);
        let by_stat = sort_stat.is_some();
        nodes.sort_by(|a, b| {
            let power = if by_stat { b.measured_power.partial_cmp(&a.measured_power).unwrap_or(std::cmp::Ordering::Equal) } else { std::cmp::Ordering::Equal };
            power.then_with(|| a.name.as_bytes().cmp(b.name.as_bytes()))
        });
        self.list = nodes;
    }

    /// The status text while sorting or when nothing matches.
    pub fn status(&self) -> Option<String> {
        if let Some(p) = &self.pending {
            return Some(format!("^7Sorting... ({}%)", p.cursor * 100 / p.nodes.len().max(1)));
        }
        self.list.is_empty().then(|| "^7No notables found that match those filters.".into())
    }

    /// `GetRowValue`: the name, red-shifted by measured power when sorting by a stat.
    pub fn row_label(&self, entry: &NotableEntry) -> String {
        if self.sort_stat().is_none() {
            return format!("^xB8DAF1{}", entry.name);
        }
        if self.max_power > 0.0 && entry.measured_power > 0.0 {
            let red = entry.measured_power / self.max_power * f64::from(0xFF - 0x80) + f64::from(0x80);
            return format!("^x{:X}8080{}", red as i64, entry.name);
        }
        format!("^x808080{}", entry.name)
    }

    /// The filter controls and list; returns the clicked notable. `tooltip` shows the
    /// hovered row's tooltip (`AddValueTooltip`).
    pub fn ui(&mut self, ui: &mut Ui, rect: Rect, tree: &PassiveTree, tooltip: impl FnOnce(&Response, NodeId)) -> Option<NodeId> {
        let header = Rect::from_min_size(rect.min, egui::vec2(rect.width(), 96.0));
        let mut head = ui.new_child(egui::UiBuilder::new().max_rect(header).layout(egui::Layout::top_down(egui::Align::Min)));
        let labels: Vec<String> = sort_options().map(|s| format!("Sort by {}", s.label)).collect();
        crate::widgets::dropdown::Dropdown::new("notable_db_sort").width(360.0).show_index(&mut head, &mut self.sort, &labels);
        head.horizontal(|ui| {
            ui.add(crate::widgets::edit::Edit::singleline(&mut self.search).hint("Search").width(258.0).clearable());
            crate::widgets::dropdown::Dropdown::new("notable_db_mode").width(100.0).show_index(ui, &mut self.search_mode, &SEARCH_MODES);
        });
        let images = emotion_images(ui.ctx(), tree);
        head.horizontal_wrapped(|ui| {
            ui.label("Emotions: ");
            for (i, emo) in EMOTIONS.iter().enumerate() {
                let response = match images[i] {
                    Some(image) => image_check(ui, &mut self.emotions[i], image),
                    None => ui.checkbox(&mut self.emotions[i], ""),
                };
                response.on_hover_text(format!("Distilled {emo}"));
            }
        });
        let body = Rect::from_min_max(egui::pos2(rect.min.x, header.max.y), rect.max);
        if let Some(text) = self.status() {
            ui.painter().text(body.min + egui::vec2(4.0, 22.0), egui::Align2::LEFT_TOP, crate::format::plain_text(&text), egui::FontId::proportional(14.0), Color32::WHITE);
        }
        let columns = [Column { label: "", width: body.width() - 4.0, sortable: false }];
        let response = table(ui, "notable_db", body, &columns, self.list.len(), self.selected, |r, _| self.row_label(&self.list[r]));
        if let Some((r, row)) = response.row_hovered {
            tooltip(&row, self.list[r].id);
        }
        if let Some(index) = response.row_selected {
            self.selected = Some(index);
        }
        let clicked = response.row_clicked?;
        self.selected = Some(clicked);
        Some(self.list[clicked].id)
    }
}

/// Each emotion's art from the tree's sprites (`tree:GetAssetByName`), once loaded.
fn emotion_images(ctx: &egui::Context, tree: &PassiveTree) -> [Option<Image>; 13] {
    Artwork::of(ctx).with(ctx, tree, |res| {
        if res.textures.poll(ctx, &res.catalog) {
            ctx.request_repaint();
        }
        EMOTIONS.map(|name| {
            let sprite = *res.catalog.get(name)?;
            Some(Image { texture: res.textures.texture(&res.catalog, &sprite)?, uv: sprite.uv })
        })
    })
}

/// `CheckBoxControl` with `SetCheckImage`: a 26px box showing `image`, full colour when
/// checked (brightened under the pointer) and dimmed when not.
fn image_check(ui: &mut Ui, checked: &mut bool, image: Image) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }
    let hovered = response.hovered();
    let gray = |v: u8| Color32::from_rgb(v, v, v);
    let border = if hovered { Color32::WHITE } else if *checked { gray(191) } else { gray(128) };
    let fill = if hovered && response.is_pointer_button_down_on() {
        gray(128)
    } else if hovered {
        gray(84)
    } else {
        Color32::BLACK
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, border);
    painter.rect_filled(rect.shrink(1.0), 0.0, fill);
    let tint = if *checked { Color32::WHITE } else { gray(128) };
    painter.image(image.texture, rect.shrink(1.0), image.uv, tint);
    response
}

/// Infinite powers sort first, at twice the largest finite power; returns the scale maximum.
fn settle_infinites(nodes: &mut [NotableEntry]) -> f64 {
    let max = nodes.iter().map(|n| n.measured_power).filter(|p| *p != f64::INFINITY).fold(0.0, f64::max);
    if !nodes.iter().any(|n| n.measured_power == f64::INFINITY) {
        return max;
    }
    for n in nodes.iter_mut().filter(|n| n.measured_power == f64::INFINITY) {
        n.measured_power = max * 2.0;
    }
    max * 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_tinted_by_power() {
        let mut db = NotableDb { sort: 2, max_power: 10.0, ..Default::default() };
        let entry = |p: f64| NotableEntry { id: 1, name: "Heart".into(), measured_power: p };
        assert_eq!(db.row_label(&entry(10.0)), "^xFF8080Heart");
        assert_eq!(db.row_label(&entry(5.0)), "^xBF8080Heart");
        assert_eq!(db.row_label(&entry(0.0)), "^x808080Heart");
        db.sort = 0;
        assert_eq!(db.row_label(&entry(5.0)), "^xB8DAF1Heart");
    }

    #[test]
    fn infinite_power_doubles_the_maximum() {
        let mut nodes = vec![
            NotableEntry { id: 1, name: "a".into(), measured_power: 4.0 },
            NotableEntry { id: 2, name: "b".into(), measured_power: f64::INFINITY },
        ];
        assert_eq!(settle_infinites(&mut nodes), 8.0);
        assert_eq!(nodes[1].measured_power, 8.0);
    }

    #[test]
    fn search_is_literal() {
        assert_eq!(escape_literal("+10% (a)"), "%+10%% (a)");
    }
}
