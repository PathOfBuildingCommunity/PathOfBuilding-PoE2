//! `CheckBoxControl.lua`: the label drawn beside a check box is part of it, so clicking the
//! label toggles the box too.

use eframe::egui::{self, Color32, Response, Sense, Ui, WidgetText, vec2};

use super::tooltip::art::{self, Image};

/// A label followed by its check box (two cells in a grid).
pub fn labeled(ui: &mut Ui, label: impl Into<WidgetText>, checked: &mut bool, enabled: bool) -> Response {
    let label = ui.add(egui::Label::new(label).sense(Sense::click()));
    let response = ui.add_enabled(enabled, egui::Checkbox::without_text(checked));
    label_toggles(&label, response, checked)
}

/// A `size` square box showing `image` in place of a check mark (`SetCheckImage`): full
/// brightness when checked (doubled under the pointer), half when not.
pub fn image(ui: &mut Ui, checked: &mut bool, image: Option<Image>, size: f32, tooltip: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }
    let hovered = response.hovered();
    let border = match () {
        _ if hovered => 1.0,
        _ if *checked && image.is_some() => 0.75,
        _ => 0.5,
    };
    let fill = match () {
        _ if hovered && response.is_pointer_button_down_on() => 0.5,
        _ if hovered => 0.33,
        _ => 0.0,
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, gray(border));
    painter.rect_filled(rect.shrink(1.0), 0.0, gray(fill));
    let Some(image) = image else { return response.on_hover_text(tooltip) };
    let inner = rect.shrink(1.0);
    art::paint(painter, image, inner, if *checked { Color32::WHITE } else { gray(0.5) });
    if *checked && hovered {
        // Alpha 0 adds the colour (premultiplied blending): `SetDrawColor(2, 2, 2)`.
        art::paint(painter, image, inner, Color32::from_rgba_premultiplied(255, 255, 255, 0));
    }
    response.on_hover_text(tooltip)
}

fn gray(level: f32) -> Color32 {
    Color32::from_gray((level * 255.0).round() as u8)
}

/// Makes `label` (a click-sensing response over the box's label) toggle `checked`; the
/// returned response is the box's, marked changed.
pub fn label_toggles(label: &Response, mut box_response: Response, checked: &mut bool) -> Response {
    if label.clicked() && box_response.enabled() {
        *checked = !*checked;
        box_response.mark_changed();
    }
    box_response
}
