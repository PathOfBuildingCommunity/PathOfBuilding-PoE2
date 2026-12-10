//! `itemLib.formatModLine`: the coloured display text of a mod line.

use super::{apply_range, is_zero_value_line};
use crate::color;
use crate::context::ItemContext;
use crate::item::ModLine;

/// `itemLib.formatModLine(modLine, dbMode, skipUnsupported)`. Returns `None` for
/// lines that resolve to a zero value, which are hidden.
pub fn format_mod_line(
    ctx: &ItemContext,
    mod_line: &ModLine,
    db_mode: bool,
    skip_unsupported: bool,
) -> Option<String> {
    let value_scalar = match mod_line.display_value_scalar {
        Some(display) => Some(mod_line.value_scalar.unwrap_or(1.0) * display),
        None => mod_line.value_scalar,
    };
    let mut line =
        if !db_mode && (mod_line.range.is_some() || mod_line.display_value_scalar.is_some()) {
            let range = mod_line
                .range
                .unwrap_or(ctx.settings.default_item_affix_quality);
            apply_range(
                ctx,
                &mod_line.line,
                range,
                value_scalar,
                mod_line.corrupted_range,
            )
        } else {
            mod_line.line.clone()
        };
    if is_zero_value_line(&line) {
        return None;
    }
    if mod_line.disabled {
        return Some(format!("{}{line}", color::DISABLED));
    }
    let color_code = match &mod_line.extra {
        Some(extra) if !skip_unsupported => {
            if ctx.settings.not_supported_mod_tooltips {
                line.push_str(&ctx.settings.not_supported_tooltip_text);
            }
            if ctx.settings.dev_mode_alt {
                line = format!("{line}   ^1'{extra}'");
            }
            color::UNSUPPORTED
        }
        _ if mod_line.fractured => color::FRACTURED,
        _ if mod_line.crafted => color::CRAFTED,
        _ if mod_line.enchant => color::ENCHANTED,
        _ if mod_line.mutated => color::MUTATED,
        _ if mod_line.custom && !mod_line.desecrated => color::CUSTOM,
        _ => color::MAGIC,
    };
    Some(format!("{color_code}{line}"))
}
