//! The skills half of `ImportTab:ImportItemsAndSkills`: a socket group per skill of the
//! character, with the state of matching groups carried over from before the import.

use std::collections::HashMap;

use pob_build::skills::{GemInstance, SkillsTab, SocketGroup};
use pob_core::common::sanitise_text;
use pob_data::ItemBase;
use pob_lua_pattern::matches;
use serde_json::Value as Json;

use super::json::{JsonExt, escape_ggg_string, lua_number};

const SPECTRE_GEM: &str = "Metadata/Items/Gems/SkillGemSummonSpectre";
const COMPANION_GEM: &str = "Metadata/Items/Gems/SkillGemSummonBeast";

/// The equipped weapons the character's default attacks depend on.
#[derive(Clone, Copy, Default)]
pub struct Weapons {
    pub main: Option<&'static ItemBase>,
    pub off: Option<&'static ItemBase>,
    pub main_swap: Option<&'static ItemBase>,
    pub off_swap: Option<&'static ItemBase>,
}

/// Minions a skill import selects, added to the build's spectre and beast lists.
#[derive(Default)]
pub struct ImportedMinions {
    pub spectres: Vec<String>,
    pub beasts: Vec<String>,
}

/// The socket groups before a reimport: the skill order and each group's state.
pub struct PriorSkills {
    order: Vec<String>,
    states: HashMap<String, Vec<(SocketGroup, bool)>>,
}

impl PriorSkills {
    /// Takes the groups out of the skill set, remembering what a reimport restores.
    pub fn take(groups: &mut Vec<SocketGroup>, main_socket_group: f64) -> Self {
        let order = groups.iter().flat_map(|g| &g.gem_list).filter_map(active_effect_name).collect();
        let mut states: HashMap<String, Vec<(SocketGroup, bool)>> = HashMap::new();
        for (index, group) in groups.drain(..).enumerate() {
            let is_main = index as f64 + 1.0 == main_socket_group;
            states.entry(reimport_key(&group)).or_default().push((group, is_main));
        }
        Self { order, states }
    }

    /// Sorts the new groups by the old skill order, then restores the state of groups whose
    /// gems match an old group. Returns the restored main group's 1-based index.
    pub fn restore(mut self, groups: &mut [SocketGroup]) -> Option<f64> {
        groups.sort_by_key(|g| {
            let order = g.gem_list.iter().filter_map(active_effect_name).filter_map(|n| self.order.iter().position(|o| *o == n)).min();
            (order.is_none(), order)
        });
        let mut main = None;
        for (index, group) in groups.iter_mut().enumerate() {
            let Some(states) = self.states.get_mut(&reimport_key(group)).filter(|s| !s.is_empty()) else { continue };
            let (state, is_main) = states.remove(0);
            apply_group_state(group, state);
            if is_main {
                main = Some(index as f64 + 1.0);
            }
        }
        main
    }
}

/// Builds a socket group per skill of the character's `skills` list.
pub fn import_skill_groups(skills: &[Json], weapons: &Weapons, minions: &mut ImportedMinions) -> Vec<SocketGroup> {
    let mut groups = Vec::new();
    for skill in skills {
        let Some(gem) = gem_instance(skill, weapons, minions) else { continue };
        let mut group = SocketGroup { enabled: true, label: Some(String::new()), gem_list: vec![gem], ..Default::default() };
        group.gem_list.extend(skill.array("socketedItems").iter().filter_map(|s| gem_instance(s, weapons, minions)));
        SkillsTab::process_socket_group(&mut group);
        groups.push(group);
    }
    groups
}

/// `GuessMainSocketGroup`: the first of the largest groups, 1-based.
pub fn guess_main_socket_group(groups: &[SocketGroup]) -> f64 {
    let mut best = (0, 1);
    for (index, group) in groups.iter().enumerate() {
        if group.gem_list.len() > best.0 {
            best = (group.gem_list.len(), index + 1);
        }
    }
    best.1 as f64
}

/// `getSocketGroupReimportKey`: the gem count and lower-cased gem names.
fn reimport_key(group: &SocketGroup) -> String {
    let names: Vec<String> = group.gem_list.iter().map(|g| g.name_spec.to_lowercase()).collect();
    format!("{}\u{1f}{}", group.gem_list.len(), names.join("\u{1f}"))
}

fn active_effect_name(gem: &GemInstance) -> Option<String> {
    gem.effect().filter(|e| !e.support).map(|e| e.name.clone())
}

/// `applySocketGroupReimportState`.
fn apply_group_state(group: &mut SocketGroup, state: SocketGroup) {
    group.enabled = state.enabled;
    group.include_in_full_dps = state.include_in_full_dps;
    group.group_count = state.group_count;
    group.label = state.label;
    group.main_active_skill = state.main_active_skill;
    group.main_active_skill_calcs = state.main_active_skill_calcs;
    for (gem, old) in group.gem_list.iter_mut().zip(state.gem_list) {
        apply_gem_state(gem, old);
    }
}

/// `applyGemReimportState`.
fn apply_gem_state(gem: &mut GemInstance, old: GemInstance) {
    gem.enabled = old.enabled;
    gem.count = old.count;
    gem.stat_set = old.stat_set;
    gem.stat_set_calcs = old.stat_set_calcs;
    gem.skill_part = old.skill_part;
    gem.skill_part_calcs = old.skill_part_calcs;
    gem.skill_stage_count = old.skill_stage_count;
    gem.skill_stage_count_calcs = old.skill_stage_count_calcs;
    gem.skill_mine_count = old.skill_mine_count;
    gem.skill_mine_count_calcs = old.skill_mine_count_calcs;
    gem.skill_minion = old.skill_minion;
    gem.skill_minion_calcs = old.skill_minion_calcs;
    gem.skill_minion_item_set = old.skill_minion_item_set;
    gem.skill_minion_item_set_calcs = old.skill_minion_item_set_calcs;
    gem.skill_minion_skill = old.skill_minion_skill;
    gem.skill_minion_skill_calcs = old.skill_minion_skill_calcs;
    gem.skill_minion_skill_stat_set_index_lookup = old.skill_minion_skill_stat_set_index_lookup;
    gem.skill_minion_skill_stat_set_index_lookup_calcs = old.skill_minion_skill_stat_set_index_lookup_calcs;
    gem.enable_global1 = old.enable_global1;
    gem.enable_global2 = old.enable_global2;
}

/// `funcGetGemInstance`: the gem of a skill entry, or `None` when the game data has no gem
/// for it.
fn gem_instance(skill: &Json, weapons: &Weapons, minions: &mut ImportedMinions) -> Option<GemInstance> {
    let data = pob_data::global();
    let support = skill.flag("support");
    let type_line = sanitise_text(skill.str("typeLine").unwrap_or_default()) + if support { " Support" } else { "" };
    let gem_id = if type_line.starts_with("Spectre:") {
        Some(SPECTRE_GEM.to_string())
    } else if type_line.starts_with("Companion:") {
        Some(COMPANION_GEM.to_string())
    } else if type_line.contains("Mace Strike") {
        mace_strike_gem(skill, weapons)
    } else if type_line.contains("Spear Stab") {
        spear_stab_gem(weapons)
    } else {
        data.gem_for_base_name.get(&type_line.to_lowercase()).cloned()
    }?;
    let gem_data = data.gem(&gem_id)?;
    let mut gem = GemInstance {
        enable_global2: true,
        corrupted: skill.flag("corrupted"),
        gem_id: Some(gem_id.clone()),
        ..GemInstance::new(&gem_data.name, 20.0, 0.0)
    };
    if let Some(name) = type_line.strip_prefix("Spectre: ") {
        let reservation = reservation(skill, "(%d+)");
        select_minion(&mut gem, &mut minions.spectres, name, |m| m.spectre_reservation, reservation);
    }
    if let Some(name) = type_line.strip_prefix("Companion: ") {
        let reservation = reservation(skill, "([%d%.]+)%%?");
        select_minion(&mut gem, &mut minions.beasts, name, |m| m.companion_reservation, reservation);
    }
    apply_level_and_quality(&mut gem, skill.array("properties"));
    Some(gem)
}

/// The default attack variant for Mace Strike: the skill's weapon requirement, else the
/// equipped weapons. Facebreaker uses the one-handed variant when no mace is equipped.
fn mace_strike_gem(skill: &Json, weapons: &Weapons) -> Option<String> {
    let required = skill.array("weaponRequirements").first().and_then(first_value).map(|v| escape_ggg_string(&v));
    let two_hand = |base: Option<&ItemBase>| base.is_some_and(|b| b.item_type == "Two Hand Mace");
    let main_type = if required.as_deref() == Some("Two Hand Mace") || two_hand(weapons.main) { "Two Hand Mace" } else { "One Hand Mace" };
    let off_type = match weapons.off {
        Some(base) if required.as_deref() != Some("Two Hand Mace") => base.item_type.as_str(),
        _ => "Unarmed",
    };
    let skills = pob_data::global().character_melee_skills.get(main_type);
    let variants = if skills.get(off_type).is_nil() { skills.get("Unarmed") } else { skills.get(off_type) };
    first_melee_gem(variants)
}

/// The Spear Stab variant: with a buckler in the off hand of the set holding the spear.
fn spear_stab_gem(weapons: &Weapons) -> Option<String> {
    let is_spear = |base: Option<&ItemBase>| base.is_some_and(|b| b.item_type == "Spear");
    let off = if !is_spear(weapons.main) && is_spear(weapons.main_swap) { weapons.off_swap } else { weapons.off };
    let off_type = if off.is_some_and(|b| b.tags.contains("buckler")) { "Buckler" } else { "Unarmed" };
    first_melee_gem(pob_data::global().character_melee_skills.get("Spear").get(off_type))
}

/// The gem id of the first entry of a `characterMeleeSkills` list of game ids.
fn first_melee_gem(game_ids: &pob_core::Value) -> Option<String> {
    let data = pob_data::global();
    let game_id = game_ids.idx(1).as_str()?;
    data.gems_by_game_id.get(game_id)?.values().next().cloned()
}

/// The reservation a minion skill's `Reservation` property shows ("42 [Spirit]").
fn reservation(skill: &Json, pattern: &str) -> Option<f64> {
    let property = skill.array("properties").iter().find(|p| p.str("name") == Some("Reservation"))?;
    let value = first_value(property)?;
    matches(&value, pattern).and_then(|c| lua_number(&c.str(0)))
}

/// Selects the minion of that name and reservation and adds it to the build's list.
fn select_minion(
    gem: &mut GemInstance,
    list: &mut Vec<String>,
    name: &str,
    reservation_of: impl Fn(&pob_data::MinionData) -> Option<f64>,
    reservation: Option<f64>,
) {
    let data = pob_data::global();
    let spectres = data.minions.values().filter(|m| m.limit.as_deref() == Some("ActiveSpectreLimit"));
    let Some(minion) = spectres.into_iter().find(|m| m.name == name && reservation_of(m) == reservation) else { return };
    if !list.contains(&minion.id) {
        list.push(minion.id.clone());
    }
    gem.skill_minion = Some(minion.id.clone());
    gem.skill_minion_calcs = Some(minion.id.clone());
}

/// The gem level (the "from Gem" level when shown), corruption levels and quality.
fn apply_level_and_quality(gem: &mut GemInstance, properties: &[Json]) {
    let value_at = |i: usize| properties.get(i).and_then(first_value).unwrap_or_default();
    let capture = |text: String, pattern: &str| matches(&text, pattern).and_then(|c| lua_number(&c.str(0)));
    for (i, property) in properties.iter().enumerate() {
        let name = property.str("name").unwrap_or_default();
        if name == "Level" {
            gem.level = capture(value_at(i + 1), "(%d+) Levels? from Gem").or_else(|| capture(value_at(i), "(%d+)"));
            gem.corrupt_level = capture(value_at(i + 2), "(-?%d+) Levels? from Corruption").unwrap_or(0.0);
        } else if escape_ggg_string(name) == "Quality" {
            gem.quality = capture(value_at(i), "(%d+)");
        }
    }
}

/// `values[1][1]` of a property, as text.
fn first_value(property: &Json) -> Option<String> {
    match property.array("values").first()?.get(0)? {
        Json::String(s) => Some(s.clone()),
        Json::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn gem_entry(support: bool, type_line: &str, level: u32) -> Json {
        json!({
            "support": support,
            "typeLine": type_line,
            "properties": [
                { "name": "Level", "values": [[level.to_string(), 0]] },
                { "name": "Quality", "values": [["+0%", 0]] },
            ],
        })
    }

    fn import(skills: &[Json], weapons: &Weapons) -> Vec<SocketGroup> {
        import_skill_groups(skills, weapons, &mut ImportedMinions::default())
    }

    fn base(name: &str) -> Option<&'static ItemBase> {
        Some(pob_data::global().get_item_base(name).unwrap_or_else(|| panic!("base {name}")))
    }

    #[test]
    fn imports_groups_with_levels_and_supports() {
        let mut effigy = gem_entry(false, "Dark Effigy", 2);
        effigy["socketedItems"] = json!([gem_entry(true, "Controlled Destruction", 1)]);
        let groups = import(&[effigy, gem_entry(false, "Fireball", 20)], &Weapons::default());
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].gem_list.len(), 2);
        assert_eq!(groups[0].gem_list[0].name_spec, "Dark Effigy");
        assert_eq!(groups[0].gem_list[0].level, Some(2.0));
        assert_eq!(groups[0].gem_list[1].name_spec, "Controlled Destruction");
        assert_eq!(guess_main_socket_group(&groups), 1.0);
    }

    #[test]
    fn reads_gem_levels_from_gem_and_corruption() {
        let mut skill = gem_entry(false, "Fireball", 22);
        skill["properties"] = json!([
            { "name": "Level", "values": [["22", 0]] },
            { "name": "", "values": [["19 Levels from Gem", 0]] },
            { "name": "", "values": [["1 Level from Corruption", 0]] },
            { "name": "[Quality]", "values": [["+13%", 0]] },
        ]);
        let groups = import(&[skill], &Weapons::default());
        let gem = &groups[0].gem_list[0];
        assert_eq!((gem.level, gem.corrupt_level, gem.quality), (Some(19.0), 1.0, Some(13.0)));
    }

    /// TestImportReimport: "resolves imported default attack variants from equipment when
    /// weapon requirements are absent".
    #[test]
    fn resolves_default_attack_variants() {
        let cases: [(Option<&str>, Option<&str>, &str, &str, bool); 9] = [
            (None, None, "1HMace", "Mace Strike", false),
            (Some("Wooden Club"), None, "1HMace", "Mace Strike", false),
            (Some("Wooden Club"), Some("Splintered Tower Shield"), "1HMace", "Mace Strike", false),
            (Some("Wooden Club"), Some("Wooden Club"), "MaceMace", "Mace Strike", false),
            (Some("Ironwood Greathammer"), None, "2HMace", "Mace Strike", false),
            (Some("Hardwood Spear"), None, "Spear", "Spear Stab", false),
            (Some("Hardwood Spear"), Some("Leather Buckler"), "SpearOffHand", "Spear Stab", false),
            (Some("Hardwood Spear"), Some("Splintered Tower Shield"), "Spear", "Spear Stab", false),
            (Some("Hardwood Spear"), Some("Leather Buckler"), "SpearOffHand", "Spear Stab", true),
        ];
        for (main, off, variant, skill_name, swap) in cases {
            let weapons = if swap {
                Weapons { main: base("Crude Bow"), off: None, main_swap: main.and_then(base), off_swap: off.and_then(base) }
            } else {
                Weapons { main: main.and_then(base), off: off.and_then(base), ..Default::default() }
            };
            let mut skill = gem_entry(false, skill_name, 1);
            skill["socketedItems"] = json!([gem_entry(true, "Minion Pact I", 1)]);
            let groups = import(&[skill], &weapons);
            let gem = &groups[0].gem_list[0];
            assert_eq!(gem.gem_id.as_deref(), Some(format!("Metadata/Items/Gems/SkillGemPlayerDefault{variant}").as_str()), "{main:?} {off:?}");
            assert_eq!(groups[0].gem_list.len(), 2);
            assert_eq!(groups[0].gem_list[1].name_spec, "Minion Pact I");
        }
    }

    /// TestImportReimport: "keeps an imported shield equipped with Bringer of Rain and a
    /// two-handed mace".
    #[test]
    fn weapon_requirement_picks_two_handed_mace_strike() {
        let mut skill = gem_entry(false, "Mace Strike", 20);
        skill["weaponRequirements"] = json!([{ "name": "", "values": [["[Mace|Two Hand Mace]", 0]] }]);
        let weapons = Weapons { off: base("Glacial Fortress"), ..Default::default() };
        let groups = import(&[skill], &weapons);
        assert_eq!(groups[0].gem_list[0].gem_id.as_deref(), Some("Metadata/Items/Gems/SkillGemPlayerDefault2HMace"));
    }

    /// TestImportReimport: "preserves two socket groups when reimporting items and skills",
    /// "preserves full DPS state and manually disabled gems".
    #[test]
    fn reimport_restores_group_state_and_order() {
        let mut effigy = gem_entry(false, "Dark Effigy", 1);
        effigy["socketedItems"] = json!([gem_entry(true, "Controlled Destruction", 1)]);
        let fireball = gem_entry(false, "Fireball", 20);
        let mut old = import(&[effigy.clone(), fireball.clone()], &Weapons::default());
        old[0].include_in_full_dps = Some(true);
        old[0].main_active_skill = Some(2.0);
        old[0].gem_list[1].enabled = false;
        old[1].enabled = false;
        let prior = PriorSkills::take(&mut old, 2.0);
        assert!(old.is_empty());

        effigy["properties"][0]["values"][0][0] = json!("2");
        let mut groups = import(&[fireball, effigy], &Weapons::default());
        assert_eq!(prior.restore(&mut groups), Some(2.0));
        assert_eq!(groups[0].gem_list[0].name_spec, "Dark Effigy");
        assert_eq!(groups[0].include_in_full_dps, Some(true));
        assert_eq!(groups[0].main_active_skill, Some(2.0));
        assert_eq!(groups[0].gem_list[0].level, Some(2.0));
        assert!(!groups[0].gem_list[1].enabled);
        assert!(!groups[1].enabled);
    }
}
