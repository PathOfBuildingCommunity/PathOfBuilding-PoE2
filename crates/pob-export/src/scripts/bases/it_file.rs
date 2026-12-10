//! Tags and maximum quality inherited through the `.it` item templates' `extends` chains.

use pob_lua_pattern as pat;

use crate::context::Ctx;
use crate::dat::table::utf16_to_utf8;
use crate::lua_util::non_empty_lines;

/// The root template every chain ends at.
const ROOT: &str = "nothing";

pub(super) enum Quality {
    /// The chain reached the root without a `max_quality` line.
    Zero,
    /// The raw text after `max_quality = `.
    Text(String),
}

/// `getBaseItemTags`; `None` when the template was not extracted.
pub(super) fn tags(ctx: &Ctx, base_type: &str) -> Option<Vec<String>> {
    if base_type == ROOT {
        return Some(Vec::new());
    }
    let text = template_text(ctx, base_type)?;
    let mut tags = Vec::new();
    for line in non_empty_lines(&text) {
        if let Some(c) = pat::matches(line, "extends \"(.+)\"") {
            tags.extend(self::tags(ctx, &c.str(0)).unwrap_or_default());
        } else if line.contains("remove_tag") {
            let target = pat::matches(line, "remove_tag = \"(.+)\"").map(|c| c.str(0).into_owned());
            remove_tag(&mut tags, target.as_deref());
        } else if line.contains("tag")
            && let Some(c) = pat::matches(line, "tag = \"(.+)\"")
        {
            tags.push(c.str(0).into_owned());
        }
    }
    Some(tags)
}

/// `getMaximumQuality`; `None` when a template is missing or its `max_quality` line is malformed.
pub(super) fn max_quality(ctx: &Ctx, base_type: &str) -> Option<Quality> {
    if base_type == ROOT {
        return Some(Quality::Zero);
    }
    let text = template_text(ctx, base_type)?;
    let mut inherited = None;
    for line in non_empty_lines(&text) {
        if let Some(c) = pat::matches(line, "extends \"(.+)\"") {
            inherited = max_quality(ctx, &c.str(0));
        } else if line.contains("max_quality") {
            return pat::matches(line, "max_quality = (.+)").map(|c| Quality::Text(c.str(0).into_owned()));
        }
    }
    inherited
}

fn template_text(ctx: &Ctx, base_type: &str) -> Option<String> {
    ctx.get_file(&format!("{base_type}.it")).map(|bytes| utf16_to_utf8(&bytes, 0))
}

/// `table.remove(tags, isValueInTable(tags, tag))`: a tag that is not present
/// removes the last one instead, as `table.remove(t, nil)` does.
fn remove_tag(tags: &mut Vec<String>, tag: Option<&str>) {
    match tag.and_then(|t| tags.iter().position(|x| x == t)) {
        Some(i) => {
            tags.remove(i);
        }
        None => {
            tags.pop();
        }
    }
}
