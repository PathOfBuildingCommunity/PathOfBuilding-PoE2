//! Colour code editing for the notes text (`NotesTab:SetColor`) and the layout that renders
//! the codes as colours.

use std::ops::Range;

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontId};

use crate::format::parse_hex_color;

const DEFAULT_COLOR: &str = "^7";
/// Hidden escapes still occupy characters of the buffer, so they are laid out with a
/// near-zero font instead of being dropped, keeping cursor positions aligned with the text.
const HIDDEN_FONT_SIZE: f32 = 0.5;

/// `SetColor`: with no selection the code is inserted at the cursor; a selection is recoloured
/// by dropping its `^xRRGGBB` codes and restoring the last of them (or `^7`) after it.
/// `selection` is a char range; returns the new text and the cursor's char position.
pub fn apply_color(text: &str, selection: Range<usize>, color: &str) -> (String, usize) {
    let start = byte_index(text, selection.start);
    let end = byte_index(text, selection.end);
    let selected = &text[start..end];
    let replacement = if start == end {
        color.to_string()
    } else {
        let last_color = hex_codes(selected).last().map_or(DEFAULT_COLOR, |r| &selected[r.clone()]);
        format!("{color}{}{last_color}", strip_hex_codes(selected))
    };
    let cursor = selection.start + replacement.chars().count();
    (format!("{}{replacement}{}", &text[..start], &text[end..]), cursor)
}

/// The notes text with each run in its escape's colour. Escapes are shown in grey when
/// `show_codes` is set (the Lua "Show Color Codes" mode), otherwise collapsed.
pub fn layout(text: &str, font: FontId, show_codes: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut color = Color32::WHITE;
    let mut start = 0;
    for (range, next) in escapes(text) {
        append(&mut job, &text[start..range.start], &font, color);
        let code_font = if show_codes { font.clone() } else { FontId::new(HIDDEN_FONT_SIZE, font.family.clone()) };
        let code_color = if show_codes { Color32::GRAY } else { Color32::TRANSPARENT };
        append(&mut job, &text[range.clone()], &code_font, code_color);
        color = next;
        start = range.end;
    }
    append(&mut job, &text[start..], &font, color);
    job
}

fn append(job: &mut LayoutJob, text: &str, font: &FontId, color: Color32) {
    if !text.is_empty() {
        job.append(text, 0.0, TextFormat { font_id: font.clone(), color, ..Default::default() });
    }
}

/// Byte ranges and colours of the `^N` and `^xRRGGBB` escapes.
fn escapes(text: &str) -> Vec<(Range<usize>, Color32)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'^' {
            i += 1;
            continue;
        }
        match bytes.get(i + 1) {
            Some(d) if d.is_ascii_digit() => {
                out.push((i..i + 2, crate::format::escape_color(*d)));
                i += 2;
            }
            Some(b'x') => match text.get(i + 2..i + 8).and_then(parse_hex_color) {
                Some(c) => {
                    out.push((i..i + 8, c));
                    i += 8;
                }
                None => i += 1,
            },
            _ => i += 1,
        }
    }
    out
}

fn hex_codes(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    escapes(text).into_iter().map(|(r, _)| r).filter(move |r| r.len() == 8)
}

fn strip_hex_codes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut start = 0;
    for range in hex_codes(text) {
        out.push_str(&text[start..range.start]);
        start = range.end;
    }
    out.push_str(&text[start..]);
    out
}

fn byte_index(text: &str, char_index: usize) -> usize {
    text.char_indices().nth(char_index).map_or(text.len(), |(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: &str = "^xFF0000";

    #[test]
    fn inserts_at_cursor() {
        assert_eq!(apply_color("ab", 1..1, RED), (format!("a{RED}b"), 9));
    }

    #[test]
    fn wraps_selection_and_restores_last_colour() {
        let (text, _) = apply_color("one two three", 4..7, RED);
        assert_eq!(text, format!("one {RED}two^7 three"));
        let text = format!("x^x00FF00ab^x0000FFcd");
        let (out, cursor) = apply_color(&text, 1..text.len(), RED);
        assert_eq!(out, format!("x{RED}abcd^x0000FF"));
        assert_eq!(cursor, out.chars().count());
    }

    #[test]
    fn digit_codes_are_kept_in_a_selection() {
        let (out, _) = apply_color("^1ab", 0..4, RED);
        assert_eq!(out, format!("{RED}^1ab^7"));
    }

    #[test]
    fn layout_keeps_every_character() {
        let text = "^1red ^x00FF00green ^bad";
        for show in [false, true] {
            let job = layout(text, FontId::proportional(16.0), show);
            assert_eq!(job.text, text);
        }
        let job = layout(text, FontId::proportional(16.0), false);
        let red = job.sections.iter().find(|s| &job.text[s.byte_range.start.0..s.byte_range.end.0] == "red ").unwrap();
        assert_eq!(red.format.color, Color32::from_rgb(255, 0, 0));
    }
}
