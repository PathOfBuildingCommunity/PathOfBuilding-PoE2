//! `ConfigTab:Load` / `ConfigTab:Save`: the `<Config>` section.

use std::collections::BTreeMap;

use anyhow::{Result, bail};
use pob_lua_pattern::{replace, replace_with};

use super::{ConfigTab, ConfigValue, CustomModBlock};
use crate::lua::lua_tonumber;
use crate::xml::{XmlChild, XmlNode};

impl ConfigTab {
    pub fn load(&mut self, xml: &XmlNode) -> Result<()> {
        self.active_config_set_id = 1;
        self.config_sets.clear();
        // Lua stores set ids at the position of the <ConfigSet> among all children,
        // starting from { 1 }; `ipairs` later stops at the first gap.
        let mut order: BTreeMap<usize, u32> = BTreeMap::from([(1, 1)]);
        if xml.empty {
            self.create_config_set(Some(1), Some("Default"));
        }
        for (index, child) in xml.children.iter().enumerate() {
            let XmlChild::Node(node) = child else { continue };
            if node.elem != "ConfigSet" {
                if !self.config_sets.contains_key(&1) {
                    self.create_config_set(Some(1), Some("Default"));
                }
                if node.elem == "CustomModifierBlock" {
                    let block = custom_block(node);
                    self.config_sets.get_mut(&1).expect("set 1").custom_mods.push(block);
                } else {
                    self.load_entry(node, 1)?;
                }
                continue;
            }
            let Some(id) = node.attr("id").and_then(lua_tonumber) else { bail!("'ConfigSet' element with invalid id") };
            let id = id as u32;
            self.create_config_set(Some(id), Some(node.attr("title").unwrap_or("Default")));
            order.insert(index + 1, id);
            self.config_sets.get_mut(&id).expect("new set").custom_mods.clear();
            for child in node.nodes() {
                if child.elem == "CustomModifierBlock" {
                    let block = custom_block(child);
                    self.config_sets.get_mut(&id).expect("new set").custom_mods.push(block);
                } else {
                    self.load_entry(child, id)?;
                }
            }
        }
        self.config_set_order = (1..).map_while(|i| order.get(&i).copied()).collect();
        self.migrate_legacy_custom_mods();
        let active = xml.attr("activeConfigSet").and_then(lua_tonumber).map(|n| n as u32).unwrap_or(1);
        self.set_active_config_set(Some(active));
        Ok(())
    }

    fn load_entry(&mut self, node: &XmlNode, set_id: u32) -> Result<()> {
        let is_input = node.elem == "Input";
        if !is_input && node.elem != "Placeholder" {
            return Ok(());
        }
        let Some(name) = node.attr("name") else { bail!("'{}' element missing name attribute", node.elem) };
        let Some(set) = self.config_sets.get_mut(&set_id) else { bail!("config set {set_id} does not exist") };
        if let Some(number) = node.attr("number") {
            let target = if is_input { &mut set.input } else { &mut set.placeholder };
            match lua_tonumber(number) {
                Some(n) => target.insert(name.to_string(), ConfigValue::Num(n)),
                None => target.remove(name),
            };
        } else if let Some(string) = node.attr("string") {
            // A string placeholder is stored as an input, as the Lua loader does.
            set.input.insert(name.to_string(), ConfigValue::Str(legacy_string_input(name, string, is_input)));
        } else if is_input && let Some(boolean) = node.attr("boolean") {
            set.input.insert(name.to_string(), ConfigValue::Bool(boolean == "true"));
        } else {
            bail!("'{}' element missing number, string or boolean attribute", node.elem);
        }
        Ok(())
    }

    /// Builds saved before custom modifier blocks keep their text in the
    /// `customMods` input; it becomes the single "Default" block.
    fn migrate_legacy_custom_mods(&mut self) {
        let order = self.config_set_order.clone();
        for id in order {
            let Some(set) = self.config_sets.get_mut(&id) else { continue };
            let legacy = set.input.get("customMods").map(ConfigValue::to_lua_string).unwrap_or_default();
            let blank =
                set.custom_mods.is_empty() || (set.custom_mods.len() == 1 && set.custom_mods[0].text.is_empty());
            if !legacy.is_empty() && blank {
                set.custom_mods = vec![CustomModBlock::default_block(&legacy)];
            } else if set.custom_mods.is_empty() {
                set.custom_mods = vec![CustomModBlock::default_block("")];
            }
            set.input.remove("customMods");
        }
    }

    pub fn save(&self) -> XmlNode {
        let mut xml = XmlNode::new("Config").with_attr("activeConfigSet", self.active_config_set_id.to_string());
        for id in &self.config_set_order {
            let Some(set) = self.config_sets.get(id) else { continue };
            let mut child = XmlNode::new("ConfigSet").with_attr("id", id.to_string());
            child.set_attr("title", set.title.clone());
            for (name, value) in &set.input {
                if Some(value) == self.default_state(name, Some(value.lua_type())).as_ref() {
                    continue;
                }
                let key = match value {
                    ConfigValue::Num(_) => "number",
                    ConfigValue::Bool(_) => "boolean",
                    ConfigValue::Str(_) => "string",
                };
                child.push(XmlNode::new("Input").with_attr("name", name).with_attr(key, value.to_lua_string()));
            }
            for (name, value) in &set.placeholder {
                let key = if matches!(value, ConfigValue::Num(_)) { "number" } else { "string" };
                child.push(XmlNode::new("Placeholder").with_attr("name", name).with_attr(key, value.to_lua_string()));
            }
            for block in &set.custom_mods {
                let mut node = XmlNode::new("CustomModifierBlock")
                    .with_attr("title", &block.title)
                    .with_attr("enabled", block.enabled.to_string());
                node.push_text(&block.text);
                child.push(node);
            }
            xml.push(child);
        }
        xml
    }
}

fn custom_block(node: &XmlNode) -> CustomModBlock {
    CustomModBlock {
        title: node.attr("title").unwrap_or("Default").to_string(),
        enabled: node.attr("enabled").is_none_or(|e| e == "true"),
        text: node.first_text().unwrap_or_default().to_string(),
    }
}

/// Renames from older versions: boss tiers and `Uber `-prefixed boss skills.
fn legacy_string_input(name: &str, value: &str, is_input: bool) -> String {
    if !is_input {
        return value.to_string();
    }
    match name {
        "enemyIsBoss" => {
            let lower = value.to_ascii_lowercase();
            let titled =
                replace_with(&lower, "(%l)(%w*)", |c| Some(format!("{}{}", c.str(0).to_ascii_uppercase(), c.str(1))));
            let titled = replace(&titled, "Uber Atziri", "Boss");
            let titled = replace(&titled, "Shaper", "Pinnacle");
            replace(&titled, "Sirus", "Pinnacle")
        }
        "presetBossSkills" => replace(value, "^Uber ", ""),
        _ => value.to_string(),
    }
}
