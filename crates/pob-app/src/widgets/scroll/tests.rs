//! Clicks on the scroll bar against `ScrollBarControl:OnKeyDown`, with the cursor placed on
//! each part of bars of several content sizes and offsets.

use eframe::egui::{Id, Rect, pos2, vec2};
use pob_oracle::Oracle;

use super::{BarState, Knob, ScrollBar};

const LUA_CLICK: &str = r#"
local bar = new("ScrollBarControl"):ScrollBarControl(nil, { 0, 0, 18, __height }, 40)
bar:SetContentDimension(__content, __view)
bar:SetOffset(__offset)
local saved = GetCursorPos
GetCursorPos = function() return 9, __y end
local _, part = bar:IsMouseOver()
bar:OnKeyDown("LEFTBUTTON")
if bar.dragging then
    GetCursorPos = function() return 9, __y + __drag end
    bar:OnKeyUp("LEFTBUTTON")
end
GetCursorPos = saved
return { part = part, offset = bar.offset }
"#;

/// `(height, content, view)` of each bar.
const BARS: [(f32, f32, f32); 3] = [(200.0, 1000.0, 200.0), (300.0, 450.0, 296.0), (120.0, 5000.0, 116.0)];

#[test]
fn clicks_match_scroll_bar_control() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let mut checked = 0;
    for (height, content, view) in BARS {
        let max = content - view;
        for offset in [0.0, (max / 3.0).floor(), max] {
            for y in (1..height as i32).step_by(7).map(|y| y as f32) {
                let drag = 23.0;
                let globals = oracle.lua().globals();
                for (key, value) in [("__height", height), ("__content", content), ("__view", view), ("__offset", offset), ("__y", y), ("__drag", drag)] {
                    globals.set(key, value).unwrap();
                }
                let lua = oracle.eval_json(LUA_CLICK).unwrap();
                let rust = rust_click(height, content, view, offset, y, drag);
                let at = format!("bar {height}/{content}/{view} offset {offset} y {y}");
                assert_eq!(Some(rust.0), lua["part"].as_str(), "{at}: part");
                assert_eq!(rust.1 as f64, lua["offset"].as_f64().unwrap(), "{at}: offset");
                checked += 1;
            }
        }
    }
    assert!(checked > 100, "{checked}");
}

#[test]
fn fitting_content_disables_the_bar() {
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(18.0, 200.0));
    assert!(Knob::new(rect, 150.0, 200.0).is_none());
    assert!(Knob::new(rect, 200.0, 200.0).is_none());
}

/// The part under the cursor and the offset after pressing there (and for the knob, dragging
/// by `drag` and releasing).
fn rust_click(height: f32, content: f32, view: f32, offset: f32, y: f32, drag: f32) -> (&'static str, f32) {
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(18.0, height));
    let knob = Knob::new(rect, content, view).expect("overflowing content");
    let part = knob.part_at(rect, y, offset);
    let mut state = BarState::default();
    let mut offset = knob.clamp(offset);
    ScrollBar::new(Id::NULL, 40.0).press(part, &knob, y, 0.0, &mut offset, &mut state);
    if let Some((start_y, start_knob)) = state.drag {
        offset = knob.offset_at(f64::from(y + drag - start_y) + start_knob);
    }
    let name = match part {
        super::Part::Up => "UP",
        super::Part::Down => "DOWN",
        super::Part::SlideUp => "SLIDEUP",
        super::Part::SlideDown => "SLIDEDOWN",
        super::Part::Knob => "KNOB",
    };
    (name, offset)
}
