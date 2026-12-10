//! The open dropdown of a gem name field: the rows with their DPS marks, scrolling, and the
//! hovered gem's tooltip comparing the build with it.

use eframe::egui::{self, Color32, FontId, Rect, Sense, Ui, vec2};
use pob_build::skills::gem_name;
use pob_calc::model::GroupRef;

use super::context::{candidate_gem, compare_context, tooltip_context};
use super::gem_select::Dropdown;
use super::gem_sort::SortCache;
use super::gem_tooltip::{TipOptions, gem_tooltip};
use super::tooltip::{Tip, hover_tip};
use crate::build::state::BuildState;
use crate::format::ColorCode;
use crate::settings::Settings;
use crate::stats::compare_lines;

pub(super) const ROW_HEIGHT: f32 = 16.0;
pub(super) const MAX_ROWS: usize = 15;

/// A scroll the next draw of the list applies.
#[derive(Clone, Copy)]
pub(super) enum Scroll {
    /// Rows to move by (PageUp/PageDown).
    Rows(f32),
    /// `ScrollSelIntoView`.
    Selection,
}

/// `IsHoverSelectionReady`: the hovered row's tooltip runs a full calculation, so it waits
/// until the same row has been hovered for three frames.
#[derive(Default)]
pub(super) struct HoverSettle {
    last: Option<String>,
    frames: u32,
}

impl HoverSettle {
    /// Called once per frame with the hovered row.
    pub fn ready(&mut self, hovered: Option<&str>) -> bool {
        let Some(hovered) = hovered else {
            self.last = None;
            self.frames = 0;
            return false;
        };
        if self.last.as_deref() == Some(hovered) {
            self.frames += 1;
        } else {
            self.last = Some(hovered.to_string());
            self.frames = 0;
        }
        self.frames >= 2
    }
}

/// `itemLib.wiki.openGem`.
pub(super) fn open_gem_wiki(gem: &pob_data::Gem) {
    crate::links::open_gem_wiki(&gem.name, gem.tags.contains("support"));
}

/// The dropdown rows below the field. Returns the clicked row, 1-based.
#[allow(clippy::too_many_arguments)]
pub(super) fn dropdown_list(
    ui: &mut Ui,
    build: &mut BuildState,
    settings: &Settings,
    group: &GroupRef,
    field: Rect,
    dropdown: &mut Dropdown,
    cache: &SortCache,
    progress: Option<usize>,
) -> Option<usize> {
    let data = pob_data::global();
    let mut picked = None;
    let mut hovered = None;
    let area = egui::Area::new(ui.scope_id().with("gem_dropdown")).order(egui::Order::Foreground).fixed_pos(field.left_bottom() + vec2(0.0, 1.0));
    let inner = area.show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).inner_margin(2.0).show(ui, |ui| {
            ui.set_width(296.0);
            if let Some(p) = progress {
                ui.label(egui::RichText::new(format!("Sorting {p}%")).color(Color32::from_gray(190)).size(12.0));
            }
            if dropdown.list.is_empty() {
                ui.label("<No matches>");
                return;
            }
            let stride = ROW_HEIGHT + ui.spacing().item_spacing.y;
            let view = (stride * dropdown.list.len().min(MAX_ROWS) as f32).min(ROW_HEIGHT * MAX_ROWS as f32 + 4.0);
            let mut area = egui::ScrollArea::vertical().max_height(ROW_HEIGHT * MAX_ROWS as f32 + 4.0);
            if let Some(scroll) = dropdown.scroll.take() {
                let max = (stride * dropdown.list.len() as f32 - view).max(0.0);
                area = area.vertical_scroll_offset(scrolled_offset(scroll, dropdown.scroll_offset, dropdown.sel, stride, view).clamp(0.0, max));
            }
            let output = area.show_rows(ui, ROW_HEIGHT, dropdown.list.len(), |ui, rows| {
                for index in rows {
                    let id = &dropdown.list[index];
                    let Some(gem) = data.gem(id) else { continue };
                    let effect = data.gem_effect(gem);
                    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
                    let selected = index + 1 == dropdown.sel || (index == 0 && dropdown.sel == 0);
                    if response.hovered() || selected {
                        ui.painter().rect_filled(rect, 0.0, Color32::from_gray(51));
                    }
                    let color = match effect.and_then(|e| e.color) {
                        Some(1) => ColorCode::Strength.color(),
                        Some(2) => ColorCode::Dexterity.color(),
                        Some(3) => ColorCode::Intelligence.color(),
                        _ => Color32::WHITE,
                    };
                    ui.painter().text(rect.left_center() + vec2(2.0, 0.0), egui::Align2::LEFT_CENTER, gem_name(gem), FontId::proportional(13.0), color);
                    if let Some(mark) = dps_mark(cache, gem, effect) {
                        let mark_color = crate::format::parse_hex_color(&mark.1[2..]).unwrap_or(Color32::WHITE);
                        ui.painter().text(rect.right_center() - vec2(10.0, 0.0), egui::Align2::CENTER_CENTER, mark.0, FontId::proportional(13.0), mark_color);
                    }
                    if response.clicked() {
                        picked = Some(index + 1);
                    }
                    if response.hovered() {
                        hovered = Some((id.clone(), response));
                    }
                }
            });
            dropdown.scroll_offset = output.state.clamped_offset().y;
        });
    });
    dropdown.rect = Some(inner.response.rect);
    let ready = dropdown.hover_settle.ready(hovered.as_ref().map(|(id, _)| id.as_str()));
    if let Some((id, response)) = hovered {
        if crate::links::wiki_key_released(ui.ctx())
            && let Some(gem) = data.gem(&id)
        {
            open_gem_wiki(gem);
        }
        if !ready {
            return picked;
        }
        let revision = build.revision;
        let stale = dropdown.hover_tip.as_ref().is_none_or(|(tip_id, rev, _)| *tip_id != id || *rev != revision);
        if stale && let Some(gem) = data.gem(&id) {
            dropdown.hover_tip = Some((id.clone(), revision, hover_tooltip(build, settings, group, cache, gem)));
        }
        if let Some((_, _, tip)) = &dropdown.hover_tip {
            hover_tip(&response, tip);
        }
    }
    picked
}

/// The list offset after `scroll`; `sel` is 1-based. `ScrollSelIntoView` keeps a row
/// above and below the selection in view.
pub(super) fn scrolled_offset(scroll: Scroll, offset: f32, sel: usize, stride: f32, view: f32) -> f32 {
    match scroll {
        Scroll::Rows(rows) => offset + rows * stride,
        Scroll::Selection => {
            let min = (sel as f32 - 2.0) * stride;
            let size = 3.0 * stride;
            if offset > min {
                min
            } else if offset + view < min + size {
                min + size - view
            } else {
                offset
            }
        }
    }
}

/// The check mark of a support that applies, or the "+" of a gem with a global effect,
/// coloured by how the DPS compares.
fn dps_mark(cache: &SortCache, gem: &pob_data::Gem, effect: Option<&pob_data::GrantedEffect>) -> Option<(&'static str, &'static str)> {
    let effect = effect?;
    let color = *cache.colors.get(&gem.id)?;
    if effect.support && cache.keys.can_support.contains(&gem.id) {
        return Some(("\u{2714}", color));
    }
    effect.has_global_effect.then_some(("+", color))
}

/// The dropdown hover tooltip: the gem as it would be added, and the stat changes from
/// adding it.
fn hover_tooltip(build: &mut BuildState, settings: &Settings, group: &GroupRef, cache: &SortCache, gem: &'static pob_data::Gem) -> Tip {
    let compared = cache.compare(build, group, gem);
    let candidate = candidate_gem(build, gem);
    let mut tip = gem_tooltip(&tooltip_context(build, settings), &candidate, TipOptions::default());
    if let Some((base, output)) = compared {
        tip.sep(10.0);
        for line in compare_lines(&compare_context(build, settings), &base, &output, "^7Selecting this gem will give you:", None) {
            tip.line(14.0, line);
        }
    }
    tip
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hover_tooltip_waits_for_the_row_to_settle() {
        let mut settle = HoverSettle::default();
        assert!(!settle.ready(Some("b")));
        assert!(!settle.ready(Some("b")));
        assert!(settle.ready(Some("b")));
        assert!(!settle.ready(Some("c")), "a new row starts over");
        assert!(!settle.ready(None));
        assert_eq!((settle.last.as_deref(), settle.frames), (None, 0));
    }

    #[test]
    fn the_selection_scrolls_into_view_with_a_row_either_side() {
        let (stride, view) = (16.0, 160.0);
        assert_eq!(scrolled_offset(Scroll::Selection, 0.0, 5, stride, view), 0.0, "already in view");
        assert_eq!(scrolled_offset(Scroll::Selection, 0.0, 12, stride, view), 13.0 * stride - view);
        assert_eq!(scrolled_offset(Scroll::Selection, 200.0, 3, stride, view), stride);
        assert_eq!(scrolled_offset(Scroll::Rows(-4.0), 100.0, 1, stride, view), 100.0 - 4.0 * stride);
    }
}
