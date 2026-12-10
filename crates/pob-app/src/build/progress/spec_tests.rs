//! `spec/System/TestWeaponSetPoints_spec.lua`: which weapon set the "passives available"
//! warning names, from the per-set counts of `CountAllocNodes`.

use pob_oracle::Oracle;

use super::Acts;
use crate::build::state::BuildState;

/// The spec's `warningFor`: fake normal nodes placed straight into `allocNodes`.
const LUA_WARNING_FOR: &str = r#"
newBuild()
local id = 0
for _ = 1, __set1 + __set2 do
    id = id + 1
    build.spec.allocNodes["fake" .. id] = { type = "Normal", allocMode = id <= __set1 and 1 or 2 }
end
build.controls.warnings.lines = { }
build:EstimatePlayerProgress()
for _, line in ipairs(build.controls.warnings.lines) do
    if line:match("passives available") then return line end
end
return false
"#;

#[test]
fn names_weapon_set_1_when_set_1_has_fewer_points_allocated() {
    assert_eq!(warning_for(1, 3).as_deref(), Some("You have 2 Weapon set 1 passives available"));
}

#[test]
fn names_weapon_set_2_when_set_2_has_fewer_points_allocated() {
    assert_eq!(warning_for(3, 1).as_deref(), Some("You have 2 Weapon set 2 passives available"));
}

/// Marks `set1 + set2` normal nodes allocated to the weapon sets without pathing, as the
/// spec does, and checks the Rust warning against the Lua one.
fn warning_for(set1: usize, set2: usize) -> Option<String> {
    let build = BuildState::new_build(None, 0.0).expect("new build");
    {
        let mut spec = build.spec_mut();
        let ids: Vec<_> = spec.nodes.iter().filter(|(_, n)| is_plain_normal(n)).map(|(id, _)| *id).take(set1 + set2).collect();
        for (i, id) in ids.into_iter().enumerate() {
            let node = spec.nodes.get_mut(&id).expect("node");
            node.alloc = true;
            node.alloc_mode = if i < set1 { 1 } else { 2 };
            spec.alloc_nodes.insert(id);
        }
    }
    let counts = build.spec().count_alloc_nodes();
    let got = Acts::load().estimate(&counts, 0.0, 0.0).warnings.into_iter().find(|w| w.contains("passives available"));
    assert_eq!(got, lua_warning_for(set1, set2), "set 1: {set1}, set 2: {set2}");
    got
}

fn lua_warning_for(set1: usize, set2: usize) -> Option<String> {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let globals = oracle.lua().globals();
    globals.set("__set1", set1).unwrap();
    globals.set("__set2", set2).unwrap();
    oracle.eval_json(LUA_WARNING_FOR).expect("Lua warning").as_str().map(str::to_string)
}

fn is_plain_normal(node: &pob_tree::spec::SpecNode) -> bool {
    node.node_type() == pob_tree::NodeType::Normal && node.ascendancy_name().is_none() && !node.alloc && !node.is_free_allocate()
}
