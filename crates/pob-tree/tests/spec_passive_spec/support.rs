//! A build stand-in for the `TestPassiveSpec_spec.lua` cases: the Rust spec with an items view
//! shaped like `build.itemsTab`, and the Lua original booted once to run the same setup.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock};

use pob_core::Value;
use pob_oracle::Oracle;
use pob_tree::spec::{GrantedPassive, GrantedSlotOverride, ItemId, ItemSlot, JewelData, JewelItem, SpecItems};
use pob_tree::{NodeId, NodeType, PassiveSpec, PassiveTree, SpecContext};
use serde_json::Value as Json;

/// The spec file's local helpers, plus the allocation summary of [`alloc_summary`].
const LUA_PRELUDE: &str = r#"
__ps = {}
function __ps.findNodeByName(spec, name)
    for nodeId, node in pairs(spec.nodes) do
        if node.name == name or node.dn == name then
            return nodeId, node
        end
    end
end
function __ps.makeAmulet(rawMod)
    return new("Item"):Item("Rarity: RARE\nTest Locket\nGold Amulet\n--------\nItem Level: 80\n--------\n" .. (rawMod or "") .. "\n")
end
function __ps.makeCustomAmulet(rawMod)
    local item = __ps.makeAmulet(rawMod)
    build.itemsTab:AddItem(item, true)
    build.itemsTab.slots["Amulet"]:SetSelItemId(item.id)
    build.buildFlag = true
    return item
end
function __ps.socketJewel(nodeId, raw)
    local item = new("Item"):Item(raw)
    build.itemsTab:AddItem(item, true)
    build.spec.jewels[nodeId] = item.id
    if build.itemsTab.sockets[nodeId] then
        build.itemsTab.sockets[nodeId]:SetSelItemId(item.id)
    end
    build.buildFlag = true
    return item
end
function __ps.voices(count)
    return "Rarity: UNIQUE\nVoices\nSapphire\n--------\nLimited to: 1\nAllocates " .. count .. " Sinister Jewel sockets\nCorrupted\n"
end
function __ps.rareJewel(title, line)
    return "Rarity: RARE\n" .. title .. "\nSapphire\n--------\nItem Level: 80\n--------\n" .. line .. "\n"
end
function __ps.allocNode(spec, nodeId, allocMode)
    local node = spec.nodes[nodeId]
    spec.allocMode = allocMode
    spec:AllocNode(node)
    return node
end
function __ps.allocSummary(spec)
    local counts, out = { [0] = 0, 0, 0 }, { }
    for id, node in pairs(spec.allocNodes) do
        counts[node.allocMode or 0] = counts[node.allocMode or 0] + 1
        if node.isFreeAllocate then
            out[#out + 1] = "free " .. id
        end
    end
    for mode = 0, 2 do
        out[#out + 1] = "mode " .. mode .. " = " .. counts[mode]
    end
    table.sort(out)
    return out
end
"#;

/// Runs `body` (a Lua function body ending in `return`) on a fresh `newBuild()`, as the spec's
/// `before_each` does.
pub fn lua(body: &str) -> Json {
    static ORACLE: OnceLock<Mutex<Oracle>> = OnceLock::new();
    let oracle = ORACLE.get_or_init(|| {
        let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();
        oracle.exec(LUA_PRELUDE).unwrap();
        Mutex::new(oracle)
    });
    let oracle = oracle.lock().unwrap_or_else(|e| e.into_inner());
    oracle.eval_json(&format!("newBuild()\nreturn (function()\n{body}\nend)()")).unwrap()
}

/// A Lua sequence of strings; an empty Lua table may come back as an object.
pub fn lua_strings(v: &Json) -> Vec<String> {
    match v {
        Json::Array(a) => a.iter().map(|x| x.as_str().expect("string").to_string()).collect(),
        _ => Vec::new(),
    }
}

/// `__ps.allocSummary`: nodes allocated per allocation mode and the free (item-granted) ones.
/// Lua breaks ties between equally short paths by table iteration order, so the nodes on a
/// path are compared by count only.
pub fn alloc_summary(spec: &PassiveSpec) -> Vec<String> {
    let mut counts = [0u32; 3];
    let mut out = Vec::new();
    for id in &spec.alloc_nodes {
        let node = &spec.nodes[id];
        counts[usize::from(node.alloc_mode)] += 1;
        if node.is_free_allocate() {
            out.push(format!("free {id}"));
        }
    }
    out.extend(counts.iter().enumerate().map(|(mode, n)| format!("mode {mode} = {n}")));
    out.sort();
    out
}

/// The latest tree, with stats parsed natively.
pub fn latest_tree() -> Arc<PassiveTree> {
    static TREE: OnceLock<Arc<PassiveTree>> = OnceLock::new();
    TREE.get_or_init(|| {
        let parser = |line: &str| pob_modparser::parse_mod(line, false);
        let version = lua("return latestTreeVersion");
        Arc::new(PassiveTree::load(version.as_str().unwrap(), pob_data::global(), &parser).unwrap())
    })
    .clone()
}

/// `build`: the spec of a new build and its items tab.
pub struct TestBuild {
    pub spec: PassiveSpec,
    pub items: Arc<TestItems>,
}

impl TestBuild {
    pub fn new() -> Self {
        let tree = latest_tree();
        let items = Arc::new(TestItems::new(tree.clone()));
        let spec = PassiveSpec::new(tree, Self::context(&items));
        Self { spec, items }
    }

    /// `new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)`: another spec of the same build.
    pub fn new_spec(&self) -> PassiveSpec {
        PassiveSpec::new(self.spec.tree.clone(), Self::context(&self.items))
    }

    fn context(items: &Arc<TestItems>) -> SpecContext {
        let parser = Arc::new(|line: &str| pob_modparser::parse_mod(line, false));
        SpecContext::new(parser).with_items(items.clone())
    }

    /// `makeCustomAmulet`.
    pub fn equip_amulet(&self, item: JewelItem) {
        let id = self.items.add(item);
        self.items.state().amulet = id;
    }

    pub fn unequip_amulet(&self) {
        self.items.state().amulet = 0;
    }

    /// `socketJewel`.
    pub fn socket_jewel(&mut self, node_id: NodeId, item: JewelItem) -> ItemId {
        let id = self.items.add(item);
        self.set_socket(node_id, id);
        id
    }

    pub fn set_socket(&mut self, node_id: NodeId, item_id: ItemId) {
        self.spec.jewels.insert(node_id, item_id);
        self.items.state().sockets.insert(node_id, item_id);
    }

    /// The item-granted passive part of `runCallback("OnFrame")`: the main calculation pass
    /// syncing the spec with the jewel sockets equipped items grant.
    pub fn recompute(&mut self) {
        let granted = self.granted_sockets(&GrantedSlotOverride::default());
        self.spec.set_granted_passive_nodes(&granted);
    }

    /// `spec:CollectGrantedPassiveNodesFromItems(itemsTab, nil, false, override)` in weapon set 1.
    pub fn granted_sockets(&self, over: &GrantedSlotOverride) -> BTreeSet<NodeId> {
        self.spec.collect_granted_passive_nodes_from_items(self.items.as_ref(), None, false, over, false, Some(1))
    }

    pub fn find_node_by_name(&self, name: &str) -> NodeId {
        self.spec
            .nodes
            .iter()
            .find(|(_, n)| n.base.name == name || n.dn() == name)
            .map(|(id, _)| *id)
            .unwrap_or_else(|| panic!("no node named {name}"))
    }

    /// The first `count` ordinary jewel sockets of the spec, by node id.
    pub fn normal_jewel_sockets(&self, count: usize) -> Vec<NodeId> {
        self.spec
            .nodes
            .iter()
            .filter(|(_, n)| n.base.is_jewel_socket && n.base.name == "Jewel Socket")
            .map(|(id, _)| *id)
            .take(count)
            .collect()
    }
}

/// `build.itemsTab`: the items, the amulet slot and the tree's jewel socket slots.
pub struct TestItems {
    tree: Arc<PassiveTree>,
    state: Mutex<ItemsState>,
}

#[derive(Default)]
struct ItemsState {
    items: BTreeMap<ItemId, Arc<JewelItem>>,
    amulet: ItemId,
    sockets: BTreeMap<NodeId, ItemId>,
}

impl TestItems {
    fn new(tree: Arc<PassiveTree>) -> Self {
        Self { tree, state: Mutex::new(ItemsState::default()) }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, ItemsState> {
        self.state.lock().unwrap()
    }

    /// `itemsTab:AddItem`: the lowest unused id.
    fn add(&self, item: JewelItem) -> ItemId {
        let mut state = self.state();
        let id = (1..).find(|id| !state.items.contains_key(id)).unwrap();
        state.items.insert(id, Arc::new(item));
        id
    }
}

impl SpecItems for TestItems {
    fn item(&self, item_id: ItemId) -> Option<Arc<JewelItem>> {
        self.state().items.get(&item_id).cloned()
    }

    /// Equipment slots come first, then one `Jewel <id>` slot per tree socket in id order.
    fn ordered_slots(&self) -> Vec<ItemSlot> {
        let state = self.state();
        let amulet = ItemSlot { slot_name: "Amulet".into(), node_id: None, weapon_set: None, sel_item_id: state.amulet };
        let sockets = self.tree.nodes.values().filter(|n| n.node_type == NodeType::Socket || n.contain_jewel_socket).map(|n| ItemSlot {
            slot_name: format!("Jewel {}", n.id),
            node_id: Some(n.id),
            weapon_set: None,
            sel_item_id: state.sockets.get(&n.id).copied().unwrap_or(0),
        });
        std::iter::once(amulet).chain(sockets).collect()
    }

    fn socket_selected_item(&self, node_id: NodeId) -> Option<ItemId> {
        self.state().sockets.get(&node_id).copied()
    }
}

/// `makeAmulet(rawMod)`.
pub fn amulet(mod_line: &str) -> JewelItem {
    item("Test Locket", "RARE", None, false, &[mod_line])
}

/// The unique Voices jewel granting `count` Sinister Jewel sockets.
pub fn voices(count: u32) -> JewelItem {
    item("Voices", "UNIQUE", Some(1), true, &[&format!("Allocates {count} Sinister Jewel sockets")])
}

pub fn rare_jewel(title: &str, mod_line: &str) -> JewelItem {
    item(title, "RARE", None, true, &[mod_line])
}

/// The passive spec's view of an item with these explicit mods, parsed by the Rust mod parser.
fn item(title: &str, rarity: &str, limit: Option<u32>, jewel: bool, mod_lines: &[&str]) -> JewelItem {
    let granted_passives = mod_lines
        .iter()
        .filter(|line| !line.is_empty())
        .flat_map(|line| pob_modparser::parse_mod(line, false).0.unwrap_or_default())
        .filter(|m| m.name == "GrantedPassive")
        .filter_map(|m| match &m.value {
            Value::Str(name) => Some(GrantedPassive::Name(name.clone())),
            Value::Table(t) => t.get("count").and_then(Value::as_num).map(|c| GrantedPassive::SinisterJewelSockets { count: c as u32 }),
            _ => None,
        })
        .collect();
    JewelItem {
        title: title.to_string(),
        rarity: rarity.to_string(),
        limit,
        is_jewel: jewel,
        jewel_data: jewel.then(JewelData::default),
        has_mod_list: true,
        granted_passives,
        ..JewelItem::default()
    }
}
