//! The display item's version, base and variant dropdowns (`displayItemVersion`,
//! `displayItemBaseVariant`, `displayItemVariant`/`displayItemAltVariant<n>`, kept up to date
//! by `UpdateDisplayItemVariantControls`) and their selection (`SelectDisplayItemVariant`).

use pob_items::Item;

/// Variant group dropdowns beyond this many are not shown (`displayItemAltVariant5` is the last).
const MAX_GROUP_CONTROLS: usize = 6;

const NO_AVAILABLE_VARIANTS: &str = "No available variants";

/// What a dropdown selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VariantKind {
    Version,
    Base,
    Variant,
    /// The variant chosen for a variant group (`control.variantGroupId`).
    Group(i64),
    /// `variantAlt`..`variantAlt5` of a legacy item, by index.
    Alt(usize),
}

/// A shown dropdown.
#[derive(Clone, Debug, PartialEq)]
pub struct VariantSelector {
    pub kind: VariantKind,
    /// The value each entry selects, with its label. An exhausted group has a single
    /// "No available variants" entry that selects nothing.
    pub entries: Vec<(Option<i64>, String)>,
    pub sel_index: usize,
    pub enabled: bool,
}

impl VariantSelector {
    pub fn labels(&self) -> Vec<&str> {
        self.entries.iter().map(|(_, label)| label.as_str()).collect()
    }

    pub fn selected_label(&self) -> &str {
        self.entries.get(self.sel_index).map_or("", |(_, label)| label.as_str())
    }
}

/// The dropdowns shown for the item, top to bottom.
pub fn variant_selectors(item: &Item) -> Vec<VariantSelector> {
    let mut out = Vec::new();
    let versioned = item.uses_versioned_or_grouped_variants();
    if versioned && let Some(versions) = item.version_list.as_ref().filter(|l| l.len() > 1) {
        out.push(indexed(VariantKind::Version, versions, item.selected_version.unwrap_or(1)));
    }
    if let Some(bases) = item.base_list.as_ref().filter(|l| l.len() > 1) {
        out.push(indexed(VariantKind::Base, bases, item.selected_base.unwrap_or(1)));
    }
    let Some(variants) = item.variant_list.as_ref() else { return out };
    if versioned && !item.has_independent_variants() {
        out.extend(group_selectors(item, variants));
        return out;
    }
    if variants.len() > 1 {
        out.push(indexed(VariantKind::Variant, variants, item.variant.unwrap_or(1)));
    }
    if versioned {
        return out;
    }
    for (i, shown) in item.has_alt_variant.iter().enumerate() {
        if *shown {
            out.push(indexed(VariantKind::Alt(i), variants, item.variant_alt[i].unwrap_or(1)));
        }
    }
    out
}

/// The control's change function: records the choice and normalises the selections. The
/// caller rebuilds the item (`BuildAndParseRaw`).
pub fn select_variant(item: &mut Item, kind: VariantKind, value: i64) {
    match kind {
        VariantKind::Version => {
            item.selected_version = Some(value);
            item.normalise_variant_selections();
        }
        VariantKind::Base => {
            item.selected_base = Some(value);
            item.normalise_variant_selections();
        }
        VariantKind::Group(group) => {
            item.variant_group_selections.insert(group, value);
            item.normalise_variant_selections();
        }
        VariantKind::Variant => item.variant = Some(value),
        VariantKind::Alt(i) => item.variant_alt[i] = Some(value),
    }
}

/// One dropdown per group with eligible options in the selected version, each listing the
/// variants the other groups have not taken.
fn group_selectors(item: &Item, variants: &[String]) -> Vec<VariantSelector> {
    let groups = item.variant_groups.keys().copied().filter(|g| !item.get_variant_group_options(*g, false).is_empty());
    groups
        .take(MAX_GROUP_CONTROLS)
        .map(|group| {
            let available = item.get_variant_group_options(group, true);
            let selected = item.variant_group_selections.get(&group).copied();
            let mut entries: Vec<(Option<i64>, String)> = available.iter().map(|v| (Some(*v), label_at(variants, *v))).collect();
            let sel_index = available.iter().position(|v| Some(*v) == selected).unwrap_or(0);
            if entries.is_empty() {
                entries.push((None, NO_AVAILABLE_VARIANTS.into()));
            }
            VariantSelector { kind: VariantKind::Group(group), entries, sel_index, enabled: available.len() > 1 }
        })
        .collect()
}

fn indexed(kind: VariantKind, list: &[String], selected: i64) -> VariantSelector {
    let entries = list.iter().enumerate().map(|(i, label)| (Some(i as i64 + 1), label.clone())).collect();
    VariantSelector { kind, entries, sel_index: (selected - 1).max(0) as usize, enabled: true }
}

fn label_at(list: &[String], index: i64) -> String {
    list.get((index - 1).max(0) as usize).cloned().unwrap_or_default()
}
