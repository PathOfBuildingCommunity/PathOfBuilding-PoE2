//! The `IMMUNE` form: "immune to X", "cannot be X", "immunity to X and Y".

use pob_core::Value;
use pob_lua_pattern as lp;

use crate::lua::{cat, combine_to_upper, list};
use crate::parser::{LuaResult, Shape, table_field_or};
use crate::tables::Tables;

/// Wordings that match the form without granting an immunity.
const EFFECT_BLACKLIST: &[&str] = &["used manually"];

/// Turns the remaining text into one or two `<Effect>Immune` flags. Effects are
/// expected to be one or two words each; anything longer is likely not an immunity.
pub(crate) fn parse_immune(t: &Tables, s: &mut Shape, line: &mut String) -> Result<(), LuaResult> {
    let effect_line = lp::replace(line, "%s+$", "").to_ascii_lowercase();
    let num_words = word_count(&effect_line);
    let multi_effect = lp::find(&effect_line, " and ", 1, false).is_some();
    let reject = || Err((list![], Some(line.clone())));
    if multi_effect {
        if num_words > 3 {
            let (pre, post) = split_and(&effect_line);
            if word_count(&pre) > 2 || word_count(&post) > 2 {
                return reject();
            }
        }
    } else if !(1..=2).contains(&num_words) || EFFECT_BLACKLIST.contains(&effect_line.as_str()) {
        return reject();
    }

    let ty = table_field_or(&s.value, "type", Value::from("FLAG"));
    let value = table_field_or(&s.value, "value", Value::Bool(true));
    if multi_effect {
        let (pre, post) = split_and(&effect_line);
        let first = effect_name(t, &pre);
        let second = effect_name(t, &post);
        s.name = list![cat!(first, "Immune"), cat!(second, "Immune")];
        s.ty = list![ty.clone(), ty];
        s.value = list![value.clone(), value];
    } else {
        s.name = cat!(effect_name(t, &effect_line), "Immune");
        s.ty = ty;
        s.value = value;
    }
    line.clear();
    Ok(())
}

fn word_count(s: &str) -> usize {
    lp::gsub(s, "%S+", lp::Repl::Str(""), None).1
}

/// `effectLine:match("^(.-) and (.*)")`.
fn split_and(s: &str) -> (String, String) {
    let caps = lp::matches(s, "^(.-) and (.*)").expect("checked for \" and \"");
    (caps.str(0).into_owned(), caps.str(1).into_owned())
}

/// `combineToUpper(statusToEffectMap[status:lower()] or status)`.
fn effect_name(t: &Tables, status: &str) -> Value {
    let mapped = t
        .status_to_effect
        .get(&status.to_ascii_lowercase())
        .and_then(|e| e.as_static())
        .cloned();
    combine_to_upper(mapped.unwrap_or_else(|| Value::from(status)), Value::Nil)
}
