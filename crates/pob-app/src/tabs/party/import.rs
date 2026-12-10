//! The party tab's import (`finishImport` and `clearInputText`): another build's
//! `ExportedBuffs` merged into this build's `ImportedBuffs` boxes.

use pob_build::sections::{PARTY_IMPORTED_BUFFS, PartySection};

const EMPTY_CURSES: &str = "--- Curse Limit ---\n1";

/// The boxes (`ImportedBuffs` names) a destination of the dropdown covers.
pub fn boxes_for(destination: &str) -> Vec<&'static str> {
    let single = match destination {
        "Party Member Stats" => "PartyMemberStats",
        "All" => return PARTY_IMPORTED_BUFFS.to_vec(),
        other => match PARTY_IMPORTED_BUFFS.iter().find(|b| **b == other) {
            Some(name) => name,
            None => return Vec::new(),
        },
    };
    vec![single]
}

/// Empties the boxes of the selected destination.
pub fn clear(party: &mut PartySection) {
    for name in boxes_for(&party.destination) {
        party.imported_buffs.remove(name);
    }
}

/// Puts the exported buffs into the destination's boxes, replacing them or, in append mode,
/// adding to them. Curses and links don't append: an import without any keeps the current
/// ones, one with some replaces them.
pub fn merge(party: &mut PartySection, exported: &[(String, String)]) {
    let targets = boxes_for(&party.destination);
    let (mut kept_curses, mut kept_links) = (None, None);
    if party.append {
        if targets.contains(&"Curse") {
            kept_curses = Some(party.imported_buffs.remove("Curse").unwrap_or_default());
        }
        if targets.contains(&"Link Skills") {
            kept_links = Some(party.imported_buffs.remove("Link Skills").unwrap_or_default());
        }
    } else {
        clear(party);
    }
    for (name, text) in exported {
        let Some(name) = targets.iter().find(|t| **t == name) else { continue };
        let current = party.imported_buffs.get(*name).filter(|t| !t.is_empty());
        let mut merged = match current {
            Some(current) => format!("{current}\n{text}"),
            None => text.clone(),
        };
        match *name {
            "Curse" if merged == EMPTY_CURSES => merged = kept_curses.take().unwrap_or(merged),
            "Link Skills" if merged.is_empty() => merged = kept_links.take().unwrap_or(merged),
            _ => {}
        }
        party.imported_buffs.insert(name.to_string(), merged);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exported(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect()
    }

    fn party(destination: &str, append: bool, boxes: &[(&str, &str)]) -> PartySection {
        let mut party = PartySection { destination: destination.into(), append, ..Default::default() };
        for (name, text) in boxes {
            party.imported_buffs.insert(name.to_string(), text.to_string());
        }
        party
    }

    #[test]
    fn destinations_map_to_boxes() {
        assert_eq!(boxes_for("All").len(), 7);
        assert_eq!(boxes_for("Party Member Stats"), ["PartyMemberStats"]);
        assert_eq!(boxes_for("Warcry Skills"), ["Warcry Skills"]);
        assert!(boxes_for("Nope").is_empty());
    }

    #[test]
    fn replaces_only_the_destination() {
        let mut p = party("Aura", false, &[("Aura", "old aura"), ("Curse", "old curse")]);
        merge(&mut p, &exported(&[("Aura", "new aura"), ("Curse", "new curse")]));
        assert_eq!(p.imported_buffs["Aura"], "new aura");
        assert_eq!(p.imported_buffs["Curse"], "old curse");
    }

    #[test]
    fn appends_but_keeps_curses_and_links_when_none_are_imported() {
        let mut p = party("All", true, &[("Aura", "a1"), ("Curse", "c1"), ("Link Skills", "l1")]);
        merge(&mut p, &exported(&[("Aura", "a2"), ("Curse", EMPTY_CURSES), ("Link Skills", "")]));
        assert_eq!(p.imported_buffs["Aura"], "a1\na2");
        assert_eq!(p.imported_buffs["Curse"], "c1");
        assert_eq!(p.imported_buffs["Link Skills"], "l1");

        merge(&mut p, &exported(&[("Curse", "--- Curse Limit ---\n2\nX")]));
        assert_eq!(p.imported_buffs["Curse"], "--- Curse Limit ---\n2\nX");
    }

    #[test]
    fn clear_empties_the_destination() {
        let mut p = party("EnemyMods", false, &[("EnemyMods", "x"), ("Aura", "y")]);
        clear(&mut p);
        assert!(!p.imported_buffs.contains_key("EnemyMods"));
        assert!(p.imported_buffs.contains_key("Aura"));
    }
}
