//! Popped-out sections (`CalcSectionControl:ToggleOverlay` and the overlay drawing): floating
//! panes that stay on screen on every tab, in raise order (last is topmost).

use eframe::egui::{self, Color32, Context, Id, Order, Pos2, Rect, Sense, pos2, vec2};

use super::CalcsTab;
use super::layout::section_width;
use super::query::{check_flag, shown_actor};
use super::sections::SECTIONS;
use super::view::{Align, DrawCtx, Drawn, draw_content, escape_colour, overlay_height, text};
use crate::build::state::BuildState;
use crate::settings::Settings;

/// The open panes, bottom to top.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Overlays {
    pub panes: Vec<Pane>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pane {
    pub section: usize,
    pub pos: Pos2,
}

impl Overlays {
    pub fn contains(&self, section: usize) -> bool {
        self.panes.iter().any(|p| p.section == section)
    }

    /// `ToggleOverlay`: pops a section out at `pos` (its place in the tab) or puts it back.
    pub fn toggle(&mut self, section: usize, pos: Pos2) {
        match self.panes.iter().position(|p| p.section == section) {
            Some(i) => {
                self.panes.remove(i);
            }
            None => self.panes.push(Pane { section, pos }),
        }
    }

    /// `RaiseOverlay`: moves a pane to the top.
    pub fn raise(&mut self, section: usize) {
        if let Some(i) = self.panes.iter().position(|p| p.section == section) {
            let pane = self.panes.remove(i);
            self.panes.push(pane);
        }
    }
}

/// What happened in a pane this frame.
enum PaneEvent {
    Close,
    Toggle(usize),
    Pin(super::view::CellId),
}

impl CalcsTab {
    /// Draws the popped-out sections over whatever tab is open.
    pub fn overlays_ui(&mut self, ctx: &Context, settings: &Settings, build: &mut BuildState) {
        let num = &settings.number_format;
        if self.overlays.panes.is_empty() {
            return;
        }
        self.begin_frame(ctx);
        self.refresh(build);
        let Some(env) = self.env.clone() else { return };
        let show_minion = self.show_minion(build);
        let actor = shown_actor(&env, show_minion);
        let screen = ctx.content_rect();
        let label = super::socket_group_label(build);
        let panes = self.overlays.panes.clone();
        for pane in panes {
            let section = &SECTIONS[pane.section];
            let width = section_width(section);
            let collapsed = self.collapsed[pane.section].clone();
            let enabled = check_flag(section.cond(), &actor, &env.player);
            let height = overlay_height(section, enabled, &collapsed, |c| check_flag(c, &actor, &env.player));
            let pos = pos2(pane.pos.x.clamp(screen.min.x, (screen.max.x - width).max(screen.min.x)), pane.pos.y.clamp(screen.min.y, (screen.max.y - 24.0).max(screen.min.y)));
            let area_id = Id::unique(("calcs_overlay", pane.section));
            let mut events = Vec::new();
            let mut drawn = Drawn::default();
            let mut new_pos = pos;
            let mut raised = false;
            egui::Area::new(area_id).order(Order::Middle).fixed_pos(pos).show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                let painter = ui.painter_at(rect);
                let colour = escape_colour(section.colour);
                painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(20, 20, 20, 242));
                painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, colour), egui::StrokeKind::Inside);
                let header = Rect::from_min_size(rect.min + vec2(1.0, 1.0), vec2(width - 2.0, 22.0));
                painter.rect_filled(header, 0.0, Color32::from_gray(46));
                painter.rect_filled(Rect::from_min_size(rect.min + vec2(2.0, 24.0), vec2(width - 4.0, 1.0)), 0.0, colour);
                let close = Rect::from_min_size(pos2(rect.max.x - 18.0, rect.min.y + 2.0), vec2(14.0, 16.0));
                text(&painter, pos2(close.min.x + 2.0, close.min.y), Align::Left, 16.0, "^7x");
                let draw_ctx = DrawCtx {
                    actor: &actor,
                    player: &env.player,
                    num,
                    search: "",
                    selected: None,
                    overlay: true,
                    socket_group_label: &label,
                };
                draw_content(&painter, pane.section, section, rect.min.x, rect.min.y + 26.0, width, enabled, &[], &collapsed, &draw_ctx, &mut drawn);
                for (sub, toggle) in &drawn.toggles {
                    let sign = if collapsed.get(*sub).copied().unwrap_or(false) { "+" } else { "-" };
                    text(&painter, pos2(toggle.min.x + 3.0, toggle.min.y), Align::Left, 14.0, &format!("^7{sign}"));
                }
                let response = ui.interact(rect, area_id.with("pane"), Sense::click_and_drag());
                if response.drag_started() || response.clicked() {
                    raised = true;
                }
                let pointer = response.interact_pointer_pos();
                if response.clicked()
                    && let Some(p) = pointer
                {
                    if close.contains(p) {
                        events.push(PaneEvent::Close);
                    } else if let Some((sub, _)) = drawn.toggles.iter().find(|(_, r)| r.contains(p)) {
                        events.push(PaneEvent::Toggle(*sub));
                    } else if let Some((cell, _)) = drawn.cells.iter().find(|(_, r)| r.contains(p)) {
                        events.push(PaneEvent::Pin(*cell));
                    }
                }
                if response.drag_started() && ui.input(|i| i.pointer.press_origin()).is_some_and(|p| header.contains(p)) {
                    self.overlay_drag = Some(pane.section);
                }
                if response.dragged() && self.overlay_drag == Some(pane.section) {
                    new_pos = pos + response.drag_delta();
                }
                if response.drag_stopped() {
                    self.overlay_drag = None;
                }
                if let Some(hover) = response.hover_pos() {
                    let hovered = drawn.cells.iter().find(|(_, r)| r.contains(hover));
                    if let Some((cell, cell_rect)) = hovered {
                        self.set_display(*cell, false, build, &env);
                        if self.display == Some(*cell) {
                            self.overlay_hover = Some((*cell, *cell_rect));
                        }
                    }
                }
            });
            if raised {
                self.overlays.raise(pane.section);
                ctx.move_to_top(egui::LayerId::new(Order::Middle, area_id));
            }
            if let Some(p) = self.overlays.panes.iter_mut().find(|p| p.section == pane.section) {
                p.pos = new_pos;
            }
            let pinned_here = self.pinned && self.display.is_some_and(|d| d.section == pane.section);
            let anchor = match self.overlay_hover.filter(|(c, _)| c.section == pane.section) {
                Some((_, r)) => Some(r),
                None if pinned_here => self.display.and_then(|d| drawn.cells.iter().find(|(c, _)| *c == d).map(|(_, r)| *r)),
                None => None,
            };
            if let Some(anchor) = anchor {
                self.show_popup(ctx, anchor, screen, settings, build);
            }
            for event in events {
                match event {
                    PaneEvent::Close => self.overlays.toggle(pane.section, pos),
                    PaneEvent::Toggle(sub) => self.toggle_collapsed(pane.section, sub, build),
                    PaneEvent::Pin(cell) => self.set_display(cell, true, build, &env),
                }
            }
        }
        self.overlay_hover = None;
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, PointerButton, RawInput};

    use super::*;

    /// The build screen drawing only the overlays, as on a tab other than Calcs.
    struct Harness {
        ctx: Context,
        tab: CalcsTab,
        build: BuildState,
        settings: Settings,
    }

    impl Harness {
        fn new() -> Self {
            let build = BuildState::new_build(None, 0.0).expect("new build");
            Self { ctx: Context::default(), tab: CalcsTab::new(&build), build, settings: Settings::default() }
        }

        /// Runs a frame; the number of shapes drawn.
        fn frame(&mut self, events: Vec<Event>) -> usize {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 900.0))), events, ..Default::default() };
            let Self { ctx, tab, build, settings } = self;
            let output = ctx.run_ui(input, |ui| tab.overlays_ui(ui.ctx(), settings, build));
            let shapes = output.shapes.len();
            output.drop_without_applying_deltas();
            shapes
        }

        fn click(&mut self, pos: Pos2) {
            let press = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![press(true)]);
            self.frame(vec![press(false)]);
            self.frame(Vec::new());
        }

        fn sections(&self) -> Vec<usize> {
            self.tab.overlays.panes.iter().map(|p| p.section).collect()
        }
    }

    /// The close button's point the Lua spec clicks: `overlayX + width - 10, overlayY + 10`.
    fn close_point(section: usize, pos: Pos2) -> Pos2 {
        pos2(pos.x + section_width(&SECTIONS[section]) - 10.0, pos.y + 10.0)
    }

    /// "closes an overlay through its close button".
    #[test]
    fn the_close_button_puts_the_section_back() {
        let mut h = Harness::new();
        let pos = pos2(100.0, 120.0);
        h.tab.overlays.toggle(1, pos);
        h.frame(Vec::new());
        h.click(close_point(1, pos));
        assert!(h.sections().is_empty());
    }

    /// "draws a populated overlay outside the Calcs tab".
    #[test]
    fn a_popped_out_section_draws_outside_the_calcs_tab() {
        let mut h = Harness::new();
        assert_eq!(h.frame(Vec::new()), 0);
        h.tab.overlays.toggle(1, pos2(100.0, 120.0));
        assert!(h.frame(Vec::new()) > 20, "the pane and its rows are drawn");
    }

    /// "routes a click only to the topmost overlay": a click on the lower pane's close
    /// button, covered by a wider pane on top, leaves both open.
    #[test]
    fn a_click_goes_only_to_the_topmost_overlay() {
        let mut h = Harness::new();
        let pos = pos2(100.0, 120.0);
        let mut sections: Vec<usize> = (1..SECTIONS.len()).collect();
        sections.sort_by(|a, b| section_width(&SECTIONS[*a]).total_cmp(&section_width(&SECTIONS[*b])));
        let (bottom, top) = (sections[0], sections[sections.len() - 1]);
        assert!(section_width(&SECTIONS[bottom]) < section_width(&SECTIONS[top]) - 20.0);
        h.tab.overlays.toggle(bottom, pos);
        h.tab.overlays.toggle(top, pos);
        h.frame(Vec::new());
        h.click(close_point(bottom, pos));
        assert_eq!(h.sections(), [bottom, top]);
        h.click(close_point(top, pos));
        assert_eq!(h.sections(), [bottom], "the top pane's own close button works");
    }

    #[test]
    fn panes_toggle_raise_and_close_in_order() {
        let mut overlays = Overlays::default();
        overlays.toggle(3, pos2(100.0, 120.0));
        overlays.toggle(5, pos2(200.0, 220.0));
        assert_eq!(overlays.panes.iter().map(|p| p.section).collect::<Vec<_>>(), [3, 5]);
        assert_eq!(overlays.panes[0].pos, pos2(100.0, 120.0));
        overlays.raise(3);
        assert_eq!(overlays.panes.iter().map(|p| p.section).collect::<Vec<_>>(), [5, 3]);
        overlays.toggle(3, Pos2::ZERO);
        assert_eq!(overlays.panes.iter().map(|p| p.section).collect::<Vec<_>>(), [5]);
        assert!(!overlays.contains(3));
    }

    #[test]
    fn only_sections_without_controls_can_pop_out() {
        assert!(SECTIONS[0].has_controls());
        assert!(SECTIONS[1..].iter().all(|s| !s.has_controls()));
    }
}
