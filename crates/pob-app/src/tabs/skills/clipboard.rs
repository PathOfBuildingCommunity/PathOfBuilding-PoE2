//! `SkillsTab:CopySocketGroup` and `SkillsTab:PasteSocketGroup`: socket groups as text.

use std::cell::RefCell;
use std::rc::Rc;

use pob_build::skills::{find_skill_gem, gem_name};
use pob_calc::model::{GemInstance, GroupRef, SocketGroup};
use pob_core::Value;
use pob_core::common::sanitise_text;
use pob_core::lua_format::lua_format;
use pob_lua_pattern::{gmatch, matches, replace};

const GEM_LINE: &str = "^([ %a':]+) (%d+)/(%d+)%s*(%u*)%s+([%d%.]+)%s*(C?)([+%-]?%d*)%s*$";

/// The clipboard text of a group: label, weapon set and one line per gem.
pub fn copy_text(group: &SocketGroup) -> String {
    let mut text = String::new();
    if let Some(label) = group.label.as_deref().filter(|l| l.chars().any(|c| !c.is_whitespace())) {
        text.push_str(&format!("Label: {label}\r\n"));
    }
    text.push_str(&format!("Weapon Set: {}\r\n", weapon_set_label(group)));
    for gem in &group.gem_list {
        let g = gem.borrow();
        let corrupt = match (g.corrupted, g.corrupt_level) {
            (false, _) => String::new(),
            (true, 0.0) => " C".to_string(),
            (true, level) => format!(" C{}{}", if level > 0.0 { "+" } else { "" }, pob_core::lua_fmt::num_to_string(level)),
        };
        let line = lua_format(
            "%s %d/%d %s %s%s\r\n",
            &[
                Value::Str(g.name_spec.clone()),
                Value::Num(g.level),
                Value::Num(g.quality),
                Value::Str(if g.enabled { "" } else { "DISABLED" }.into()),
                Value::Str(lua_format("%g", &[Value::Num(g.count)]).unwrap_or_default()),
                Value::Str(corrupt),
            ],
        );
        text.push_str(&line.unwrap_or_default());
    }
    text
}

/// `GetSocketGroupWeaponSetLabel`.
pub fn weapon_set_label(group: &SocketGroup) -> &'static str {
    match (group.set1, group.set2) {
        (true, true) => "Both",
        (_, true) => "Set 2",
        _ => "Set 1",
    }
}

/// `GetSocketGroupWeaponSetLabel`, "Both" without a group.
pub fn group_weapon_set_label(group: Option<&GroupRef>) -> &'static str {
    group.map_or("Both", |g| weapon_set_label(&g.borrow()))
}

/// A pasted group, and the spectres and companions its gems name.
pub struct Pasted {
    pub group: SocketGroup,
    pub spectres: Vec<String>,
    pub beasts: Vec<String>,
}

/// Parses pasted text into a new group; `None` when no line names a gem.
pub fn parse_paste(text: &str) -> Option<Pasted> {
    let text = sanitise_text(text);
    let capture = |pattern: &str| matches(&text, pattern).map(|c| c.str(0).into_owned());
    let mut group = SocketGroup { label: Some(String::new()), enabled: true, ..Default::default() };
    if let Some(label) = capture("Label: (%C+)") {
        group.label = Some(label);
    }
    group.slot = capture("Slot: (%C+)");
    if let Some(set) = capture("Weapon Set: Set ([12])") {
        group.set1 = set == "1";
        group.set2 = set == "2";
    }
    let mut pasted = Pasted { group, spectres: Vec::new(), beasts: Vec::new() };
    for caps in gmatch(&text, "([^\r\n]+)") {
        let line = caps.str(0).into_owned();
        if let Some(gem) = parse_gem_line(&line, &mut pasted) {
            pasted.group.gem_list.push(Rc::new(RefCell::new(gem)));
        }
    }
    (!pasted.group.gem_list.is_empty()).then_some(pasted)
}

fn parse_gem_line(line: &str, pasted: &mut Pasted) -> Option<GemInstance> {
    let data = pob_data::global();
    let mut skill_id = matches(line, "^skillId:(%w+) ").map(|c| c.str(0).into_owned());
    let line = if skill_id.is_some() { replace(line, "^skillId:%w+ ", "") } else { line.to_string() };
    let caps = matches(&line, GEM_LINE)?;
    let field = |i: usize| caps.str(i - 1).into_owned();
    let mut name_spec = field(1);
    if skill_id.as_ref().is_some_and(|id| data.skill(id).and_then(|e| e.base_type_name.as_deref()) != Some(name_spec.as_str())) {
        skill_id = None;
    }
    let mut skill_minion = None;
    let minion_name = matches(&name_spec, ": (.+)").map(|c| c.str(0).into_owned());
    let list = if name_spec.contains("Spectre") {
        name_spec = "Summon Spectre".into();
        Some(&mut pasted.spectres)
    } else if name_spec.contains("Companion") {
        name_spec = "Tamed Companion".into();
        Some(&mut pasted.beasts)
    } else {
        None
    };
    if let (Some(list), Some(minion_name)) = (list, minion_name) {
        if let Some((id, _)) = data.minions.iter().find(|(_, m)| m.name == minion_name) {
            if !list.contains(id) {
                list.push(id.clone());
            }
            skill_minion = Some(id.clone());
        }
    }
    let num = |i: usize, default: f64| pob_build::lua::lua_tonumber(&field(i)).unwrap_or(default);
    let mut gem = GemInstance {
        name_spec,
        level: num(2, 20.0),
        quality: num(3, 0.0),
        enabled: field(4) != "DISABLED",
        count: num(5, 1.0),
        corrupted: field(6) == "C",
        corrupt_level: num(7, 0.0),
        enable_global1: true,
        enable_global2: true,
        skill_minion_calcs: skill_minion.clone(),
        skill_minion,
        skill_id,
        ..Default::default()
    };
    resolve_by_name(&mut gem);
    Some(gem)
}

/// The name lookup of `ProcessSocketGroup` for gems that have neither a gem nor a skill id.
fn resolve_by_name(gem: &mut GemInstance) {
    if gem.gem_id.is_some() || gem.skill_id.is_some() || gem.name_spec.trim().is_empty() {
        return;
    }
    match find_skill_gem(&gem.name_spec) {
        Ok(found) => {
            gem.gem_id = Some(found.id.clone());
            gem.skill_id = Some(found.granted_effect_id.clone());
            gem.name_spec = gem_name(found).into_owned();
        }
        Err(msg) => gem.err_msg = Some(msg),
    }
}
