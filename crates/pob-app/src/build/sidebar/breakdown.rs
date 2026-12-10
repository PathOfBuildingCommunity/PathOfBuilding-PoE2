//! The side bar's breakdown popup (Build.lua's `controls.breakdown`, a `CalcBreakdownControl`
//! over the MAIN calculation): hovering a stat line shows its breakdown beside the stat list,
//! clicking pins it, and a click anywhere else unpins it.

use std::cell::RefCell;

use eframe::egui::{Context, Id, Pos2, Rect, pos2, vec2};

use super::stat_list::HoveredLine;
use crate::build::state::BuildState;
use crate::format::ColorCode;
use crate::settings::Settings;
use crate::stats::{LineBreakdown, StatRow};
use crate::tabs::calcs::breakdown::popup::Popup;
use crate::tabs::calcs::breakdown::sidebar::sidebar_sections;
use crate::tabs::calcs::view::escape_colour;
use crate::tabs::item_tips::ItemTips;

#[derive(Default)]
pub struct SidebarBreakdown {
    shown: Option<Shown>,
    pinned: bool,
    /// The popup's rectangle last frame, for presses outside it.
    rect: Option<Rect>,
    item_tips: RefCell<ItemTips>,
}

/// `breakdownInputs` and the popup made from them.
struct Shown {
    line: LineBreakdown,
    anchor: Rect,
    revision: u64,
    popup: Popup,
}

/// A stat line under the pointer, and where the popup goes beside it.
pub struct Hover<'a> {
    pub line: Option<&'a LineBreakdown>,
    pub anchor: Rect,
}

impl<'a> Hover<'a> {
    /// `hovered.x - 1`, `hovered.y` and `hovered.width` of a stat list line: the line's row
    /// across the whole list, scroll bar included.
    pub fn new(rows: &'a [StatRow], hovered: HoveredLine, list: Rect) -> Self {
        let rect = hovered.rect;
        let anchor = Rect::from_min_size(pos2(list.min.x - 1.0, rect.min.y), vec2(list.width(), rect.height()));
        Self { line: rows[hovered.index].breakdown.as_ref(), anchor }
    }
}

impl SidebarBreakdown {
    /// One frame of input: a mouse button press (`pressed`, with the pointer over the stat list
    /// when `on_list`) and the hovered line, as Build.lua's `OnFrame` handles them.
    pub fn update(&mut self, build: &BuildState, hover: Option<Hover>, pressed: bool, on_list: bool, pointer: Option<Pos2>) {
        if self.shown.as_ref().is_some_and(|s| s.revision != build.revision) {
            self.rebuild(build);
        }
        if pressed && self.pinned && !pointer.is_some_and(|p| self.rect.is_some_and(|r| r.contains(p))) {
            self.clear();
        }
        if pressed && on_list {
            self.set_display(build, hover.as_ref(), true);
        }
        self.set_display(build, hover.as_ref(), false);
    }

    /// Draws the shown popup over the whole window.
    pub fn show(&mut self, ctx: &Context, settings: &Settings, build: &BuildState) {
        self.rect = None;
        let Some(shown) = &mut self.shown else { return };
        let border = if self.pinned { ColorCode::Custom.color() } else { escape_colour(shown.line.colour) };
        let id = Id::unique("sidebar_breakdown");
        self.rect = Some(shown.popup.show(ctx, id, shown.anchor, ctx.content_rect(), border, settings, build, &self.item_tips));
    }

    /// `SetDisplayStat`.
    fn set_display(&mut self, build: &BuildState, hover: Option<&Hover>, pin: bool) {
        let Some((line, anchor)) = hover.and_then(|h| Some((h.line?, h.anchor))).filter(|_| pin || !self.pinned) else {
            if !self.pinned {
                self.clear();
            }
            return;
        };
        if pin && self.pinned {
            self.clear();
            return;
        }
        if pin && line.key.is_none() {
            return;
        }
        self.pinned = pin;
        if self.shown.as_ref().is_some_and(|s| s.line == *line && s.anchor == anchor) {
            return;
        }
        self.shown = Some(Shown { line: line.clone(), anchor, revision: build.revision, popup: Popup::new(Vec::new()) });
        self.rebuild(build);
    }

    /// `SetBreakdownData`: an empty breakdown clears the display (`clearDisplayFunc`).
    fn rebuild(&mut self, build: &BuildState) {
        let Some(shown) = &mut self.shown else { return };
        let sections = build.env.as_ref().map(|env| sidebar_sections(&shown.line, env)).unwrap_or_default();
        if sections.is_empty() {
            self.clear();
            return;
        }
        shown.popup = Popup::new(sections);
        shown.revision = build.revision;
    }

    /// `ClearDisplayStat`.
    fn clear(&mut self) {
        self.shown = None;
        self.pinned = false;
    }
}
