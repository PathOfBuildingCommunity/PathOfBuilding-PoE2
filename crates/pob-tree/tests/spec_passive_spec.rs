//! `spec/System/TestPassiveSpec_spec.lua`: the cases about `PassiveSpec` itself (allocation,
//! pathing, item-granted jewel sockets, stale jewel ids), each also run on the Lua original
//! with the same inputs and compared with Rust.
//!
//! `runCallback("OnFrame")` is reduced to the part these cases exercise: the main calculation
//! pass syncing the spec with the jewel sockets equipped items grant.

#[path = "spec_passive_spec/support.rs"]
mod support;

use std::sync::Arc;

use pob_tree::spec::{GrantedPassive, GrantedSlotOverride, JewelItem, SpecItems, XmlElement, XmlNode};
use pob_tree::{NodeId, PassiveSpec};
use support::{TestBuild, alloc_summary, amulet, lua, lua_strings, rare_jewel, voices};

const VOICES_SLOT_1: NodeId = 62152;
const VOICES_SLOT_2: NodeId = 26178;

#[test]
fn anoint_tooltip_comparison_includes_jewels_in_a_prospective_zarokhs_gift_socket() {
    let mut b = TestBuild::new();
    b.equip_amulet(amulet(""));
    b.recompute();
    let zarokh = b.find_node_by_name("Zarokh's Gift");
    let jewel = b.socket_jewel(zarokh, rare_jewel("Test Mind", "+10 to Intelligence"));

    let prospective = |item: JewelItem| GrantedSlotOverride { rep_slot_name: Some("Amulet".into()), rep_item: Some(Arc::new(item)) };
    assert!(!b.granted_sockets(&prospective(amulet(""))).contains(&zarokh));
    assert!(b.granted_sockets(&prospective(amulet("Allocates Zarokh's Gift"))).contains(&zarokh));
    assert_eq!(b.spec.jewels.get(&zarokh), Some(&jewel), "the prospective socket keeps its jewel");
    assert!(!b.spec.alloc_nodes.contains(&zarokh));

    let want = lua(
        r#"__ps.makeCustomAmulet("")
        runCallback("OnFrame")
        local zarokhNodeId, zarokhNode = __ps.findNodeByName(build.spec, "Zarokh's Gift")
        __ps.socketJewel(zarokhNodeId, __ps.rareJewel("Test Mind", "+10 to Intelligence"))
        build.itemsTab.displayItem = __ps.makeAmulet("")
        local capturedBase, capturedNew
        local original = build.AddStatComparesToTooltip
        build.AddStatComparesToTooltip = function(_, tooltip, outputBase, outputNew)
            capturedBase, capturedNew = outputBase, outputNew
            return 1
        end
        build.itemsTab:AppendAnointTooltip({ AddLine = function() end }, zarokhNode)
        build.AddStatComparesToTooltip = original
        local granted = build.spec:CollectGrantedPassiveNodesFromItems(build.itemsTab, nil, false,
            { repSlotName = "Amulet", repItem = __ps.makeAmulet("Allocates Zarokh's Gift") }, new("ModList"), 1)
        return {
            id = zarokhNodeId,
            intGain = (capturedNew.Int or 0) - (capturedBase.Int or 0),
            allocated = build.spec.allocNodes[zarokhNodeId] ~= nil,
            granted = granted[zarokhNodeId] ~= nil,
        }"#,
    );
    assert_eq!(want["id"], zarokh);
    assert_eq!(want["intGain"], 10);
    assert_eq!(want["allocated"], false);
    assert_eq!(want["granted"], true);
}

#[test]
fn does_not_remove_a_user_allocated_passive_when_an_item_grant_goes_away() {
    let mut b = TestBuild::new();
    let id = b.find_node_by_name("Acceleration");
    b.spec.alloc_node(id, None);
    let points_used = b.spec.count_alloc_nodes().used;
    assert!(points_used > 0);

    b.equip_amulet(amulet("Allocates Acceleration"));
    b.recompute();
    assert!(b.spec.alloc_nodes.contains(&id));
    assert!(!b.spec.nodes[&id].is_free_allocate());

    b.unequip_amulet();
    b.recompute();
    assert!(b.spec.alloc_nodes.contains(&id));
    assert_eq!(b.spec.count_alloc_nodes().used, points_used);

    let want = lua(
        r#"local nodeId, node = __ps.findNodeByName(build.spec, "Acceleration")
        build.spec:AllocNode(node)
        __ps.makeCustomAmulet("Allocates Acceleration")
        runCallback("OnFrame")
        build.itemsTab.slots["Amulet"]:SetSelItemId(0)
        build.buildFlag = true
        runCallback("OnFrame")
        return { id = nodeId, used = build.spec:CountAllocNodes(), state = __ps.allocSummary(build.spec) }"#,
    );
    assert_eq!(want["id"], id);
    assert_eq!(want["used"], points_used);
    assert_eq!(lua_strings(&want["state"]), alloc_summary(&b.spec));
}

#[test]
fn normal_passive_allocation_promotes_the_shortest_path_instead_of_using_a_longer_detour() {
    let mut b = TestBuild::new();
    alloc(&mut b.spec, 56651, 0);
    alloc(&mut b.spec, 38143, 1);
    assert_eq!(b.spec.nodes[&38143].dn(), "Strength");
    assert_eq!(b.spec.nodes[&43923].dn(), "Accuracy");

    b.spec.alloc_mode = 0;
    b.spec.alloc_node(43923, None);

    assert!(b.spec.nodes[&43923].alloc);
    assert_eq!(b.spec.nodes[&43923].alloc_mode, 0);
    assert_eq!(b.spec.nodes[&38143].alloc_mode, 0);
    assert_lua_alloc_summary(&b.spec, "__ps.allocNode(spec, 56651, 0) __ps.allocNode(spec, 38143, 1) __ps.allocNode(spec, 43923, 0)");
}

#[test]
fn normal_passives_cannot_stay_connected_through_weapon_set_only_paths() {
    let mut b = TestBuild::new();
    for (id, mode) in [(56651, 0), (35234, 0), (6789, 0), (4313, 0), (28992, 0), (35660, 1), (18548, 1)] {
        alloc(&mut b.spec, id, mode);
    }

    b.spec.dealloc_node(4313);

    assert!(!b.spec.nodes[&28992].alloc);
    assert!(b.spec.nodes[&35660].alloc);
    assert!(b.spec.nodes[&18548].alloc);
    assert_eq!(b.spec.nodes[&35660].alloc_mode, 1);
    assert_eq!(b.spec.nodes[&18548].alloc_mode, 1);
    assert_lua_alloc_summary(
        &b.spec,
        "for _, a in ipairs({ { 56651, 0 }, { 35234, 0 }, { 6789, 0 }, { 4313, 0 }, { 28992, 0 }, { 35660, 1 }, { 18548, 1 } }) do
            __ps.allocNode(spec, a[1], a[2])
        end
        spec:DeallocNode(spec.nodes[4313])",
    );
}

#[test]
fn ignores_stale_jewel_socket_item_ids_when_loading_saved_builds() {
    let b = TestBuild::new();
    let mut spec = b.new_spec();
    let socket = first_loaded_socket_node(&spec);
    let socket_elem = XmlElement::new("Socket").with_attr("nodeId", socket.to_string()).with_attr("itemId", "999999");
    let sockets = XmlElement { children: vec![XmlNode::Element(socket_elem)], ..XmlElement::new("Sockets") };
    let xml = XmlElement { children: vec![XmlNode::Element(sockets)], ..XmlElement::new("Spec").with_attr("title", "Stale Socket Test") };

    spec.load(&xml, "stale_socket.xml").unwrap();

    assert_eq!(spec.jewels.get(&socket), None);
    let want = lua(&format!(
        r#"local spec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
        spec:Load({{
            attrib = {{ title = "Stale Socket Test" }},
            {{ elem = "Sockets", {{ elem = "Socket", attrib = {{ nodeId = "{socket}", itemId = "999999" }} }} }},
        }}, "stale_socket.xml")
        return spec.jewels[{socket}] == nil"#
    ));
    assert_eq!(want, true);
}

#[test]
fn grants_zarokhs_gift_as_an_active_free_sinister_jewel_socket_from_item_mods() {
    let mut b = TestBuild::new();
    b.equip_amulet(amulet("Allocates Zarokh's Gift"));
    b.recompute();

    let id = b.find_node_by_name("Zarokh's Gift");
    let node = &b.spec.nodes[&id];
    assert!(node.base.is_jewel_socket);
    assert!(node.base.sinister);
    // `itemsTab.sockets[id].inactive` is false exactly when the socket is in `allocNodes`.
    assert!(b.spec.alloc_nodes.contains(&id));
    assert!(node.is_free_allocate());
    assert!(node.is_granted_passive);
    assert_eq!(b.spec.count_alloc_nodes().used, 0);

    let saved = b.spec.save();
    let saved_ids: Vec<&str> = saved.attr("nodes").unwrap_or_default().split(|c: char| !c.is_ascii_digit()).collect();
    assert!(!saved_ids.contains(&id.to_string().as_str()));

    let want = lua(
        r#"__ps.makeCustomAmulet("Allocates Zarokh's Gift")
        runCallback("OnFrame")
        local nodeId = __ps.findNodeByName(build.spec, "Zarokh's Gift")
        local xml = { }
        build.spec:Save(xml)
        return {
            id = nodeId,
            inactive = build.itemsTab.sockets[nodeId].inactive,
            granted = build.spec.allocNodes[nodeId].isGrantedPassive == true,
            used = build.spec:CountAllocNodes(),
            nodes = xml.attrib.nodes,
            state = __ps.allocSummary(build.spec),
        }"#,
    );
    assert_eq!(want["id"], id);
    assert_eq!(want["inactive"], false);
    assert_eq!(want["granted"], true);
    assert_eq!(want["used"], 0);
    assert_eq!(want["nodes"], saved.attr("nodes").unwrap_or_default());
    assert_eq!(lua_strings(&want["state"]), alloc_summary(&b.spec));
}

#[test]
fn ignores_grants_from_duplicate_limited_voices_jewels() {
    let mut b = TestBuild::new();
    let sockets = b.normal_jewel_sockets(2);
    assert_eq!(sockets.len(), 2);
    b.spec.alloc_node(sockets[0], None);
    b.spec.alloc_node(sockets[1], None);
    b.socket_jewel(sockets[0], voices(2));
    b.socket_jewel(sockets[1], voices(3));

    b.recompute();

    let active = active_sinister_aliases(&b.spec);
    assert_eq!(active, ["voices_jewel_slot1", "voices_jewel_slot2"]);
    let want = lua(&format!(
        r#"build.spec:AllocNode(build.spec.nodes[{a}])
        build.spec:AllocNode(build.spec.nodes[{b}])
        __ps.socketJewel({a}, __ps.voices(2))
        __ps.socketJewel({b}, __ps.voices(3))
        runCallback("OnFrame")
        return __ps.allocSummary(build.spec)"#,
        a = sockets[0],
        b = sockets[1],
    ));
    assert_eq!(lua_strings(&want), alloc_summary(&b.spec));
}

#[test]
fn normal_passive_allocation_preserves_an_unused_weapon_set_path() {
    let mut b = TestBuild::new();
    for (id, mode) in [(56651, 0), (35324, 0), (35660, 1), (18548, 1)] {
        alloc(&mut b.spec, id, mode);
    }
    assert_eq!(b.spec.nodes[&28992].dn(), "Honed Instincts");

    b.spec.alloc_mode = 0;
    b.spec.alloc_node(28992, None);

    assert!(b.spec.nodes[&28992].alloc);
    assert_eq!(b.spec.nodes[&28992].alloc_mode, 0);
    assert_eq!(b.spec.nodes[&18548].alloc_mode, 1);
    assert_eq!(b.spec.nodes[&35660].alloc_mode, 1);
    assert_lua_alloc_summary(
        &b.spec,
        "for _, a in ipairs({ { 56651, 0 }, { 35324, 0 }, { 35660, 1 }, { 18548, 1 }, { 28992, 0 } }) do
            __ps.allocNode(spec, a[1], a[2])
        end",
    );
}

#[test]
fn does_not_crash_when_radius_helpers_see_a_stale_jewel_socket_item_id() {
    let b = TestBuild::new();
    let mut spec = b.new_spec();
    let socket = first_loaded_socket_node(&spec);
    spec.jewels.insert(socket, 999999);

    assert!(spec.nodes_in_intuitive_leap_like_radius(socket).is_empty());

    let want = lua(&format!(
        r#"local spec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
        spec.jewels[{socket}] = 999999
        local ok = pcall(function() return spec:NodesInIntuitiveLeapLikeRadius(spec.nodes[{socket}]) end)
        return ok"#
    ));
    assert_eq!(want, true);
}

#[test]
fn normal_passive_allocation_promotes_a_required_weapon_set_path() {
    let mut b = TestBuild::new();
    alloc(&mut b.spec, 35660, 1);
    alloc(&mut b.spec, 18548, 1);
    assert_eq!(b.spec.nodes[&28992].dn(), "Honed Instincts");

    b.spec.alloc_mode = 0;
    b.spec.alloc_node(28992, None);

    assert!(b.spec.nodes[&28992].alloc);
    assert_eq!(b.spec.nodes[&28992].alloc_mode, 0);
    assert_eq!(b.spec.nodes[&18548].alloc_mode, 0);
    assert_eq!(b.spec.nodes[&35660].alloc_mode, 0);
    assert_lua_alloc_summary(&b.spec, "__ps.allocNode(spec, 35660, 1) __ps.allocNode(spec, 18548, 1) __ps.allocNode(spec, 28992, 0)");
}

#[test]
fn does_not_allow_unique_jewels_in_item_granted_zarokhs_gift() {
    let mut b = TestBuild::new();
    b.equip_amulet(amulet("Allocates Zarokh's Gift"));
    b.recompute();
    let zarokh = b.find_node_by_name("Zarokh's Gift");

    let voices = voices(2);
    let socket = b.spec.tree.nodes.get(&zarokh).map(|n| &**n).or_else(|| b.spec.nodes.get(&zarokh).map(|n| &*n.base));
    assert!(!b.items.is_item_valid_for_slot(&voices, &format!("Jewel {zarokh}"), socket));
    b.socket_jewel(zarokh, voices);
    b.recompute();

    assert!(!b.spec.alloc_nodes.contains(&VOICES_SLOT_1));
    assert!(!b.spec.alloc_nodes.contains(&VOICES_SLOT_2));
    let want = lua(
        r#"__ps.makeCustomAmulet("Allocates Zarokh's Gift")
        runCallback("OnFrame")
        local nodeId = __ps.findNodeByName(build.spec, "Zarokh's Gift")
        local voices = new("Item"):Item(__ps.voices(2))
        build.itemsTab:AddItem(voices, true)
        local valid = build.itemsTab:IsItemValidForSlot(voices, "Jewel " .. nodeId)
        build.spec.jewels[nodeId] = voices.id
        build.itemsTab.sockets[nodeId]:SetSelItemId(voices.id)
        build.buildFlag = true
        runCallback("OnFrame")
        return { valid = valid, state = __ps.allocSummary(build.spec) }"#,
    );
    assert_eq!(want["valid"], false);
    assert_eq!(lua_strings(&want["state"]), alloc_summary(&b.spec));
}

#[test]
fn rebuilds_an_allocated_jewel_sockets_distance_from_the_class_start() {
    let mut b = TestBuild::new();
    b.spec.alloc_node(60735, None);

    let distance = b.spec.nodes[&60735].distance_to_class_start;
    assert!(distance > 0);
    assert_eq!(lua("build.spec:AllocNode(build.spec.nodes[60735]) return build.spec.nodes[60735].distanceToClassStart"), distance);
}

#[test]
fn remaps_legacy_class_ids_only_for_trees_before_0_4() {
    let b = TestBuild::new();
    let load_class = |tree_version: &str, class_id: u32| {
        let mut spec = b.new_spec();
        spec.tree_version = tree_version.to_string();
        let xml = XmlElement::new("Spec")
            .with_attr("title", "Legacy Class Test")
            .with_attr("classId", class_id.to_string())
            .with_attr("ascendClassId", "0")
            .with_attr("nodes", "");
        spec.load(&xml, "legacy_class.xml").unwrap();
        spec.cur_class_name
    };

    for (tree_version, class_id, class_name) in [("0_1", 3, "Witch"), ("0_2", 1, "Huntress"), ("0_3", 6, "Monk"), ("0_4", 1, "Witch")] {
        assert_eq!(load_class(tree_version, class_id), class_name, "{tree_version} class {class_id}");
        let want = lua(&format!(
            r#"local spec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
            spec.treeVersion = "{tree_version}"
            spec:Load({{ attrib = {{ title = "Legacy Class Test", classId = "{class_id}", ascendClassId = "0", nodes = "" }} }}, "legacy_class.xml")
            return spec.curClassName"#
        ));
        assert_eq!(want, class_name, "Lua: {tree_version} class {class_id}");
    }
}

#[test]
fn removes_secondary_socket_grants_from_jewels_in_a_removed_granted_socket() {
    let mut b = TestBuild::new();
    b.equip_amulet(amulet("Allocates Zarokh's Gift"));
    b.recompute();
    let zarokh = b.find_node_by_name("Zarokh's Gift");
    b.socket_jewel(zarokh, rare_jewel("Test Eye", "Allocates 2 Sinister Jewel sockets"));
    b.recompute();
    assert!(b.spec.alloc_nodes.contains(&VOICES_SLOT_1));
    assert!(b.spec.alloc_nodes.contains(&VOICES_SLOT_2));
    let granted_state = alloc_summary(&b.spec);

    b.unequip_amulet();
    b.recompute();

    assert!(!b.spec.alloc_nodes.contains(&zarokh));
    assert!(!b.spec.alloc_nodes.contains(&VOICES_SLOT_1));
    assert!(!b.spec.alloc_nodes.contains(&VOICES_SLOT_2));
    let want = lua(
        r#"__ps.makeCustomAmulet("Allocates Zarokh's Gift")
        runCallback("OnFrame")
        local nodeId = __ps.findNodeByName(build.spec, "Zarokh's Gift")
        __ps.socketJewel(nodeId, __ps.rareJewel("Test Eye", "Allocates 2 Sinister Jewel sockets"))
        runCallback("OnFrame")
        local granted = __ps.allocSummary(build.spec)
        build.itemsTab.slots["Amulet"]:SetSelItemId(0)
        build.buildFlag = true
        runCallback("OnFrame")
        return { granted = granted, removed = __ps.allocSummary(build.spec) }"#,
    );
    assert_eq!(lua_strings(&want["granted"]), granted_state);
    assert_eq!(lua_strings(&want["removed"]), alloc_summary(&b.spec));
}

#[test]
fn removes_voices_granted_sockets_when_the_voices_jewel_is_removed() {
    let mut b = TestBuild::new();
    let host = b.normal_jewel_sockets(1)[0];
    b.spec.alloc_node(host, None);
    b.socket_jewel(host, voices(2));
    b.recompute();
    assert!(b.spec.alloc_nodes.contains(&VOICES_SLOT_1));
    let granted_state = alloc_summary(&b.spec);

    b.set_socket(host, 0);
    b.recompute();

    assert!(!b.spec.alloc_nodes.contains(&VOICES_SLOT_1));
    assert!(!b.spec.alloc_nodes.contains(&VOICES_SLOT_2));
    let want = lua(&format!(
        r#"build.spec:AllocNode(build.spec.nodes[{host}])
        __ps.socketJewel({host}, __ps.voices(2))
        runCallback("OnFrame")
        local granted = __ps.allocSummary(build.spec)
        build.spec.jewels[{host}] = 0
        build.itemsTab.sockets[{host}]:SetSelItemId(0)
        build.buildFlag = true
        runCallback("OnFrame")
        return {{ granted = granted, removed = __ps.allocSummary(build.spec) }}"#
    ));
    assert_eq!(lua_strings(&want["granted"]), granted_state);
    assert_eq!(lua_strings(&want["removed"]), alloc_summary(&b.spec));
}

#[test]
fn resolves_voices_sinister_socket_grants_by_alias_order() {
    let b = TestBuild::new();
    let nodes = b.spec.resolve_granted_passive_nodes(&GrantedPassive::SinisterJewelSockets { count: 3 });

    let aliases: Vec<&str> = nodes.iter().map(|id| b.spec.nodes[id].base.alias_passive_socket.as_deref().unwrap_or_default()).collect();
    assert_eq!(aliases, ["voices_jewel_slot1", "voices_jewel_slot2", "voices_jewel_slot3__"]);
    let want = lua(
        r#"local ids = { }
        for i, node in ipairs(build.spec:ResolveGrantedPassiveNodes({ type = "SinisterJewelSockets", count = 3 })) do
            ids[i] = node.id
        end
        return ids"#,
    );
    assert_eq!(want, serde_json::json!(nodes));
}

#[test]
fn switching_an_attribute_nodes_attribute_leaves_the_tree_every_spec_shares_as_it_was() {
    let mut b = TestBuild::new();
    let id = *b.spec.tree.nodes.iter().find(|(id, n)| n.is_attribute && b.spec.nodes.contains_key(id)).unwrap().0;
    let tree = b.spec.tree.clone();
    let before = format!("{:?}", tree.nodes[&id].content);

    for i in 1..=6 {
        b.spec.switch_attribute_node(id, (i % 3) + 1);
    }
    b.spec.switch_attribute_node(id, 3);

    assert_eq!(format!("{:?}", tree.nodes[&id].content), before);
    let chosen = &b.spec.hash_overrides[&id];
    assert_eq!(chosen.dn, "Intelligence");
    assert_eq!(*chosen.sd, ["+5 to Intelligence"]);
    let want = lua(
        r#"local spec = build.spec
        local attributeId
        for nodeId, treeNode in pairs(spec.tree.nodes) do
            if treeNode.isAttribute and spec.nodes[nodeId] and (not attributeId or nodeId < attributeId) then
                attributeId = nodeId
            end
        end
        local modList = rawget(spec.tree.nodes[attributeId], "modList")
        local function fields(object)
            local list = { }
            for key, value in next, object do
                table.insert(list, tostring(key) .. "=" .. tostring(value))
            end
            table.sort(list)
            return table.concat(list, " ")
        end
        local before = fields(modList)
        for i = 1, 6 do
            spec:SwitchAttributeNode(attributeId, (i % 3) + 1)
        end
        spec:SwitchAttributeNode(attributeId, 3)
        return { id = attributeId, unchanged = before == fields(modList), dn = spec.hashOverrides[attributeId].dn, sd = spec.hashOverrides[attributeId].sd }"#,
    );
    assert_eq!(want["id"], id);
    assert_eq!(want["unchanged"], true);
    assert_eq!(want["dn"], chosen.dn);
    assert_eq!(lua_strings(&want["sd"]), *chosen.sd);
}

#[test]
fn voices_grants_free_sinister_jewel_sockets_from_an_active_tree_jewel() {
    let mut b = TestBuild::new();
    let host = b.normal_jewel_sockets(1)[0];
    b.spec.alloc_node(host, None);
    b.socket_jewel(host, voices(3));

    b.recompute();

    assert_eq!(active_sinister_aliases(&b.spec), ["voices_jewel_slot1", "voices_jewel_slot2", "voices_jewel_slot3__"]);
    for id in b.spec.alloc_nodes.iter().filter(|id| b.spec.nodes[id].base.sinister) {
        assert!(b.spec.nodes[id].is_free_allocate(), "{id} is free");
    }
    let want = lua(&format!(
        r#"build.spec:AllocNode(build.spec.nodes[{host}])
        __ps.socketJewel({host}, __ps.voices(3))
        runCallback("OnFrame")
        return __ps.allocSummary(build.spec)"#
    ));
    assert_eq!(lua_strings(&want), alloc_summary(&b.spec));
}

#[test]
fn weapon_set_allocation_cannot_originate_from_another_weapon_set_path() {
    let mut b = TestBuild::new();
    for (id, mode) in [(56651, 0), (35324, 0), (35660, 1), (18548, 1)] {
        alloc(&mut b.spec, id, mode);
    }
    assert_eq!(b.spec.nodes[&28992].dn(), "Honed Instincts");

    b.spec.alloc_mode = 2;
    b.spec.alloc_node(28992, None);

    assert!(b.spec.nodes[&28992].alloc);
    assert_eq!(b.spec.nodes[&28992].alloc_mode, 2);
    assert_eq!(b.spec.nodes[&18548].alloc_mode, 1);
    assert_eq!(b.spec.nodes[&35660].alloc_mode, 1);
    assert_lua_alloc_summary(
        &b.spec,
        "for _, a in ipairs({ { 56651, 0 }, { 35324, 0 }, { 35660, 1 }, { 18548, 1 }, { 28992, 2 } }) do
            __ps.allocNode(spec, a[1], a[2])
        end",
    );
}

#[test]
fn weapon_set_allocation_paths_around_jewel_sockets() {
    let mut b = TestBuild::new();
    alloc(&mut b.spec, 56651, 0);
    assert!(b.spec.nodes[&26432].path.as_ref().is_some_and(|p| p.contains(&60735)));

    alloc(&mut b.spec, 26432, 1);

    assert!(!b.spec.nodes[&60735].alloc);
    assert_lua_alloc_summary(&b.spec, "__ps.allocNode(spec, 56651, 0) __ps.allocNode(spec, 26432, 1)");
}

/// The spec's `allocNode(spec, nodeId, allocMode)`.
fn alloc(spec: &mut PassiveSpec, id: NodeId, alloc_mode: u8) {
    spec.alloc_mode = alloc_mode;
    spec.alloc_node(id, None);
    assert_eq!(spec.nodes[&id].alloc_mode, alloc_mode, "allocMode of {id}");
}

/// Runs `steps` on the Lua `build.spec` (bound to `spec`) and compares the allocation state.
fn assert_lua_alloc_summary(spec: &PassiveSpec, steps: &str) {
    let want = lua(&format!("local spec = build.spec\n{steps}\nreturn __ps.allocSummary(spec)"));
    assert_eq!(lua_strings(&want), alloc_summary(spec), "allocation vs Lua");
}

/// `firstLoadedSocketNode`, taking the lowest id so both sides pick the same socket.
fn first_loaded_socket_node(spec: &PassiveSpec) -> NodeId {
    spec.tree.sockets.iter().copied().find(|id| spec.nodes.contains_key(id)).unwrap()
}

/// `aliasPassiveSocket` of the allocated sinister sockets, sorted.
fn active_sinister_aliases(spec: &PassiveSpec) -> Vec<String> {
    let mut aliases: Vec<String> = spec
        .alloc_nodes
        .iter()
        .filter_map(|id| spec.nodes[id].base.alias_passive_socket.clone().filter(|_| spec.nodes[id].base.sinister))
        .collect();
    aliases.sort();
    aliases
}
