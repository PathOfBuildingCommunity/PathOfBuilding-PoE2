//! The column layout against `Tooltip:GetSize` / `Tooltip:CalculateColumns` (with
//! `DrawStringWidth` stubbed to `#text * size / 2` on both sides), and the placement rules.

use eframe::egui::{Rect, pos2, vec2};
use pob_oracle::Oracle;
use serde_json::{Value as Json, json};

use super::columns::{AddLine, Frame, Options, Placed, Sheet, calculate_columns, get_size};
use super::placement::{beside, children, fit_columns, node_anchor};
use super::{Font, header};

enum Spec {
    Line { size: f32, text: &'static str, centered: bool, mod_line: Option<bool> },
    Sep(f32),
}

struct Case {
    name: &'static str,
    flavour: bool,
    header: Option<&'static str>,
    recipe: &'static [&'static str],
    max_width: Option<f32>,
    title_y_offset: f32,
    viewport_height: f32,
    lines: Vec<Spec>,
}

fn text(size: f32, text: &'static str) -> Spec {
    Spec::Line { size, text, centered: false, mod_line: None }
}

fn stub(size: f32, _: Font, text: &str) -> f32 {
    text.len() as f32 * size / 2.0
}

/// A tooltip with stat difference blocks ("Equipping ..." / "Removing ..."), each moving to
/// the next column as a whole.
fn blocks() -> Vec<Spec> {
    let mut lines = vec![Spec::Line { size: 20.0, text: "^xAF6025Grim Bane", centered: true, mod_line: None }, Spec::Sep(10.0), text(16.0, "^x7F7F7FOne Hand Axe")];
    for block in ["Equipping this item in Weapon 1 will give you:", "Removing this item from Weapon 2 will give you:", "Equipping this item in Weapon 2 will give you:"] {
        lines.push(Spec::Sep(14.0));
        lines.push(text(14.0, block));
        lines.push(text(14.0, "^x33FF77+12.5 Total DPS"));
        lines.push(text(14.0, "^xDD0022-3% Chance to Hit with a long tail of text"));
    }
    lines
}

fn cases() -> Vec<Case> {
    let base = |name, viewport_height| Case { name, flavour: false, header: None, recipe: &[], max_width: None, title_y_offset: 0.0, viewport_height, lines: blocks() };
    vec![
        base("one column", 2000.0),
        base("two columns", 160.0),
        base("three columns", 117.0),
        Case {
            name: "header art, mod lines",
            flavour: true,
            header: Some("RARE"),
            title_y_offset: 4.0,
            lines: vec![
                Spec::Line { size: 22.0, text: "^xFFFF77Doom Grip", centered: true, mod_line: None },
                Spec::Sep(10.0),
                Spec::Sep(10.0),
                Spec::Line { size: 18.0, text: "^x8888FF+20 to maximum Life", centered: true, mod_line: Some(false) },
                Spec::Line { size: 18.0, text: "^x8888FF+15% to Fire Resistance", centered: true, mod_line: Some(true) },
                Spec::Sep(10.0),
                Spec::Line { size: 14.0, text: "Equipping this item will give you:", centered: false, mod_line: None },
                text(14.0, "^x33FF77+20 Life"),
            ],
            ..base("", 120.0)
        },
        Case {
            name: "recipe",
            flavour: true,
            header: Some("NOTABLE"),
            recipe: &["Disgust", "GoldenOil", "Ire"],
            title_y_offset: 6.0,
            lines: vec![Spec::Line { size: 24.0, text: "^xF8E6CAHeart of the Warrior", centered: true, mod_line: None }, text(18.0, "^x8888FF+10 to Strength"), Spec::Sep(10.0), text(14.0, "Tip")],
            ..base("", 2000.0)
        },
        Case {
            name: "wrapped",
            max_width: Some(220.0),
            lines: vec![text(16.0, "^x8888FFAdds 1 to 2 Physical Damage to Attacks with a very long line that wraps"), Spec::Sep(10.0), text(16.0, "short ^7line after the wrap")],
            ..base("", 2000.0)
        },
    ]
}

const LUA_COLUMNS: &str = r#"
local spec = __spec
main.showFlavourText = spec.flavour
local width = DrawStringWidth
DrawStringWidth = function(size, font, text) return #text * size / 2 end
local t = new("Tooltip"):Tooltip()
t.tooltipHeader = spec.header or false
t.maxWidth = spec.maxWidth
if #spec.recipe > 0 then
    local recipe = { }
    for i, name in ipairs(spec.recipe) do recipe[i] = { name = name, sprite = { } } end
    t:SetRecipe(recipe)
end
for _, l in ipairs(spec.lines) do
    if l.sep then
        t:AddSeparator(l.size)
    else
        t.center = l.centered
        t:AddLine(l.size, l.text, "FONTIN SC", nil, l.mod and { disabled = l.disabled } or nil)
    end
end
t.titleYOffset = spec.titleYOffset
local w, h = t:GetSize()
local columns, maxHeight, stack, extra = t:CalculateColumns(0, 0, h, w, { x = 0, y = 0, width = 4000, height = spec.viewport })
DrawStringWidth = width
local out = { }
for i, e in ipairs(stack) do
    if #e >= 6 then
        local b = e.bounds
        out[i] = { k = "t", x = e[1], y = e[2], a = e[3], s = e[4], text = e[6], b = b and { b.x, b.y, b.width, b.height } or false, st = e.strikethrough or false }
    else
        local kind = type(e[1]) == "table" and (e[1].isSeparator and "sep" or "icon") or "div"
        out[i] = { k = kind, x = e[2], y = e[3], w = e[4], h = e[5] }
    end
end
return { w = w, h = h, columns = columns, maxHeight = maxHeight, extra = extra, stack = out }
"#;

#[test]
fn columns_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let mut column_counts = Vec::new();
    for case in cases() {
        let want = oracle.eval_json(&format!("__spec = {}\n{LUA_COLUMNS}", lua_spec(&case))).unwrap_or_else(|e| panic!("{}: {e}", case.name));
        let got = rust_columns(&case);
        assert_json_close(&got, &want, case.name);
        column_counts.push(got["columns"].as_u64().unwrap());
    }
    assert_eq!(&column_counts[..3], &[1, 2, 3], "the block cases split into 1, 2 and 3 columns");
}

fn rust_columns(case: &Case) -> Json {
    let mut sheet = Sheet::default();
    for (entry, line) in case.lines.iter().enumerate() {
        match line {
            Spec::Sep(size) => sheet.add_separator(*size, case.header.is_some(), entry),
            Spec::Line { size, text, centered, mod_line } => {
                let font = if case.flavour { Font::FontinSc } else { Font::Var };
                let add = AddLine { size: *size, text, font, centered: *centered, background: None, clickable: mod_line.is_some(), strike: mod_line.unwrap_or(false), entry };
                sheet.add_line(add, case.max_width, &stub);
            }
        }
    }
    let recipe: Vec<String> = case.recipe.iter().map(|s| s.to_string()).collect();
    let options = Options { recipe: &recipe, min_width: None, show_flavour_text: case.flavour };
    let (w, h) = get_size(&sheet, &options, &stub);
    let layout = calculate_columns(&sheet, &options, case.title_y_offset, Frame { x: 0.0, y: 0.0, w, h, viewport_height: case.viewport_height }, &stub);
    let text_of = |line: usize| sheet.lines[line].text.clone().unwrap_or_default();
    let stack: Vec<Json> = layout
        .stack
        .iter()
        .map(|p| match p {
            Placed::Text { line, x, y, centered, bounds } => {
                let l = &sheet.lines[*line];
                let b = bounds.map_or(json!(false), |b| json!([b.x, b.y, b.w, b.h]));
                json!({ "k": "t", "x": x, "y": y, "a": if *centered { "CENTER_X" } else { "LEFT" }, "s": l.size, "text": text_of(*line), "b": b, "st": l.clickable && l.strike })
            }
            Placed::Title { line, x, y } => json!({ "k": "t", "x": x, "y": y, "a": "LEFT", "s": sheet.lines[*line].size, "text": text_of(*line), "b": false, "st": false }),
            Placed::OilName { text, x, y, size } => json!({ "k": "t", "x": x, "y": y, "a": "LEFT", "s": size, "text": text, "b": false, "st": false }),
            Placed::OilIcon { x, y, size, .. } => json!({ "k": "icon", "x": x, "y": y, "w": size, "h": size }),
            Placed::SeparatorImage { x, y, w, h } => json!({ "k": "sep", "x": x, "y": y, "w": w, "h": h }),
            Placed::Divider { x, y, w, h } => json!({ "k": "div", "x": x, "y": y, "w": w, "h": h }),
        })
        .collect();
    json!({ "w": w, "h": h, "columns": layout.columns, "maxHeight": layout.max_column_height, "extra": layout.extra_column_width, "stack": stack })
}

fn lua_spec(case: &Case) -> String {
    let lines: Vec<String> = case
        .lines
        .iter()
        .map(|l| match l {
            Spec::Sep(size) => format!("{{ sep = true, size = {size} }}"),
            Spec::Line { size, text, centered, mod_line } => {
                format!("{{ size = {size}, text = {text:?}, centered = {centered}, mod = {}, disabled = {} }}", mod_line.is_some(), mod_line.unwrap_or(false))
            }
        })
        .collect();
    let recipe: Vec<String> = case.recipe.iter().map(|r| format!("{r:?}")).collect();
    let max_width = case.max_width.map_or("nil".to_string(), |w| w.to_string());
    let header = case.header.map_or("nil".to_string(), |h| format!("{h:?}"));
    format!(
        "{{ flavour = {}, header = {header}, recipe = {{ {} }}, maxWidth = {max_width}, titleYOffset = {}, viewport = {}, lines = {{ {} }} }}",
        case.flavour,
        recipe.join(", "),
        case.title_y_offset,
        case.viewport_height,
        lines.join(", ")
    )
}

fn assert_json_close(got: &Json, want: &Json, path: &str) {
    match (got, want) {
        (Json::Number(a), Json::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            assert!((a - b).abs() < 1e-3, "{path}: {a} != {b}");
        }
        (Json::Array(a), Json::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length\n got {got}\nwant {want}");
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                assert_json_close(x, y, &format!("{path}[{i}]"));
            }
        }
        (Json::Object(a), Json::Object(b)) => {
            for (key, y) in b {
                let x = a.get(key).unwrap_or_else(|| panic!("{path}.{key} missing"));
                assert_json_close(x, y, &format!("{path}.{key}"));
            }
        }
        _ => assert_eq!(got, want, "{path}"),
    }
}

const SCREEN: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1000.0, 800.0) };

#[test]
fn hover_placement_prefers_the_right_then_the_left() {
    let target = Rect::from_min_size(pos2(100.0, 100.0), vec2(50.0, 20.0));
    assert_eq!(beside(target, vec2(300.0, 200.0), SCREEN), pos2(155.0, 100.0), "right of the control");
    let near_right = Rect::from_min_size(pos2(800.0, 100.0), vec2(50.0, 20.0));
    assert_eq!(beside(near_right, vec2(300.0, 200.0), SCREEN), pos2(495.0, 100.0), "left of it when the right overflows");
    let wide = Rect::from_min_size(pos2(200.0, 100.0), vec2(700.0, 20.0));
    assert_eq!(beside(wide, vec2(300.0, 200.0), SCREEN), pos2(0.0, 120.0), "below it when the left still overlaps");
    let low = Rect::from_min_size(pos2(100.0, 700.0), vec2(50.0, 20.0));
    assert_eq!(beside(low, vec2(300.0, 200.0), SCREEN), pos2(155.0, 520.0), "bottom aligned with the control when it would overflow");
}

#[test]
fn extra_columns_move_a_hover_tooltip_left() {
    assert_eq!(fit_columns(600.0, 500.0, 2, SCREEN), 500.0);
    assert_eq!(fit_columns(600.0, 500.0, 1, SCREEN), 600.0, "one column stays");
    assert_eq!(fit_columns(600.0, 1200.0, 3, SCREEN), 0.0, "never past the left edge");
}

#[test]
fn node_tooltips_stay_in_the_viewport() {
    assert_eq!(node_anchor(pos2(100.4, 50.7), vec2(300.0, 200.0), SCREEN), pos2(100.0, 50.0));
    assert_eq!(node_anchor(pos2(900.0, 700.0), vec2(300.0, 200.0), SCREEN), pos2(700.0, 600.0));
}

#[test]
fn child_tooltips_stack_and_move_up_as_a_group() {
    let sizes = [vec2(400.0, 300.0), vec2(400.0, 250.0)];
    assert_eq!(children(pos2(100.0, 50.0), 300.0, &sizes, &[300.0, 250.0], SCREEN), vec![pos2(400.0, 50.0), pos2(400.0, 350.0)]);
    let moved = children(pos2(100.0, 400.0), 300.0, &sizes, &[300.0, 250.0], SCREEN);
    assert_eq!(moved, vec![pos2(400.0, 250.0), pos2(400.0, 550.0)], "the group moves up to end at the bottom");
    let right = children(pos2(700.0, 0.0), 300.0, &sizes[..1], &[300.0], SCREEN);
    assert_eq!(right[0].x, 800.0, "pulled left to keep half on screen");
}

#[test]
fn header_configs_fall_back_to_normal() {
    assert_eq!(header::config_for("UNIQUE").height, 58.0);
    assert_eq!(header::config_for("GEM").text_y_offset, 6.0);
    assert_eq!(header::config_for("UNKNOWN").left, "itemsheaderwhiteleft.png");
    assert_eq!(header::separator_file("NOTABLE"), "itemsseparatorwhite.png");
    assert!(header::skips_first_separator("JEWEL") && !header::skips_first_separator("NOTABLE"));
}

#[test]
fn relic_tint_stays_warm() {
    for step in 0..50 {
        let c = header::relic_tint(f64::from(step) * 0.37);
        assert!(c.r() >= 204 && c.g() >= 191 && c.b() >= 153 && c.b() <= 191, "{c:?}");
    }
}
