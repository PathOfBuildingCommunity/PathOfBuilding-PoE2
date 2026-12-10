//! `spec/System/TestGemGroupCount_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestGemGroupCount_spec.lua";
    counts_a_normal_active_skill_group: "TestGemGroupCount counts a normal active skill group",
    counts_a_supported_normal_skill_exactly_once: "TestGemGroupCount counts a supported normal skill exactly once",
    does_not_count_the_default_weapon_attack_on_its_own: "TestGemGroupCount does not count the default weapon attack on its own",
    does_not_count_the_default_weapon_attack_when_supported: "TestGemGroupCount does not count the default weapon attack when supported",
    does_not_keep_the_previous_build_s_count_on_a_build_with_no_skills: "TestGemGroupCount does not keep the previous build's count on a build with no skills",
    ignores_a_disabled_group: "TestGemGroupCount ignores a disabled group",
}

/// "does not count an item granted skill when supported": the XML has no `fromItem`, so the
/// flag is set on the loaded group's gem instance as the Lua case sets it.
#[test]
fn does_not_count_an_item_granted_skill_when_supported() {
    let oracle = pob_oracle::Oracle::boot(&pob_oracle::Oracle::repo_root()).expect("boot oracle");
    let xml: String = oracle
        .lua()
        .load(
            r#"
newBuild()
local group = { enabled = true, gemList = { } }
for _, gemId in ipairs({ "Metadata/Items/Gems/SkillGemIceShot", "Metadata/Items/Gems/SkillGemRapidAttacksSupport" }) do
    table.insert(group.gemList, { gemId = gemId, level = 1, quality = 0, enabled = true, count = 1, enableGlobal1 = true, enableGlobal2 = true })
end
table.insert(build.skillsTab.socketGroupList, group)
build.skillsTab:ProcessSocketGroup(group)
return build:SaveDB("x")
"#,
        )
        .eval()
        .expect("Lua build");
    let count = |from_item: bool| {
        pob_calc::calcs::wipe_global_cache();
        let build = pob_engine::load_build(&xml).expect("load build");
        build.socket_groups()[0].borrow().gem_list[0].borrow_mut().from_item = from_item;
        let env = pob_calc::calcs::build_output(&build, pob_calc::model::Mode::Main);
        pob_calc::perform::gem_group_count(&env)
    };
    assert_eq!(count(false), 1.0);
    assert_eq!(count(true), 0.0);
}
