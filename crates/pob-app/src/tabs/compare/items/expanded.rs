//! The expanded item description of the Items view (`CompareTab:DrawItemExpanded`): the
//! item's key numbers and its mod lines, marked against the other build's item.

use std::collections::HashMap;

use eframe::egui::{self, Color32, FontId, Ui};
use pob_core::Value;
use pob_core::lua_format::lua_format;
use pob_items::{Item, ItemContext, ModLine};

use pob_trade::helpers::{mod_line_template, mod_line_value};
use crate::format::{ColorCode, colored_job};
use crate::tabs::items::rarity_code;

const LABEL: &str = "^x7F7F7F";
const LINE_HEIGHT: f32 = 16.0;
const FONT_SIZE: f32 = 14.0;

/// A mod line by its template: the line and its value.
pub type ModMap = HashMap<String, (String, Option<f64>)>;

pub enum Line {
    Text { size: f32, text: String },
    Gap(f32),
}

/// `buildModMap`: the item's shown mod lines keyed by template.
pub fn mod_map(ctx: &ItemContext, item: Option<&Item>) -> ModMap {
    let Some(item) = item else { return ModMap::new() };
    shown_mod_lines(ctx, item)
        .flatten()
        .map(|(line, _)| (mod_line_template(&line.line), (line.line.clone(), mod_line_value(&line.line, false))))
        .collect()
}

/// `DrawItemExpanded`'s lines. `other` marks lines missing from (+), higher than (>) or
/// lower than (<) the other build's item.
pub fn item_lines(ctx: &ItemContext, item: Option<&Item>, other: Option<&ModMap>, level: f64) -> Vec<Line> {
    let Some(item) = item else { return vec![text("^8(empty)")] };
    let mut lines = vec![Line::Text { size: 16.0, text: format!("{}{}", rarity_code(&item.rarity), item.name) }];
    let details_start = lines.len();
    if let Some(base) = item.base {
        if base.weapon.is_some() {
            weapon_lines(&mut lines, item);
        } else if base.armour.is_some() {
            armour_lines(&mut lines, item, level);
        } else if base.flask.is_some() {
            flask_lines(&mut lines, item);
        }
        let quality = item.quality.unwrap_or(0.0);
        if quality > 0.0 && base.weapon.is_none() && base.armour.is_none() && base.flask.is_none() {
            lines.push(stat("Quality: ", "+%d%%", quality));
        }
    }
    if lines.len() > details_start {
        lines.push(Line::Gap(2.0));
    }
    for section in shown_mod_lines(ctx, item) {
        let before = lines.len();
        for (line, formatted) in section {
            lines.push(text(&marked(line, formatted, other)));
        }
        if lines.len() > before {
            lines.push(Line::Gap(2.0));
        }
    }
    let negative = ColorCode::Negative.escape();
    for (flag, label) in [(item.corrupted, "Corrupted"), (item.mirrored, "Mirrored")] {
        if flag {
            lines.push(text(&format!("{negative}{label}")));
        }
    }
    lines
}

/// The enchant, implicit and explicit lines of the item's variant that display, with their
/// display text, per section.
fn shown_mod_lines<'a>(ctx: &'a ItemContext, item: &'a Item) -> impl Iterator<Item = impl Iterator<Item = (&'a ModLine, String)>> {
    [&item.enchant_mod_lines, &item.implicit_mod_lines, &item.explicit_mod_lines].into_iter().map(move |section| {
        section
            .iter()
            .filter(|line| item.check_mod_line_variant(line))
            .filter_map(|line| pob_items::tools::format_mod_line(ctx, line, false, false).map(|formatted| (line, formatted)))
    })
}

fn marked(line: &ModLine, formatted: String, other: Option<&ModMap>) -> String {
    let Some(other) = other else { return formatted };
    let Some((other_line, other_value)) = other.get(&mod_line_template(&line.line)) else {
        return format!("{}+ {formatted}", ColorCode::Positive.escape());
    };
    if *other_line == line.line {
        return formatted;
    }
    match (mod_line_value(&line.line, false), other_value) {
        (Some(mine), Some(theirs)) if mine > *theirs => format!("{}> {formatted}", ColorCode::Positive.escape()),
        (Some(mine), Some(theirs)) if mine < *theirs => format!("{}< {formatted}", ColorCode::Negative.escape()),
        _ => formatted,
    }
}

fn weapon_lines(lines: &mut Vec<Line>, item: &Item) {
    let Some(data) = item.weapon_data.as_ref().and_then(|w| w.get(&1)) else { return };
    let num = |key: &str| data.get(key).and_then(Value::as_num);
    for (key, label) in [("PhysicalDPS", "Phys DPS: "), ("ElementalDPS", "Ele DPS: "), ("ChaosDPS", "Chaos DPS: "), ("TotalDPS", "Total DPS: ")] {
        if let Some(value) = num(key) {
            lines.push(stat(label, "%.1f", value));
        }
    }
    lines.push(stat("Crit: ", "%.2f%%", num("CritChance").unwrap_or(0.0)));
    lines.push(stat("APS: ", "%.2f", num("AttackRate").unwrap_or(0.0)));
}

fn armour_lines(lines: &mut Vec<Line>, item: &Item, level: f64) {
    let Some(data) = &item.armour_data else { return };
    for (key, label) in [("Armour", "Armour: "), ("Evasion", "Evasion: "), ("EnergyShield", "ES: "), ("Ward", "Runic Ward: ")] {
        let value = item.get_armour_data_value(key, Some(level));
        if value > 0.0 {
            lines.push(stat(label, "%d", value));
        }
    }
    if let Some(block) = data.get("BlockChance").and_then(Value::as_num).filter(|b| *b > 0.0) {
        lines.push(stat("Block: ", "%d%%", block));
    }
}

fn flask_lines(lines: &mut Vec<Line>, item: &Item) {
    let Some(data) = &item.flask_data else { return };
    let num = |key: &str| data.get(key).and_then(Value::as_num);
    let duration = num("duration");
    let magic = ColorCode::Magic.escape();
    for (key, label) in [("lifeTotal", "Life: "), ("manaTotal", "Mana: ")] {
        if let Some(total) = num(key) {
            let amount = lua_format(&format!("{LABEL}{label}{magic}%d {LABEL}(%.1fs)"), &[Value::Num(total), Value::Num(duration.unwrap_or(0.0))]).unwrap_or_default();
            lines.push(text(&amount));
        }
    }
    if num("lifeTotal").is_none() && num("manaTotal").is_none()
        && let Some(duration) = duration
    {
        lines.push(stat("Duration: ", "%.2fs", duration));
    }
    if let (Some(used), Some(max)) = (num("chargesUsed"), num("chargesMax")) {
        let charges = lua_format(&format!("{LABEL}Charges: {magic}%d/%d"), &[Value::Num(used), Value::Num(max)]).unwrap_or_default();
        lines.push(text(&charges));
    }
    for line in &item.buff_mod_lines {
        let color = if line.extra.is_some() { ColorCode::Unsupported } else { ColorCode::Magic };
        lines.push(text(&format!("{}{}", color.escape(), line.line)));
    }
}

/// Paints the lines top-down; returns their height.
pub fn show(ui: &mut Ui, lines: &[Line]) -> f32 {
    let top = ui.cursor().min.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    for line in lines {
        match line {
            Line::Gap(height) => ui.add_space(*height),
            Line::Text { size, text } => {
                let job = colored_job(text, FontId::proportional(*size), Color32::WHITE);
                let height = if *size > FONT_SIZE { 18.0 } else { LINE_HEIGHT };
                ui.add_sized([ui.available_width(), height], egui::Label::new(job).wrap_mode(egui::TextWrapMode::Truncate));
            }
        }
    }
    ui.cursor().min.y - top
}

fn stat(label: &str, format: &str, value: f64) -> Line {
    let value = lua_format(format, &[Value::Num(value)]).unwrap_or_default();
    text(&format!("{LABEL}{label}{}{value}", ColorCode::Magic.escape()))
}

fn text(text: &str) -> Line {
    Line::Text { size: FONT_SIZE, text: text.to_string() }
}
