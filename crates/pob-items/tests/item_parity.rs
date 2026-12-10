//! Items parsed by the Rust port must match `new("Item"):Item(raw)` in the Lua oracle:
//! names, bases, every mod line with its mods, item data, requirements, mod lists and
//! `BuildRaw` output, for every unique (and each of its variants), the unique and rare
//! databases, and generated normal/magic/rare items.

#![recursion_limit = "256"]

mod common;

use common::{Flat, LuaModParser, Rng, boot, diff, lua_summary, rust_summary};
use pob_core::Value;
use pob_items::tools::apply_range;
use pob_items::{Item, ItemContext, UniqueDb};
use pob_oracle::Oracle;

const SHOWN_DIFFS: usize = 8;
const SHOWN_ITEMS: usize = 15;

/// Collects mismatching items and fails with a readable report.
#[derive(Default)]
struct Report {
    checked: usize,
    failures: Vec<String>,
}

impl Report {
    fn compare(&mut self, label: &str, lua: Result<Flat, String>, rust: &Flat) {
        self.checked += 1;
        let lua = match lua {
            Ok(l) => l,
            Err(e) => {
                self.failures.push(format!("{label}: Lua error {e}"));
                return;
            }
        };
        let d = diff(&lua, rust, SHOWN_DIFFS);
        if !d.is_empty() {
            self.failures.push(format!("{label}\n{}", d.join("\n")));
        }
    }

    fn finish(self, what: &str) {
        eprintln!(
            "{what}: {} checked, {} mismatched",
            self.checked,
            self.failures.len()
        );
        if self.failures.is_empty() {
            return;
        }
        let shown: Vec<&String> = self.failures.iter().take(SHOWN_ITEMS).collect();
        panic!(
            "{what}: {} of {} mismatched\n{}",
            self.failures.len(),
            self.checked,
            shown
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}

fn set_global(oracle: &Oracle, name: &str, value: &str) {
    oracle.lua().globals().set(name, value).unwrap();
}

#[test]
fn unique_db_matches_lua() {
    let oracle = boot();
    let parser = LuaModParser::new(&oracle);
    let parse = |line: &str| parser.parse(line);
    let ctx = ItemContext::new(&parse);
    let mut db = UniqueDb::load(&ctx);
    let lua_names: Vec<String> = serde_json::from_value(
        oracle.eval_json("local out = {} for name in pairs(main.uniqueDB.list) do out[#out + 1] = name end table.sort(out) return out").unwrap(),
    )
    .unwrap();
    let mut rust_names: Vec<String> = db.list.keys().cloned().collect();
    rust_names.sort();
    assert_eq!(lua_names, rust_names, "unique DB names");

    let mut report = Report::default();
    let mut lines = Report::default();
    let ctx_db = ctx.with_db(None);
    for name in &rust_names {
        let item = db.list.get_mut(name).unwrap();
        set_global(&oracle, "__name", name);
        lines.compare(
            name,
            lua_formatted_lines(&oracle),
            &formatted_lines(item, &ctx_db),
        );
        let lua = lua_summary(&oracle, "main.uniqueDB.list[__name]");
        let rust = rust_summary(item, &ctx_db);
        report.compare(name, lua, &rust);
    }
    lines.finish("formatModLine");
    report.finish("unique DB");
}

const FORMAT_CASES: [(bool, bool); 3] = [(false, false), (true, false), (false, true)];

/// `itemLib.formatModLine` of every displayed line of `main.uniqueDB.list[__name]`.
fn lua_formatted_lines(oracle: &Oracle) -> Result<Flat, String> {
    let json = oracle
        .eval_json(
            r#"local item, out = main.uniqueDB.list[__name], {}
            for _, section in ipairs({ "enchantModLines", "runeModLines", "implicitModLines", "explicitModLines" }) do
                for _, line in ipairs(item[section]) do
                    for _, case in ipairs({ { false, false }, { true, false }, { false, true } }) do
                        out[#out + 1] = itemLib.formatModLine(line, case[1], case[2]) or "nil"
                    end
                end
            end
            return out"#,
        )
        .map_err(|e| e.to_string())?;
    let list: Vec<String> = serde_json::from_value(json).unwrap_or_default();
    Ok(list
        .into_iter()
        .enumerate()
        .map(|(i, l)| (format!("{i:04}"), l))
        .collect())
}

fn formatted_lines(item: &Item, ctx: &ItemContext) -> Flat {
    let sections = [
        &item.enchant_mod_lines,
        &item.rune_mod_lines,
        &item.implicit_mod_lines,
        &item.explicit_mod_lines,
    ];
    let lines = sections.into_iter().flatten().flat_map(|line| {
        FORMAT_CASES.map(|(db_mode, skip)| {
            pob_items::tools::format_mod_line(ctx, line, db_mode, skip)
                .unwrap_or_else(|| "nil".into())
        })
    });
    lines
        .enumerate()
        .map(|(i, l)| (format!("{i:04}"), l))
        .collect()
}

#[test]
fn apply_range_matches_lua() {
    let oracle = boot();
    let parser = LuaModParser::new(&oracle);
    let parse = |line: &str| parser.parse(line);
    let ctx = ItemContext::new(&parse);
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let mut report = Report::default();
    let mut cases = Vec::new();
    for kind in ["Item", "Jewel", "Runes", "Exclusive"] {
        let Some(mods) = pob_data::global()
            .item_mods
            .get(kind)
            .and_then(Value::as_table)
        else {
            continue;
        };
        for m in mods.map.values() {
            for line in m.as_table().map(|t| t.seq.clone()).unwrap_or_default() {
                let line = line.to_lua_string();
                let range = [0.0, 1.0, 0.5, rng.unit()][rng.below(4)];
                let scalar = [None, Some(1.0), Some(1.5), Some(0.75 + rng.unit())][rng.below(4)];
                let base_scalar = [None, Some(1.0), Some(1.2)][rng.below(3)];
                cases.push((line, range, scalar, base_scalar));
            }
        }
    }
    let apply: pob_oracle::mlua::Function = oracle
        .lua()
        .load("return itemLib.applyRange")
        .eval()
        .unwrap();
    for (line, range, scalar, base_scalar) in &cases {
        let lua: Result<String, _> = apply.call((line.as_str(), *range, *scalar, *base_scalar));
        let rust = apply_range(&ctx, line, *range, *scalar, *base_scalar);
        let label = format!("applyRange({line:?}, {range}, {scalar:?}, {base_scalar:?})");
        let flat = |s: String| Flat::from([(String::new(), s)]);
        report.compare(
            &label,
            lua.map(flat).map_err(|e| e.to_string()),
            &flat(rust),
        );
    }
    report.finish("applyRange");
}

/// One selection change applied before `BuildAndParseRaw`.
enum Step {
    Variant(i64),
    Alt(usize, i64),
    Base(i64),
    Version(i64),
    Group(i64, i64),
}

impl Step {
    fn lua(&self) -> String {
        match self {
            Step::Variant(v) => format!("__item.variant = {v}"),
            Step::Alt(i, v) => format!(
                "__item.variantAlt{} = {v}",
                if *i == 0 {
                    String::new()
                } else {
                    (i + 1).to_string()
                }
            ),
            Step::Base(b) => format!("__item.selectedBase = {b}"),
            Step::Version(v) => format!("__item.selectedVersion = {v}"),
            Step::Group(g, o) => format!(
                "__item.variantGroupSelections = __item.variantGroupSelections or {{}} __item.variantGroupSelections[{g}] = {o}"
            ),
        }
    }

    fn apply(&self, item: &mut Item) {
        match *self {
            Step::Variant(v) => item.variant = Some(v),
            Step::Alt(i, v) => item.variant_alt[i] = Some(v),
            Step::Base(b) => item.selected_base = Some(b),
            Step::Version(v) => item.selected_version = Some(v),
            Step::Group(g, o) => {
                item.variant_group_selections.insert(g, o);
            }
        }
    }

    fn label(&self) -> String {
        match self {
            Step::Variant(v) => format!("variant {v}"),
            Step::Alt(i, v) => format!("alt{} {v}", i + 1),
            Step::Base(b) => format!("base {b}"),
            Step::Version(v) => format!("version {v}"),
            Step::Group(g, o) => format!("group {g}={o}"),
        }
    }
}

fn selection_steps(item: &Item) -> Vec<Step> {
    let mut steps = Vec::new();
    let variants = item.variant_list.as_ref().map_or(0, Vec::len) as i64;
    if item.has_variant_groups() {
        for &group in item.variant_groups.keys() {
            steps.extend(
                item.get_variant_group_options(group, false)
                    .into_iter()
                    .map(|o| Step::Group(group, o)),
            );
        }
    } else {
        steps.extend((1..=variants).map(Step::Variant));
    }
    for i in 0..5 {
        if item.has_alt_variant[i] {
            steps.extend((1..=variants).map(|v| Step::Alt(i, v)));
        }
    }
    steps.extend((1..=item.version_list.as_ref().map_or(0, Vec::len) as i64).map(Step::Version));
    steps.extend((1..=item.base_list.as_ref().map_or(0, Vec::len) as i64).map(Step::Base));
    steps
}

#[test]
fn uniques_and_variants_match_lua() {
    let oracle = boot();
    let parser = LuaModParser::new(&oracle);
    let parse = |line: &str| parser.parse(line);
    let base_ctx = ItemContext::new(&parse);
    let db = UniqueDb::load(&base_ctx);
    let ctx = base_ctx.with_db(Some(&db));
    let mut report = Report::default();
    for (kind, list) in &pob_data::global().uniques {
        for (index, raw) in list.iter().enumerate() {
            set_global(&oracle, "__raw", raw);
            oracle.exec("__item = new(\"Item\"):Item(__raw)").unwrap();
            let mut item = Item::new(&ctx, raw, None, false);
            let label = format!("{kind}[{}] {}", index + 1, item.name);
            report.compare(
                &label,
                lua_summary(&oracle, "__item"),
                &rust_summary(&mut item, &ctx),
            );
            for step in selection_steps(&item) {
                oracle
                    .exec(&format!("{} __item:BuildAndParseRaw()", step.lua()))
                    .unwrap();
                step.apply(&mut item);
                item.build_and_parse_raw(&ctx);
                report.compare(
                    &format!("{label} / {}", step.label()),
                    lua_summary(&oracle, "__item"),
                    &rust_summary(&mut item, &ctx),
                );
            }
        }
    }
    report.finish("uniques");
}

#[test]
fn rare_db_matches_lua() {
    let oracle = boot();
    let parser = LuaModParser::new(&oracle);
    let parse = |line: &str| parser.parse(line);
    let base_ctx = ItemContext::new(&parse);
    let db = UniqueDb::load(&base_ctx);
    let ctx = base_ctx.with_db(Some(&db));
    let rares = &pob_data::global().rares;
    let mut report = Report::default();
    let mut index = 0;
    for raw in rares.as_table().map(|t| t.seq.clone()).unwrap_or_default() {
        index += 1;
        let raw = raw.to_lua_string();
        let mut item = Item::new(&ctx, &raw, Some("RARE"), true);
        let Some(base) = item.base else { continue };
        if item.crafted {
            if item.implicit_mod_lines.is_empty() {
                for (i, line) in base
                    .implicit
                    .as_deref()
                    .unwrap_or("")
                    .split('\n')
                    .filter(|l| !l.is_empty())
                    .enumerate()
                {
                    let tags = base.implicit_mod_types.idx(i + 1);
                    let mut mod_line = pob_items::ModLine::new(line);
                    mod_line.mod_tags = tags
                        .as_table()
                        .map(|t| t.seq.iter().map(Value::to_lua_string).collect())
                        .unwrap_or_default();
                    item.implicit_mod_lines.push(mod_line);
                }
            }
            item.craft(&ctx);
        }
        set_global(&oracle, "__name", &item.name);
        report.compare(
            &format!("rare {index} {}", item.name),
            lua_summary(&oracle, "main.rareDB.list[__name]"),
            &rust_summary(&mut item, &ctx),
        );
    }
    report.finish("rare DB");
}

#[test]
fn generated_items_match_lua() {
    let oracle = boot();
    let parser = LuaModParser::new(&oracle);
    let parse = |line: &str| parser.parse(line);
    let base_ctx = ItemContext::new(&parse);
    let db = UniqueDb::load(&base_ctx);
    let ctx = base_ctx.with_db(Some(&db));
    let data = pob_data::global();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut report = Report::default();
    for base in data.item_bases.values() {
        if base.hidden {
            continue;
        }
        for rarity in ["NORMAL", "MAGIC", "RARE"] {
            let raw = generate_item(&mut rng, base, rarity);
            set_global(&oracle, "__raw", &raw);
            let lua = match oracle.exec("__item = new(\"Item\"):Item(__raw)") {
                Ok(()) => lua_summary(&oracle, "__item"),
                Err(e) => Err(e.to_string()),
            };
            let mut item = Item::new(&ctx, &raw, None, false);
            report.compare(
                &format!("{rarity} {}\n{raw}", base.id),
                lua,
                &rust_summary(&mut item, &ctx),
            );
        }
    }
    report.finish("generated items");
}

/// Game-format item text with base implicits and random affixes of the base's mod pool
/// (`data.itemMods.Item`), rolled within their ranges.
fn generate_item(rng: &mut Rng, base: &pob_data::ItemBase, rarity: &str) -> String {
    let data = pob_data::global();
    let mut lines = vec![
        format!("Item Class: {}", base.item_type),
        format!("Rarity: {}", title_case(rarity)),
    ];
    if rarity == "RARE" {
        lines.push("Doom Crest".into());
    }
    lines.push(base.name.clone());
    if rng.below(2) == 0 {
        lines.push(format!("Quality: +{}%", rng.below(21)));
    }
    lines.push(format!("Item Level: {}", 1 + rng.below(82)));
    let implicits: Vec<String> = base
        .implicit
        .as_deref()
        .unwrap_or("")
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| roll(rng, l))
        .collect();
    let affix_count = match rarity {
        "NORMAL" => 0,
        "MAGIC" => 1 + rng.below(2),
        _ => 3 + rng.below(4),
    };
    let pool: Vec<&Value> = data
        .item_mods
        .get("Item")
        .and_then(Value::as_table)
        .map(|t| t.map.values().filter(|m| spawns_on(m, base)).collect())
        .unwrap_or_default();
    let mut explicits = Vec::new();
    let mut groups = Vec::new();
    for _ in 0..affix_count {
        if pool.is_empty() {
            break;
        }
        let m = pool[rng.below(pool.len())];
        let group = m.get("group").to_lua_string();
        if groups.contains(&group) {
            continue;
        }
        groups.push(group);
        for line in m.as_table().map(|t| t.seq.clone()).unwrap_or_default() {
            explicits.push(roll(rng, &line.to_lua_string()));
        }
    }
    if !implicits.is_empty() {
        lines.push("--------".into());
        lines.extend(implicits.into_iter().map(|l| format!("{l} (implicit)")));
    }
    if !explicits.is_empty() {
        lines.push("--------".into());
        lines.extend(explicits);
    }
    if rng.below(10) == 0 {
        lines.push("--------".into());
        lines.push("Corrupted".into());
    }
    lines.join("\n")
}

fn spawns_on(m: &Value, base: &pob_data::ItemBase) -> bool {
    let keys = m.get("weightKey").as_table();
    let vals = m.get("weightVal").as_table();
    let (Some(keys), Some(vals)) = (keys, vals) else {
        return false;
    };
    for (key, val) in keys.seq.iter().zip(&vals.seq) {
        let key = key.to_lua_string();
        if base.tags.contains(&key) || key == "default" {
            return val.as_num().unwrap_or(0.0) > 0.0;
        }
    }
    false
}

/// Replaces each `(a-b)` with a value in range, keeping decimals when the bounds have them.
fn roll(rng: &mut Rng, line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find('(') {
        let Some(len) = rest[start..].find(')') else {
            break;
        };
        let inner = &rest[start + 1..start + len];
        let bounds = inner
            .rsplit_once('-')
            .and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?)));
        out.push_str(&rest[..start]);
        match bounds {
            Some((a, b)) => {
                let v = a + (b - a) * rng.unit();
                if inner.contains('.') {
                    out.push_str(&format!("{:.1}", v));
                } else {
                    out.push_str(&format!("{}", v.round()));
                }
            }
            None => out.push_str(&rest[start..=start + len]),
        }
        rest = &rest[start + len + 1..];
    }
    out.push_str(rest);
    out
}

fn title_case(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let mut chars = lower.chars();
    chars
        .next()
        .map(|c| c.to_ascii_uppercase().to_string() + chars.as_str())
        .unwrap_or_default()
}
