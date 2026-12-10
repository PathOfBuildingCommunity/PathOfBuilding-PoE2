//! The stats the query options popup offers as required or blocked filters (`getModList`
//! of `TradeQueryGenerator:RequestQuery`).

use pob_lua_pattern as lp;

use crate::category::{SlotItem, trade_category};
use crate::data::{query_mods, stat_entries};

const MAGIC: &str = "^x8888FF";
const MEMORY: &str = "^xBFE2FA";
/// Map, logbook and similar pseudo stats that never apply to equipment.
const IGNORED_PSEUDO: [&str; 6] = ["^pseudo.lake", "^pseudo.pseudo_lake", "^pseudo.pseudo_logbook", "^pseudo.pseudo_temple", "^pseudo.pseudo_map", "^pseudo.pseudo_ritual"];

/// A selectable stat: its colour-coded label and trade id.
#[derive(Clone, Debug, PartialEq)]
pub struct StatChoice {
    pub label: String,
    pub trade_id: String,
}

/// The mods that roll on the slot's item category (prefixed by the jewel type for jewel
/// sockets), then every pseudo stat.
pub fn stat_choices(slot_name: &str, item: SlotItem, jewel_type: Option<&str>) -> Vec<StatChoice> {
    let mut out: Vec<StatChoice> = Vec::new();
    let category = trade_category(slot_name, item).and_then(|(_, c)| c).map(|c| format!("{}{c}", jewel_type.unwrap_or("")));
    if let Some(category) = category {
        let mods = query_mods();
        for mod_type in ["Explicit", "Implicit", "Corrupted"] {
            for data in mods.get(mod_type).into_iter().flat_map(|m| m.values()) {
                let id = &data.trade_mod.id;
                if !data.ranges.contains_key(&category) || out.iter().any(|c| &c.trade_id == id) {
                    continue;
                }
                let mut label = format!("{MAGIC}{}", lp::replace(&data.trade_mod.text, "(%a+) Passive Skills in Radius also grant ", "%1: "));
                if mod_type != "Explicit" {
                    let colour = if mod_type == "Corrupted" { "^x9E3E38" } else { "^x989654" };
                    label.push_str(&format!(" {colour}({mod_type})"));
                }
                out.push(StatChoice { label, trade_id: id.clone() });
            }
        }
    }
    for entry in stat_entries("pseudo").unwrap_or_default() {
        if IGNORED_PSEUDO.iter().any(|p| lp::matches(&entry.id, p).is_some()) {
            continue;
        }
        out.push(StatChoice { label: format!("{MEMORY}{} ^7(Pseudo)", entry.text), trade_id: entry.id.clone() });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_choices() {
        let choices = stat_choices("Ring 1", SlotItem::default(), None);
        assert!(choices.iter().any(|c| c.trade_id.starts_with("explicit.") && c.label.starts_with(MAGIC)));
        assert!(choices.iter().any(|c| c.trade_id.starts_with("pseudo.") && c.label.ends_with("(Pseudo)")));
        assert!(!choices.iter().any(|c| c.trade_id.starts_with("pseudo.pseudo_map")));
        let mut ids: Vec<&str> = choices.iter().map(|c| c.trade_id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), choices.len());
    }

    #[test]
    fn jewel_choices_depend_on_the_type() {
        let base = stat_choices("Jewel 26725", SlotItem::default(), Some("Base"));
        let radius = stat_choices("Jewel 26725", SlotItem::default(), Some("Radius"));
        assert_ne!(base, radius);
    }
}
