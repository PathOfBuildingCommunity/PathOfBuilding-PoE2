//! Port of `spec/System/TestUniqueVariantExport_spec.lua`: unique text exported by
//! `Export/Scripts/uModsToText.lua` keeps versions, variants and groups, and parses back
//! into the expected item.
//!
//! The exporter runs in the Lua oracle with the spec's in-memory files: the Rust
//! exporter (`pob-export`) only reads from the workspace, so it cannot take these
//! inputs. The exported text is then parsed by the Rust `Item`.

#![recursion_limit = "256"]

#[allow(dead_code)]
mod common;
mod spec_support;

use pob_core::ModType;
use pob_items::Item;
use spec_support::{assert_matches_lua, item, oracle, sum};

/// The spec's `export(source, base, mods, tables)`, with each table given as Lua source.
const EXPORT_LUA: &str = r#"
return function(source, base, mods, tables)
    local outputs = { }
    local env = setmetatable({
        table = setmetatable({ containsId = true }, { __index = table }),
        print = function() end,
        LoadModule = function(path)
            if path:find("/Bases/", 1, true) then
                return function(bases)
                    base.name = "Gold Ring"
                    bases["Metadata/Items/Rings/FourRing4"] = base
                end
            end
            return path:find("ModItemExclusive", 1, true) and mods or { }
        end,
        dat = function(name)
            return tables and tables[name] or { GetRow = function() end }
        end,
        io = {
            open = function(path, mode)
                if mode == "r" then
                    return { close = function() end }
                end
                local output = { }
                outputs[path] = output
                return {
                    write = function(_, ...) table.insert(output, table.concat({ ... })) end,
                    close = function() end,
                }
            end,
            lines = function(path)
                return (path == "Uniques/ring.lua" and source or ""):gmatch("[^\n]+")
            end,
        },
    }, { __index = _G })
    setfenv(assert(loadfile("Export/Scripts/uModsToText.lua")), env)()
    return table.concat(outputs["../Data/Uniques/ring.lua"])
end
"#;

#[test]
fn preserves_versions_and_reusable_groups_on_translated_and_literal_modifiers() {
    let result = export(
        "return {
[[
Export Test
Gold Ring
Version: Legacy
Version: Current
Variant: Life and Mana
Variant: Armour
Selected Variant Group: 1=1
{version:2}{variant:1}{group:1,2}{fractured}TestMod
{version:1}{variant:2}{group:1,2}+30 to Armour
]],
}",
        "{ req = { level = 1 } }",
        r#"{ TestMod = { "+10 to maximum Life", "+20 to maximum Mana", modTags = { "life" }, statOrder = { 1, 2 } } }"#,
        "nil",
    );
    assert_contains(&result, "Version: Legacy\nVersion: Current");
    assert_contains(&result, "Selected Variant Group: 1=1");
    assert_contains(
        &result,
        "{version:2}{variant:1}{group:1,2}{tags:life}{fractured}+10 to maximum Life",
    );
    assert_contains(
        &result,
        "{version:2}{variant:1}{group:1,2}{tags:life}{fractured}+20 to maximum Mana",
    );
    assert_contains(&result, "{version:1}{variant:2}{group:1,2}+30 to Armour");
    let raw = first_unique(&result);
    let item = item(&raw);
    assert_eq!(base(&item, "Life"), 10.0);
    assert_eq!(base(&item, "Mana"), 20.0);
    assert_matches_lua(&raw);
}

#[test]
fn preserves_independent_versioned_variants_without_adding_group_tags() {
    let result = export(
        "return {
[[
Independent Variant Export Test
Gold Ring
Version: Legacy
Version: Current
Selected Variant: 2
Variant: Life
Variant: Mana
{variant:1}TestMod
{variant:2}+20 to maximum Mana
]],
}",
        "{ req = { level = 1 } }",
        r#"{ TestMod = { "+10 to maximum Life", modTags = { "life" }, statOrder = { 1 } } }"#,
        "nil",
    );
    assert_contains(&result, "Version: Legacy\nVersion: Current");
    assert_contains(&result, "{variant:1}{tags:life}+10 to maximum Life");
    assert_contains(&result, "{variant:2}+20 to maximum Mana");
    assert!(!result.contains("{group:"), "{result}");
    let raw = first_unique(&result);
    let item = item(&raw);
    assert_eq!(item.variant, Some(2));
    assert!(item.has_independent_variants());
    assert!(item.variant_groups.is_empty());
    assert_eq!(base(&item, "Mana"), 20.0);
    assert_matches_lua(&raw);
}

#[test]
fn replaces_a_base_implicit_with_versioned_implicit_lines() {
    let result = export(
        "return {
[[
Implicit Test
Gold Ring
Version: Legacy
Version: Current
{version:1}TestImplicit
{version:2}TestImplicit
]],
}",
        r#"{ req = { level = 1 }, implicit = "+10 to maximum Life" }"#,
        r#"{ TestImplicit = { "+10 to maximum Life", modTags = { "life" }, statOrder = { 1 } } }"#,
        "nil",
    );
    assert_contains(&result, "Implicits: 2");
    assert_contains(&result, "{version:1}{tags:life}+10 to maximum Life");
    assert_contains(&result, "{version:2}{tags:life}+10 to maximum Life");
    let raw = first_unique(&result);
    let item = item(&raw);
    assert_eq!(base(&item, "Life"), 10.0);
    assert_eq!(item.implicit_mod_lines.len(), 2);
    assert_matches_lua(&raw);
}

#[test]
fn preserves_selection_tags_on_granted_skills() {
    let result = export(
        "return {
[[
Skill Test
Gold Ring
Version: Current
Variant: Skill
{version:1}{variant:1}{group:1}SkillMod
]],
}",
        "{ req = { level = 1 } }",
        "{ }",
        r#"(function()
            local rawMod = { Level = 1 }
            return {
                Mods = { GetRow = function(_, _, name) return name == "SkillMod" and rawMod or nil end },
                ModGrantedSkills = { GetRow = function()
                    return { SkillGem = {
                        IsSupport = true,
                        GemEffects = { { GrantedEffect = { ActiveSkill = { DisplayName = "Test Skill" } } } },
                    } }
                end },
            }
        end)()"#,
    );
    assert_contains(
        &result,
        "Implicits: 1\n{version:1}{variant:1}{group:1}Grants Skill: Test Skill",
    );
}

/// Runs the spec's `export` in the Lua oracle; `base`, `mods` and `tables` are Lua expressions.
fn export(source: &str, base: &str, mods: &str, tables: &str) -> String {
    let oracle = oracle().lock().unwrap_or_else(|e| e.into_inner());
    let lua = oracle.lua();
    lua.globals().set("__exportSource", source).unwrap();
    lua.load(format!(
        "local export = (function() {EXPORT_LUA} end)()
        return export(__exportSource, {base}, {mods}, {tables})"
    ))
    .eval()
    .unwrap_or_else(|e| panic!("export: {e}"))
}

/// `assert(loadstring(result))()[1]`.
fn first_unique(result: &str) -> String {
    let oracle = oracle().lock().unwrap_or_else(|e| e.into_inner());
    let lua = oracle.lua();
    lua.globals().set("__exportResult", result).unwrap();
    lua.load("return assert(loadstring(__exportResult))()[1]")
        .eval()
        .unwrap_or_else(|e| panic!("exported text: {e}"))
}

fn base(item: &Item, name: &str) -> f64 {
    sum(&item.base_mod_list, ModType::Base, None, name)
}

fn assert_contains(text: &str, expected: &str) {
    assert!(text.contains(expected), "{expected:?} not in:\n{text}");
}
