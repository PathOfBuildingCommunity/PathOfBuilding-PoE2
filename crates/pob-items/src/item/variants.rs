//! Variant selection: independent variants (with up to five alternates), versions,
//! variant groups and base variants.

use std::collections::BTreeSet;

use super::{IdSet, Item, ModLine};

fn contains(set: &IdSet, id: Option<i64>) -> bool {
    id.is_some_and(|id| set.contains(&id))
}

impl Item {
    pub fn has_variant_groups(&self) -> bool {
        !self.variant_groups.is_empty()
    }

    pub fn has_independent_variants(&self) -> bool {
        self.version_list.is_some() && self.variant_list.is_some() && !self.has_variant_groups()
    }

    pub fn uses_versioned_or_grouped_variants(&self) -> bool {
        self.version_list.is_some() || self.has_variant_groups()
    }

    fn variant_count(&self) -> i64 {
        self.variant_list.as_ref().map_or(0, |l| l.len() as i64)
    }

    pub fn is_variant_group_option_eligible(&self, group_id: i64, variant_id: i64) -> bool {
        let Some(versions) = self
            .variant_groups
            .get(&group_id)
            .and_then(|g| g.get(&variant_id))
        else {
            return false;
        };
        versions.contains(&0) || contains(versions, self.selected_version)
    }

    /// Variant ids selectable for a group, optionally excluding those other groups use.
    pub fn get_variant_group_options(&self, group_id: i64, exclude_selected: bool) -> Vec<i64> {
        if !self.variant_groups.contains_key(&group_id) {
            return Vec::new();
        }
        let mut used = BTreeSet::new();
        if exclude_selected {
            for &other in self.variant_groups.keys().filter(|g| **g != group_id) {
                if let Some(&variant_id) = self.variant_group_selections.get(&other)
                    && self.is_variant_group_option_eligible(other, variant_id)
                {
                    used.insert(variant_id);
                }
            }
        }
        (1..=self.variant_count())
            .filter(|id| self.is_variant_group_option_eligible(group_id, *id) && !used.contains(id))
            .collect()
    }

    /// Clamps the selected version and variant, and gives every group a distinct
    /// eligible selection.
    pub fn normalise_variant_selections(&mut self) {
        self.selected_version = match &self.version_list {
            Some(list) if !list.is_empty() => {
                let n = list.len() as i64;
                Some(self.selected_version.unwrap_or(n).min(n).max(1))
            }
            _ => None,
        };
        if self.has_independent_variants() {
            let n = self.variant_count();
            self.variant = Some(self.variant.unwrap_or(n).min(n).max(1));
        }
        let groups: Vec<i64> = self.variant_groups.keys().copied().collect();
        self.variant_group_selections
            .retain(|g, _| groups.contains(g));

        let mut used = BTreeSet::new();
        let mut needs_selection = Vec::new();
        for &group_id in &groups {
            if self.get_variant_group_options(group_id, false).is_empty() {
                continue;
            }
            match self.variant_group_selections.get(&group_id) {
                Some(&sel)
                    if self.is_variant_group_option_eligible(group_id, sel)
                        && !used.contains(&sel) =>
                {
                    used.insert(sel);
                }
                _ => needs_selection.push(group_id),
            }
        }
        for group_id in needs_selection {
            let selected = self
                .get_variant_group_options(group_id, false)
                .into_iter()
                .find(|v| !used.contains(v));
            match selected {
                Some(v) => {
                    self.variant_group_selections.insert(group_id, v);
                    used.insert(v);
                }
                None => {
                    self.variant_group_selections.remove(&group_id);
                }
            }
        }
    }

    /// Whether a mod line applies with the current variant selection.
    pub fn check_mod_line_variant(&self, mod_line: &ModLine) -> bool {
        if self.uses_versioned_or_grouped_variants() {
            if mod_line
                .version_list
                .as_ref()
                .is_some_and(|v| !contains(v, self.selected_version))
            {
                return false;
            }
            if mod_line
                .base_variant_list
                .as_ref()
                .is_some_and(|b| !contains(b, self.selected_base))
            {
                return false;
            }
            if let Some(groups) = &mod_line.variant_group_list {
                let Some(variants) = &mod_line.variant_list else {
                    return false;
                };
                return groups
                    .iter()
                    .any(|g| contains(variants, self.variant_group_selections.get(g).copied()));
            }
            if self.has_independent_variants()
                && let Some(variants) = &mod_line.variant_list
            {
                return contains(variants, self.variant);
            }
            return mod_line.variant_list.is_none();
        }
        if self.base_list.is_some()
            && mod_line
                .base_variant_list
                .as_ref()
                .is_some_and(|b| !contains(b, self.selected_base))
        {
            return false;
        }
        let Some(variants) = &mod_line.variant_list else {
            return true;
        };
        contains(variants, self.variant)
            || (0..5).any(|i| self.has_alt_variant[i] && contains(variants, self.variant_alt[i]))
    }

    /// How many times a line applies: alternate variants may pick the same variant
    /// more than once when duplicates are allowed.
    pub fn get_mod_line_variant_count(&self, mod_line: &ModLine) -> usize {
        let variants = match &mod_line.variant_list {
            Some(v)
                if !self.uses_versioned_or_grouped_variants() && self.allow_duplicate_variants =>
            {
                v
            }
            _ => return usize::from(self.check_mod_line_variant(mod_line)),
        };
        let mut count = usize::from(contains(variants, self.variant));
        for i in 0..5 {
            if self.has_alt_variant[i] && contains(variants, self.variant_alt[i]) {
                count += 1;
            }
        }
        count
    }
}
