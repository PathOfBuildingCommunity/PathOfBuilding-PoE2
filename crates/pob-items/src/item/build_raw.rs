//! `BuildRaw`: the item in PoB's own text format, which `parse_raw` reads back.

use pob_core::Value;
use pob_core::common::round_to;

use super::parse::spec::CATALYST_NAMES;
use super::{IdSet, Item, ModLine};
use crate::context::ItemContext;
use crate::lua::{match1, tostr};
use crate::tools::{Range, apply_range};

fn id_spec(ids: &IdSet) -> String {
    ids.iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn affix_line(kind: &str, affix: &super::Affix) -> String {
    let range = match &affix.range {
        Some(Range::Multi(list)) => format!(
            "{{range:{}}}",
            list.iter().map(|r| tostr(*r)).collect::<Vec<_>>().join(",")
        ),
        Some(Range::Single(r)) => format!("{{range:{}}}", tostr(round_to(*r, 3))),
        None => String::new(),
    };
    format!(
        "{kind}: {}{range}{}",
        if affix.fractured { "{fractured}" } else { "" },
        affix.mod_id
    )
}

impl Item {
    pub fn build_raw(&mut self, ctx: &ItemContext) -> String {
        let data = pob_data::global();
        let mut out: Vec<String> = Vec::new();
        let versioned = self.uses_versioned_or_grouped_variants();
        if !self.rune_mod_lines.is_empty() {
            self.apply_socketed_rune_display_scalars();
        }
        out.push(format!("Rarity: {}", self.rarity));
        let base_name = self.base_name.clone().unwrap_or_default();
        match &self.title {
            Some(title) => {
                out.push(title.clone());
                out.push(base_name.clone());
            }
            None => out.push(format!(
                "{}{base_name}{}",
                self.name_prefix, self.name_suffix
            )),
        }
        // Items with base variants re-resolve from their tagged implicits instead.
        if let Some(base) = self.base
            && self.base_list.is_none()
            && data
                .item_bases_by_name
                .get(&base_name)
                .is_some_and(|l| l.len() > 1)
        {
            out.push(format!("Base Type Id: {}", base.id));
        }
        if let Some(limit) = self.charm_limit {
            out.push(format!("Charm Slots: {}", tostr(limit)));
        }
        if let Some(spirit) = self.spirit_value {
            out.push(format!("Spirit: {}", tostr(spirit)));
        }
        if let Some(armour) = &self.armour_data {
            for (key, label) in [
                ("Armour", "Armour"),
                ("Evasion", "Evasion"),
                ("EnergyShield", "Energy Shield"),
                ("Ward", "Runic Ward"),
            ] {
                if let Some(v) = armour.get(key).and_then(Value::as_num).filter(|v| *v > 0.0) {
                    out.push(format!("{label}: {}", tostr(v)));
                }
            }
        }
        if let Some(id) = &self.unique_id {
            out.push(format!("Unique ID: {id}"));
        }
        if let Some(league) = &self.league {
            out.push(format!("League: {league}"));
        }
        if self.unreleased {
            out.push("Unreleased: true".into());
        }
        if self.crafted {
            out.push("Crafted: true".into());
            out.extend(self.prefixes.list.iter().map(|a| affix_line("Prefix", a)));
            out.extend(self.suffixes.list.iter().map(|a| affix_line("Suffix", a)));
        }
        if let Some(catalyst) = self.catalyst.filter(|c| *c > 0)
            && let Some(name) = CATALYST_NAMES.get(catalyst - 1)
        {
            out.push(format!("Catalyst: {name}"));
        }
        if let Some(q) = self.catalyst_quality {
            out.push(format!("CatalystQuality: {}", tostr(q)));
        }
        if let Some(tier) = self.talisman_tier {
            out.push(format!("Talisman Tier: {}", tostr(tier)));
        }
        if let Some(level) = self.item_level {
            out.push(format!("Item Level: {}", tostr(level)));
        }
        if let Some(versions) = &self.version_list {
            out.extend(versions.iter().map(|v| format!("Version: {v}")));
            if let Some(selected) = self.selected_version {
                out.push(format!("Selected Version: {selected}"));
            }
        }
        if let Some(bases) = &self.base_list {
            out.extend(bases.iter().map(|b| format!("Base Variant: {b}")));
            for index in 1..=bases.len() as i64 {
                let id = self.base_type_ids.as_ref().and_then(|ids| ids.get(&index));
                let shared = id
                    .and_then(|id| data.item_bases.get(id))
                    .and_then(|b| data.item_bases_by_name.get(&b.name))
                    .is_some_and(|l| l.len() > 1);
                if shared {
                    out.push(format!(
                        "Base Type Id: {index}={}",
                        id.expect("base type id")
                    ));
                }
            }
            if let Some(selected) = self.selected_base {
                out.push(format!("Selected Base Variant: {selected}"));
            }
        }
        if let Some(variants) = &self.variant_list {
            out.extend(variants.iter().map(|v| format!("Variant: {v}")));
            let variant = || {
                self.variant
                    .map_or_else(|| "nil".to_string(), |v| v.to_string())
            };
            if self.has_independent_variants() {
                out.push(format!("Selected Variant: {}", variant()));
            } else if versioned {
                for group_id in self.variant_groups.keys() {
                    if let Some(v) = self.variant_group_selections.get(group_id) {
                        out.push(format!("Selected Variant Group: {group_id}={v}"));
                    }
                }
            } else {
                out.push(format!("Selected Variant: {}", variant()));
            }
            for (_, line) in &self.base_lines {
                if line.variant_list.is_some()
                    || line.version_list.is_some()
                    || line.variant_group_list.is_some()
                    || line.base_variant_list.is_some()
                {
                    out.push(self.write_mod_line(ctx, line));
                }
            }
            const ALT_NAMES: [&str; 5] = ["", " Two", " Three", " Four", " Five"];
            for ((suffix, has_alt), alt) in ALT_NAMES
                .iter()
                .zip(self.has_alt_variant)
                .zip(self.variant_alt)
            {
                if !versioned && has_alt {
                    out.push(format!("Has Alt Variant{suffix}: true"));
                    let alt = alt.map_or_else(|| "nil".to_string(), |v| v.to_string());
                    out.push(format!("Selected Alt Variant{suffix}: {alt}"));
                }
            }
            if self.allow_duplicate_variants {
                out.push("Allow Duplicate Variants: true".into());
            }
        } else {
            for (_, line) in &self.base_lines {
                if line.version_list.is_some()
                    || line.variant_group_list.is_some()
                    || line.base_variant_list.is_some()
                {
                    out.push(self.write_mod_line(ctx, line));
                }
            }
        }
        if let Some(q) = self.quality {
            out.push(format!("Quality: {}", tostr(q)));
        }
        if self.item_socket_count > 0 {
            out.push(format!(
                "Sockets: {}",
                vec!["S"; self.item_socket_count].join(" ")
            ));
            for i in 0..self.item_socket_count {
                out.push(format!(
                    "Rune: {}",
                    self.runes.get(i).map_or("None", String::as_str)
                ));
            }
        }
        if self.jewel_socket_count > 0 {
            out.push(format!(
                "Sockets: {}",
                vec!["J"; self.jewel_socket_count].join(" ")
            ));
        }
        if let Some(level) = self.requirements.level {
            out.push(format!("LevelReq: {}", tostr(level)));
        }
        if let Some(label) = &self.jewel_radius_label {
            out.push(format!("Radius: {label}"));
        }
        if let Some(limit) = self.limit {
            out.push(format!("Limited to: {}", tostr(limit)));
        }
        if let Some(class) = &self.class_restriction {
            out.push(format!("Requires Class {class}"));
        }
        let implicits = self.rune_mod_lines.len()
            + self.enchant_mod_lines.len()
            + self.implicit_mod_lines.len();
        out.push(format!("Implicits: {implicits}"));
        for lines in [
            &self.rune_mod_lines,
            &self.enchant_mod_lines,
            &self.class_requirement_mod_lines,
            &self.implicit_mod_lines,
            &self.explicit_mod_lines,
        ] {
            out.extend(lines.iter().map(|l| self.write_mod_line(ctx, l)));
        }
        if self.mirrored {
            out.push("Mirrored".into());
        }
        if self.sanctified {
            out.push("Sanctified".into());
        }
        if self.double_corrupted {
            out.push("Twice Corrupted".into());
        } else if self.corrupted {
            out.push("Corrupted".into());
        }
        out.join("\n")
    }

    fn write_mod_line(&self, ctx: &ItemContext, mod_line: &ModLine) -> String {
        let mut line = mod_line.line.clone();
        // In-game rune modifiers have their scaling baked into the value, unlike every
        // other line; the saved text matches that.
        if (mod_line.augment_type.is_some() || mod_line.rune)
            && let Some(display) = mod_line.display_value_scalar
        {
            let scalar = mod_line.value_scalar.unwrap_or(1.0) * display;
            let range = mod_line
                .range
                .unwrap_or(ctx.settings.default_item_affix_quality);
            line = apply_range(
                ctx,
                &mod_line.line,
                range,
                Some(scalar),
                mod_line.corrupted_range,
            );
        }
        if let Some(range) = mod_line.range
            && match1(&line, "%(%-?[%d%.]+%-%-?[%d%.]+%)").is_some()
        {
            line = format!("{{range:{}}}{line}", tostr(round_to(range, 6)));
        }
        if let Some(corrupted) = mod_line.corrupted_range {
            line = format!("{{corruptedRange:{}}}{line}", tostr(round_to(corrupted, 2)));
        }
        for (flag, name) in [
            (mod_line.rune, "rune"),
            (mod_line.enchant, "enchant"),
            (mod_line.custom, "custom"),
            (mod_line.fractured, "fractured"),
            (mod_line.desecrated, "desecrated"),
            (mod_line.mutated, "mutated"),
            (mod_line.disabled, "disabled"),
            (mod_line.crafted, "crafted"),
            (mod_line.prefix, "prefix"),
            (mod_line.suffix, "suffix"),
            (mod_line.unscalable, "unscalable"),
        ] {
            if flag {
                line = format!("{{{name}}}{line}");
            }
        }
        let tags = (!mod_line.mod_tags.is_empty())
            .then(|| format!("{{tags:{}}}", mod_line.mod_tags.join(",")));
        let new_selection =
            mod_line.version_list.is_some() || mod_line.variant_group_list.is_some();
        if new_selection && let Some(tags) = &tags {
            line = format!("{tags}{line}");
        }
        let prepend_all = |line: &str, prefix: String| {
            format!("{prefix}{}", line.replace('\n', &format!("\n{prefix}")))
        };
        if let Some(groups) = &mod_line.variant_group_list {
            line = prepend_all(&line, format!("{{group:{}}}", id_spec(groups)));
        }
        if let Some(variants) = &mod_line.variant_list {
            line = prepend_all(&line, format!("{{variant:{}}}", id_spec(variants)));
        }
        if let Some(versions) = &mod_line.version_list {
            line = prepend_all(&line, format!("{{version:{}}}", id_spec(versions)));
        }
        if let Some(bases) = &mod_line.base_variant_list {
            line = prepend_all(&line, format!("{{base:{}}}", id_spec(bases)));
        }
        if !new_selection && let Some(tags) = &tags {
            line = format!("{tags}{line}");
        }
        line
    }

    /// `BuildAndParseRaw`.
    pub fn build_and_parse_raw(&mut self, ctx: &ItemContext) {
        let raw = self.build_raw(ctx);
        self.parse_raw(ctx, &raw, None, false, None);
    }
}
