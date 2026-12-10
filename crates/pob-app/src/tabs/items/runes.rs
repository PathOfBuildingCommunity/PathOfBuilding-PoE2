//! `runeModLines` and `GetValidRunesForItem`: the augments a socket or a character rune
//! slot can take.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::OnceLock;

use pob_calc::model::RuneChoice;
use pob_core::{Table, Value};
use pob_items::Item;

/// One entry of `runeModLines`, or several merged by name for an item.
#[derive(Clone, Debug, PartialEq)]
pub struct RuneOption {
    pub name: String,
    pub label: String,
    /// Display lines; bonded lines carry a "Bonded: " prefix.
    pub lines: Vec<String>,
    /// (line, bonded) without the prefix.
    pub mod_lines: Vec<(String, bool)>,
    pub req: f64,
    pub order: f64,
    pub slot: String,
    pub rune_type: Option<String>,
    pub group: usize,
    pub is_socket_bound: bool,
    pub limit: Option<f64>,
    pub can_socket_in_chakra_slots: bool,
    pub can_socket_in_unique_items: bool,
    pub can_socket_in_jewellery: bool,
}

impl RuneOption {
    fn none() -> Self {
        Self {
            name: "None".into(),
            label: "None".into(),
            lines: vec!["None".into()],
            mod_lines: Vec::new(),
            req: 1.0,
            order: -1.0,
            slot: "None".into(),
            rune_type: None,
            group: 0,
            is_socket_bound: false,
            limit: None,
            can_socket_in_chakra_slots: false,
            can_socket_in_unique_items: false,
            can_socket_in_jewellery: false,
        }
    }

    pub fn is_none(&self) -> bool {
        self.slot == "None"
    }

    /// The rune as a character rune slot selection for the calculator.
    pub fn choice(&self) -> RuneChoice {
        let source = format!("Rune:{}", self.name);
        let mods = self
            .mod_lines
            .iter()
            .filter(|(_, bonded)| !bonded)
            .filter_map(|(line, _)| pob_modparser::parse_mod(line, false).0)
            .flatten()
            .map(|mut m| {
                m.set_source(&source);
                Rc::new(m)
            })
            .collect();
        RuneChoice { name: self.name.clone(), mods }
    }
}

/// `runeModLines`, "None" first.
pub fn rune_mod_lines() -> &'static [RuneOption] {
    static LIST: OnceLock<Vec<RuneOption>> = OnceLock::new();
    LIST.get_or_init(build_list)
}

fn build_list() -> Vec<RuneOption> {
    let mut list = vec![RuneOption::none()];
    let Some(runes) = pob_data::global().item_mods.get("Runes").and_then(Value::as_table) else { return list };
    for (name, by_slot) in &runes.map {
        let Some(by_slot) = by_slot.as_table() else { continue };
        for (slot, rune) in &by_slot.map {
            let Some(rune) = rune.as_table() else { continue };
            list.push(rune_option(name, slot, rune));
        }
    }
    list[1..].sort_by(|a, b| {
        if a.order == b.order {
            a.req.total_cmp(&b.req)
        } else if a.group == b.group {
            a.order.total_cmp(&b.order)
        } else {
            a.group.cmp(&b.group)
        }
    });
    list
}

fn rune_option(name: &str, slot: &str, rune: &Table) -> RuneOption {
    let strings = |t: &Table| t.seq.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>();
    let plain = strings(rune);
    let bonded_table = rune.get("bonded").and_then(Value::as_table);
    let bonded = bonded_table.map(strings).unwrap_or_default();
    let mut lines = plain.clone();
    lines.extend(bonded.iter().map(|l| format!("Bonded: {l}")));
    let mut mod_lines: Vec<(String, bool)> = plain.iter().map(|l| (l.clone(), false)).collect();
    mod_lines.extend(bonded.iter().map(|l| (l.clone(), true)));
    let first_order = |t: Option<&Table>| t.and_then(|t| t.get("statOrder")).map(|o| o.idx(1)).and_then(|v| v.as_num());
    let order = first_order(Some(rune)).or_else(|| first_order(bonded_table)).unwrap_or(0.0);
    let flag = |key: &str| rune.get(key).is_some_and(Value::truthy);
    RuneOption {
        name: name.to_string(),
        label: plain.first().cloned().unwrap_or_default(),
        group: lines.len(),
        lines,
        mod_lines,
        req: rune.get("levelReq").and_then(Value::as_num).unwrap_or(0.0),
        order,
        slot: slot.to_string(),
        rune_type: rune.get("type").and_then(Value::as_str).map(str::to_string),
        is_socket_bound: flag("isSocketBound"),
        limit: rune.get("limit").and_then(Value::as_num),
        can_socket_in_chakra_slots: flag("canSocketInChakraSlots"),
        can_socket_in_unique_items: flag("canSocketInUniqueItems"),
        can_socket_in_jewellery: flag("canSocketInJewellery"),
    }
}

/// The runes a character rune slot of `slot_type` lists: "None", then those that fit
/// chakra slots and are not socket bound.
pub fn character_slot_runes(slot_type: &str) -> Vec<&'static RuneOption> {
    let list = rune_mod_lines();
    let mut out = vec![&list[0]];
    out.extend(list.iter().filter(|r| r.can_socket_in_chakra_slots && !r.is_socket_bound && (r.slot == slot_type || r.slot == "armour")));
    out
}

/// `GetValidRunesForItem`: "None" and every rune for the item's socket types, lines of the
/// same rune merged.
pub fn valid_runes_for_item(item: &Item) -> Vec<RuneOption> {
    let has_flag = |name: &str| item.base_mod_list.iter().any(|m| m.name == name && m.ty == pob_core::ModType::Flag);
    let socketed_type = if has_flag("SocketedSoulCoresOnly") {
        Some("SoulCore")
    } else if has_flag("SocketedRunesOnly") {
        Some("Rune")
    } else {
        None
    };
    if item.base.is_none() {
        return vec![RuneOption::none()];
    }
    let (broad, specific) = item.get_socketed_augment_types();
    let unique = item.is_unique_or_relic();
    let jewellery = matches!(item.item_type.as_deref(), Some("Ring" | "Amulet" | "Belt"));
    let mut out: Vec<RuneOption> = Vec::new();
    let mut by_name: BTreeMap<String, usize> = BTreeMap::new();
    for rune in rune_mod_lines() {
        if rune.is_none() {
            out.push(rune.clone());
            continue;
        }
        let type_fits = Some(rune.slot.as_str()) == broad.as_deref()
            || rune.slot == specific
            || (rune.rune_type.as_deref() == Some("SoulCore") && item.socketed_soul_core_types.contains(&rune.slot));
        let fits = type_fits
            && socketed_type.is_none_or(|t| rune.rune_type.as_deref() == Some(t))
            && (!unique || rune.can_socket_in_unique_items)
            && (!jewellery || rune.can_socket_in_jewellery);
        if !fits {
            continue;
        }
        let index = *by_name.entry(rune.name.clone()).or_insert_with(|| {
            out.push(RuneOption { lines: Vec::new(), mod_lines: Vec::new(), ..rune.clone() });
            out.len() - 1
        });
        let merged = &mut out[index];
        if merged.label.is_empty() {
            merged.label = rune.label.clone();
        }
        merged.lines.extend(rune.lines.iter().cloned());
        merged.mod_lines.extend(rune.mod_lines.iter().cloned());
    }
    for rune in out.iter_mut().filter(|r| r.label.is_empty()) {
        rune.label = rune.lines.first().cloned().unwrap_or_default();
    }
    out
}

/// `IsSocketBoundRune`.
pub fn is_socket_bound_rune(name: &str, valid: &[RuneOption]) -> bool {
    if name == "None" {
        return false;
    }
    valid.iter().find(|r| r.name == name).is_some_and(|r| r.is_socket_bound)
}

/// Whether each of a rune's mod lines parses, as the display item's rune tooltip colours
/// them: a line that doesn't parse alone is retried joined with the next line of the same
/// kind (normal or Bonded), as item parsing does, and both take the joined result.
pub fn rune_lines_supported(mod_lines: &[(String, bool)]) -> Vec<bool> {
    let parses = |line: &str| matches!(pob_modparser::parse_mod(line, false), (Some(_), None));
    let mut out = Vec::with_capacity(mod_lines.len());
    let mut index = 0;
    while index < mod_lines.len() {
        let (line, bonded) = &mod_lines[index];
        let line = line.trim();
        let mut supported = parses(line);
        let mut count = 1;
        if !supported
            && let Some((next, next_bonded)) = mod_lines.get(index + 1)
            && next_bonded == bonded
            && parses(&format!("{line} {}", next.trim()))
        {
            supported = true;
            count = 2;
        }
        out.extend(std::iter::repeat_n(supported, count));
        index += count;
    }
    out
}
