//! SimpleGraphic's bitmap fonts (`r_font.cpp`): a `<name>.tgf` glyph table per height and
//! a `<name>.<height>.tga` atlas each, for the faces egui has no counterpart of (bold).
//! Measuring and drawing follow `StringWidthInternal` and `DrawTextLine`: the closest
//! atlas height scaled to the asked one, glyph advances rounded up to whole pixels.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, pos2};

use super::tooltip::art;
use crate::format::color_runs;

/// A SimpleGraphic font face that is drawn from its atlases.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    /// `"VAR BOLD"`.
    VarBold,
}

impl Face {
    fn file_name(self) -> &'static str {
        match self {
            Face::VarBold => "Liberation Sans Bold",
        }
    }
}

/// `DrawStringWidth(height, face, text)`; `None` when the face's files are missing.
pub fn width(face: Face, height: f32, text: &str) -> Option<f32> {
    Some(font(face)?.width(height, text))
}

/// `DrawString` of one line, left-aligned at `pos`; returns the drawn extent, or `None` when
/// the face's files are missing.
pub fn draw(painter: &Painter, face: Face, pos: Pos2, height: f32, text: &str) -> Option<Rect> {
    let font = font(face)?;
    let level = font.level(height);
    let path = pob_data::paths::font_dir().join(format!("{}.{}.tga", face.file_name(), level.height));
    let (texture, [tex_w, tex_h]) = art::tga(painter.ctx(), &path)?;
    let mut mesh = Mesh::with_texture(texture);
    let y = pos.y.floor();
    let end = font.place(height, text, pos.x.round(), |glyph, x, w, color| {
        let uv = Rect::from_min_max(
            pos2(glyph.x as f32 / tex_w as f32, glyph.y as f32 / tex_h as f32),
            pos2((glyph.x + glyph.width) as f32 / tex_w as f32, (glyph.y + level.height) as f32 / tex_h as f32),
        );
        mesh.add_rect_with_uv(Rect::from_min_max(pos2(x, y), pos2(x + w, y + height)), uv, color);
    });
    painter.add(Shape::mesh(mesh));
    Some(Rect::from_min_max(pos2(pos.x, y), pos2(end, y + height)))
}

/// A parsed `.tgf`: its heights, smallest first, and the height each text height uses.
#[derive(Debug)]
pub struct BitmapFont {
    levels: Vec<Level>,
    /// `fontHeightMap`: the level index for each text height up to the largest.
    height_map: Vec<usize>,
}

#[derive(Debug)]
struct Level {
    height: u32,
    /// By character code; `GLYPH` lines past the 128th are ignored.
    glyphs: Vec<Glyph>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Glyph {
    x: u32,
    y: u32,
    width: u32,
    sp_left: i32,
    sp_right: i32,
}

impl Glyph {
    fn advance(self) -> f32 {
        (self.width as i32 + self.sp_left + self.sp_right) as f32
    }
}

const MAX_GLYPHS: usize = 128;

impl BitmapFont {
    pub fn parse(tgf: &str) -> Option<Self> {
        let mut levels: Vec<Level> = Vec::new();
        for line in tgf.lines() {
            if let Some(height) = line.strip_prefix("HEIGHT ").and_then(|rest| rest.split(';').next()).and_then(|h| h.trim().parse().ok()) {
                levels.push(Level { height, glyphs: Vec::new() });
                continue;
            }
            let Some(level) = levels.last_mut() else { continue };
            if let Some(glyph) = parse_glyph(line)
                && level.glyphs.len() < MAX_GLYPHS
            {
                level.glyphs.push(glyph);
            }
        }
        let max_height = levels.iter().map(|l| l.height).max()? as usize;
        let mut height_map = vec![0; max_height + 1];
        for (i, level) in levels.iter().enumerate() {
            let gh = level.height as usize;
            height_map[gh..].fill(i);
            if i > 0 {
                let below = levels[i - 1].height as usize;
                let lim = (gh - below - 1) / 2;
                for b in 0..lim {
                    height_map[gh - b - 1] = i;
                }
            }
        }
        Some(Self { levels, height_map })
    }

    /// `StringWidthInternal`: colour escapes take no room, a tab is four spaces.
    pub fn width(&self, height: f32, text: &str) -> f32 {
        self.place(height, text, 0.0, |_, _, _, _| {})
    }

    /// `FindFontHeight`.
    fn level(&self, height: f32) -> &Level {
        let index = match height as i32 {
            h if h < 0 => 0,
            h => self.height_map.get(h as usize).copied().unwrap_or(self.levels.len() - 1),
        };
        &self.levels[index]
    }

    /// Walks the glyphs of `text` from `x`, calling `quad(glyph, left, width, colour)` for each
    /// visible one; returns the end position.
    fn place(&self, height: f32, text: &str, mut x: f32, mut quad: impl FnMut(Glyph, f32, f32, Color32)) -> f32 {
        let level = self.level(height);
        let scale = (height as i32) as f32 / level.height as f32;
        for (color, run) in color_runs(text, Color32::WHITE) {
            for ch in run.chars() {
                if ch == '\t' {
                    x += level.glyph(' ').advance() * 4.0 * scale;
                    continue;
                }
                let glyph = level.glyph(ch);
                x += glyph.sp_left as f32 * scale;
                if glyph.width > 0 {
                    let w = glyph.width as f32 * scale;
                    quad(glyph, x, w, color);
                    x += w;
                }
                x += glyph.sp_right as f32 * scale;
                x = x.ceil();
            }
        }
        x
    }
}

impl Level {
    /// The glyph of `ch`; characters past the table draw as `?` (SimpleGraphic draws their
    /// code point in a smaller face).
    fn glyph(&self, ch: char) -> Glyph {
        let code = if (ch as usize) < self.glyphs.len() { ch as usize } else { '?' as usize };
        self.glyphs.get(code).copied().unwrap_or_default()
    }
}

/// `GLYPH x y w spLeft spRight;`.
fn parse_glyph(line: &str) -> Option<Glyph> {
    let body = line.strip_prefix("GLYPH")?.split(';').next()?;
    let parts: Vec<i64> = body.split_whitespace().map(str::parse).collect::<Result<_, _>>().ok()?;
    let [x, y, width, sp_left, sp_right] = parts[..] else { return None };
    Some(Glyph { x: u32::try_from(x).ok()?, y: u32::try_from(y).ok()?, width: u32::try_from(width).ok()?, sp_left: sp_left as i32, sp_right: sp_right as i32 })
}

fn font(face: Face) -> Option<Arc<BitmapFont>> {
    static FONTS: OnceLock<Mutex<HashMap<Face, Option<Arc<BitmapFont>>>>> = OnceLock::new();
    let mut fonts = FONTS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    fonts.entry(face).or_insert_with(|| load(&pob_data::paths::font_dir().join(format!("{}.tgf", face.file_name())))).clone()
}

fn load(path: &Path) -> Option<Arc<BitmapFont>> {
    let text = std::fs::read_to_string(path).ok()?;
    BitmapFont::parse(&text).map(Arc::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tgf(heights: &[u32]) -> String {
        let mut out = String::new();
        for h in heights {
            out.push_str(&format!("HEIGHT {h};\n"));
            for code in 0..130 {
                // Each glyph `code % 7` wide with one pixel either side; the space 3 wide.
                let width = if code == 32 { 3 } else { code % 7 };
                out.push_str(&format!("GLYPH {} 0 {width} 1 1;\t// {code}\n", code * 8));
            }
        }
        out
    }

    #[test]
    fn heights_map_to_the_closest_atlas() {
        let font = BitmapFont::parse(&tgf(&[10, 12, 14, 16, 20, 24])).unwrap();
        let level = |h: f32| font.level(h).height;
        assert_eq!([level(0.0), level(10.0), level(11.0), level(12.0), level(13.0)], [10, 10, 10, 12, 12]);
        // Between 16 and 20 the top (20 - 16 - 1) / 2 = 1 height rounds up.
        assert_eq!([level(17.0), level(18.0), level(19.0), level(20.0)], [16, 16, 20, 20]);
        assert_eq!([level(30.0), level(-3.0)], [24, 10]);
        assert_eq!(font.levels[0].glyphs.len(), MAX_GLYPHS, "glyphs past 128 are ignored");
    }

    #[test]
    fn width_scales_and_rounds_each_glyph() {
        let font = BitmapFont::parse(&tgf(&[10, 20])).unwrap();
        // 'A' (65) is 2 wide, 'B' (66) 3 wide, each with 1 + 1 spacing.
        assert_eq!(font.width(10.0, "AB"), 4.0 + 5.0);
        // At 15 the 10 atlas scales by 1.5: ceil(6) then ceil(6 + 7.5).
        assert_eq!(font.width(15.0, "AB"), 14.0);
        assert_eq!(font.width(10.0, "^1A^xFF0000B"), 9.0, "escapes take no room");
        assert_eq!(font.width(10.0, "\t"), 20.0, "a tab is four spaces");
        assert_eq!(font.width(10.0, "\u{e9}"), font.width(10.0, "?"));
    }

    #[test]
    fn placement_colours_by_escape() {
        let font = BitmapFont::parse(&tgf(&[10])).unwrap();
        let mut quads = Vec::new();
        font.place(10.0, "A^1B", 0.0, |glyph, x, w, color| quads.push((glyph.x, x, w, color)));
        assert_eq!(quads, [(65 * 8, 1.0, 2.0, Color32::WHITE), (66 * 8, 5.0, 3.0, crate::format::escape_color(b'1'))]);
    }

    #[test]
    fn liberation_sans_bold_loads() {
        let font = font(Face::VarBold).expect("Liberation Sans Bold.tgf");
        assert!(font.levels.iter().any(|l| l.height == 14));
        assert!(width(Face::VarBold, 14.0, "Bold") > Some(20.0));
    }
}
