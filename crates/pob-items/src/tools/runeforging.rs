//! `itemLib.addRuneforgingBaseVariants`: runeforged bases as base variants of a unique.

use pob_core::Value;
use pob_data::ItemBase;

use super::get_runeforged_prefix;
use crate::context::ItemContext;
use crate::item::{IdSet, Item, ModLine};

struct BaseChoice {
    name: String,
    base: &'static ItemBase,
    variant_name: String,
}

/// Adds the database's runeforging choices to a unique, keeping legacy bases and
/// unique implicits. Choice 1 is always the original item.
pub fn add_runeforging_base_variants(ctx: &ItemContext, item: &mut Item) {
    let data = pob_data::global();
    let Some(base) = item.base else { return };
    if item.rarity != "UNIQUE" || item.base_list.as_ref().is_some_and(|l| !l.is_empty()) {
        return;
    }
    let base_name = item.base_name.clone().unwrap_or_default();
    let mut bases = vec![BaseChoice {
        name: base_name.clone(),
        base,
        variant_name: "Regular Base".into(),
    }];
    let mut seen = vec![base.id.clone()];
    let mut craft_bases: Vec<&'static ItemBase> = Vec::new();
    for craft in data
        .runeforging_crafts
        .get(&base_name)
        .into_iter()
        .flatten()
    {
        if let Some(b) = data.item_bases.get(&craft.base_type_id)
            && !seen.contains(&b.id)
        {
            seen.push(b.id.clone());
            craft_bases.push(b);
        }
    }
    for b in &craft_bases {
        let mut variant_name =
            get_runeforged_prefix(&b.name).map_or_else(|| b.name.clone(), str::to_string);
        let same_name: Vec<&ItemBase> = craft_bases
            .iter()
            .copied()
            .filter(|o| o.name == b.name)
            .collect();
        if same_name.len() > 1 {
            variant_name = format!(
                "{variant_name}: {}",
                data.item_base_distinction(b, &same_name)
            );
        }
        bases.push(BaseChoice {
            name: b.name.clone(),
            base: b,
            variant_name,
        });
    }
    if bases.len() == 1 {
        return;
    }
    add_base_mappings(item, &bases);
    add_implicits(item, &bases);
    item.selected_base = Some(1);
    item.build_and_parse_raw(ctx);
}

fn add_base_mappings(item: &mut Item, bases: &[BaseChoice]) {
    // Older records can omit the current variant's base tag and rely on the header;
    // make that fallback explicit so switching back from a crafted base is stable.
    let current = item.base_name.clone().unwrap_or_default();
    let versioned = item.uses_versioned_or_grouped_variants();
    let current_has_variants = item
        .base_line(&current)
        .is_some_and(|l| l.variant_list.is_some());
    if let (Some(variants), false, true) =
        (item.variant_list.clone(), versioned, current_has_variants)
    {
        for variant_id in 1..=variants.len() as i64 {
            let has_base = item.base_lines.iter().any(|(_, l)| {
                l.variant_list
                    .as_ref()
                    .is_none_or(|v| v.contains(&variant_id))
            });
            if !has_base
                && let Some(list) = item
                    .base_line_mut(&current)
                    .and_then(|l| l.variant_list.as_mut())
            {
                list.insert(variant_id);
            }
        }
    }
    for (_, line) in item.base_lines.iter_mut() {
        line.base_variant_list = Some(IdSet::from([1]));
    }
    item.base_list = Some(bases.iter().map(|b| b.variant_name.clone()).collect());
    item.base_type_ids = Some(
        bases
            .iter()
            .enumerate()
            .map(|(i, b)| (i as i64 + 1, b.base.id.clone()))
            .collect(),
    );
    for (i, b) in bases.iter().enumerate().skip(1) {
        // Same-named crafts share one base line; parsing resolves them from their implicits.
        if item.base_line(&b.name).is_none() {
            item.base_lines.push((
                b.name.clone(),
                ModLine {
                    line: b.name.clone(),
                    base_variant_list: Some(IdSet::new()),
                    ..Default::default()
                },
            ));
        }
        let line = item.base_line_mut(&b.name).expect("base line");
        line.base_variant_list
            .get_or_insert_with(IdSet::new)
            .insert(i as i64 + 1);
    }
}

fn add_implicits(item: &mut Item, bases: &[BaseChoice]) {
    let lines = |b: &ItemBase| -> Vec<String> {
        b.implicit
            .as_deref()
            .unwrap_or("")
            .split('\n')
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect()
    };
    let original = lines(item.base.expect("item base"));
    let existing: Vec<String> = item
        .implicit_mod_lines
        .iter()
        .map(|l| l.line.clone())
        .collect();
    // Only the original lines are updated below, not the crafted implicits appended here.
    let original_count = item.implicit_mod_lines.len();
    for (index, choice) in bases.iter().enumerate().skip(1) {
        let base_id = index as i64 + 1;
        let craft = lines(choice.base);
        for (i, line) in craft.iter().enumerate() {
            // Only new base implicits are added; unique overrides stay intact.
            if original.contains(line) || existing.contains(line) {
                continue;
            }
            let tags = choice.base.implicit_mod_types.idx(i + 1);
            item.implicit_mod_lines.push(ModLine {
                line: line.clone(),
                range: Some(1.0),
                mod_tags: tags
                    .as_table()
                    .map(|t| t.seq.iter().map(Value::to_lua_string).collect())
                    .unwrap_or_default(),
                base_variant_list: Some(IdSet::from([base_id])),
                ..Default::default()
            });
        }
        // Original base implicits apply only to choices that still include them.
        for mod_line in item.implicit_mod_lines.iter_mut().take(original_count) {
            if original.contains(&mod_line.line) {
                let list = mod_line
                    .base_variant_list
                    .get_or_insert_with(|| IdSet::from([1]));
                if craft.contains(&mod_line.line) {
                    list.insert(base_id);
                } else {
                    list.remove(&base_id);
                }
            }
        }
    }
}
