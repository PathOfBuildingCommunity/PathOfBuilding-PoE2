//! `spec/System/TestTooltip_spec.lua` `Tooltip`: the lines `AddBuildPlannerNote` adds.

use super::planner_note_lines;
use crate::widgets::tooltip::Font;

fn lines(size: f32, note: &str) -> Vec<(String, f32, Font)> {
    planner_note_lines(size, note, "").into_iter().map(|l| (l.text, l.size, l.font)).collect()
}

fn line(text: &str, size: f32, font: Font) -> (String, f32, Font) {
    (text.to_string(), size, font)
}

#[test]
fn converts_inline_rgb_colours_and_restores_the_default_colour() {
    assert_eq!(lines(14.0, "Before <rgb(12, 34, 56)>{colour} after"), [line("Before ^x0C2238colour^7 after", 14.0, Font::Var)]);
}

#[test]
fn restores_the_parent_colour_after_nested_rgb_colours() {
    assert_eq!(
        lines(14.0, "<rgb(255, 0, 0)>{outer <rgb(0, 128, 255)>{inner} outer}"),
        [line("^xFF0000outer ^x0080FFinner^xFF0000 outer^7", 14.0, Font::Var)]
    );
}

#[test]
fn keeps_inline_styles_inside_inline_colours_on_the_default_line_style() {
    assert_eq!(lines(14.0, "Before <rgb(12, 34, 56)>{colour <i>{italic}} after"), [line("Before ^x0C2238colour italic^7 after", 14.0, Font::Var)]);
}

#[test]
fn reapplies_rgb_colours_to_each_independently_drawn_line() {
    assert_eq!(
        lines(14.0, "<rgb(10, 20, 30)>{first\nsecond}"),
        [line("^x0A141Efirst^7", 14.0, Font::Var), line("^x0A141Esecond^7", 14.0, Font::Var)]
    );
}

#[test]
fn converts_the_documented_red_tag() {
    assert_eq!(lines(14.0, "Warning <red>{danger}"), [line("Warning ^xFF0000danger^7", 14.0, Font::Var)]);
}

#[test]
fn applies_whole_line_font_and_size_tags() {
    let note = ["<i>{italic}", "<b>{bold}", "<s>{small}", "<m>{medium}", "<l>{large}", "<rgb(1, 2, 3)>{<i>{coloured italic}}"].join("\n");
    assert_eq!(
        lines(20.0, &note),
        [
            line("italic", 20.0, Font::FontinScItalic),
            line("bold", 20.0, Font::VarBold),
            line("small", 15.0, Font::Var),
            line("medium", 20.0, Font::Var),
            line("large", 25.0, Font::Var),
            line("^x010203coloured italic^7", 20.0, Font::FontinScItalic),
        ]
    );
}

#[test]
fn reset_tag_and_size_tags_combine_on_a_line() {
    assert_eq!(lines(20.0, "<b>{<l>{big bold}}\n<r>{plain}"), [line("big bold", 25.0, Font::VarBold), line("plain", 20.0, Font::Var)]);
}

#[test]
fn strips_inline_font_tags_without_applying_line_style() {
    assert_eq!(lines(14.0, "Inline <i>{italic} and <b>{bold}"), [line("Inline italic and bold", 14.0, Font::Var)]);
}

#[test]
fn strips_underline_tags_without_applying_line_style() {
    assert_eq!(lines(14.0, "Inline <u>{underline}"), [line("Inline underline", 14.0, Font::Var)]);
}

#[test]
fn keeps_malformed_markup_safe_and_plain() {
    let note = "<rgb(255, 0, 0)>{unfinished";
    assert_eq!(lines(14.0, note), [line(note, 14.0, Font::Var)]);
}
