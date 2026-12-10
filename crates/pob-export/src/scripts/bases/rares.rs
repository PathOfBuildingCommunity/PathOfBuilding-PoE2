//! `Rares.txt` directives: rare item templates built on the bases exported earlier in the run.

use anyhow::Result;
use pob_core::Value as LV;
use pob_lua_pattern as pat;

use super::Bases;
use crate::lua_util::fmt;
use crate::scripts::lua_error;

/// Item classes whose `%s` hand placeholder reads "One Hand" or "Two Hand".
const ONE_HANDED: &[&str] = &["One Hand", "Claw", "Dagger", "Sceptre", "Wand"];
const TWO_HANDED: &[&str] = &["Two Hand", "Staff", "Talisman"];

/// `#baseGroup name, [ mods ]`.
pub(super) fn base_group(bases: &mut Bases, args: &str) -> Result<()> {
    let Some(c) = pat::matches(args, "^([^%)]+), %[ ([^%)]+)%]") else {
        return lua_error("table index is nil");
    };
    bases.group_mods.insert(c.str(0).into_owned(), c.str(1).into_owned());
    Ok(())
}

/// `#setBestBase class, subType[, name], [ mods ]`: a template on the best base of that class and sub type.
pub(super) fn set_best_base(bases: &Bases, args: &str, out: &mut String) -> Result<()> {
    let (class, sub_type, name_override, values) = if let Some(c) = pat::matches(args, "^([^,]+), ([^,]+), ([^,]+), %[([^%]]+)%]") {
        (c.str(0).into_owned(), c.str(1).into_owned(), Some(c.str(2).into_owned()), c.str(3).into_owned())
    } else if let Some(c) = pat::matches(args, "^([^%)]+), ([^%)]+), %[ ([^%)]+)%]") {
        (c.str(0).into_owned(), c.str(1).into_owned(), None, c.str(2).into_owned())
    } else {
        return lua_error("attempt to concatenate local 'baseSubType' (a nil value)");
    };
    let item_name = name_override.unwrap_or_else(|| format!("{sub_type} {class}"));
    let Some((base, _)) = bases.best.get(&class).and_then(|b| b.get(&sub_type)) else {
        return lua_error("attempt to index a nil value");
    };
    out.push_str("[[\n");
    push_line(out, &item_name);
    push_line(out, base);
    // A blank mod list falls back to the group's mods, but the original reads the blank list again.
    let fallback = (values == " " && bases.group_mods.contains_key(&item_name)).then_some(values.as_str());
    write_mods(out, &values, fallback);
    Ok(())
}

/// `#setBase baseName[, nameFormat], [ mods ]`: a template on a named base.
pub(super) fn set_base(bases: &Bases, args: &str, out: &mut String) -> Result<()> {
    let (base_name, name_format, values) = if let Some(c) = pat::matches(args, "^([^,]+), ([^,]+), %[([^%]]+)%]") {
        (c.str(0).into_owned(), Some(c.str(1).into_owned()), c.str(2).into_owned())
    } else if let Some(c) = pat::matches(args, "([^,]+), %[([^%]]+)%]") {
        (c.str(0).into_owned(), None, c.str(1).into_owned())
    } else {
        return lua_error("bad argument #1 to 'unpack' (table expected, got nil)");
    };
    let Some((class, sub_type)) = bases.all.get(&base_name) else {
        eprintln!("Missing base");
        eprintln!("{base_name}");
        return Ok(());
    };
    out.push_str("[[\n");
    let group = match (&name_format, sub_type) {
        (Some(format), _) => {
            push_line(out, &fmt(format, &[LV::Str(class.clone())]).replace("One Hand", "1H").replace("Two Hand", "2H"));
            let hand = if ONE_HANDED.iter().any(|h| class.contains(h)) {
                "One Hand"
            } else if TWO_HANDED.iter().any(|h| class.contains(h)) {
                "Two Hand"
            } else {
                ""
            };
            fmt(format, &[LV::Str(hand.into())])
        }
        (None, Some(sub_type)) => {
            let group = format!("{sub_type} {class}");
            push_line(out, &group);
            group
        }
        (None, None) => {
            push_line(out, class);
            class.clone()
        }
    };
    push_line(out, &base_name);
    write_mods(out, &values, if values == " " { bases.group_mods.get(&group).map(String::as_str) } else { None });
    Ok(())
}

/// The `Crafted` marker, then one line per comma-separated mod and the closing `]],`.
fn write_mods(out: &mut String, values: &str, fallback: Option<&str>) {
    if !values.contains("Crafted: true") {
        out.push_str("Crafted: true\n");
    }
    let mods = if values != " " { Some(values) } else { fallback };
    for line in mods.into_iter().flat_map(|m| m.split(',')).filter(|l| !l.is_empty()) {
        push_line(out, line.strip_prefix(' ').unwrap_or(line));
    }
    out.push_str("]],");
}

fn push_line(out: &mut String, line: &str) {
    out.push_str(line);
    out.push('\n');
}
