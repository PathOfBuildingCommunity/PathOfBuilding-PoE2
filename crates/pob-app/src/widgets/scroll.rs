//! `ScrollBarControl.lua`: the Lua scroll bar (arrow buttons that repeat while held, track
//! clicks that page by one knob length, a draggable knob) and PageUp/PageDown scrolling the
//! hovered list, popup, text list or dropdown as a wheel notch does (`IsScrollUpKey` /
//! `IsScrollDownKey`). egui's scroll areas ignore those keys, so they become wheel events for
//! the next frame when nothing else took them (the tree view zooms with them; text boxes move
//! their caret).

use eframe::egui::scroll_area::ScrollBarVisibility;
use eframe::egui::{
    AsIdSalt, Color32, Context, Event, Id, IdSalt, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, RawInput, Response, ScrollArea, Sense, TouchPhase, Ui, UiBuilder, pos2, vec2,
};

use super::slider::arrow_shape;

/// The width of a vertical bar.
pub const BAR_WIDTH: f32 = 18.0;

/// Milliseconds an arrow is held before it repeats, and between repeats.
const HOLD_DELAY: f64 = 500.0;
const REPEAT: f64 = 50.0;

/// Wheel notches waiting for the next frame.
#[derive(Clone, Copy, Default)]
struct Pending(f32);

/// After the screens have drawn: PageUp/PageDown presses nobody consumed become wheel notches.
pub fn page_keys_to_wheel(ctx: &Context) {
    if ctx.text_edit_focused() {
        return;
    }
    let (up, down) = ctx.input_mut(|i| (i.count_and_consume_key(Modifiers::NONE, Key::PageUp), i.count_and_consume_key(Modifiers::NONE, Key::PageDown)));
    let notches = up as f32 - down as f32;
    if notches != 0.0 {
        ctx.data_mut(|d| d.insert_temp(Id::NULL.with("page_wheel"), Pending(notches)));
        ctx.request_repaint();
    }
}

/// `eframe::App::raw_input_hook`: replays the pending notches as wheel events.
pub fn inject_wheel(ctx: &Context, raw: &mut RawInput) {
    let Some(Pending(notches)) = ctx.data_mut(|d| d.remove_temp::<Pending>(Id::NULL.with("page_wheel"))) else { return };
    raw.events.push(Event::MouseWheel { unit: MouseWheelUnit::Line, delta: vec2(0.0, notches), phase: TouchPhase::Move, source: MouseWheelSource::Unknown, modifiers: Modifiers::NONE });
}

/// A vertical scroll area whose bar is a [`ScrollBar`], for the views that had a
/// `ScrollBarControl` in Lua.
pub struct Scroll {
    id_salt: IdSalt,
    step: f32,
    auto_hide: bool,
    offset: Option<f32>,
}

pub struct ScrollOutput<R> {
    pub inner: R,
    /// The offset shown this frame.
    pub offset: f32,
}

impl Scroll {
    pub fn new(id_salt: impl AsIdSalt) -> Self {
        Self { id_salt: IdSalt::new(id_salt), step: 40.0, auto_hide: false, offset: None }
    }

    /// The distance an arrow click or wheel notch over the bar scrolls.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Hides the bar, and gives its width to the content, while everything fits.
    pub fn auto_hide(mut self) -> Self {
        self.auto_hide = true;
        self
    }

    /// Scrolls to `offset` this frame.
    pub fn offset(mut self, offset: Option<f32>) -> Self {
        self.offset = offset;
        self
    }

    /// Fills the available rectangle. Bar clicks and drags take effect on the next frame.
    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> ScrollOutput<R> {
        let id = ui.make_persistent_id(self.id_salt);
        let (overflow_id, offset_id) = (id.with("overflow"), id.with("offset"));
        let full = ui.available_rect_before_wrap();
        let shown = !self.auto_hide || ui.data(|d| d.get_temp::<bool>(overflow_id)).unwrap_or(false);
        let content_rect = if shown { full.with_max_x(full.max.x - BAR_WIDTH) } else { full };
        let mut area = ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden);
        if let Some(offset) = ui.data_mut(|d| d.remove_temp::<f32>(offset_id)).or(self.offset) {
            area = area.vertical_scroll_offset(offset);
        }
        let output = ui.scope_builder(UiBuilder::new().max_rect(content_rect), |ui| area.show(ui, add)).inner;
        let (content, view) = (output.content_size.y, output.inner_rect.height());
        ui.data_mut(|d| d.insert_temp(overflow_id, content > view));
        let before = output.state.clamped_offset().y;
        if !shown {
            return ScrollOutput { inner: output.inner, offset: before };
        }
        let bar = Rect::from_min_max(pos2(content_rect.max.x, output.inner_rect.min.y), pos2(full.max.x, output.inner_rect.max.y));
        let mut offset = before;
        ScrollBar::new(id.with("bar"), self.step).show(ui, bar, content, view, &mut offset);
        ui.advance_cursor_after_rect(bar);
        if offset != before {
            ui.data_mut(|d| d.insert_temp(offset_id, offset));
            ui.ctx().request_repaint();
        }
        ScrollOutput { inner: output.inner, offset: before }
    }
}

/// `ScrollBarControl` (vertical): draws the bar and applies its clicks, holds and drags to an
/// offset the caller keeps.
pub struct ScrollBar {
    id: Id,
    step: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Up,
    Down,
    SlideUp,
    SlideDown,
    Knob,
}

#[derive(Clone, Copy, Default)]
struct BarState {
    /// Pointer y and knob position when the knob drag began.
    drag: Option<(f32, f64)>,
    hold: Option<Hold>,
}

/// A held arrow button; times in milliseconds.
#[derive(Clone, Copy)]
struct Hold {
    part: Part,
    time: f64,
    base: f32,
    repeating: bool,
    paused_at: Option<f64>,
}

/// The knob of a bar whose content overflows its view (`SetContentDimension`), computed in
/// f64 like Lua so floored offsets land on the same pixel.
struct Knob {
    size: f64,
    travel: f64,
    max_offset: f64,
}

impl ScrollBar {
    pub fn new(id: Id, step: f32) -> Self {
        Self { id, step }
    }

    /// Draws the bar in `rect` for `content` seen through `view`, updating `offset`. A bar
    /// whose content fits is drawn disabled and resets the offset.
    pub fn show(&self, ui: &Ui, rect: Rect, content: f32, view: f32, offset: &mut f32) {
        let response = ui.interact(rect, self.id, Sense::click_and_drag());
        let mut state: BarState = ui.data(|d| d.get_temp(self.id)).unwrap_or_default();
        let knob = Knob::new(rect, content, view);
        let part = match (&knob, response.hover_pos()) {
            (Some(knob), Some(pos)) => Some(knob.part_at(rect, pos.y, *offset)),
            _ => None,
        };
        match &knob {
            Some(knob) => self.update(ui, &response, knob, part, offset, &mut state),
            None => {
                *offset = 0.0;
                state = BarState::default();
            }
        }
        paint(ui, rect, knob.as_ref(), part, *offset, state.drag.is_some());
        ui.data_mut(|d| d.insert_temp(self.id, state));
    }

    fn update(&self, ui: &Ui, response: &Response, knob: &Knob, part: Option<Part>, offset: &mut f32, state: &mut BarState) {
        let (pressed, down, pointer, now, wheel) =
            ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_down(), i.pointer.latest_pos(), i.time * 1000.0, i.smooth_scroll_delta.y));
        if !down {
            state.drag = None;
            state.hold = None;
        }
        if pressed && let Some(part) = part {
            self.press(part, knob, pointer.map_or(0.0, |p| p.y), now, offset, state);
        }
        if let (Some((start_y, start_knob)), Some(pointer)) = (state.drag, pointer) {
            *offset = knob.offset_at(f64::from(pointer.y - start_y) + start_knob);
        }
        if let Some(hold) = &mut state.hold {
            self.repeat(hold, part, now, knob, offset);
            ui.ctx().request_repaint();
        }
        if response.hovered() && wheel != 0.0 {
            *offset = knob.clamp(*offset - wheel);
        }
    }

    /// `OnKeyDown("LEFTBUTTON")`.
    fn press(&self, part: Part, knob: &Knob, pointer_y: f32, now: f64, offset: &mut f32, state: &mut BarState) {
        let knob_pos = knob.position(*offset);
        match part {
            Part::Knob => state.drag = Some((pointer_y, knob_pos)),
            Part::Up | Part::Down => {
                let sign = if part == Part::Up { -1.0 } else { 1.0 };
                *offset = knob.clamp(*offset + sign * self.step);
                state.hold = Some(Hold { part, time: now, base: *offset, repeating: false, paused_at: None });
            }
            Part::SlideUp => *offset = knob.offset_at(knob_pos - knob.size),
            Part::SlideDown => *offset = knob.offset_at(knob_pos + knob.size),
        }
    }

    /// The hold-to-repeat of `Draw`: it starts after a delay and pauses while the pointer is
    /// off the held button.
    fn repeat(&self, hold: &mut Hold, part: Option<Part>, now: f64, knob: &Knob, offset: &mut f32) {
        if part != Some(hold.part) {
            if hold.repeating && hold.paused_at.is_none() {
                hold.paused_at = Some(now);
            }
            return;
        }
        if !hold.repeating && now - hold.time > HOLD_DELAY {
            hold.repeating = true;
            hold.time = now - 1.0;
        }
        if !hold.repeating {
            return;
        }
        if let Some(paused) = hold.paused_at.take() {
            hold.time += now - paused;
        }
        let steps = ((now - hold.time) / REPEAT).ceil() as f32 * self.step;
        let sign = if hold.part == Part::Up { -1.0 } else { 1.0 };
        *offset = knob.clamp(hold.base + sign * steps);
    }
}

impl Knob {
    fn new(rect: Rect, content: f32, view: f32) -> Option<Self> {
        if content <= view {
            return None;
        }
        let (width, view, content) = (f64::from(rect.width()), f64::from(view), f64::from(content));
        let track = f64::from(rect.height()) - width * 2.0;
        let size = width.max(track * view / content);
        Some(Self { size, travel: track - size, max_offset: content - view })
    }

    /// `SetOffset`: clamped and floored.
    fn clamp(&self, offset: f32) -> f32 {
        Self::floor(f64::from(offset), self.max_offset)
    }

    /// `GetKnobPosForOffset`.
    fn position(&self, offset: f32) -> f64 {
        self.travel * (f64::from(offset) / self.max_offset)
    }

    /// `SetOffsetFromKnobPos`.
    fn offset_at(&self, position: f64) -> f32 {
        Self::floor(self.max_offset * (position / self.travel), self.max_offset)
    }

    fn floor(offset: f64, max: f64) -> f32 {
        offset.clamp(0.0, max).floor() as f32
    }

    fn part_at(&self, rect: Rect, y: f32, offset: f32) -> Part {
        let rel = y - rect.min.y;
        let short = rect.width();
        let knob_pos = self.position(offset) as f32;
        if rel < short {
            Part::Up
        } else if rel >= rect.height() - short {
            Part::Down
        } else if rel < short + knob_pos {
            Part::SlideUp
        } else if rel >= short + knob_pos + self.size as f32 {
            Part::SlideDown
        } else {
            Part::Knob
        }
    }
}

/// `ScrollBarClass:Draw`'s colours: grey when disabled, white where the pointer is.
fn paint(ui: &Ui, rect: Rect, knob: Option<&Knob>, part: Option<Part>, offset: f32, dragging: bool) {
    let painter = ui.painter();
    let (disabled, idle, lit) = (Color32::from_gray(84), Color32::from_gray(128), Color32::WHITE);
    let width = rect.width();
    let enabled = knob.is_some();
    let button = |top: f32, this: Part| {
        let hovered = enabled && part == Some(this);
        let colour = if !enabled { disabled } else if hovered { lit } else { idle };
        let outer = Rect::from_min_size(pos2(rect.min.x, top), vec2(width, width));
        painter.rect_filled(outer, 0.0, colour);
        painter.rect_filled(outer.shrink(1.0), 0.0, if hovered { disabled } else { Color32::BLACK });
        painter.add(arrow_shape(outer.center(), width / 2.0, width / 2.0, this == Part::Up, colour));
    };
    button(rect.min.y, Part::Up);
    button(rect.max.y - width, Part::Down);
    let slide = Rect::from_min_max(pos2(rect.min.x, rect.min.y + width), pos2(rect.max.x, rect.max.y - width));
    let on_slide = dragging || matches!(part, Some(Part::Knob | Part::SlideUp | Part::SlideDown));
    painter.rect_filled(slide, 0.0, if !enabled { disabled } else if on_slide { lit } else { idle });
    painter.rect_filled(Rect::from_min_max(pos2(slide.min.x + 1.0, slide.min.y), pos2(slide.max.x - 1.0, slide.max.y)), 0.0, Color32::BLACK);
    let Some(knob) = knob else { return };
    let colour = if dragging || part == Some(Part::Knob) { lit } else { idle };
    let top = slide.min.y + knob.position(offset) as f32 + 1.0;
    painter.rect_filled(Rect::from_min_size(pos2(rect.min.x + 2.0, top), vec2(width - 4.0, knob.size as f32 - 2.0)), 0.0, colour);
}

#[cfg(test)]
mod tests;
