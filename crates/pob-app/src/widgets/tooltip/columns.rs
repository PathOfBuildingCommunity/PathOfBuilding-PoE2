//! The measuring half of `Tooltip.lua`, free of drawing: `AddLine`'s wrapping and blocks,
//! `GetSize`, `GetDynamicSize` and `CalculateColumns`, with text widths from a `measure`
//! callback standing in for `DrawStringWidth`.

use super::{Font, LineBackground};

pub const BORDER_WIDTH: f32 = 1.0;
pub const H_PAD: f32 = 12.0;
pub const V_PAD: f32 = 10.0;

/// `DrawStringWidth(size, font, text)`.
pub type Measure<'a> = dyn Fn(f32, Font, &str) -> f32 + 'a;

/// A line of `Tooltip.lines`: text, or a separator when `text` is `None`.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetLine {
    pub size: f32,
    pub text: Option<String>,
    pub font: Font,
    pub centered: bool,
    /// 1-based index into [`Sheet::blocks`].
    pub block: usize,
    pub separator_image: bool,
    pub background: Option<LineBackground>,
    pub clickable: bool,
    pub strike: bool,
    /// The caller's entry the line came from.
    pub entry: usize,
}

/// `Tooltip.lines` and `Tooltip.blocks` (block heights; a block is what moves to the next
/// column as a whole).
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub lines: Vec<SheetLine>,
    pub blocks: Vec<f32>,
}

/// How `AddLine` is called.
pub struct AddLine<'a> {
    pub size: f32,
    pub text: &'a str,
    pub font: Font,
    pub centered: bool,
    pub background: Option<LineBackground>,
    pub clickable: bool,
    pub strike: bool,
    pub entry: usize,
}

impl Default for Sheet {
    fn default() -> Self {
        Self { lines: Vec::new(), blocks: vec![0.0] }
    }
}

impl Sheet {
    /// `AddLine`: one line per `\n`; a line mentioning "Equipping" or "Removing" opens a new
    /// block. With `max_width` lines wrap, carrying an open `^x` colour onto the next line.
    pub fn add_line(&mut self, line: AddLine, max_width: Option<f32>, measure: &Measure) {
        let mut active: Option<String> = None;
        for source in line.text.split('\n') {
            if source.contains("Equipping") || source.contains("Removing") {
                self.blocks.push(line.size + 2.0);
            } else if let Some(last) = self.blocks.last_mut() {
                *last += line.size + 2.0;
            }
            let parts = match max_width {
                Some(width) => wrap_string(source, line.size, width - H_PAD, measure)
                    .into_iter()
                    .map(|part| {
                        let mut part = match &active {
                            Some(colour) => format!("{colour}{part}"),
                            None => part,
                        };
                        active = active_colour(&part, active.take());
                        if active.is_some() {
                            part.push_str("^7");
                        }
                        part
                    })
                    .collect(),
                None => vec![source.to_string()],
            };
            for text in parts {
                self.lines.push(SheetLine {
                    size: line.size,
                    text: Some(text),
                    font: line.font,
                    centered: line.centered,
                    block: self.blocks.len(),
                    separator_image: false,
                    background: line.background,
                    clickable: line.clickable,
                    strike: line.strike,
                    entry: line.entry,
                });
            }
        }
    }

    /// `AddSeparator`: with a header the separator is an image, and back-to-back image
    /// separators collapse.
    pub fn add_separator(&mut self, size: f32, image: bool, entry: usize) {
        let last = self.lines.last();
        if last.is_some_and(|l| l.separator_image) {
            return;
        }
        let block = last.map_or(1, |l| l.block);
        self.lines.push(SheetLine { size, text: None, font: Font::Var, centered: false, block, separator_image: image, background: None, clickable: false, strike: false, entry });
    }
}

/// `main:WrapString`: breaks after the first word that takes a line past `width`, measuring
/// in `VAR`.
pub fn wrap_string(text: &str, size: f32, width: f32, measure: &Measure) -> Vec<String> {
    let mut out = Vec::new();
    let mut line_start = 0;
    let mut search = 0;
    loop {
        let Some((s, e)) = next_whitespace(text, search) else {
            out.push(text[line_start..].to_string());
            return out;
        };
        search = e;
        if measure(size, Font::Var, &text[line_start..s]) > width {
            out.push(text[line_start..s].to_string());
            line_start = e;
        }
    }
}

/// The byte range of the next run of Lua `%s` whitespace at or after `from`.
fn next_whitespace(text: &str, from: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let start = (from..bytes.len()).find(|&i| is_lua_space(bytes[i]))?;
    let end = (start..bytes.len()).find(|&i| !is_lua_space(bytes[i])).unwrap_or(bytes.len());
    Some((start, end))
}

/// The `^xRRGGBB` colour in effect after `line`: a hex escape sets it, `^7` clears it.
fn active_colour(line: &str, mut active: Option<String>) -> Option<String> {
    let bytes = line.as_bytes();
    for (pos, _) in line.match_indices('^') {
        match bytes.get(pos + 1) {
            Some(b'x') if line.get(pos + 2..pos + 8).is_some_and(|h| h.bytes().all(|b| b.is_ascii_hexdigit())) => active = Some(line[pos..pos + 8].to_string()),
            Some(b'7') => active = None,
            _ => {}
        }
    }
    active
}

/// What sizing and column layout read besides the lines.
pub struct Options<'a> {
    pub recipe: &'a [String],
    pub min_width: Option<f32>,
    pub show_flavour_text: bool,
}

/// `GetSize`: the width of the widest line (or of the title with its recipe) and the height
/// of the lines, padded.
pub fn get_size(sheet: &Sheet, options: &Options, measure: &Measure) -> (f32, f32) {
    let lines = &sheet.lines;
    let (mut w, mut h) = (0.0f32, 0.0f32);
    for (i, line) in lines.iter().enumerate() {
        let next_is_text = lines.get(i + 1).is_some_and(|l| l.text.is_some());
        if line.text.is_some() || (i > 0 && next_is_text) {
            h += line.size + 2.0;
        }
        if let Some(text) = &line.text {
            w = w.max(measure(line.size, font_of(line, options.show_flavour_text), text));
        }
    }
    if let Some((title, text)) = recipe_title(sheet, options) {
        let font = if options.show_flavour_text { Font::Fontin } else { Font::Var };
        let mut image_x = measure(title.size, font, text) + title.size;
        let recipe_size = title.size * 3.0 / 4.0;
        for name in options.recipe {
            image_x += measure(recipe_size, font, short_oil_name(name)) + title.size * 1.25;
        }
        w = w.max(image_x);
    }
    if let Some(min) = options.min_width {
        w = w.max(min);
    }
    (w + H_PAD, h + V_PAD)
}

/// `GetDynamicSize`: the size with every column `CalculateColumns` makes for `viewport_height`.
pub fn get_dynamic_size(sheet: &Sheet, options: &Options, header_text_offset: Option<f32>, viewport_height: f32, measure: &Measure) -> (f32, f32) {
    let (mut w, h) = get_size(sheet, options, measure);
    let mut title_y_offset = 0.0;
    if let (Some(offset), Some(first)) = (header_text_offset, sheet.lines.first())
        && let Some(text) = &first.text
    {
        title_y_offset = offset;
        w = w.max(measure(first.size, first.font, text) + 50.0);
    }
    let frame = Frame { x: 0.0, y: 0.0, w, h, viewport_height };
    let layout = calculate_columns(sheet, options, title_y_offset, frame, measure);
    let extra = layout.extra_width(w);
    (w + (layout.columns.saturating_sub(1)) as f32 * extra + H_PAD, layout.max_column_height + V_PAD)
}

/// `ttX`, `ttY`, `ttW`, `ttH` and the viewport height of `CalculateColumns`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub viewport_height: f32,
}

/// A clickable line's area (`stackEntry.bounds`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// One entry of the draw stack.
#[derive(Clone, Debug, PartialEq)]
pub enum Placed {
    /// A line of [`Sheet::lines`], left-aligned at `x` or centred on it.
    Text { line: usize, x: f32, y: f32, centered: bool, bounds: Option<Bounds> },
    /// The recipe title: the first line, drawn left of its oils without decoration.
    Title { line: usize, x: f32, y: f32 },
    /// An oil's name beside the title.
    OilName { text: String, x: f32, y: f32, size: f32 },
    OilIcon { oil: usize, x: f32, y: f32, size: f32 },
    SeparatorImage { x: f32, y: f32, w: f32, h: f32 },
    /// A plain separator bar in the tooltip colour.
    Divider { x: f32, y: f32, w: f32, h: f32 },
}

impl Placed {
    fn is_text(&self) -> bool {
        matches!(self, Placed::Text { .. } | Placed::Title { .. } | Placed::OilName { .. })
    }

    pub fn x_mut(&mut self) -> &mut f32 {
        match self {
            Placed::Text { x, .. } | Placed::Title { x, .. } | Placed::OilName { x, .. } | Placed::OilIcon { x, .. } | Placed::SeparatorImage { x, .. } | Placed::Divider { x, .. } => x,
        }
    }

    pub fn bounds_mut(&mut self) -> Option<&mut Bounds> {
        match self {
            Placed::Text { bounds, .. } => bounds.as_mut(),
            _ => None,
        }
    }
}

/// `CalculateColumns`' results.
#[derive(Clone, Debug, PartialEq)]
pub struct Columns {
    pub columns: usize,
    pub max_column_height: f32,
    pub stack: Vec<Placed>,
    pub extra_column_width: f32,
}

impl Columns {
    /// The width of each column after the first: the widest of their lines, or `first`.
    pub fn extra_width(&self, first: f32) -> f32 {
        if self.columns > 1 && self.extra_column_width > 0.0 { self.extra_column_width } else { first }
    }

    pub fn total_width(&self, first: f32) -> f32 {
        first + self.columns.saturating_sub(1) as f32 * self.extra_width(first)
    }
}

/// `CalculateColumns`: places every line, starting a new column when a block would cross
/// the bottom of the tooltip or of the viewport, then narrows the extra columns to their
/// widest line.
pub fn calculate_columns(sheet: &Sheet, options: &Options, title_y_offset: f32, frame: Frame, measure: &Measure) -> Columns {
    let top = frame.y + 2.0 * BORDER_WIDTH;
    let limit = frame.y + frame.h.min(frame.viewport_height);
    let mut y = top + title_y_offset;
    let mut x = frame.x;
    let mut columns = 1usize;
    let mut current_block = 1usize;
    let mut extra = 0.0f32;
    let mut max_height = 0.0f32;
    let mut stack = Vec::new();
    let lines = &sheet.lines;
    for (i, line) in lines.iter().enumerate() {
        let font = font_of(line, options.show_flavour_text);
        let handled = i == 0 && !options.recipe.is_empty() && line.text.is_some();
        if handled && let Some(text) = &line.text {
            y = place_recipe_title(&mut stack, line, text, font, options, frame, y, measure);
        }
        match &line.text {
            Some(text) if !handled => {
                if current_block != line.block && sheet.blocks[line.block - 1] + y > limit {
                    y = top;
                    x = frame.x + frame.w * columns as f32;
                    columns += 1;
                }
                current_block = line.block;
                let line_x = if line.centered { x + frame.w / 2.0 } else { x + H_PAD / 2.0 };
                let bounds = line.clickable.then_some(Bounds { x: x + H_PAD / 2.0, y, w: frame.w - H_PAD, h: line.size + 2.0 });
                stack.push(Placed::Text { line: i, x: line_x, y, centered: line.centered, bounds });
                y += line.size + 2.0;
                if columns > 1 {
                    extra = extra.max(measure(line.size, font, text) + H_PAD);
                }
            }
            _ if line.separator_image && options.show_flavour_text => {
                if current_block != line.block && y + line.size > limit {
                    y = top;
                    x = frame.x + frame.w * columns as f32;
                    columns += 1;
                }
                current_block = line.block;
                stack.push(Placed::SeparatorImage { x: x + H_PAD / 2.0, y, w: frame.w - H_PAD, h: line.size });
                y += line.size;
            }
            _ if i > 0 && lines.get(i + 1).is_some_and(|l| l.text.is_some()) => {
                stack.push(Placed::Divider { x, y: y - 1.0 + line.size / 2.0, w: frame.w - BORDER_WIDTH, h: 2.0 });
                y += line.size + 2.0;
            }
            _ => {}
        }
        max_height = max_height.max(y - frame.y + 2.0 * BORDER_WIDTH);
    }
    if columns > 1 && extra > 0.0 {
        narrow_extra_columns(&mut stack, frame, extra);
    }
    Columns { columns, max_column_height: max_height, stack, extra_column_width: extra }
}

/// The recipe title: the first line and each oil's short name and icon, centred together.
/// Returns the y of the next line.
#[allow(clippy::too_many_arguments)]
fn place_recipe_title(stack: &mut Vec<Placed>, line: &SheetLine, text: &str, font: Font, options: &Options, frame: Frame, y: f32, measure: &Measure) -> f32 {
    const PADDING: f32 = 4.0;
    let title_size = line.size;
    let recipe_size = (title_size * 3.0 / 4.0).floor();
    let title_width = measure(title_size, font, text);
    let oils: Vec<(&str, f32)> = options.recipe.iter().map(|name| short_oil_name(name)).map(|short| (short, measure(recipe_size, font, short))).collect();
    let total = title_width + oils.iter().map(|(_, w)| w + title_size + PADDING).sum::<f32>();
    let mut cur_x = frame.x + frame.w / 2.0 - total / 2.0;
    stack.push(Placed::Title { line: 0, x: cur_x, y });
    cur_x += title_width + H_PAD / 2.0;
    let mut max_oil_height = 0.0f32;
    for (oil, (short, width)) in oils.into_iter().enumerate() {
        let text = if options.show_flavour_text { format!("^xF8E6CA{short}") } else { short.to_string() };
        stack.push(Placed::OilName { text, x: cur_x, y: y + (title_size - recipe_size) / 2.0, size: recipe_size });
        cur_x += width;
        stack.push(Placed::OilIcon { oil, x: cur_x, y, size: title_size });
        cur_x += title_size + PADDING;
        max_oil_height = max_oil_height.max(recipe_size).max(title_size);
    }
    y + title_size.max(max_oil_height) + 2.0
}

/// Moves the entries of the second and later columns onto columns `extra` wide.
fn narrow_extra_columns(stack: &mut [Placed], frame: Frame, extra: f32) {
    for placed in stack {
        let is_text = placed.is_text();
        let orig_x = *placed.x_mut();
        let column = ((orig_x - frame.x) / frame.w).floor() as i32 + 1;
        if column <= 1 {
            continue;
        }
        let old_base = frame.x + frame.w * (column - 1) as f32;
        let new_base = frame.x + frame.w + extra * (column - 2) as f32;
        let centered = matches!(placed, Placed::Text { centered: true, .. });
        *placed.x_mut() = if centered { new_base + extra / 2.0 } else { orig_x - old_base + new_base };
        if let Some(bounds) = placed.bounds_mut() {
            bounds.x = bounds.x - old_base + new_base;
            bounds.w = extra - H_PAD;
        }
        if is_text {
            continue;
        }
        match placed {
            Placed::SeparatorImage { w, .. } => *w = extra - H_PAD,
            Placed::Divider { w, .. } => *w = extra - BORDER_WIDTH,
            _ => {}
        }
    }
}

/// The recipe title line, when the tooltip has a recipe and its first line is text.
fn recipe_title<'a>(sheet: &'a Sheet, options: &Options) -> Option<(&'a SheetLine, &'a str)> {
    if options.recipe.is_empty() {
        return None;
    }
    let first = sheet.lines.first()?;
    Some((first, first.text.as_deref()?))
}

/// Without flavour text every line is drawn in `VAR`.
pub fn font_of(line: &SheetLine, show_flavour_text: bool) -> Font {
    if show_flavour_text { line.font } else { Font::Var }
}

/// "GoldenOil" -> "Golden".
fn short_oil_name(name: &str) -> &str {
    match name.strip_suffix("Oil") {
        Some(short) if name.len() > 3 => short,
        _ => name,
    }
}

fn is_lua_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}
