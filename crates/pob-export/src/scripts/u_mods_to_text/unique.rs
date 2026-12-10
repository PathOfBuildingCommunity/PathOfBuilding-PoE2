//! One `Export/Uniques/<type>.lua` template, rewritten unique by unique.

use std::collections::{BTreeMap, HashMap};

use anyhow::Result;
use pob_lua_pattern as pat;

use super::{ItemBase, UniqueMod};
use crate::context::Ctx;
use crate::dat::{Row, Value};
use crate::lua_util::{num, tonumber};
use crate::scripts::bases::granted_skill;
use crate::scripts::lua_error;
use crate::statdesc::{StatRange, StatSet};

/// Mod tags shown as `{tags:...}` on amulet and ring lines.
const CATALYST_TAGS: &[&str] =
    &["attack", "speed", "life", "mana", "caster", "attribute", "physical", "fire", "cold", "lightning", "chaos", "defences", "minion"];

pub(super) struct Exporter<'a> {
    pub ctx: &'a Ctx,
    pub item_bases: &'a HashMap<String, ItemBase>,
    pub unique_mods: &'a HashMap<String, UniqueMod>,
    pub veiled_mods: &'a HashMap<String, UniqueMod>,
}

/// What has been collected for the unique being read.
struct Unique<'a> {
    lines: Vec<String>,
    implicit_lines: Vec<String>,
    granted_skill_lines: Vec<String>,
    /// Explicit mod lines by stat order; order 0 holds literal lines that are not mod ids.
    stat_order: BTreeMap<i64, Vec<String>>,
    post_mod_lines: Vec<String>,
    /// Variant-tagged replacements for base implicit lines; `variant_keys` maps both the mod id
    /// and the stripped base line to the same list.
    variant_lists: Vec<Vec<String>>,
    variant_keys: HashMap<String, usize>,
    mod_lines: usize,
    source_implicit_lines: Option<f64>,
    header_line_count: Option<usize>,
    base: Option<&'a ItemBase>,
    base_req_level: f64,
    include_base_implicits: bool,
    unique_req_level: f64,
}

impl Unique<'_> {
    fn new(header_line_count: Option<usize>) -> Self {
        Self {
            lines: Vec::new(),
            implicit_lines: Vec::new(),
            granted_skill_lines: Vec::new(),
            stat_order: BTreeMap::new(),
            post_mod_lines: Vec::new(),
            variant_lists: Vec::new(),
            variant_keys: HashMap::new(),
            mod_lines: 0,
            source_implicit_lines: None,
            header_line_count,
            base: None,
            base_req_level: 0.0,
            include_base_implicits: true,
            unique_req_level: 0.0,
        }
    }

    fn in_source_implicits(&self) -> bool {
        self.source_implicit_lines.is_some_and(|n| n > 0.0)
    }
}

impl<'a> Exporter<'a> {
    pub fn export(&self, name: &str) -> Result<()> {
        let use_catalyst_tags = name == "amulet" || name == "ring" || name == "jewel";
        let mut out = String::new();
        let mut unique = Unique::new(None);
        for line in self.ctx.ws.read_lines(&format!("Export/Uniques/{name}.lua"))? {
            if line.contains("]],") {
                let Some(base) = unique.base else {
                    return lua_error(format!("Missing base type while exporting {name}.lua"));
                };
                self.finish(&mut unique, base, use_catalyst_tags, &line);
                write_lines(&mut out, &unique.lines);
                unique = Unique::new(Some(0));
                continue;
            }
            let spec = pat::matches(&line, "^([%a ]+): (.+)$");
            match spec {
                Some(c) if !unique.in_source_implicits() => match c.str(0).as_ref() {
                    "Requires Level" => {}
                    "Base Implicits" => unique.include_base_implicits = c.str(1) != "false",
                    "Implicits" => unique.source_implicit_lines = tonumber(&c.str(1)),
                    _ => unique.lines.push(line),
                },
                _ => {
                    self.body_line(&mut unique, &line, use_catalyst_tags)?;
                    if let Some(n) = unique.source_implicit_lines.filter(|n| *n > 0.0) {
                        unique.source_implicit_lines = Some(n - 1.0);
                    }
                }
            }
        }
        write_lines(&mut out, &unique.lines);
        self.ctx.ws.write_text(&format!("Data/Uniques/{name}.lua"), &out)
    }

    /// Assembles the finished unique: level requirement, implicits, sorted mods and the closing line.
    fn finish(&self, unique: &mut Unique<'a>, base: &ItemBase, use_catalyst_tags: bool, closing: &str) {
        if unique.unique_req_level > unique.base_req_level {
            unique.lines.push(format!("Requires Level {}", num(unique.unique_req_level)));
        }
        let mut base_implicits = Vec::new();
        let mut implicits = Vec::new();
        if let Some(implicit) = base.implicit.as_deref().filter(|_| unique.include_base_implicits) {
            for (i, base_line) in implicit.split('\n').filter(|l| !l.is_empty()).enumerate() {
                let replacement = unique.variant_keys.get(&strip_line_tags(base_line)).map(|&v| unique.variant_lists[v].clone());
                let lines = replacement.unwrap_or_else(|| {
                    let tags = base.implicit_mod_types.get(i).map(Vec::as_slice).unwrap_or_default();
                    let prefix = if use_catalyst_tags { catalyst_tag_prefix(tags) } else { String::new() };
                    vec![format!("{prefix}{base_line}")]
                });
                for line in lines {
                    if is_granted_skill_line(&line) { implicits.push(line) } else { base_implicits.push(line) }
                }
            }
        }
        implicits.append(&mut unique.granted_skill_lines);
        implicits.append(&mut base_implicits);
        implicits.append(&mut unique.implicit_lines);
        if !implicits.is_empty() {
            unique.lines.push(format!("Implicits: {}", implicits.len()));
            unique.lines.append(&mut implicits);
        }
        for lines in std::mem::take(&mut unique.stat_order).into_values() {
            unique.lines.extend(lines);
        }
        unique.lines.append(&mut unique.post_mod_lines);
        unique.lines.push(closing.to_string());
    }

    /// A line that is not a `Name: value` header: a mod id, a granted skill, or literal text.
    fn body_line(&self, unique: &mut Unique<'a>, line: &str, use_catalyst_tags: bool) -> Result<()> {
        let tag = |pattern: &str| pat::matches(line, pattern).map(|c| c.str(0).into_owned());
        let version = tag("({version:[%d,]+})");
        let variant = tag("({variant:[%d,]+})");
        let group = tag("({group:[%d,]+})");
        let fractured = tag("({fractured})").unwrap_or_default();
        let stripped = strip_line_tags(line);
        let parsed = pat::matches(&stripped, "^([%a%d_]+)([%[%]-,%d]*)$").map(|c| (c.str(0).into_owned(), c.str(1).into_owned()));
        let mod_name = parsed.as_ref().map(|(n, _)| n.as_str());
        let unique_mod = unique.base.and(mod_name).and_then(|n| self.unique_mods.get(n).or_else(|| self.veiled_mods.get(n)));
        let raw_mod = unique.base.and(mod_name).and_then(|n| self.ctx.dat("Mods").get_row_str("Id", n));
        let mod_level = raw_mod.map(|m| m.num("Level")).or_else(|| unique_mod.and_then(|m| m.level));
        if let Some(level) = mod_level {
            unique.unique_req_level = f64::max(unique.unique_req_level, (level * 0.8).floor());
        }
        let granted_skill_line = raw_mod
            .and_then(|m| self.ctx.dat("ModGrantedSkills").get_row("Mod", &Value::Row(m)))
            .map(|g| granted_skill(self.ctx, g.row("SkillGem").expect("granted skill gem")).1);
        let is_source_implicit = unique.in_source_implicits();
        let mut prefix = [version.as_deref(), variant.as_deref(), group.as_deref()].into_iter().flatten().collect::<String>();

        if let Some(unique_mod) = unique_mod {
            let (mod_name, legacy) = parsed.as_ref().expect("mod id parsed");
            unique.mod_lines += 1;
            if unique_mod.unscalable {
                prefix.push_str("{unscalable}");
            }
            if use_catalyst_tags {
                let Some(tags) = &unique_mod.mod_tags else { return lua_error("bad argument #1 to 'ipairs' (table expected, got nil)") };
                prefix.push_str(&catalyst_tag_prefix(tags));
            }
            prefix.push_str(&fractured);
            for tag in unique_mod.mod_tags.iter().flatten() {
                if tag == "unveiled_mod" {
                    prefix.push_str("{desecrated}");
                }
            }
            let legacy_lines = if legacy.is_empty() { None } else { Some(self.describe_legacy(raw_mod, legacy)?) };
            let has_variant = version.is_some() || variant.is_some();
            for (i, line) in legacy_lines.as_ref().unwrap_or(&unique_mod.lines).iter().enumerate() {
                let Some(order) = unique_mod.stat_order.get(i) else {
                    return lua_error("bad argument #1 to 'floor' (number expected, got nil)");
                };
                let mut variant_list = if has_variant { unique.variant_keys.get(mod_name).copied() } else { None };
                if has_variant && variant_list.is_none() {
                    variant_list = link_variant_implicit(unique, mod_name, line);
                }
                let text = format!("{prefix}{line}");
                if let Some(v) = variant_list {
                    unique.variant_lists[v].push(text);
                } else if is_source_implicit {
                    if is_granted_skill_line(line) { unique.granted_skill_lines.push(text) } else { unique.implicit_lines.push(text) }
                } else {
                    unique.stat_order.entry(order.floor() as i64).or_default().push(text);
                }
            }
            if let Some(granted) = granted_skill_line {
                unique.granted_skill_lines.push(format!("{prefix}{granted}"));
            }
            return Ok(());
        }
        if let Some(granted) = granted_skill_line {
            unique.mod_lines += 1;
            unique.granted_skill_lines.push(format!("{prefix}{granted}"));
            return Ok(());
        }
        self.literal_line(unique, line, is_source_implicit);
        Ok(())
    }

    /// A line that is neither a known mod nor a granted skill: header text, a base name,
    /// a literal mod or a line after the mods (e.g. "Mirrored").
    fn literal_line(&self, unique: &mut Unique<'a>, line: &str, is_source_implicit: bool) {
        if unique.mod_lines > 0 {
            unique.post_mod_lines.push(line.to_string());
            return;
        }
        if is_source_implicit {
            if is_granted_skill_line(line) {
                unique.granted_skill_lines.push(line.to_string());
            } else {
                unique.implicit_lines.push(line.to_string());
            }
            return;
        }
        if pat::find(line, "^Requires:? Level", 1, false).is_some() {
            return;
        }
        let stripped = strip_line_tags(line);
        if unique.base.is_some() && !self.item_bases.contains_key(&stripped) {
            unique.stat_order.entry(0).or_default().push(line.to_string());
            return;
        }
        unique.lines.push(line.to_string());
        if line.contains("[[") {
            unique.header_line_count = Some(0);
            unique.base = None;
            return;
        }
        let Some(count) = unique.header_line_count.as_mut() else { return };
        *count += 1;
        if *count <= 1 {
            return;
        }
        let Some(parsed) = self.item_bases.get(&stripped) else { return };
        unique.base = unique.base.or(Some(parsed));
        if let Some(level) = parsed.req_level {
            unique.base_req_level = f64::max(unique.base_req_level, level);
        }
    }

    /// Describes a mod with overridden `[min,max]` ranges, one per stat slot.
    fn describe_legacy(&self, raw_mod: Option<Row<'_>>, legacy: &str) -> Result<Vec<String>> {
        let mut values = Vec::new();
        for range in pat::gmatch(legacy, "%b[]") {
            let range = range.str(0);
            let Some(c) = pat::matches(&range, "%[([%d%-]+),([%d%-]+)%]") else {
                return lua_error("bad argument #1 to 'tonumber' (value expected)");
            };
            let (Some(min), Some(max)) = (tonumber(&c.str(0)), tonumber(&c.str(1))) else {
                return lua_error(format!("malformed range {range}"));
            };
            values.push(StatRange::new(min, max));
        }
        let Some(raw_mod) = raw_mod else { return lua_error("attempt to index local 'mod' (a nil value)") };
        let mut stats = StatSet::new();
        for i in 1..=6 {
            let Some(stat) = raw_mod.row(&format!("Stat{i}")) else { continue };
            if let Some(v) = values.get(i - 1) {
                stats.insert(stat.str("Id"), v.clone());
            }
        }
        Ok(self.ctx.stats.borrow().describe_stats(&mut stats).lines)
    }
}

/// A variant-tagged mod line that rewords a base implicit replaces that implicit;
/// returns the shared replacement list once the base line is found.
fn link_variant_implicit(unique: &mut Unique<'_>, mod_name: &str, line: &str) -> Option<usize> {
    let implicit = unique.base?.implicit.as_deref()?;
    let wanted = strip_line_tags(line);
    let base_line = implicit.split('\n').filter(|l| !l.is_empty()).find(|l| strip_line_tags(l) == wanted)?;
    let v = unique.variant_lists.len();
    unique.variant_lists.push(Vec::new());
    unique.variant_keys.insert(mod_name.to_string(), v);
    unique.variant_keys.insert(strip_line_tags(base_line), v);
    Some(v)
}

fn catalyst_tag_prefix(mod_tags: &[String]) -> String {
    let tags: Vec<&str> = mod_tags.iter().map(String::as_str).filter(|t| CATALYST_TAGS.contains(t)).collect();
    if tags.is_empty() { String::new() } else { format!("{{tags:{}}}", tags.join(",")) }
}

fn write_lines(out: &mut String, lines: &[String]) {
    for line in lines {
        out.push_str(line);
        out.push('\n');
    }
}

fn is_granted_skill_line(line: &str) -> bool {
    strip_line_tags(line).starts_with("Grants Skill")
}

fn strip_line_tags(line: &str) -> String {
    pat::replace(line, "{[^}]+}", "")
}
