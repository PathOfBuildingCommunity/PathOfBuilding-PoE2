//! `spec/System/TestTooltip_spec.lua` `Tooltip`: colours carried across `AddLine`'s wrapping,
//! and the header fallback when drawing.

use eframe::egui::{Context, Pos2, RawInput, Rect, pos2, vec2};
use pob_oracle::Oracle;

use super::columns::{AddLine, Sheet};
use super::{Doc, Entry, Font, Line, header, show_at};
use crate::format::planner_note_lines;

const LUA_WRAPPED_NOTE: &str = r#"
newBuild()
local tooltip = new("Tooltip"):Tooltip()
tooltip.maxWidth = 12
tooltip:AddBuildPlannerNote(14, "<rgb(10, 20, 30)>{first second}")
local texts = { }
for i, line in ipairs(tooltip.lines) do texts[i] = line.text end
return texts
"#;

/// `maxWidth = 12` leaves no room past the padding, so every word starts a line.
#[test]
fn reapplies_rgb_colours_to_lines_wrapped_by_add_line() {
    let mut sheet = Sheet::default();
    let measure = |size: f32, _: Font, text: &str| text.len() as f32 * size / 2.0;
    for (entry, line) in planner_note_lines(14.0, "<rgb(10, 20, 30)>{first second}", "").iter().enumerate() {
        let add = AddLine { size: line.size, text: &line.text, font: line.font, centered: false, background: None, clickable: false, strike: false, entry };
        sheet.add_line(add, Some(12.0), &measure);
    }
    let got: Vec<String> = sheet.lines.iter().filter_map(|l| l.text.clone()).collect();
    assert_eq!(got, ["^x0A141Efirst^7", "^x0A141Esecond^7"]);
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.eval_json(LUA_WRAPPED_NOTE).expect("Lua tooltip");
    let want: Vec<&str> = lua.as_array().expect("lines").iter().filter_map(|l| l.as_str()).collect();
    assert_eq!(got, want);
}

#[test]
fn draws_unknown_tooltip_headers_with_the_normal_header_fallback() {
    assert!(std::ptr::eq(header::config_for("UNKNOWN"), header::config_for("NORMAL")));
    let doc = Doc { entries: vec![Entry::Text(Line::new(14.0, "Unknown node"))], header: Some("UNKNOWN".into()), ..Default::default() };
    let viewport = Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0));
    let ctx = Context::default();
    ctx.run_ui(RawInput { screen_rect: Some(viewport), ..Default::default() }, |ui| {
        show_at(ui.ctx(), &doc, viewport, |_| pos2(0.0, 0.0));
    })
    .drop_without_applying_deltas();
}
