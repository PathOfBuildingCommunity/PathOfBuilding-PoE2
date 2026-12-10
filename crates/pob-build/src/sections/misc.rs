//! The `<Notes>`, `<Party>`, `<Calcs>` and `<Import>` sections.

use std::collections::BTreeMap;

use crate::config::ConfigValue;
use crate::xml::XmlNode;

/// The party tab's import destinations (`partyDestinations`).
pub const PARTY_DESTINATIONS: [&str; 8] =
    ["All", "Party Member Stats", "Aura", "Curse", "Warcry Skills", "Link Skills", "EnemyConditions", "EnemyMods"];

/// The `ImportedBuffs` names of the party tab's text boxes, in save order.
pub const PARTY_IMPORTED_BUFFS: [&str; 7] =
    ["PartyMemberStats", "Aura", "Curse", "Warcry Skills", "Link Skills", "EnemyConditions", "EnemyMods"];

pub fn load_notes(xml: &XmlNode) -> String {
    xml.texts().last().unwrap_or_default().to_string()
}

pub fn save_notes(notes: &str) -> XmlNode {
    let mut xml = XmlNode::new("Notes");
    xml.push_text(notes);
    xml
}

#[derive(Clone, Debug, PartialEq)]
pub struct PartySection {
    /// `ImportedBuffs` text by name; only the names in [`PARTY_IMPORTED_BUFFS`] are kept.
    pub imported_buffs: BTreeMap<String, String>,
    /// `ExportedBuffs` as loaded. Lua regenerates them from the calculation output.
    pub exported_buffs: Vec<(String, String)>,
    pub destination: String,
    pub append: bool,
    pub show_advanced_tools: bool,
}

impl Default for PartySection {
    fn default() -> Self {
        Self {
            imported_buffs: BTreeMap::new(),
            exported_buffs: Vec::new(),
            destination: PARTY_DESTINATIONS[0].into(),
            append: false,
            show_advanced_tools: false,
        }
    }
}

impl PartySection {
    pub fn load(xml: &XmlNode) -> Self {
        let mut party = Self::default();
        for node in xml.nodes() {
            let Some(name) = node.attr("name") else { continue };
            let text = node.first_text().unwrap_or_default().to_string();
            match node.elem.as_str() {
                "ImportedBuffs" if PARTY_IMPORTED_BUFFS.contains(&name) => {
                    party.imported_buffs.insert(name.to_string(), text);
                }
                "ExportedBuffs" => party.exported_buffs.push((name.to_string(), text)),
                _ => {}
            }
        }
        if let Some(dest) = xml.attr("destination").filter(|d| PARTY_DESTINATIONS.contains(d)) {
            party.destination = dest.to_string();
        }
        party.append = xml.attr("append") == Some("true");
        party.show_advanced_tools = xml.attr("ShowAdvanceTools") == Some("true");
        party
    }

    pub fn save(&self) -> XmlNode {
        let mut xml = XmlNode::new("Party")
            .with_attr("destination", &self.destination)
            .with_attr("append", self.append.to_string())
            .with_attr("ShowAdvanceTools", self.show_advanced_tools.to_string());
        for name in PARTY_IMPORTED_BUFFS {
            let Some(text) = self.imported_buffs.get(name).filter(|t| !t.is_empty()) else { continue };
            xml.push(text_node("ImportedBuffs", name, text));
        }
        for (name, text) in self.exported_buffs.iter().filter(|(_, t)| !t.is_empty()) {
            xml.push(text_node("ExportedBuffs", name, text));
        }
        xml
    }
}

fn text_node(elem: &str, name: &str, text: &str) -> XmlNode {
    let mut node = XmlNode::new(elem).with_attr("name", name);
    node.push_text(text);
    node
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalcsSection {
    pub input: BTreeMap<String, ConfigValue>,
    /// (section id, subsection id, collapsed), as loaded. Lua writes every
    /// subsection of the calcs tab layout.
    pub sections: Vec<(String, Option<String>, bool)>,
}

impl CalcsSection {
    pub fn load(xml: &XmlNode) -> Self {
        let mut calcs = Self::default();
        for node in xml.nodes() {
            match node.elem.as_str() {
                "Input" => {
                    let Some(name) = node.attr("name") else { continue };
                    let value = if node.attr("number").is_some() {
                        node.attr_num("number").map(ConfigValue::Num)
                    } else if let Some(s) = node.attr("string") {
                        Some(ConfigValue::Str(s.to_string()))
                    } else {
                        node.attr("boolean").map(|b| ConfigValue::Bool(b == "true"))
                    };
                    match value {
                        Some(v) => calcs.input.insert(name.to_string(), v),
                        None => calcs.input.remove(name),
                    };
                }
                "Section" => {
                    let Some(id) = node.attr("id") else { continue };
                    let subsection = node.attr("subsection").map(str::to_string);
                    calcs.sections.push((id.to_string(), subsection, node.attr("collapsed") == Some("true")));
                }
                _ => {}
            }
        }
        calcs
    }

    pub fn save(&self) -> XmlNode {
        let mut xml = XmlNode::new("Calcs");
        for (name, value) in &self.input {
            let key = match value {
                ConfigValue::Num(_) => "number",
                ConfigValue::Bool(_) => "boolean",
                ConfigValue::Str(_) => "string",
            };
            xml.push(XmlNode::new("Input").with_attr("name", name).with_attr(key, value.to_lua_string()));
        }
        for (id, subsection, collapsed) in &self.sections {
            let mut node = XmlNode::new("Section").with_attr("id", id).with_attr("collapsed", collapsed.to_string());
            node.set_attr("subsection", subsection.clone());
            xml.push(node);
        }
        xml
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportSection {
    pub last_realm: Option<String>,
    pub last_league: Option<String>,
    pub last_account_hash: Option<String>,
    pub last_character_hash: Option<String>,
    pub import_link: Option<String>,
    pub export_party: bool,
    pub use_generated_item_text: bool,
}

impl Default for ImportSection {
    fn default() -> Self {
        Self {
            last_realm: None,
            last_league: None,
            last_account_hash: None,
            last_character_hash: None,
            import_link: None,
            export_party: false,
            use_generated_item_text: true,
        }
    }
}

impl ImportSection {
    pub fn load(xml: &XmlNode) -> Self {
        let attr = |k: &str| xml.attr(k).map(str::to_string);
        Self {
            last_realm: attr("lastRealm"),
            last_league: attr("lastLeague"),
            last_account_hash: attr("lastAccountHash"),
            last_character_hash: attr("lastCharacterHash"),
            import_link: attr("importLink"),
            export_party: xml.attr("exportParty") == Some("true"),
            use_generated_item_text: xml.attr("useGeneratedItemText") != Some("false"),
        }
    }

    /// Import links of 100 characters or more are dropped: some files hold a whole
    /// nested build code there.
    pub fn save(&self) -> XmlNode {
        let mut xml = XmlNode::new("Import")
            .with_attr("exportParty", self.export_party.to_string())
            .with_attr("useGeneratedItemText", self.use_generated_item_text.to_string());
        xml.set_attr("lastRealm", self.last_realm.clone());
        xml.set_attr("lastLeague", self.last_league.clone());
        xml.set_attr("lastAccountHash", self.last_account_hash.clone());
        xml.set_attr("lastCharacterHash", self.last_character_hash.clone());
        xml.set_attr("importLink", self.import_link.clone().filter(|l| l.len() < 100));
        xml
    }
}
