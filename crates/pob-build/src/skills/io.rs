//! `SkillsTab:Load` / `LoadSkill` / `Save`: the `<Skills>` section.

use std::collections::BTreeMap;

use pob_core::common::sanitise_text;
use pob_core::lua_fmt::num_to_string;

use super::{
    DEFAULT_GEM_LEVEL_LIST, GemInstance, RemovedKey, SHOW_SUPPORT_GEM_TYPE_LIST, SORT_GEM_TYPE_LIST, SkillsTab,
    SocketGroup,
};
use crate::lua::{lua_tonumber, tostring_opt};
use crate::xml::XmlNode;

type IndexLookup = BTreeMap<String, Vec<(f64, f64)>>;

impl SkillsTab {
    pub fn load(&mut self, xml: &XmlNode) {
        self.active_skill_set_id = 0;
        self.skill_sets.clear();
        self.skill_set_order.clear();
        let gem_level = if xml.attr("matchGemLevelToCharacterLevel") == Some("true") {
            "characterLevel"
        } else {
            xml.attr("defaultGemLevel").filter(|v| lua_tonumber(v).is_none()).unwrap_or("normalMaximum")
        };
        self.default_gem_level = select(&DEFAULT_GEM_LEVEL_LIST, gem_level);
        self.default_gem_quality = num(xml.attr("defaultGemQuality")).unwrap_or(0.0).clamp(0.0, 23.0);
        if let Some(v) = xml.attr("sortGemsByDPS") {
            self.sort_gems_by_dps = v == "true";
        }
        if let Some(v) = xml.attr("showLegacyGems") {
            self.show_legacy_gems = v == "true";
        }
        self.show_support_gem_types =
            select(&SHOW_SUPPORT_GEM_TYPE_LIST, xml.attr("showSupportGemTypes").unwrap_or("ALL"));
        self.sort_gems_by_dps_field =
            select(&SORT_GEM_TYPE_LIST, xml.attr("sortGemsByDPSField").unwrap_or("CombinedDPS"));
        for node in xml.nodes() {
            if node.elem == "Skill" {
                // Old format without skill sets
                if self.skill_set_order.is_empty() {
                    self.skill_set_order.push(1);
                    self.create_skill_set(Some(1), None);
                }
                self.load_skill(node, 1);
            }
            if node.elem == "SkillSet" {
                let id = num(node.attr("id")).map(|n| n as u32);
                let id = self.create_skill_set(id, None);
                self.skill_sets.get_mut(&id).expect("new set").title = node.attr("title").map(str::to_string);
                self.skill_set_order.push(id);
                for sub in node.nodes() {
                    self.load_skill(sub, id);
                }
            }
        }
        let active = num(xml.attr("activeSkillSet")).map(|n| n as u32).unwrap_or(1);
        self.set_active_skill_set(Some(active));
    }

    fn load_skill(&mut self, node: &XmlNode, set_id: u32) {
        if node.elem != "Skill" {
            return;
        }
        let a = |k: &str| node.attr(k);
        let mut group = SocketGroup {
            enabled: a("active") == Some("true") || a("enabled") == Some("true"),
            include_in_full_dps: a("includeInFullDPS").map(|v| v == "true"),
            group_count: num(a("groupCount")),
            label: a("label").map(str::to_string),
            source: a("source").map(str::to_string),
            slot: a("slot").map(str::to_string),
            // Absent means "not excluded"; `process_socket_group` resolves it to true.
            set1: a("set1").is_none_or(|v| v == "true"),
            set2: a("set2").is_none_or(|v| v == "true"),
            main_active_skill: Some(num(a("mainActiveSkill")).unwrap_or(1.0)),
            main_active_skill_calcs: Some(num(a("mainActiveSkillCalcs")).unwrap_or(1.0)),
            ..Default::default()
        };
        group.gem_list = node.nodes().map(load_gem).collect();
        if let (Some(part), Some(first)) = (a("skillPart"), group.gem_list.first_mut()) {
            first.skill_part = lua_tonumber(part);
        }
        Self::process_socket_group(&mut group);
        let Some(set) = self.skill_sets.get_mut(&set_id) else { return };
        if a("removed") == Some("true") {
            let key = RemovedKey {
                source: a("removedSource").unwrap_or_default().to_string(),
                slot: a("removedSlot").unwrap_or_default().to_string(),
                skill_id: a("removedSkillId").unwrap_or_default().to_string(),
            };
            set.removed_socket_groups.insert(key, group);
        } else {
            set.socket_groups.push(group);
        }
    }

    pub fn save(&self) -> XmlNode {
        let mut xml = XmlNode::new("Skills")
            .with_attr("activeSkillSet", self.active_skill_set_id.to_string())
            .with_attr("defaultGemLevel", &self.default_gem_level)
            .with_attr("defaultGemQuality", num_to_string(self.default_gem_quality))
            .with_attr("sortGemsByDPS", self.sort_gems_by_dps.to_string())
            .with_attr("showSupportGemTypes", &self.show_support_gem_types)
            .with_attr("sortGemsByDPSField", &self.sort_gems_by_dps_field)
            .with_attr("showLegacyGems", self.show_legacy_gems.to_string());
        for id in &self.skill_set_order {
            let Some(set) = self.skill_sets.get(id) else { continue };
            let mut child = XmlNode::new("SkillSet").with_attr("id", id.to_string());
            child.set_attr("title", set.title.clone());
            for group in &set.socket_groups {
                child.push(save_group(group, None));
            }
            for (key, group) in &set.removed_socket_groups {
                child.push(save_group(group, Some(key)));
            }
            xml.push(child);
        }
        xml
    }
}

fn load_gem(child: &XmlNode) -> GemInstance {
    let data = pob_data::global();
    let a = |k: &str| child.attr(k);
    let mut gem = GemInstance { name_spec: sanitise_text(a("nameSpec").unwrap_or_default()), ..Default::default() };
    if let Some(game_id) = a("gemId") {
        // Without a stored variant (or with an unknown one) the first variant is
        // assumed; Lua takes whichever `pairs` yields first.
        let resolved = data
            .gems_by_game_id
            .get(game_id)
            .and_then(|variants| a("variantId").and_then(|v| variants.get(v)).or_else(|| variants.values().next()));
        if let Some(gem_id) = resolved {
            gem.gem_id = Some(gem_id.clone());
            gem.skill_id = Some(data.gems[gem_id].granted_effect_id.clone());
        }
    } else if let Some(effect) = a("skillId").and_then(|id| data.skill(id)) {
        gem.gem_id = data.gem_for_skill.get(&effect.id).cloned();
        gem.skill_id = Some(effect.id.clone());
        gem.name_spec = effect.name.clone();
    }
    gem.level = num(a("level"));
    gem.quality = num(a("quality"));
    gem.note = a("note").map(str::to_string);
    gem.enabled = a("enabled").is_none_or(|v| v == "true");
    gem.enable_global1 = a("enableGlobal1").is_none_or(|v| v == "true");
    gem.enable_global2 = a("enableGlobal2") == Some("true");
    gem.count = num(a("count")).unwrap_or(1.0);
    gem.skill_part = num(a("skillPart"));
    gem.skill_part_calcs = num(a("skillPartCalcs"));
    gem.skill_stage_count = num(a("skillStageCount"));
    gem.skill_stage_count_calcs = num(a("skillStageCountCalcs"));
    gem.skill_mine_count = num(a("skillMineCount"));
    gem.skill_mine_count_calcs = num(a("skillMineCountCalcs"));
    gem.skill_minion = a("skillMinion").map(str::to_string);
    gem.skill_minion_calcs = a("skillMinionCalcs").map(str::to_string);
    gem.skill_minion_item_set = num(a("skillMinionItemSet"));
    gem.skill_minion_item_set_calcs = num(a("skillMinionItemSetCalcs"));
    gem.skill_minion_skill = num(a("skillMinionSkill"));
    gem.skill_minion_skill_calcs = num(a("skillMinionSkillCalcs"));
    gem.corrupted = a("corrupted") == Some("true");
    gem.corrupt_level = num(a("corruptLevel")).unwrap_or(0.0);
    // The statSetIndex attributes are read and then discarded by the Lua loader.
    let mut stat_set = BTreeMap::new();
    let mut stat_set_calcs = BTreeMap::new();
    let mut lookup = IndexLookup::new();
    let mut lookup_calcs = IndexLookup::new();
    for sub in child.nodes() {
        let Some(effect) = sub.attr("grantedEffect") else { continue };
        match sub.elem.as_str() {
            "StatSetIndex" => set_index(&mut stat_set, effect, num(sub.attr("index"))),
            "StatSetCalcsIndex" => set_index(&mut stat_set_calcs, effect, num(sub.attr("index"))),
            "MinionSkillIndexLookup" => {
                lookup.insert(effect.to_string(), index_map(sub));
            }
            "MinionSkillIndexLookupCalcs" => {
                lookup_calcs.insert(effect.to_string(), index_map(sub));
            }
            _ => {}
        }
    }
    gem.stat_set = Some(stat_set);
    gem.stat_set_calcs = Some(stat_set_calcs);
    gem.skill_minion_skill_stat_set_index_lookup = Some(lookup);
    gem.skill_minion_skill_stat_set_index_lookup_calcs = Some(lookup_calcs);
    gem
}

fn set_index(map: &mut BTreeMap<String, f64>, effect: &str, index: Option<f64>) {
    match index {
        Some(i) => map.insert(effect.to_string(), i),
        None => map.remove(effect),
    };
}

/// `MinionSkillIndexMap` children as (skill index, stat set index); entries whose
/// numbers do not parse are dropped like `t[nil] = v` would fail to store them.
fn index_map(node: &XmlNode) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for map in node.nodes() {
        let (Some(k), Some(v)) = (num(map.attr("skillIndex")), num(map.attr("statSetIndex"))) else { continue };
        match out.iter_mut().find(|(ek, _)| *ek == k) {
            Some(entry) => entry.1 = v,
            None => out.push((k, v)),
        }
    }
    out
}

fn save_group(group: &SocketGroup, removed: Option<&RemovedKey>) -> XmlNode {
    let mut node = XmlNode::new("Skill")
        .with_attr("enabled", group.enabled.to_string())
        .with_attr("includeInFullDPS", opt_bool(group.include_in_full_dps))
        .with_attr("set1", group.set1.to_string())
        .with_attr("set2", group.set2.to_string())
        .with_attr("mainActiveSkill", tostring_opt(group.main_active_skill))
        .with_attr("mainActiveSkillCalcs", tostring_opt(group.main_active_skill_calcs));
    node.set_attr("groupCount", group.group_count.map(num_to_string));
    node.set_attr("label", group.label.clone());
    node.set_attr("slot", group.slot.clone());
    node.set_attr("source", group.source.clone());
    if let Some(key) = removed {
        node.set_attr("removed", Some("true"));
        node.set_attr("removedSource", Some(key.source.clone()));
        node.set_attr("removedSlot", Some(key.slot.clone()));
        node.set_attr("removedSkillId", Some(key.skill_id.clone()));
    }
    for gem in &group.gem_list {
        node.push(save_gem(gem));
    }
    node
}

fn save_gem(gem: &GemInstance) -> XmlNode {
    let data = pob_data::global();
    let gem_data = gem.gem_data.as_deref().and_then(|id| data.gem(id));
    let mut node = XmlNode::new("Gem")
        .with_attr("nameSpec", &gem.name_spec)
        .with_attr("level", tostring_opt(gem.level))
        .with_attr("quality", tostring_opt(gem.quality))
        .with_attr("enabled", gem.enabled.to_string())
        .with_attr("enableGlobal1", gem.enable_global1.to_string())
        .with_attr("enableGlobal2", gem.enable_global2.to_string())
        .with_attr("count", num_to_string(gem.count))
        .with_attr("corrupted", gem.corrupted.to_string())
        .with_attr("corruptLevel", num_to_string(gem.corrupt_level));
    node.set_attr("skillId", gem.skill_id.clone());
    node.set_attr("gemId", gem_data.map(|g| g.game_id.clone()));
    node.set_attr("variantId", gem_data.map(|g| g.variant_id.clone()));
    // `tostring(statSet.index)`: "nil" unless a granted effect is literally named "index".
    node.set_attr("statSetIndex", gem.stat_set.as_ref().map(|s| tostring_opt(s.get("index").copied())));
    node.set_attr("statSetIndexCalcs", gem.stat_set_calcs.as_ref().map(|s| tostring_opt(s.get("index").copied())));
    for (key, value) in [
        ("skillPart", gem.skill_part),
        ("skillPartCalcs", gem.skill_part_calcs),
        ("skillStageCount", gem.skill_stage_count),
        ("skillStageCountCalcs", gem.skill_stage_count_calcs),
        ("skillMineCount", gem.skill_mine_count),
        ("skillMineCountCalcs", gem.skill_mine_count_calcs),
        ("skillMinionItemSet", gem.skill_minion_item_set),
        ("skillMinionItemSetCalcs", gem.skill_minion_item_set_calcs),
        ("skillMinionSkill", gem.skill_minion_skill),
        ("skillMinionSkillCalcs", gem.skill_minion_skill_calcs),
    ] {
        node.set_attr(key, value.map(num_to_string));
    }
    node.set_attr("skillMinion", gem.skill_minion.clone());
    node.set_attr("skillMinionCalcs", gem.skill_minion_calcs.clone());
    node.set_attr("note", gem.note.clone().filter(|n| !n.is_empty()));
    for (elem, map) in [("StatSetIndex", &gem.stat_set), ("StatSetCalcsIndex", &gem.stat_set_calcs)] {
        for (effect, index) in map.iter().flatten() {
            node.push(XmlNode::new(elem).with_attr("grantedEffect", effect).with_attr("index", num_to_string(*index)));
        }
    }
    for (elem, lookup) in [
        ("MinionSkillIndexLookup", &gem.skill_minion_skill_stat_set_index_lookup),
        ("MinionSkillIndexLookupCalcs", &gem.skill_minion_skill_stat_set_index_lookup_calcs),
    ] {
        for (effect, map) in lookup.iter().flatten() {
            let mut child = XmlNode::new(elem).with_attr("grantedEffect", effect);
            for (k, v) in map {
                child.push(
                    XmlNode::new("MinionSkillIndexMap")
                        .with_attr("skillIndex", num_to_string(*k))
                        .with_attr("statSetIndex", num_to_string(*v)),
                );
            }
            node.push(child);
        }
    }
    node
}

/// A dropdown `SelByValue`: unknown values leave the first entry selected.
fn select(list: &[(&str, &str)], value: &str) -> String {
    list.iter().find(|(v, _)| *v == value).unwrap_or(&list[0]).0.to_string()
}

fn num(v: Option<&str>) -> Option<f64> {
    v.and_then(lua_tonumber)
}

fn opt_bool(v: Option<bool>) -> String {
    v.map_or_else(|| "nil".to_string(), |b| b.to_string())
}
