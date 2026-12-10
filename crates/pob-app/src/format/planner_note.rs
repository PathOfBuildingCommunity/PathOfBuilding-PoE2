//! `Tooltip:AddBuildPlannerNote`: build planner notes with their markup rendered.

use std::collections::BTreeMap;

use crate::widgets::tooltip::{Font, Line};

#[cfg(test)]
mod tests;

const STYLE_TAGS: [&str; 7] = ["r", "b", "i", "u", "s", "m", "l"];

/// The tooltip lines of a note: `<red>{..}` and `<rgb(r,g,b)>{..}` colour their text (nested
/// spans restore the parent colour); spanning whole lines, `<s>`, `<m>` and `<l>` resize them
/// and `<b>`, `<i>` and `<r>` set their font (bold, Fontin SmallCaps italic, back to the
/// default). Other uses of the tags only drop their markup. The first line gets `prefix`.
pub fn planner_note_lines(size: f32, text: &str, prefix: &str) -> Vec<Line> {
    let mut parser = Parser { text, size, line_styles: BTreeMap::new() };
    let rendered = parser.parse(0, text.len(), None, true, true);
    rendered
        .split('\n')
        .enumerate()
        .map(|(i, line)| {
            let style = parser.line_styles.get(&(i + 1)).copied().unwrap_or_default();
            let text = if i == 0 { format!("{prefix}{line}") } else { line.to_string() };
            Line { font: style.font.unwrap_or_default(), ..Line::new(style.size.unwrap_or(size), text) }
        })
        .collect()
}

struct Parser<'a> {
    text: &'a str,
    size: f32,
    /// `lineStyles` by 1-based line number.
    line_styles: BTreeMap<usize, LineStyle>,
}

#[derive(Clone, Copy, Default)]
struct LineStyle {
    size: Option<f32>,
    font: Option<Font>,
}

impl Parser<'_> {
    /// Renders `text[start..finish]`; `starts_line`/`ends_line` say whether the range begins
    /// or ends a line of the whole note.
    fn parse(&mut self, start: usize, finish: usize, colour: Option<&str>, starts_line: bool, ends_line: bool) -> String {
        let text = self.text;
        let bytes = text.as_bytes();
        let mut out = String::new();
        let append = |out: &mut String, value: &str| match colour {
            Some(c) => out.push_str(&value.replace('\n', &format!("^7\n{c}"))),
            None => out.push_str(value),
        };
        let mut pos = start;
        while pos < finish {
            let Some(tag_start) = find_byte(bytes, b'<', pos).filter(|t| *t < finish) else {
                append(&mut out, &text[pos..finish]);
                break;
            };
            append(&mut out, &text[pos..tag_start]);
            let tag_end = find_byte(bytes, b'>', tag_start + 1).filter(|e| *e < finish);
            let Some(tag_end) = tag_end else {
                append(&mut out, &text[tag_start..finish]);
                break;
            };
            let tag = text[tag_start + 1..tag_end].to_lowercase();
            let new_colour = tag_colour(&tag);
            let open_brace = tag_end + 1;
            let is_markup = new_colour.is_some() || STYLE_TAGS.contains(&tag.as_str());
            let Some(close) = (is_markup && bytes.get(open_brace) == Some(&b'{')).then(|| matching_brace(bytes, open_brace, finish)).flatten() else {
                append(&mut out, &text[tag_start..=tag_end]);
                pos = tag_end + 1;
                continue;
            };
            let covers_start = (tag_start == start && starts_line) || (tag_start > 0 && bytes[tag_start - 1] == b'\n');
            let covers_end = (close == finish && ends_line) || bytes.get(close) == Some(&b'\n');
            if new_colour.is_none() && covers_start && covers_end {
                self.style_lines(&tag, tag_start, close);
            }
            if let Some(c) = &new_colour {
                out.push_str(c);
            }
            let inner_colour = new_colour.as_deref().or(colour);
            out.push_str(&self.parse(open_brace + 1, close - 1, inner_colour, covers_start, covers_end));
            if new_colour.is_some() {
                out.push_str(colour.unwrap_or("^7"));
            }
            pos = close;
        }
        out
    }

    fn style_lines(&mut self, tag: &str, tag_start: usize, close: usize) {
        let style = match tag {
            "b" => LineStyle { font: Some(Font::VarBold), size: None },
            "i" => LineStyle { font: Some(Font::FontinScItalic), size: None },
            "r" => LineStyle { font: Some(Font::Var), size: None },
            "s" => LineStyle { size: Some((self.size * 0.75 + 0.5).floor()), font: None },
            "m" => LineStyle { size: Some(self.size), font: None },
            "l" => LineStyle { size: Some((self.size * 1.25 + 0.5).floor()), font: None },
            _ => return,
        };
        let first = 1 + newlines(&self.text[..tag_start]);
        let last = first + newlines(&self.text[tag_start..close]);
        for line in first..=last {
            let entry = self.line_styles.entry(line).or_default();
            entry.size = style.size.or(entry.size);
            entry.font = style.font.or(entry.font);
        }
    }
}

/// `^xRRGGBB` for `red` and `rgb(r, g, b)` with each part at most 255.
fn tag_colour(tag: &str) -> Option<String> {
    if tag == "red" {
        return Some("^xFF0000".into());
    }
    let caps = pob_lua_pattern::matches(tag, r"^rgb%(%s*(%d+)%s*,%s*(%d+)%s*,%s*(%d+)%s*%)$")?;
    let parts: Vec<f64> = (0..3).map(|i| caps.str(i).parse::<f64>().unwrap_or(f64::MAX)).collect();
    if parts.iter().any(|p| *p > 255.0) {
        return None;
    }
    Some(format!("^x{:02X}{:02X}{:02X}", parts[0] as u8, parts[1] as u8, parts[2] as u8))
}

/// The index after the `}` closing the `{` at `open`, when it closes before `finish`.
fn matching_brace(bytes: &[u8], open: usize, finish: usize) -> Option<usize> {
    let mut depth = 1;
    let mut i = open + 1;
    while i < finish && depth > 0 {
        match bytes[i] {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    (depth == 0).then_some(i)
}

fn find_byte(bytes: &[u8], b: u8, from: usize) -> Option<usize> {
    bytes.get(from..)?.iter().position(|c| *c == b).map(|i| from + i)
}

fn newlines(s: &str) -> usize {
    s.matches('\n').count()
}
