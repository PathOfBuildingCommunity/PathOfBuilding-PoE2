//! "Name: value" spec lines (quality, sockets, requirements, affixes, ...).

use pob_core::{Table, Value};
use pob_lua_pattern as lp;

use super::{ParseState, Stage, VARIANT_SELECTION_SPECS, spec_to_number, try_matches};
use crate::item::{Affix, Item};
use crate::lua::{gsub, has_plain, match_all, match1, tonumber};
use crate::tools::Range;

const CATALYSTS: &[&str] = &[
    "Flesh",
    "Neural",
    "Carapace",
    "Uul-Netol's",
    "Xoph's",
    "Tul's",
    "Esh's",
    "Chayula's",
    "Reaver",
    "Sibilant",
    "Skittering",
    "Adaptive",
    "Necrotic",
];
pub(crate) const CATALYST_DESCRIPTORS: &[&str] = &[
    "Life",
    "Mana",
    "Defence",
    "Physical",
    "Fire",
    "Cold",
    "Lightning",
    "Chaos",
    "Attack",
    "Caster",
    "Speed",
    "Attribute",
    "Minion",
];
pub(crate) const CATALYST_NAMES: &[&str] = CATALYSTS;

/// Specs shown on pasted items whose values are recomputed (or only used to choose
/// between same-named bases).
const HIDDEN_SPECS: &[&str] = &[
    "Critical Hit Range",
    "Attacks per Second",
    "Weapon Range",
    "Critical Hit Chance",
    "Physical Damage",
    "Elemental Damage",
    "Chaos Damage",
    "Fire Damage",
    "Cold Damage",
    "Lightning Damage",
    "Reload Time",
    "Chance to Block",
    "Block chance",
    "Armour",
    "Energy Shield",
    "Evasion",
    "Requires",
];

pub(super) enum SpecOutcome {
    /// The line is fully handled.
    Done,
    /// Continue with mod line handling.
    Continue,
}

impl Item {
    pub(super) fn parse_spec(
        &mut self,
        st: &mut ParseState,
        name: &str,
        val: &str,
        line_is_base_implicit: bool,
        default_affix_quality: f64,
    ) -> SpecOutcome {
        let num = || spec_to_number(val);
        let is_jewel = self.item_type.as_deref() == Some("Jewel");
        match name {
            "Unique ID" => {
                self.unique_id = Some(val.to_string());
                return SpecOutcome::Done;
            }
            "Base Type Id" => {
                // Base variants save one id per option as "<option>=<id>".
                match match_all(val, "^(%d+)=(.+)$")
                    .and_then(|c| tonumber(&c[0]).map(|i| (i, c[1].clone())))
                {
                    Some((index, id)) => {
                        self.base_type_ids
                            .get_or_insert_with(Default::default)
                            .insert(index as i64, id);
                    }
                    None => {
                        st.saved_base_id.get_or_insert_with(|| val.to_string());
                    }
                }
                return SpecOutcome::Done;
            }
            "Item Level" => self.item_level = num(),
            "Requires Class" => self.class_restriction = Some(val.to_string()),
            "Charm Slots" => self.charm_limit = num(),
            "Spirit" => self.spirit_value = num(),
            _ if match1(name, "Quality %(%a+ Modifiers%)").is_some() => {
                self.catalyst_quality = match1(val, "(%d+)%%").and_then(|q| spec_to_number(&q));
                let descriptor = match1(name, "Quality %(([%a%s]+) Modifiers%)");
                if let Some(i) = CATALYST_DESCRIPTORS
                    .iter()
                    .position(|d| Some(*d) == descriptor.as_deref())
                {
                    self.catalyst = Some(i + 1);
                }
            }
            "Quality" => self.quality = num(),
            "Sockets" => {
                let mut group = 0;
                for c in val.bytes() {
                    match c {
                        b'S' => {
                            self.sockets.push(group);
                            group += 1;
                        }
                        b'J' => self.jewel_socket_count += 1,
                        _ => {}
                    }
                }
                self.item_socket_count = self.sockets.len();
            }
            "Rune" => self.runes.push(val.to_string()),
            "Radius" if is_jewel => {
                let label = match1(val, "^[%a ]+");
                self.jewel_radius_label = label.clone();
                if match1(val, "^%a+").as_deref() == Some("Variable") {
                    // A variable radius is read from the jewel's mods once they are parsed.
                    st.defer_jewel_radius_index = true;
                } else if let Some(label) = label {
                    let radii = jewel_radius();
                    if let Some(i) = radii
                        .seq
                        .iter()
                        .position(|r| r.get("label").as_str() == Some(label.as_str()))
                    {
                        self.jewel_radius_index = Some(Value::Num((i + 1) as f64));
                    }
                }
            }
            "Limited to" if is_jewel => self.limit = num(),
            _ if VARIANT_SELECTION_SPECS.contains(&name) => {}
            "Talisman Tier" => self.talisman_tier = num(),
            "Armour" | "Evasion Rating" | "Evasion" | "Energy Shield" | "Ward" | "Runic Ward" => {
                let key = match name {
                    "Evasion Rating" => "Evasion",
                    "Energy Shield" => "EnergyShield",
                    "Runic Ward" => "Ward",
                    other => other,
                };
                self.armour_data
                    .get_or_insert_with(Table::new)
                    .set(key, num());
            }
            // Requirements from imported items can't always be trusted.
            "Level" => st.imported_level_req = num(),
            "Requires Level" | "LevelReq" => self.requirements.level = num(),
            "Has Alt Variant" => self.has_alt_variant[0] = true,
            "Has Alt Variant Two" => self.has_alt_variant[1] = true,
            "Has Alt Variant Three" => self.has_alt_variant[2] = true,
            "Has Alt Variant Four" => self.has_alt_variant[3] = true,
            "Has Alt Variant Five" => self.has_alt_variant[4] = true,
            "Selected Alt Variant" => self.variant_alt[0] = num().map(|n| n as i64),
            "Selected Alt Variant Two" => self.variant_alt[1] = num().map(|n| n as i64),
            "Selected Alt Variant Three" => self.variant_alt[2] = num().map(|n| n as i64),
            "Selected Alt Variant Four" => self.variant_alt[3] = num().map(|n| n as i64),
            "Selected Alt Variant Five" => self.variant_alt[4] = num().map(|n| n as i64),
            "Allow Duplicate Variants" => self.allow_duplicate_variants = val == "true",
            // Skipped for builds saved with an old Watcher's Eye implementation.
            "Has Variants" | "Selected Variants" => st.l += 1,
            "League" => self.league = Some(val.to_string()),
            "Crafted" => self.crafted = true,
            "Implicit" => self.implicit = true,
            "Prefix" | "Suffix" => {
                st.has_serialized_crafted_affixes = true;
                let affix = parse_affix_spec(val, default_affix_quality);
                let list = if name == "Prefix" {
                    &mut self.prefixes
                } else {
                    &mut self.suffixes
                };
                list.list.push(affix);
            }
            "Implicits" => {
                st.implicit_lines = num().unwrap_or(0.0);
                st.stage = Stage::Explicit;
            }
            "Unreleased" => self.unreleased = val == "true",
            "Upgrade" => self.upgrade_paths.push(val.to_string()),
            "Source" => self.source = Some(val.to_string()),
            // Cluster jewels don't exist on these items; the specs are accepted and ignored.
            "Cluster Jewel Skill" | "Cluster Jewel Node Count" => {}
            "Catalyst" => {
                if let Some(i) = CATALYSTS.iter().position(|c| *c == val) {
                    self.catalyst = Some(i + 1);
                }
            }
            "CatalystQuality" => self.catalyst_quality = num(),
            "Note" => self.note = Some(val.to_string()),
            _ if HIDDEN_SPECS.contains(&name) => {
                self.hidden_specs = true;
                match name {
                    "Attacks per Second" => set_stat(st, "AttackRate", num()),
                    "Critical Hit Chance" => set_stat(st, "CritChance", num()),
                    "Physical Damage" => {
                        let c = match_all(val, "^(%d+)%-(%d+)");
                        set_stat(st, "PhysicalMin", c.as_ref().and_then(|c| tonumber(&c[0])));
                        set_stat(st, "PhysicalMax", c.as_ref().and_then(|c| tonumber(&c[1])));
                    }
                    _ => {}
                }
            }
            // Anything else is an explicit with a colon in it (Pure Talent, ...) unless it's
            // part of a custom name.
            _ if !line_is_base_implicit
                && !(try_matches(&self.name, name) && try_matches(&self.name, val)) =>
            {
                st.found_explicit = true;
                st.stage = Stage::Explicit;
            }
            _ => {}
        }
        SpecOutcome::Continue
    }
}

fn set_stat(st: &mut ParseState, key: &'static str, value: Option<f64>) {
    match value {
        Some(v) => {
            st.reported_weapon_stats.insert(key, v);
        }
        None => {
            st.reported_weapon_stats.remove(key);
        }
    }
}

/// "Prefix: {fractured}{range:0.5}ModId".
fn parse_affix_spec(val: &str, default_affix_quality: f64) -> Affix {
    let fractured = match1(val, "^{fractured}").is_some();
    let val = gsub(val, "^{fractured}", "");
    let (range_text, affix) = match match_all(&val, "{range:([^}]+)}(.+)") {
        Some(c) => (Some(c[0].clone()), Some(c[1].clone())),
        None => (None, None),
    };
    let mut range = match range_text {
        Some(r) if has_plain(&r, ",") => Some(Range::Multi(
            lp::gmatch(&r, "[^,]+")
                .filter_map(|v| tonumber(&v.str(0)))
                .collect(),
        )),
        Some(r) => tonumber(&r).map(Range::Single),
        None => None,
    };
    let mod_id = affix.unwrap_or(val);
    if range.is_none() && mod_id != "None" {
        range = Some(Range::Single(default_affix_quality));
    }
    Affix {
        mod_id,
        range,
        fractured,
    }
}

/// `data.jewelRadius`: the radius table of the newest tree version.
pub(crate) fn jewel_radius() -> &'static Table {
    static EMPTY: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    let radii = pob_data::global().constant("jewelRadii");
    let newest = radii.as_table().and_then(|t| {
        t.map.iter().max_by_key(|(k, _)| {
            let c = match_all(k, "(%d+)_(%d+)").unwrap_or_default();
            let n = |i: usize| c.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
            (n(0), n(1))
        })
    });
    newest
        .and_then(|(_, v)| v.as_table())
        .unwrap_or_else(|| EMPTY.get_or_init(Table::new))
}
