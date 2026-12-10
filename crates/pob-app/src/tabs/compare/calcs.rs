//! The Calcs view of the Compare tab (`CompareTab:DrawCalcs`): every calculation section
//! with the open build's and the compared build's values side by side, under both builds'
//! CALCS skill selectors. Hovering a row shows both builds' breakdowns and modifiers;
//! clicking pins it.

mod diff;
mod grid;
mod header;
mod tooltip;

use std::rc::Rc;

use eframe::egui::{self, Color32, Id, Rect, Sense, Ui, UiBuilder, pos2, vec2};
use pob_calc::calcs::{build_output, wipe_global_cache};
use pob_calc::model::{CalcBuild, Env, Mode};
use pob_core::Table;

use super::ViewContext;
use crate::build::state::{BuildState, guarded};
use crate::format::ColorCode;
use crate::tabs::calcs::CalcsTab;
use crate::tabs::calcs::controls::EditBuffers;
use crate::tabs::calcs::query::shown_actor;
use crate::tabs::calcs::sections::SECTIONS;
use crate::tabs::calcs::selectors::{Action, apply};
use crate::tabs::calcs::view::CellId;
use diff::Side;
use grid::Card;
use header::{HeaderSide, shows_minion};
use tooltip::{TipBuild, TipLine};

pub struct CalcsView {
    /// `calcsShowOnlyDifferences`.
    show_only_differences: bool,
    /// The CALCS environment of the primary and the compared build.
    envs: [EnvCache; 2],
    edits: [EditBuffers; 2],
    cards: Option<CardCache>,
    /// `calcsPinnedColData`.
    pinned: Option<CellId>,
    tip: Option<TipCache>,
    /// The tooltip's rectangle last frame, so clicks inside it keep the pin.
    tip_rect: Option<Rect>,
    primary_undo: Vec<Table>,
}

impl Default for CalcsView {
    fn default() -> Self {
        Self {
            show_only_differences: true,
            envs: Default::default(),
            edits: Default::default(),
            cards: None,
            pinned: None,
            tip: None,
            tip_rect: None,
            primary_undo: Vec::new(),
        }
    }
}

/// A build's CALCS-mode calculation, redone when the build is recalculated.
#[derive(Default)]
struct EnvCache {
    calc: Option<Rc<CalcBuild>>,
    revision: u64,
    result: Option<Result<Rc<Env>, String>>,
}

/// The shown cards, kept while the inputs they were filtered with are unchanged.
struct CardCache {
    envs: [Rc<Env>; 2],
    show_minion: [bool; 2],
    only_differences: bool,
    cards: Rc<Vec<Card>>,
}

/// The tooltip lines of a row.
struct TipCache {
    cell: CellId,
    envs: [Rc<Env>; 2],
    lines: Rc<Vec<TipLine>>,
}

impl CalcsView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut ViewContext) {
        CalcsTab::ensure_input_defaults(cx.primary);
        CalcsTab::ensure_input_defaults(&mut cx.entry.state);
        let view = ui.max_rect();
        ui.painter().rect_filled(view, 0.0, Color32::from_gray(12));
        let envs = match (self.envs[0].get(cx.primary), self.envs[1].get(&cx.entry.state)) {
            (Ok(p), Ok(c)) => [p, c],
            (Err(e), _) | (_, Err(e)) => {
                ui.colored_label(ColorCode::Negative.color(), e);
                return;
            }
        };
        let [primary_actions, compare_actions] = self.draw(ui, view, cx, &envs);
        for action in primary_actions {
            if action.undoable() {
                self.primary_undo.push(cx.primary.calc.calcs_input.borrow().clone());
            }
            act(&action, cx.primary);
        }
        for action in compare_actions {
            act(&action, &mut cx.entry.state);
        }
    }

    /// The open build's calcs inputs from before each undoable selector change since the
    /// last call. Both views edit the same `calcsTab.input`, so these join the Calcs tab's
    /// undo history.
    pub fn take_primary_undo(&mut self) -> Vec<Table> {
        std::mem::take(&mut self.primary_undo)
    }

    /// Draws the header, the filter and the grid; returns each side's selector changes.
    fn draw(&mut self, ui: &mut Ui, view: Rect, cx: &ViewContext, envs: &[Rc<Env>; 2]) -> [Vec<Action>; 2] {
        let builds = [&*cx.primary, &cx.entry.state];
        let primary_side = HeaderSide { build: builds[0], env: &envs[0], name: cx.primary_name, colour: ColorCode::Positive };
        let compare_side = HeaderSide { build: builds[1], env: &envs[1], name: &cx.entry.label, colour: ColorCode::Warning };
        let head = header::show(ui, view, [&primary_side, &compare_side], &mut self.edits);
        let check = Rect::from_min_size(pos2(view.min.x + 4.0, view.min.y + head.height + 4.0), vec2(220.0, 18.0));
        ui.put(check, egui::Checkbox::new(&mut self.show_only_differences, "Show only differences"))
            .on_hover_text("Show only rows that differ between both builds. Disable to include unchanged rows.");
        let grid_rect = Rect::from_min_max(pos2(view.min.x, check.max.y + 4.0), view.max);
        let show_minion = builds.map(shows_minion);
        let [p, c] = [0, 1].map(|i| Side { env: &envs[i], actor: shown_actor(&envs[i], show_minion[i]) });
        let num = &cx.ctx.settings.number_format;
        let cards = self.cards(envs, show_minion, &p, &c, num);
        let mut child = ui.new_child(UiBuilder::new().id_salt("compare_calcs_grid").max_rect(grid_rect));
        let drawn = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let width = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(vec2(width, grid::content_height(&cards, width)), Sense::hover());
                grid::paint(ui, rect, &cards, &p, &c, self.pinned, num)
            })
            .inner;
        self.handle_click(ui, grid_rect, drawn.hovered.map(|(cell, _)| cell));
        let names = [cx.primary_name, cx.entry.label.as_str()];
        let shown = shown_row(self.pinned.zip(drawn.pinned), drawn.hovered);
        self.tip_rect = match (shown, head.hover) {
            (Some((cell, anchor)), _) => Some(self.show_row_tip(ui, cell, anchor, envs, names)),
            (None, Some((side, key, anchor))) => {
                tooltip::show_skill_breakdown(ui.ctx(), Id::unique("compare_calcs_skill_breakdown"), anchor, &envs[side], key);
                None
            }
            (None, None) => None,
        };
        head.actions
    }

    /// The cards for these environments, refiltered only when an input changed.
    fn cards(&mut self, envs: &[Rc<Env>; 2], show_minion: [bool; 2], p: &Side, c: &Side, num: &crate::format::NumberFormat) -> Rc<Vec<Card>> {
        let only_differences = self.show_only_differences;
        if let Some(cache) = &self.cards
            && Rc::ptr_eq(&cache.envs[0], &envs[0])
            && Rc::ptr_eq(&cache.envs[1], &envs[1])
            && cache.show_minion == show_minion
            && cache.only_differences == only_differences
        {
            return cache.cards.clone();
        }
        let cards = Rc::new(grid::cards(p, c, only_differences, num));
        self.cards = Some(CardCache { envs: envs.clone(), show_minion, only_differences, cards: cards.clone() });
        cards
    }

    /// A click on a row pins it, or unpins it when it is already pinned; a click elsewhere in
    /// the grid, outside the tooltip, unpins.
    fn handle_click(&mut self, ui: &Ui, grid_rect: Rect, hovered: Option<CellId>) {
        let Some(pos) = ui.input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten()) else { return };
        if !grid_rect.contains(pos) || self.tip_rect.is_some_and(|r| r.contains(pos)) {
            return;
        }
        self.pinned = click_pin(self.pinned, hovered);
    }

    fn show_row_tip(&mut self, ui: &Ui, cell: CellId, anchor: Rect, envs: &[Rc<Env>; 2], names: [&str; 2]) -> Rect {
        let cached = self.tip.as_ref().filter(|t| t.cell == cell && Rc::ptr_eq(&t.envs[0], &envs[0]) && Rc::ptr_eq(&t.envs[1], &envs[1]));
        let lines = match cached {
            Some(tip) => tip.lines.clone(),
            None => {
                let lines = Rc::new(row_tip_lines(cell, envs, names));
                self.tip = Some(TipCache { cell, envs: envs.clone(), lines: lines.clone() });
                lines
            }
        };
        tooltip::show_tip(ui.ctx(), Id::unique("compare_calcs_tooltip"), anchor, self.pinned == Some(cell), &lines)
    }
}

impl EnvCache {
    /// The CALCS environment of `build`, recalculated when the build changed.
    fn get(&mut self, build: &BuildState) -> Result<Rc<Env>, String> {
        let fresh = self.calc.as_ref().is_some_and(|c| Rc::ptr_eq(c, &build.calc)) && self.revision == build.revision;
        if !fresh || self.result.is_none() {
            let calc = build.calc.clone();
            let result = guarded(|| {
                wipe_global_cache();
                build_output(&calc, Mode::Calcs)
            });
            self.result = Some(result.map_err(|e| e.to_string()));
            self.calc = Some(calc);
            self.revision = build.revision;
        }
        self.result.clone().expect("calculated above")
    }
}

/// `DrawCalcsTooltip`'s content, empty of panics: a failed query shows just the label.
fn row_tip_lines(cell: CellId, envs: &[Rc<Env>; 2], names: [&str; 2]) -> Vec<TipLine> {
    let Some(data) = cell.cell() else { return Vec::new() };
    let label = SECTIONS[cell.section].subs[cell.sub].rows[cell.row].label.unwrap_or("");
    let primary = TipBuild { env: &envs[0], label: names[0] };
    let compare = TipBuild { env: &envs[1], label: names[1] };
    guarded(|| tooltip::tooltip_lines(data, label, &primary, &compare)).unwrap_or_else(|_| vec![TipLine::Text(16.0, format!("^7{label}"))])
}

/// A click pins the hovered row, unpins it when it was pinned, and unpins on empty space.
fn click_pin(pinned: Option<CellId>, hovered: Option<CellId>) -> Option<CellId> {
    hovered.filter(|cell| pinned != Some(*cell))
}

/// The row whose tooltip shows: the pinned row while it is drawn, else the hovered one.
fn shown_row(pinned: Option<(CellId, Rect)>, hovered: Option<(CellId, Rect)>) -> Option<(CellId, Rect)> {
    pinned.or(hovered)
}

/// Applies a selector change to a build and recalculates it when needed.
fn act(action: &Action, build: &mut BuildState) {
    let recalc = apply(action, build);
    build.unsaved = true;
    if recalc {
        build.modified();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `TestCompareCalcs_spec`: "pins a calcs breakdown on click like the Calcs tab".
    #[test]
    fn pins_a_calcs_breakdown_on_click_like_the_calcs_tab() {
        let cell = |row| CellId { section: 0, sub: 0, row, col: 0 };
        let at = |row: usize| (cell(row), Rect::from_min_size(pos2(0.0, row as f32 * 18.0), vec2(100.0, 18.0)));
        let (row, other) = (at(0), at(3));
        assert_eq!(shown_row(None, Some(row)), Some(row), "hovering a row shows it");
        assert_eq!(shown_row(None, None), None, "empty space shows nothing");

        let pinned = click_pin(None, Some(row.0));
        assert_eq!(pinned, Some(row.0));
        let drawn = pinned.map(|c| (c, row.1));
        assert_eq!(shown_row(drawn, None), Some(row), "the pin survives moving away");
        assert_eq!(shown_row(drawn, Some(other)), Some(row), "the pin survives hovering other rows");

        let pinned = click_pin(pinned, Some(row.0));
        assert_eq!(pinned, None, "clicking the pinned row unpins it");
        assert_eq!(shown_row(None, None), None);

        let pinned = click_pin(click_pin(None, Some(row.0)), None);
        assert_eq!(pinned, None, "clicking empty space unpins");
    }
}
