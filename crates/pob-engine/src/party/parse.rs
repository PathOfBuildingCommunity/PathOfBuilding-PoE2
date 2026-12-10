//! `PartyTab:ParseBuffs`: the text other builds export (`ExportedBuffs`) turned into the
//! party members' stats, buffs and enemy modifiers, plus the summaries shown when the
//! advanced boxes are hidden.

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_build::lua::lua_tonumber;
use pob_calc::model::{AllyBuff, PartyBuffs};
use pob_core::{KeywordFlag, Mod, ModFlag, ModTag, ModType, Table, TagType, Value};
use pob_lua_pattern::matches;

const DIVIDER: &str = "---------------------------";

/// `actor.modDB` and `actor.output` from the "Party Member Stats" box.
#[derive(Default)]
pub struct MemberStats {
    pub mods: Vec<Mod>,
    pub output: Table,
}

/// One box of buffs (`actor.Aura`, `actor.Curse`, ...): buffs by effect type
/// (`Aura`, `AuraDebuff`, `extraAura`, `otherEffects`, `Curse`, `Warcry`, `Link`), then name.
#[derive(Default)]
pub struct BuffList {
    pub groups: BTreeMap<String, BuffGroup>,
    pub limit: Option<f64>,
}

#[derive(Default)]
pub struct BuffGroup {
    pub buffs: BTreeMap<String, AllyBuff>,
    /// The `Vaal` sub-table.
    pub vaal: BTreeMap<String, AllyBuff>,
}

/// Which box a buff list was parsed from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuffKind {
    Aura,
    Curse,
    Warcry,
    Link,
}

/// `ParseBuffs(list, buf, "PartyMemberStats", output)`; `into` keeps the stats already parsed.
pub fn parse_member_stats(text: &str, into: &mut MemberStats) {
    for line in lua_lines(text) {
        if !line.contains('=') {
            if !line.is_empty() {
                into.mods.push(Mod::flag(line).with_source("Party"));
            }
            continue;
        }
        if let Some(c) = matches(line, "^([%w ]-%w+)%.([%w ]-%w+)=(.+)$") {
            let (outer, inner, value) = (c.str(0), c.str(1), c.str(2));
            let mut table = into.output.get(&outer).and_then(Value::as_table).cloned().unwrap_or_default();
            set_num(&mut table, &inner, lua_tonumber(&value));
            into.output.set(outer.as_ref(), Value::table(table));
        } else if line.contains('|') {
            let Some(c) = matches(line, "([%w ]-%w+)|(.+)=(.+)") else { continue };
            let key = c.str(0);
            let mut value = lua_tonumber(&c.str(2));
            for tag in c.str(1).split('|') {
                match tag {
                    "percent" => value = value.map(|v| v / 100.0),
                    "max" => {
                        let current = into.output.get(&key).and_then(Value::as_num).unwrap_or(1.0);
                        value = value.map(|v| v.max(current));
                    }
                    _ => {}
                }
            }
            set_num(&mut into.output, &key, value);
        } else if let Some(c) = matches(line, "([%w ]-%w+)=(.+)") {
            set_num(&mut into.output, &c.str(0), lua_tonumber(&c.str(1)));
        }
    }
}

fn set_num(table: &mut Table, key: &str, value: Option<f64>) {
    match value {
        Some(v) => table.set(key, v),
        None => {
            table.map.remove(key);
        }
    }
}

/// `ParseBuffs` for the Aura, Curse, Warcry and Link boxes.
pub fn parse_buff_list(text: &str, kind: BuffKind, list: &mut BuffList) {
    #[derive(PartialEq)]
    enum Mode {
        CurseLimit,
        Name,
        Effect,
        IsMark,
        Stats,
    }
    let mut mode = if kind == BuffKind::Curse { Mode::CurseLimit } else { Mode::Name };
    let mut current_name = String::new();
    let mut current_effect: Option<f64> = None;
    let mut is_mark = false;
    let mut current_type = match kind {
        BuffKind::Link => "Link",
        BuffKind::Warcry => "Warcry",
        _ => "Unknown",
    }
    .to_string();
    for line in lua_lines(text) {
        if line != "---" && line.contains("---") {
            continue;
        }
        if mode == Mode::CurseLimit && !line.is_empty() {
            list.limit = lua_tonumber(line);
            mode = Mode::Name;
        } else if mode == Mode::Name && !line.is_empty() {
            current_name = line.replace("_Debuff", "");
            current_effect = Some(0.0);
            if line == "extraAura" || line == "otherEffects" {
                current_type = line.to_string();
                mode = Mode::Stats;
            } else {
                current_type = "Unknown".into();
                mode = Mode::Effect;
            }
        } else if mode == Mode::Effect {
            current_effect = lua_tonumber(line);
            mode = if kind == BuffKind::Curse { Mode::IsMark } else { Mode::Stats };
        } else if mode == Mode::IsMark {
            is_mark = line == "true";
            mode = Mode::Stats;
        } else if line == "---" {
            mode = Mode::Name;
        } else if line.contains('|') && current_name != "SKIP" && !line.contains("MinionModifier|LIST") {
            let mut mod_line = line.to_string();
            if current_type == "otherEffects" {
                let Some(c) = matches(line, "([%w ']-%w+)|(%w+)|(.+)") else { continue };
                current_name = c.str(0).into_owned();
                current_effect = lua_tonumber(&c.str(1));
                mod_line = c.str(2).into_owned();
            }
            let Some(mut m) = parse_formatted_source_mod(&mod_line) else { continue };
            for tag in &m.tags {
                if tag.ty == TagType::GlobalEffect && !["Link", "Warcry", "otherEffects"].contains(&current_type.as_str()) {
                    current_type = tag.str("effectType").unwrap_or("nil").to_string();
                }
            }
            let group = list.groups.entry(current_type.clone()).or_default();
            let entries = if current_name.starts_with("Vaal") { &mut group.vaal } else { &mut group.buffs };
            match entries.get(&current_name) {
                None => {
                    entries.insert(current_name.clone(), new_buff(current_effect, is_mark));
                }
                Some(existing) if existing.effect_mult != current_effect => {
                    if lua_lt(existing.effect_mult, current_effect) {
                        entries.insert(current_name.clone(), new_buff(current_effect, false));
                    } else {
                        current_name = "SKIP".into();
                        continue;
                    }
                }
                Some(_) => {}
            }
            rename_source(&mut m, &current_name);
            if kind == BuffKind::Link {
                m.name = m.name.replace("Parent", "PartyMember");
                for tag in &mut m.tags {
                    if tag.str("actor") == Some("parent") {
                        tag.set("actor", "partyMembers");
                    }
                }
            }
            if let Some(buff) = entries.get_mut(&current_name) {
                buff.mod_list.push(Rc::new(m));
            }
        }
    }
}

fn new_buff(effect_mult: Option<f64>, is_mark: bool) -> AllyBuff {
    AllyBuff { effect_mult, mod_list: Vec::new(), is_mark }
}

/// `a < b` where a missing effect is Lua `nil` (an error in Lua; treated as not less).
fn lua_lt(a: Option<f64>, b: Option<f64>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a < b)
}

/// Item sources become `Party - <name>`; skill sources the build doesn't know are matched by
/// the buff's name with its words capitalised and joined.
fn rename_source(m: &mut Mod, buff_name: &str) {
    let Some(source) = m.source.clone() else { return };
    let mut source = source;
    if source.contains("Item") {
        let rest = matches(&source, "Item:(%d+):(.+)").map(|c| c.str(1).into_owned());
        source = format!("Party - {}", rest.unwrap_or_else(|| "nil".into()));
    }
    if source.contains("Skill")
        && let Some(c) = matches(&source, "Skill:(.+)")
    {
        let skill_id = c.str(0).into_owned();
        let data = pob_data::global();
        if data.skill(&skill_id).is_none() {
            let minimised: String = capitalise_words(buff_name).replace(' ', "");
            source = if data.skill(&minimised).is_some() { format!("Skill:{minimised}") } else { skill_id };
        }
    }
    m.source = Some(source);
}

/// `name:gsub(" %l", string.upper)`.
fn capitalise_words(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut after_space = false;
    for c in name.chars() {
        out.push(if after_space && c.is_ascii_lowercase() { c.to_ascii_uppercase() } else { c });
        after_space = c == ' ';
    }
    out
}

/// `ParseBuffs(enemyModList, buf, "EnemyConditions")`.
pub fn parse_enemy_conditions(text: &str, into: &mut Vec<Mod>) {
    for line in lua_lines(text).filter(|l| !l.is_empty()) {
        into.push(Mod::flag(line.replacen("Condition:", "Condition:Party:", usize::MAX)).with_source("Party"));
    }
}

/// `ParseBuffs(enemyModList, buf, "EnemyMods", label)`; returns the summary label.
pub fn parse_enemy_mods(text: &str, into: &mut Vec<Mod>) -> String {
    let mut summary: BTreeMap<String, Vec<(Value, ModType)>> = BTreeMap::new();
    let mut current_name = String::new();
    for line in lua_lines(text) {
        if !line.contains('|') {
            current_name = line.to_string();
            if !current_name.is_empty() {
                summary.entry(current_name.clone()).or_default();
            }
            continue;
        }
        let Some(mut m) = parse_formatted_source_mod(line) else { continue };
        m.source = Some(format!("Party{}", m.source.as_deref().unwrap_or_default()));
        summary.entry(current_name.clone()).or_default().push((m.value.clone(), m.ty));
        into.push(m);
    }
    let mut label = format!("^7{DIVIDER}");
    for (name, mods) in &summary {
        label.push_str(&format!("\n{name}:"));
        for (value, ty) in mods {
            let value = if value.truthy() { "True".to_string() } else { value.to_lua_string() };
            let ty = if *ty == ModType::Flag { "" } else { ty.as_str() };
            label.push_str(&format!(" {value} {ty}, "));
        }
    }
    label.push_str(if summary.is_empty() { "\n" } else { "\n---------------------------\n" });
    label
}

/// `modLib.parseFormattedSourceMod`: `value|source|name|type|flags|keywordFlags|tags`.
pub fn parse_formatted_source_mod(line: &str) -> Option<Mod> {
    let parts: Vec<&str> = line.split('|').collect();
    if parts.len() < 4 {
        return None;
    }
    let value = if parts[0] == "true" { Value::Bool(true) } else { Value::Num(lua_tonumber(parts[0]).unwrap_or(0.0)) };
    let ty = ModType::parse(parts[3])?;
    let mut m = Mod::new(parts[2], ty, value).with_source(parts[1]);
    m.flags = parts.get(4).and_then(|f| ModFlag::from_name(f)).unwrap_or(0);
    m.keyword_flags = parts.get(5).and_then(|f| KeywordFlag::from_name(f)).unwrap_or(0);
    m.tags = parse_tags(parts.get(6).copied());
    Some(m)
}

/// `modLib.parseTags`: `type=Condition/var=X,type=...`.
fn parse_tags(text: Option<&str>) -> Vec<ModTag> {
    let Some(text) = text.filter(|t| *t != "-") else { return Vec::new() };
    let mut tags = Vec::new();
    for group in text.split(',').filter(|g| !g.is_empty()) {
        let mut table = Table::new();
        for part in group.split('/').filter(|p| !p.is_empty()) {
            let Some(c) = matches(part, "^(%a+)=(.+)") else { continue };
            let (name, value) = (c.str(0), c.str(1));
            let value = match (name.as_ref(), value.as_ref()) {
                (_, "true") => Value::Bool(true),
                ("threshold", v) => lua_tonumber(v).map_or(Value::Nil, Value::Num),
                (_, v) => Value::Str(v.to_string()),
            };
            table.set(name.as_ref(), value);
        }
        if let Ok(tag) = ModTag::from_table(table) {
            tags.push(tag);
        }
    }
    tags
}

/// The Lua `buf:gmatch("([^\n]*)\n?")` lines, which end with an empty match.
fn lua_lines(text: &str) -> impl Iterator<Item = &str> {
    let trailing = (!text.ends_with('\n') && !text.is_empty()).then_some("");
    text.split('\n').chain(trailing)
}

/// The simple-view summary of a buff box (the `label` argument of `ParseBuffs`).
pub fn buff_label(list: &BuffList, kind: BuffKind) -> String {
    let names = |group: &str| -> Vec<String> {
        let Some(g) = list.groups.get(group) else { return Vec::new() };
        g.buffs.iter().chain(&g.vaal).map(|(name, b)| format!("{name}: {}%\n", effect_text(b))).collect()
    };
    if kind != BuffKind::Aura {
        let group = match kind {
            BuffKind::Curse => "Curse",
            BuffKind::Warcry => "Warcry",
            _ => "Link",
        };
        let mut lines: Vec<String> = list.groups.get(group).map_or_else(Vec::new, |g| {
            g.buffs.iter().map(|(name, b)| format!("{name}: {}%\n", effect_text(b))).collect()
        });
        if lines.is_empty() {
            return String::new();
        }
        lines.sort();
        return format!("^7{DIVIDER}\n{}{DIVIDER}\n", lines.concat());
    }
    let mut label = format!("^7{DIVIDER}\n");
    let auras = list.groups.get("Aura");
    let mut lines = names("Aura");
    if let Some(debuffs) = list.groups.get("AuraDebuff") {
        for (name, b) in &debuffs.buffs {
            if !auras.is_some_and(|a| a.buffs.contains_key(name)) {
                lines.push(format!("{name}: {}%\n", effect_text(b)));
            }
        }
        lines.extend(debuffs.vaal.iter().map(|(name, b)| format!("{name}: {}%\n", effect_text(b))));
    }
    if !lines.is_empty() {
        lines.sort();
        label.push_str(&lines.concat());
        label.push_str(&format!("{DIVIDER}\n"));
    }
    if let Some(extra) = list.groups.get("extraAura").and_then(|g| g.buffs.get("extraAura")) {
        label.push_str("extraAuras:\n");
        label.push_str(&mod_lines(&extra.mod_list));
        label.push_str(&format!("{DIVIDER}\n"));
    }
    if let Some(other) = list.groups.get("otherEffects") {
        label.push_str("otherEffects:\n");
        for buff in other.buffs.values() {
            label.push_str(&mod_lines(&buff.mod_list));
        }
        label.push_str(&format!("{DIVIDER}\n"));
    }
    label
}

fn effect_text(buff: &AllyBuff) -> String {
    buff.effect_mult.map_or_else(|| "nil".into(), pob_core::lua_fmt::num_to_string)
}

fn mod_lines(mods: &[Rc<Mod>]) -> String {
    mods.iter()
        .map(|m| {
            let ty = if m.ty == ModType::Flag { String::new() } else { format!("{} ", m.ty.as_str()) };
            format!("  {ty}{}: {}\n", m.name, m.value.to_lua_string())
        })
        .collect()
}

impl BuffList {
    /// Copies the groups the calculation reads into `env.partyMembers`.
    pub fn apply(&self, kind: BuffKind, buffs: &mut PartyBuffs) {
        let take = |name: &str| self.groups.get(name).map(|g| g.buffs.clone());
        let vaal = |name: &str| self.groups.get(name).map(|g| g.vaal.clone());
        match kind {
            BuffKind::Aura => {
                buffs.aura = take("Aura");
                buffs.aura_vaal = vaal("Aura");
                buffs.aura_debuff = take("AuraDebuff");
                buffs.aura_debuff_vaal = vaal("AuraDebuff");
                buffs.extra_aura = take("extraAura");
                buffs.other_effects = take("otherEffects");
            }
            BuffKind::Curse => {
                buffs.curse = take("Curse");
                buffs.curse_limit = self.limit;
            }
            BuffKind::Warcry => buffs.warcry = take("Warcry"),
            BuffKind::Link => buffs.link = take("Link"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_tagged_member_stats() {
        let mut stats = MemberStats::default();
        parse_member_stats("MovementSpeedMod|percent|max=129.6", &mut stats);
        let v = stats.output.get("MovementSpeedMod").and_then(Value::as_num).unwrap();
        assert!((v - 1.296).abs() < 1e-6);
    }

    #[test]
    fn nested_member_stats_are_kept() {
        let mut stats = MemberStats::default();
        parse_member_stats("MainHand.CritChance=4.5\nMainHand.Speed=1.2\nCondition:Onslaught", &mut stats);
        let main_hand = stats.output.get("MainHand").and_then(Value::as_table).unwrap().clone();
        assert_eq!(main_hand.get("CritChance").and_then(Value::as_num), Some(4.5));
        assert_eq!(main_hand.get("Speed").and_then(Value::as_num), Some(1.2));
        assert_eq!(stats.mods.len(), 1);
        assert_eq!(stats.mods[0].name, "Condition:Onslaught");
        assert_eq!(stats.mods[0].source.as_deref(), Some("Party"));
    }

    #[test]
    fn formatted_source_mods() {
        let m = parse_formatted_source_mod("10|Skill:Purity|FireResist|BASE|Attack|Aura|type=GlobalEffect/effectType=Aura,type=Condition/var=X")
            .unwrap();
        assert_eq!(m.value, Value::Num(10.0));
        assert_eq!(m.ty, ModType::Base);
        assert_eq!(m.flags, ModFlag::Attack);
        assert_eq!(m.keyword_flags, KeywordFlag::Aura);
        assert_eq!(m.tags.len(), 2);
        assert_eq!(m.tags[0].ty, TagType::GlobalEffect);
        assert_eq!(m.tags[1].str("var"), Some("X"));
        assert_eq!(pob_core::modifier::format_source_mod(&m), "10|Skill:Purity|FireResist|BASE|Attack|Aura|type=GlobalEffect/effectType=Aura,type=Condition/var=X");
        assert!(parse_formatted_source_mod("1|2|3").is_none());
    }

    const AURAS: &str = "Purity of Fire\n50\n10|Skill:PurityOfFire|FireResist|BASE|None|None|type=GlobalEffect/effectType=Aura\n---\n\
Purity of Fire\n40\n99|Skill:PurityOfFire|FireResist|BASE|None|None|type=GlobalEffect/effectType=Aura\n---\n\
Vaal Haste\n20\n5|Item:3:Ring|Speed|INC|None|None|type=GlobalEffect/effectType=Aura\n---\n\
extraAura\n1|Skill:X|Life|BASE|None|None|-\n---";

    #[test]
    fn aura_priority_vaal_and_label() {
        let mut list = BuffList::default();
        parse_buff_list(AURAS, BuffKind::Aura, &mut list);
        let aura = &list.groups["Aura"];
        let purity = &aura.buffs["Purity of Fire"];
        assert_eq!(purity.effect_mult, Some(50.0));
        assert_eq!(purity.mod_list.len(), 1, "the weaker copy is skipped");
        assert_eq!(purity.mod_list[0].value, Value::Num(10.0));
        let haste = &aura.vaal["Vaal Haste"];
        assert_eq!(haste.mod_list[0].source.as_deref(), Some("Party - Ring"));
        assert_eq!(list.groups["extraAura"].buffs["extraAura"].mod_list.len(), 1);
        let label = buff_label(&list, BuffKind::Aura);
        assert_eq!(
            label,
            format!("^7{DIVIDER}\nPurity of Fire: 50%\nVaal Haste: 20%\n{DIVIDER}\nextraAuras:\n  BASE Life: 1\n{DIVIDER}\n")
        );
        let mut buffs = PartyBuffs::default();
        list.apply(BuffKind::Aura, &mut buffs);
        assert!(buffs.aura.as_ref().unwrap().contains_key("Purity of Fire"));
        assert!(buffs.aura_vaal.as_ref().unwrap().contains_key("Vaal Haste"));
    }

    #[test]
    fn curses_with_limit_and_marks() {
        let text = "--- Curse Limit ---\n2\nVulnerability\n30\nfalse\n-5|Skill:Vulnerability|PhysicalDamageTaken|INC|None|None|type=GlobalEffect/effectType=Curse\n---\n\
Sniper's Mark\n100\ntrue\n10|Skill:SnipersMark|CritChance|INC|None|None|type=GlobalEffect/effectType=Curse\n---";
        let mut list = BuffList::default();
        parse_buff_list(text, BuffKind::Curse, &mut list);
        assert_eq!(list.limit, Some(2.0));
        let curses = &list.groups["Curse"].buffs;
        assert!(!curses["Vulnerability"].is_mark);
        assert!(curses["Sniper's Mark"].is_mark);
        assert_eq!(buff_label(&list, BuffKind::Curse), format!("^7{DIVIDER}\nSniper's Mark: 100%\nVulnerability: 30%\n{DIVIDER}\n"));
    }

    #[test]
    fn links_point_at_party_members() {
        let text = "Destructive Link\n100\n1|Skill:DestructiveLink|ParentCritChance|BASE|None|None|type=GlobalEffect/effectType=Link,type=ActorCondition/actor=parent/var=X\n---";
        let mut list = BuffList::default();
        parse_buff_list(text, BuffKind::Link, &mut list);
        let m = &list.groups["Link"].buffs["Destructive Link"].mod_list[0];
        assert_eq!(m.name, "PartyMemberCritChance");
        assert_eq!(m.tags[1].str("actor"), Some("partyMembers"));
    }

    #[test]
    fn enemy_conditions_and_mods() {
        let mut mods = Vec::new();
        parse_enemy_conditions("Condition:Shocked\n\nCondition:Chilled", &mut mods);
        assert_eq!(mods.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["Condition:Party:Shocked", "Condition:Party:Chilled"]);
        let label = parse_enemy_mods("Exposure\n-10|Skill:X|FireResist|BASE|None|None|-", &mut mods);
        assert_eq!(mods[2].source.as_deref(), Some("PartySkill:X"));
        assert_eq!(label, format!("^7{DIVIDER}\nExposure: True BASE, \n{DIVIDER}\n"));
        assert_eq!(parse_enemy_mods("", &mut mods), format!("^7{DIVIDER}\n"));
    }
}
