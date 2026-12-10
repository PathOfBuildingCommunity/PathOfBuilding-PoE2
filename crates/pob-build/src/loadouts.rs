//! Loadouts (`buildMode:SyncLoadouts` and `GetLoadoutByName`): a passive tree with the item,
//! skill and config sets of the same name, or the sets sharing a `{link}` in their titles.

use std::collections::{BTreeMap, BTreeSet};

use pob_lua_pattern::{gmatch, matches, replace};

use crate::BuildDocument;

/// The fixed entries ending the loadouts dropdown; the `^7^7` prefix keeps them apart from
/// set names.
pub const MENU_ENTRIES: [&str; 4] = ["^7^7-----", "^7^7Manage", "^7^7Sync", "^7^7Help >>"];
pub const HEADER: &str = "^7^7Loadouts:";

/// The dropdown entries and the `{link}` set ids they resolve through.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loadouts {
    /// The header, a name per loadout, then [`MENU_ENTRIES`].
    pub list: Vec<String>,
    /// `loadoutsList`: the specs (1-based) of the loadouts matched by name, in list order.
    pub specs: Vec<usize>,
    tree_links: BTreeMap<String, usize>,
    item_links: BTreeMap<String, u32>,
    skill_links: BTreeMap<String, u32>,
    config_links: BTreeMap<String, u32>,
}

/// The sets a loadout switches to; the spec is a 1-based index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loadout {
    pub spec: Option<usize>,
    pub item_set: Option<u32>,
    pub skill_set: Option<u32>,
    pub config_set: Option<u32>,
}

impl Loadouts {
    /// `SyncLoadouts`: trees whose item, skill and config sets all share their name (or are
    /// the only set), then the trees whose `{link}` every other set list also has.
    pub fn sync(doc: &BuildDocument, latest_tree_version: &str) -> Self {
        let mut out = Self::default();
        let one = Singles::of(doc);
        let mut plain_specs = Vec::new();
        let mut linked_trees: Vec<(String, String)> = Vec::new();
        for (index, spec) in doc.tree.specs.iter().enumerate() {
            let title = spec.title.as_deref().unwrap_or("Default");
            let Some((name, links)) = link_ids(title) else {
                plain_specs.push((index + 1, spec));
                continue;
            };
            for link in links {
                out.tree_links.insert(link.clone(), index + 1);
                linked_trees.push((name.clone(), link));
            }
        }
        let items: Vec<(u32, String)> = doc.items.item_set_order.iter().filter_map(|id| doc.items.item_sets.get(id).map(|s| (*id, s.title.clone()))).collect();
        let skills: Vec<(u32, String)> =
            doc.skills.skill_set_order.iter().filter_map(|id| doc.skills.skill_sets.get(id).map(|s| (*id, s.title.clone().unwrap_or_else(|| "Default".into())))).collect();
        let configs: Vec<(u32, String)> =
            doc.config.config_set_order.iter().filter_map(|id| doc.config.config_sets.get(id).map(|s| (*id, s.title.clone().unwrap_or_else(|| "Default".into())))).collect();
        let item_names = identify_links(&items, &mut out.item_links);
        let skill_names = identify_links(&skills, &mut out.skill_links);
        let config_names = identify_links(&configs, &mut out.config_links);

        out.list.push(HEADER.to_string());
        for (index, spec) in plain_specs {
            let tree = spec_name(spec, latest_tree_version);
            if (one.item || item_names.contains(&tree)) && (one.skill || skill_names.contains(&tree)) && (one.config || config_names.contains(&tree)) {
                out.list.push(tree);
                out.specs.push(index);
            }
        }
        for (name, link) in linked_trees {
            if (one.item || out.item_links.contains_key(&link)) && (one.skill || out.skill_links.contains_key(&link)) && (one.config || out.config_links.contains_key(&link)) {
                out.list.push(format!("{name} {{{link}}}"));
            }
        }
        out.list.extend(MENU_ENTRIES.iter().map(|e| e.to_string()));
        out
    }

    /// The loadout names in the list.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.list.iter().map(String::as_str).filter(|n| !n.starts_with("^7^7"))
    }

    /// `itemListSpecialLinks[link].setId`: the item set a `{link}` names.
    pub fn item_link(&self, link: &str) -> Option<u32> {
        self.item_links.get(link).copied()
    }

    /// `treeListSpecialLinks[link].setId`: the spec (1-based) a `{link}` names.
    pub fn tree_link(&self, link: &str) -> Option<usize> {
        self.tree_links.get(link).copied()
    }

    /// `GetLoadoutByName`. A `{link}` name takes the linked sets; a lone set list always
    /// gives its set. `None` when nothing matches.
    pub fn by_name(&self, doc: &BuildDocument, name: &str, latest_tree_version: &str) -> Option<Loadout> {
        let one = Singles::of(doc);
        let link = matches(name, "%{(%w+)%}").map(|c| c.str(0).into_owned());
        let spec_names: Vec<String> = doc.tree.specs.iter().map(|s| spec_name(s, latest_tree_version)).collect();
        let spec = find_set(spec_names.iter().enumerate().map(|(i, n)| (i + 1, n.clone())), name, link.as_deref(), &self.tree_links);
        let items = doc.items.item_set_order.iter().filter_map(|id| doc.items.item_sets.get(id).map(|s| (*id, s.title.clone())));
        let skills = doc.skills.skill_set_order.iter().filter_map(|id| doc.skills.skill_sets.get(id).map(|s| (*id, s.title.clone().unwrap_or_else(|| "Default".into()))));
        let configs =
            doc.config.config_set_order.iter().filter_map(|id| doc.config.config_sets.get(id).map(|s| (*id, s.title.clone().unwrap_or_else(|| "Default".into()))));
        let item_set = if one.item { doc.items.item_set_order.first().copied() } else { find_set(items, name, link.as_deref(), &self.item_links) };
        let skill_set = if one.skill { doc.skills.skill_set_order.first().copied() } else { find_set(skills, name, link.as_deref(), &self.skill_links) };
        let config_set = if one.config { doc.config.config_set_order.first().copied() } else { find_set(configs, name, link.as_deref(), &self.config_links) };
        let loadout = Loadout { spec, item_set, skill_set, config_set };
        (loadout != Loadout::default()).then_some(loadout)
    }

    /// The entry `SyncLoadouts` selects (an index into `list`): the active tree's loadout
    /// when the active skill, item and config sets contain its name or `{link}` (or are the
    /// only set), else the header.
    pub fn active_index(&self, doc: &BuildDocument) -> usize {
        let active = doc.tree.active_spec as usize;
        let tree_name = doc.tree.specs.get(active.wrapping_sub(1)).and_then(|s| s.title.as_deref()).unwrap_or("Default");
        let Some(index) = self.list.iter().position(|entry| entry == tree_name) else { return 0 };
        let link = matches(tree_name, "%{(%w+)%}").map_or_else(|| tree_name.to_string(), |c| c.str(0).into_owned());
        let one = Singles::of(doc);
        let has_link = |title: Option<&str>| title.unwrap_or("Default").contains(link.as_str());
        let skill = one.skill || has_link(doc.skills.skill_sets.get(&doc.skills.active_skill_set_id).and_then(|s| s.title.as_deref()));
        let item = one.item || has_link(doc.items.item_sets.get(&doc.items.active_item_set_id).map(|s| s.title.as_str()));
        let config = one.config || has_link(doc.config.config_sets.get(&doc.config.active_config_set_id).and_then(|s| s.title.as_deref()));
        if skill && item && config { index } else { 0 }
    }
}

/// Whether each set list has a single set, which then joins every loadout.
struct Singles {
    item: bool,
    skill: bool,
    config: bool,
}

impl Singles {
    fn of(doc: &BuildDocument) -> Self {
        Self { item: doc.items.item_set_order.len() == 1, skill: doc.skills.skill_set_order.len() == 1, config: doc.config.config_set_order.len() == 1 }
    }
}

/// `GetSpecList`'s entry: the title, after the version in brackets for older trees.
fn spec_name(spec: &crate::sections::TreeSpec, latest_tree_version: &str) -> String {
    let title = spec.title.as_deref().unwrap_or("Default");
    match spec.tree_version.as_deref().unwrap_or(DEFAULT_TREE_VERSION) {
        version if version != latest_tree_version => format!("[{version}] {title}"),
        _ => title.to_string(),
    }
}

/// `defaultTreeVersion`: what a spec without a version loads as.
const DEFAULT_TREE_VERSION: &str = "0_1";

/// The set name without its `{a,b}` link (or "Default" when nothing is left) and each link.
fn link_ids(title: &str) -> Option<(String, Vec<String>)> {
    let caps = matches(title, "%{([%w,]+)%}")?;
    let ids = caps.str(0).into_owned();
    let stripped = replace(title, &format!("%{{{ids}%}}"), "");
    let name = stripped.trim_matches(|c: char| c.is_ascii_whitespace());
    let name = if name.is_empty() { "Default".to_string() } else { name.to_string() };
    let links = gmatch(&ids, "[^%,]+").map(|c| c.str(0).into_owned()).collect();
    Some((name, links))
}

/// `identifyLinks`: records each linked set by link id, and returns the unlinked names.
fn identify_links<T: Copy>(sets: &[(T, String)], links: &mut BTreeMap<String, T>) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for (id, title) in sets {
        match link_ids(title) {
            Some((_, ids)) => {
                for link in ids {
                    links.insert(link, *id);
                }
            }
            None => {
                names.insert(title.clone());
            }
        }
    }
    names
}

/// `findSetId` / `findNamedSetId`: the first set named `name`, except that a `{link}` name
/// resolves through the links as soon as the first set doesn't match.
fn find_set<T: Copy>(sets: impl Iterator<Item = (T, String)>, name: &str, link: Option<&str>, links: &BTreeMap<String, T>) -> Option<T> {
    for (id, title) in sets {
        if title == name {
            return Some(id);
        }
        if let Some(link) = link {
            return links.get(link).copied();
        }
    }
    None
}
