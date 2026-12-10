//! `SliderControl.lua`: a 0..1 slider. Clicking the track jumps the knob there, dragging moves
//! it with the pointer; the wheel and the arrow keys step it (0.05, Shift 0.25, Ctrl 0.01,
//! the wheel direction flipped by "invert slider scroll"). Sliders split into tiers
//! (`divCount`) draw a tick per tier and an up/down arrow knob, and a tooltip previews the
//! value under the pointer (or being dragged).

use eframe::egui::{self, Color32, EventFilter, Key, Modifiers, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

use super::input::{Prefs, swallow_scroll, wheel_steps};

/// `scrollWheelSpeedTbl`.
const STEP: f64 = 0.05;
const STEP_SHIFT: f64 = 0.25;
const STEP_CTRL: f64 = 0.01;

/// `SliderClass:GetDivVal`: the 1-based tier `val` falls in and the position inside it.
pub fn div_val(val: f64, div_count: Option<usize>) -> (usize, f64) {
    match div_count {
        Some(count) if count > 1 => {
            let index = ((val * count as f64).ceil() as usize).max(1);
            (index, val * count as f64 - index as f64 + 1.0)
        }
        _ => (1, val),
    }
}

/// The step of one wheel notch or arrow key with these modifiers.
pub fn step_for(modifiers: Modifiers) -> f64 {
    if modifiers.shift {
        STEP_SHIFT
    } else if modifiers.ctrl || modifiers.command {
        STEP_CTRL
    } else {
        STEP
    }
}

pub struct Slider<'a> {
    value: &'a mut f64,
    size: egui::Vec2,
    div_count: Option<usize>,
    tooltip: Option<Box<dyn Fn(&mut Ui, f64) + 'a>>,
}

#[derive(Clone, Copy)]
struct Drag {
    start_x: f32,
    start_knob: f32,
}

impl<'a> Slider<'a> {
    pub fn new(value: &'a mut f64) -> Self {
        Self { value, size: vec2(100.0, 18.0), div_count: None, tooltip: None }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = vec2(width, height);
        self
    }

    /// `divCount`: the number of tiers (ticks and the arrow knob when more than one).
    pub fn div_count(mut self, count: usize) -> Self {
        self.div_count = (count > 0).then_some(count);
        self
    }

    /// `tooltipFunc(tooltip, val)`: called with the value under the pointer, or the value
    /// being dragged.
    pub fn tooltip(mut self, tooltip: impl Fn(&mut Ui, f64) + 'a) -> Self {
        self.tooltip = Some(Box::new(tooltip));
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let knob = rect.height() - 2.0;
        let travel = (rect.width() - knob - 2.0).max(1.0);
        let old = *self.value;
        let drag_id = response.id.with("drag");
        let knob_x = |val: f64| travel * val as f32;
        let from_pointer = |x: f32| ((x - rect.left() - 1.0 - knob / 2.0) / travel).clamp(0.0, 1.0) as f64;

        if response.drag_started() || response.is_pointer_button_down_on() && !ui.data(|d| d.get_temp::<Drag>(drag_id).is_some()) {
            if let Some(pointer) = response.interact_pointer_pos() {
                let on_knob = (0.0..knob).contains(&(pointer.x - rect.left() - 2.0 - knob_x(*self.value)));
                if !on_knob {
                    *self.value = from_pointer(pointer.x);
                }
                ui.data_mut(|d| d.insert_temp(drag_id, Drag { start_x: pointer.x, start_knob: knob_x(*self.value) }));
                response.request_focus();
            }
        }
        if response.dragged()
            && let (Some(drag), Some(pointer)) = (ui.data(|d| d.get_temp::<Drag>(drag_id)), response.interact_pointer_pos())
        {
            *self.value = ((drag.start_knob + pointer.x - drag.start_x) / travel).clamp(0.0, 1.0) as f64;
        }
        if !response.is_pointer_button_down_on() && !response.dragged() {
            ui.data_mut(|d| d.remove::<Drag>(drag_id));
        }
        if response.hovered() && ui.is_enabled() {
            let mut notches = wheel_steps(ui);
            if notches != 0 {
                swallow_scroll(ui);
                if Prefs::get(ui.ctx()).invert_slider_scroll {
                    notches = -notches;
                }
                *self.value += f64::from(notches) * step_for(ui.input(|i| i.modifiers));
            }
        }
        if response.has_focus() {
            ui.memory_mut(|m| m.set_focus_lock_filter(response.id, EventFilter { horizontal_arrows: true, vertical_arrows: true, tab: false, escape: false }));
            let modifiers = ui.input(|i| i.modifiers);
            let count = |key: Key| ui.input(|i| i.num_presses(key)) as f64;
            let keys = count(Key::ArrowUp) + count(Key::ArrowRight) - count(Key::ArrowDown) - count(Key::ArrowLeft);
            *self.value += keys * step_for(modifiers);
        }
        *self.value = self.value.clamp(0.0, 1.0);
        if *self.value != old {
            response.mark_changed();
        }

        paint(ui, rect, &response, *self.value, self.div_count, knob, travel);
        if let Some(tooltip) = &self.tooltip
            && ui.is_enabled()
            && (response.hovered() || response.dragged())
        {
            let preview = match response.hover_pos() {
                Some(pointer) if !response.dragged() => from_pointer(pointer.x),
                _ => *self.value,
            };
            response.clone().show_tooltip_ui(|ui| tooltip(ui, preview));
        }
        response
    }
}

fn paint(ui: &Ui, rect: Rect, response: &Response, val: f64, div_count: Option<usize>, knob: f32, travel: f32) {
    let painter = ui.painter();
    let enabled = ui.is_enabled();
    let active = response.hovered() || response.dragged();
    let border = if !enabled {
        Color32::from_gray(84)
    } else if active {
        Color32::WHITE
    } else {
        Color32::from_gray(128)
    };
    painter.rect(rect, 0.0, Color32::BLACK, Stroke::new(1.0, border), StrokeKind::Inside);
    if !enabled {
        return;
    }
    if let Some(count) = div_count {
        let tick = Color32::from_gray(84);
        for d in 0..=count {
            let x = rect.left() + knob / 2.0 + travel * d as f32 / count as f32;
            painter.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 1.0), vec2(2.0, rect.height() - 2.0)), 0.0, tick);
        }
    }
    let on_knob = response.hover_pos().is_some_and(|p| {
        let x = p.x - rect.left() - 2.0 - travel * val as f32;
        (0.0..knob).contains(&x)
    });
    let color = if response.dragged() || on_knob { Color32::WHITE } else { Color32::from_gray(128) };
    let knob_left = rect.left() + 1.0 + travel * val as f32;
    if div_count.is_some() {
        let center_x = knob_left + knob / 2.0;
        let arrow = knob / 2.0;
        let top = rect.center().y - arrow / 2.0;
        painter.add(arrow_shape(pos2(center_x, top), knob, arrow, true, color));
        painter.add(arrow_shape(pos2(center_x, top + arrow), knob, arrow, false, color));
    } else {
        painter.rect_filled(Rect::from_min_size(pos2(knob_left + 1.0, rect.top() + 2.0), vec2(knob - 2.0, knob - 2.0)), 0.0, color);
    }
}

/// `main:DrawArrow(x, y, width, height, "UP"/"DOWN")`, centred on `center`.
pub(crate) fn arrow_shape(center: Pos2, width: f32, height: f32, up: bool, color: Color32) -> Shape {
    let (w, h) = (width / 2.0, height / 2.0);
    let points = if up {
        vec![center + vec2(0.0, -h), center + vec2(w, h), center + vec2(-w, h)]
    } else {
        vec![center + vec2(-w, -h), center + vec2(w, -h), center + vec2(0.0, h)]
    };
    Shape::convex_polygon(points, color, Stroke::NONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_split_the_range() {
        assert_eq!(div_val(0.0, Some(4)), (1, 0.0));
        assert_eq!(div_val(0.25, Some(4)), (1, 1.0));
        assert_eq!(div_val(0.3, Some(4)).0, 2);
        assert!((div_val(0.3, Some(4)).1 - 0.2).abs() < 1e-9);
        assert_eq!(div_val(1.0, Some(4)), (4, 1.0));
        assert_eq!(div_val(0.4, None), (1, 0.4));
        assert_eq!(div_val(0.4, Some(1)), (1, 0.4));
    }

    #[test]
    fn modifiers_pick_the_step() {
        assert_eq!(step_for(Modifiers::NONE), 0.05);
        assert_eq!(step_for(Modifiers::SHIFT), 0.25);
        assert_eq!(step_for(Modifiers::CTRL), 0.01);
    }
}
