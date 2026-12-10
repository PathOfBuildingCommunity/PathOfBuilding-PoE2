//! Rendering of strings carrying SimpleGraphic colour escapes (`^7`, `^xRRGGBB`).

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontId};

use super::color::{escape_color, parse_hex_color};

/// A layout job colouring each run of `text` by the escape preceding it.
pub fn colored_job(text: &str, font: FontId, default: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (color, run) in color_runs(text, default) {
        job.append(run, 0.0, TextFormat { font_id: font.clone(), color, ..Default::default() });
    }
    job
}

/// Appends `text` with its escapes kept as invisible text, so a text edit's galley still
/// holds every character of its buffer. With `uncoloured` the escapes keep `default`.
pub fn append_keeping_escapes(job: &mut LayoutJob, text: &str, font: &FontId, default: Color32, uncoloured: bool) {
    for piece in pieces(text, default) {
        match piece {
            Piece::Text(color, run) => {
                let color = if uncoloured { default } else { color };
                job.append(run, 0.0, TextFormat { font_id: font.clone(), color, ..Default::default() });
            }
            Piece::Escape(escape) => append_hidden(job, escape, font),
        }
    }
}

/// The length of the escapes and whitespace `text` starts with.
pub fn leading_escapes_and_spaces(text: &str) -> usize {
    match pieces(text, Color32::WHITE).first() {
        Some(Piece::Escape(escape)) => escape.len() + leading_escapes_and_spaces(&text[escape.len()..]),
        Some(Piece::Text(_, run)) => {
            let spaces = run.len() - run.trim_start_matches(|c: char| c.is_ascii_whitespace()).len();
            if spaces == run.len() { spaces + leading_escapes_and_spaces(&text[spaces..]) } else { spaces }
        }
        None => 0,
    }
}

/// Text in a layout job that takes almost no room and doesn't show.
pub fn append_hidden(job: &mut LayoutJob, text: &str, font: &FontId) {
    let font_id = FontId::new(1.0, font.family.clone());
    job.append(text, 0.0, TextFormat { font_id, color: Color32::TRANSPARENT, ..Default::default() });
}

/// `text` without colour escapes.
pub fn plain_text(text: &str) -> String {
    color_runs(text, Color32::WHITE).map(|(_, run)| run).collect()
}

enum Piece<'a> {
    Text(Color32, &'a str),
    Escape(&'a str),
}

/// The runs of `text` between colour escapes, each with the colour in force.
pub fn color_runs(text: &str, default: Color32) -> impl Iterator<Item = (Color32, &str)> {
    pieces(text, default).into_iter().filter_map(|piece| match piece {
        Piece::Text(color, run) => Some((color, run)),
        Piece::Escape(_) => None,
    })
}

fn pieces(text: &str, default: Color32) -> Vec<Piece<'_>> {
    let bytes = text.as_bytes();
    let mut color = default;
    let mut i = 0;
    let mut start = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        if bytes[i] != b'^' {
            i += 1;
            continue;
        }
        let escape = match bytes.get(i + 1) {
            Some(d) if d.is_ascii_digit() => Some((escape_color(*d), 2)),
            Some(b'x') => text.get(i + 2..i + 8).and_then(parse_hex_color).map(|c| (c, 8)),
            _ => None,
        };
        let Some((next, len)) = escape else {
            i += 1;
            continue;
        };
        if start < i {
            out.push(Piece::Text(color, &text[start..i]));
        }
        out.push(Piece::Escape(&text[i..i + len]));
        color = next;
        i += len;
        start = i;
    }
    if start < text.len() {
        out.push(Piece::Text(color, &text[start..]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_escapes_hold_every_character() {
        let text = "  ^x8888FF+10 ^7to Life ^";
        let mut job = LayoutJob::default();
        append_keeping_escapes(&mut job, text, &FontId::proportional(13.0), Color32::WHITE, false);
        assert_eq!(job.text, text);
        assert_eq!(leading_escapes_and_spaces(text), 10);
        assert_eq!(leading_escapes_and_spaces("^7 ^1  x"), 7);
        assert_eq!(plain_text(text), "  +10 to Life ^");
    }
}
