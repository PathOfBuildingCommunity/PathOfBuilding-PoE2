//! `TreeTab:OpenImportPopup`'s link handling: official, poeskilltree.com and poeplanner.com
//! links each decode into a new spec of the version the link names.

use pob_engine::{LATEST_TREE_VERSION, TREE_VERSION_LIST};
use pob_lua_pattern::{Repl, gsub, matches};
use pob_tree::PassiveSpec;

use crate::build::state::BuildState;

const VERSION_LOOKUP: &str = "tree/([0-9]+)%.([0-9]+)%.([0-9]+)/";
const OLD_STYLE_VERSION_LOOKUP: &str = "/%?v=([0-9]+)%.([0-9]+)%.([0-9]+)%-?r?u?t?h?l?e?s?s?#";
/// Removes the `?v=x.y.z#` version part of poeskilltree.com and poeplanner.com links.
const STRIP_VERSION: &str = "/%?v=.+#";

/// Decodes `link` into a new spec titled `name`, added after the others and made active.
pub fn import_tree(build: &mut BuildState, name: &str, link: &str) -> Result<(), String> {
    if contains(link, "poeurl%.com/") {
        return Err("PoEURL links are not supported.".into());
    }
    let spec = if contains(link, "poeplanner%.com/") {
        decode_poeplanner(build, name, &gsub(link, STRIP_VERSION, Repl::Str("/"), None).0)?
    } else if contains(link, "poeskilltree%.com/") {
        let version = validate_tree_version(contains(link, "-ruthless#"), version_numbers(link, OLD_STYLE_VERSION_LOOKUP));
        decode_official(build, name, &gsub(link, STRIP_VERSION, Repl::Str("/"), None).0, &version)?
    } else {
        let version = validate_tree_version(contains(link, "tree/ruthless"), version_numbers(link, VERSION_LOOKUP));
        decode_official(build, name, link, &version)?
    };
    build.add_spec(&spec);
    Ok(())
}

/// `validateTreeVersion`: the link's `major_minor` when its `major.%02d minor` number lies
/// within the supported versions' numbers, else the latest version.
pub fn validate_tree_version(ruthless: bool, numbers: Option<(u32, u32)>) -> String {
    let suffix = if ruthless { "_ruthless" } else { "" };
    let Some((major, minor)) = numbers else { return format!("{LATEST_TREE_VERSION}{suffix}") };
    let num: f64 = format!("{major}.{minor:02}").parse().unwrap_or(f64::NAN);
    let range = version_num(TREE_VERSION_LIST[0])..=version_num(LATEST_TREE_VERSION);
    if range.contains(&num) {
        return format!("{major}_{minor}{suffix}");
    }
    format!("{LATEST_TREE_VERSION}{suffix}")
}

fn decode_official(build: &BuildState, name: &str, link: &str, version: &str) -> Result<PassiveSpec, String> {
    let mut spec = new_spec(build, version)?;
    spec.title = Some(name.to_string());
    spec.decode_url(link)?;
    Ok(spec)
}

/// The tree version is only known after decoding the link once.
fn decode_poeplanner(build: &BuildState, name: &str, link: &str) -> Result<PassiveSpec, String> {
    let version = new_spec(build, LATEST_TREE_VERSION)?.decode_poeplanner_url(link, true)?.unwrap_or_else(|| LATEST_TREE_VERSION.into());
    let mut spec = new_spec(build, &version)?;
    spec.title = Some(name.to_string());
    spec.decode_poeplanner_url(link, false)?;
    Ok(spec)
}

fn new_spec(build: &BuildState, version: &str) -> Result<PassiveSpec, String> {
    let tree = pob_engine::passive_tree(version).map_err(|e| format!("{e:#}"))?;
    Ok(PassiveSpec::new(tree, build.spec().ctx.clone()))
}

fn version_numbers(link: &str, pattern: &str) -> Option<(u32, u32)> {
    let caps = matches(link, pattern)?;
    Some((caps.str(0).parse().ok()?, caps.str(1).parse().ok()?))
}

/// `treeVersions[v].num`: "0_5" is 0.5.
fn version_num(version: &str) -> f64 {
    version.replacen('_', ".", 1).parse().unwrap_or(0.0)
}

fn contains(s: &str, pattern: &str) -> bool {
    matches(s, pattern).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_numbered_with_a_two_digit_minor() {
        assert_eq!(validate_tree_version(false, Some((0, 4))), LATEST_TREE_VERSION, "0.04 lies below 0.1");
        assert_eq!(validate_tree_version(false, Some((0, 10))), "0_10");
        assert_eq!(validate_tree_version(false, Some((0, 50))), "0_50");
        assert_eq!(validate_tree_version(false, Some((0, 51))), LATEST_TREE_VERSION);
        assert_eq!(validate_tree_version(true, None), format!("{LATEST_TREE_VERSION}_ruthless"));
    }

    #[test]
    fn link_versions_are_read_from_both_styles() {
        assert_eq!(version_numbers("https://www.pathofexile.com/passive-skill-tree/0.4.0/AAAA", VERSION_LOOKUP), Some((0, 4)));
        assert_eq!(version_numbers("https://poeskilltree.com/?v=0.3.1#AAAA", OLD_STYLE_VERSION_LOOKUP), Some((0, 3)));
        assert_eq!(gsub("https://poeplanner.com/?v=0.3#AbCd", STRIP_VERSION, Repl::Str("/"), None).0, "https://poeplanner.com/AbCd");
    }
}
