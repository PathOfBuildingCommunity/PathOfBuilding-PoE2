//! Busted spec ports: `spec/System/TestItemMods_spec.lua` cases about the Items tab and the
//! side bar (stat colours, item tooltips, toggling mod lines, sorting by a stat, attribute
//! requirement and lineage warnings).

use pob_build::BuildDocument;
use pob_calc::ModStore;
use pob_core::ModType;
use pob_items::{Item, ItemContext, Section};
use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::db::item_context;
use super::db_sort::{SortJob, measured_power};
use super::display::{from_raw, toggle_mod_line};
use super::display_craft::{CraftSort, affix_entries, affix_sort_items, sorted_order};
use super::env_flags;
use super::model::{EnvFlags, Model, SlotView};
use super::tooltip::{ItemOrigin, TipContext, Tooltip, item_tooltip, stat_color};
use crate::build::state::BuildState;
use crate::format::{ColorCode, NumberFormat};
use crate::settings::Settings;
use crate::tabs::tree::power::power_stats;

#[test]
fn does_not_colour_a_stat_as_modified_without_a_base_value() {
    let got = [stat_color(10.0, None, Some(90.0)), stat_color(10.0, Some(5.0), Some(90.0)), stat_color(100.0, None, Some(90.0))];
    assert_eq!(got, ["^7", pob_items::color::MAGIC, ColorCode::Negative.escape()]);
    let lua = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let want = lua.eval_json("return { main:StatColor(10, nil, 90), main:StatColor(10, 5, 90), main:StatColor(100, nil, 90) }").expect("Lua colours");
    assert_eq!(Json::from(got.to_vec()), want);
}

#[test]
fn shows_duplicate_selected_variants_in_item_tooltips_when_enabled() {
    let fixture = Fixture::new(BuildDocument::new());
    let raw = "Rarity: Unique\nMageblood\nUtility Belt\nHas Alt Variant: true\nSelected Variant: 1\nSelected Alt Variant: 1\nAllow Duplicate Variants: true\nVariant: Legacy of Amethyst\nImplicits: 0\n{variant:1}Legacy of Amethyst";
    let tooltip = fixture.with(|cx| item_tooltip(cx, &Item::new(cx.item_ctx, raw, None, false), ItemOrigin::Other, None, false));
    let legacy_lines = texts(&tooltip).iter().filter(|t| t.contains("Legacy of Amethyst")).count();
    assert_eq!(legacy_lines, 2);
}

#[test]
fn toggles_modifiers_from_the_display_item_tooltip() {
    let fixture = Fixture::new(BuildDocument::new());
    let ctx = item_context(&fixture.settings);
    let mut item = display_item(&ctx, &fixture, "Rarity: Rare\nToggle Test\nRing\nImplicits: 0\n+100 to maximum Life");
    assert_eq!(base_sum(&item, "Life"), 100.0);
    toggle_mod_line(&ctx, &mut item, (Section::Explicit, 0));
    assert!(item.explicit_mod_lines[0].disabled);
    assert_eq!(base_sum(&item, "Life"), 0.0);
    let formatted = pob_items::tools::format_mod_line(&ctx, &item.explicit_mod_lines[0], false, false);
    assert_eq!(formatted.as_deref(), Some(format!("{}+100 to maximum Life", pob_items::color::DISABLED).as_str()));
    let tooltip = fixture.with(|cx| item_tooltip(cx, &item, ItemOrigin::Other, None, false));
    let entry = tooltip.flat().iter().position(|(_, text)| text.as_deref().is_some_and(|t| t.contains("+100 to maximum Life"))).expect("the mod line");
    assert_eq!(tooltip.mod_line_at(entry), Some((Section::Explicit, 0)), "the tooltip line toggles the explicit mod line");

    toggle_mod_line(&ctx, &mut item, (Section::Explicit, 0));
    assert!(!item.explicit_mod_lines[0].disabled);
    assert_eq!(base_sum(&item, "Life"), 100.0);
}

#[test]
fn preserves_disabled_rune_modifiers_when_rebuilding_an_item() {
    let fixture = Fixture::new(BuildDocument::new());
    let ctx = item_context(&fixture.settings);
    let raw = "Test Wand\nRunic Fork\nSockets: S\nRune: Perfect Storm Rune\nLevelReq: 1\nImplicits: 1\n{enchant}{rune}Gain 12% of Damage as Extra Lightning Damage\n200% increased effect of Socketed Runes";
    let mut item = display_item(&ctx, &fixture, raw);
    let line = "Gain 12% of Damage as Extra Lightning Damage";
    let index = item.rune_mod_lines.iter().position(|l| l.line == line).expect("the rune mod line");
    assert_eq!(item.rune_mod_lines[index].display_value_scalar, Some(3.0));
    toggle_mod_line(&ctx, &mut item, (Section::Rune, index));
    let rebuilt = item.rune_mod_lines.iter().find(|l| l.line == line).expect("Disabled rune modifier not found after rebuilding item");
    assert!(rebuilt.disabled);
}

#[test]
fn shows_a_fallback_tooltip_when_an_items_base_is_no_longer_supported() {
    let fixture = Fixture::new(BuildDocument::new());
    let tooltip = fixture.with(|cx| item_tooltip(cx, &Item::new(cx.item_ctx, "Rarity: Unique\nLegacy Item\nRemoved Base", None, false), ItemOrigin::Other, None, false));
    let last = texts(&tooltip).pop().expect("a tooltip line");
    assert!(last.contains("Item base is not supported"), "{last}");
}

/// The spec's database sort, with the measured powers (`-inf` as a string) and the order
/// as indices into the spec's list.
const LUA_DEFENSIVE_SORT: &str = r#"
newBuild()
build.configTab.input.enemyFireDamage = "1000"
build.configTab:BuildModList()
runCallback("OnFrame")
local itemDB = build.itemsTab.controls.uniqueDB
local items = { new("Item"):Item("New Item\nRing"), new("Item"):Item("New Item\nRing\n+50% to Fire Resistance"), new("Item"):Item("New Item\nBroadhead Quiver") }
itemDB.db = { list = { items[1], items[2], items[3] } }
itemDB:SetSortMode("FireTakenHit")
itemDB:ListBuilder()
local order, powers = { }, { }
for i, item in ipairs(itemDB.list) do
    for j, original in ipairs(items) do
        if original == item then order[i] = j - 1 end
    end
    powers[i] = item.measuredPower == -math.huge and "-inf" or item.measuredPower
end
return { xml = build:SaveDB("x"), order = order, powers = powers }
"#;

#[test]
fn sorts_defensive_item_stats_when_the_best_score_is_negative() {
    let lua = Oracle::boot(&Oracle::repo_root()).expect("boot oracle").eval_json(LUA_DEFENSIVE_SORT).expect("Lua sort");
    let fixture = Fixture::new(BuildDocument::load(lua["xml"].as_str().expect("xml")).expect("Lua save loads"));
    let ctx = item_context(&fixture.settings);
    let items: Vec<Item> = ["New Item\nRing", "New Item\nRing\n+50% to Fire Resistance", "New Item\nBroadhead Quiver"].iter().map(|raw| Item::new(&ctx, raw, None, false)).collect();
    let stat = power_stats().iter().find(|s| s.stat() == Some("FireTakenHit")).expect("the stat");
    let (order, powers) = fixture.with(|cx| {
        let refs: Vec<&Item> = items.iter().collect();
        let mut job = SortJob::new(vec![0, 1, 2], stat);
        let order = std::iter::repeat_with(|| job.step(cx, &refs)).find_map(|step| step).expect("the sort finishes");
        let powers: Vec<f64> = order.iter().map(|i| measured_power(cx, &items[*i], stat)).collect();
        (order, powers)
    });
    assert!(powers[0] < 0.0, "{powers:?}");
    assert_eq!(powers.last().copied(), Some(f64::NEG_INFINITY));
    assert_eq!(Json::from(order), lua["order"]);
    let lua_powers: Vec<f64> = lua["powers"].as_array().expect("powers").iter().map(|p| p.as_f64().unwrap_or(f64::NEG_INFINITY)).collect();
    for (got, want) in powers.iter().zip(&lua_powers) {
        assert!(got == want || (got - want).abs() <= 1e-9 * want.abs().max(1.0), "{powers:?} vs Lua {lua_powers:?}");
    }
}

const CRAFTED_CHEST: &str = "Rarity: RARE\nArmour Chest\nChampion Cuirass\nArmour: 526\nCrafted: true\nPrefix: {range:1}IncreasedLife1\nPrefix: None\nPrefix: None\nSuffix: None\nSuffix: None\nSuffix: None\nQuality: 18\nItem Level: 100\nLevelReq: 65\nImplicits: 0\n+19 to maximum Life";

/// `UpdateAffixControl` for the first prefix sorted by Life with the real calculator: the
/// entry labels in sorted order and the selected entry's mods.
const LUA_CRAFT_SORT: &str = r#"
newBuild()
local item = new("Item"):Item(__raw)
build.itemsTab.displayItem = item
build.itemsTab.controls.craftingSorting:SelByValue("Life", "stat")
local control = build.itemsTab.controls.displayItemAffix1
build.itemsTab:UpdateAffixControl(control, item, "Prefix", "prefixes", 1, { })
local labels = { }
for i = 2, #control.list do labels[i - 1] = control.list[i].label end
return { labels = labels, selected = control.list[control.selIndex].modList }
"#;

#[test]
fn sorts_crafted_modifier_replacements_without_retaining_the_selected_modifier() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.lua().globals().set("__raw", CRAFTED_CHEST).unwrap();
    let lua = oracle.eval_json(LUA_CRAFT_SORT).expect("Lua affix sort");
    let fixture = Fixture::new(BuildDocument::new());
    let ctx = item_context(&fixture.settings);
    let item = Item::new(&ctx, CRAFTED_CHEST, None, false);
    assert_eq!(item.explicit_mod_lines[0].line, "+19 to maximum Life");
    let entries = affix_entries(&item, item.affixes.expect("crafted affixes"), true, 0);
    let candidates = affix_sort_items(&ctx, &item, &entries, (true, 0));
    assert!(candidates.len() > 1);
    let retained = candidates.iter().filter(|c| c.explicit_mod_lines.iter().any(|l| l.line == "+19 to maximum Life")).count();
    assert_eq!(retained, 0, "the measured items replace the selected modifier");

    let mut sort = CraftSort::default();
    sort.select_stat("Life");
    let order = fixture.with(|cx| sorted_order(cx, &item, &entries, &mut sort, (true, 0)));
    let labels: Vec<&str> = order.iter().map(|i| entries[*i].label.as_str()).collect();
    assert!(labels[0].contains("maximum Life"), "{labels:?}");
    assert_eq!(Json::from(labels), lua["labels"]);
    let selected = entries.iter().find(|e| e.mod_list.contains(&item.prefixes.list[0].mod_id)).expect("the selected entry");
    assert!(selected.mod_list.iter().any(|id| id == "IncreasedLife1"));
    assert_eq!(Json::from(selected.mod_list.clone()), lua["selected"]);
}

const LUA_JARNGREIPR: &str = r#"
local snaps = { }
local function snap()
    runCallback("OnFrame")
    table.insert(snaps, { xml = build:SaveDB("x"), warnings = copyTable(build.controls.warnings.lines) })
end
local function addItem(raw)
    build.itemsTab:CreateDisplayItemFromRaw(raw)
    build.itemsTab:AddDisplayItem()
end
local function setMods(mods)
    build.configTab.input.customMods = mods
    build.configTab:BuildModList()
end
local chober = "Rarity: UNIQUE\nChober Chaber\nLeaden Greathammer\nVariant: Pre 0.1.1\nVariant: Current\nSelected Variant: 2\nQuality: 20\nLevelReq: 33\nImplicits: 0\n+100 Intelligence Requirement\n{variant:1}{range:0.5}(80-120)% increased Physical Damage\n{variant:2}{range:0.5}Adds (58-65) to (102-110) Physical Damage\n{range:0.5}+(80-100) to maximum Mana\n{variant:2}+50 to Spirit\n{variant:1}+5% to Critical Hit Chance\nIncreases and Reductions to Minion Damage also affect you"
local jarngreipr = "Rarity: UNIQUE\nJarngreipr\nRingmail Gauntlets\nArmour: 23\nEvasion: 18\nVariant: Pre 0.1.1\nVariant: Current\nSelected Variant: 2\nQuality: 20\nLevelReq: 6\nImplicits: 0\n{variant:2}50% increased Armour and Evasion\n{range:0.5}Adds (2-3) to (5-6) Physical Damage to Attacks\n{range:0.5}+(30-50) to maximum Life\n{range:0.5}(4-8)% increased Attack Speed\nStrength can satisfy other Attribute Requirements of Melee Weapons and Melee Skills"
newBuild()
setMods("+1000 Strength")
addItem(chober)
snap()
addItem(jarngreipr)
snap()
newBuild()
setMods("+1000 Strength")
build.skillsTab:PasteSocketGroup("Primal Strikes 20/0 1")
snap()
addItem(jarngreipr)
snap()
build.skillsTab:PasteSocketGroup("Fireball 20/0 1")
snap()
setMods("+1000 Strength\n+100 mana\nAttribute Requirements of Gems can be satisified by your highest Attribute")
snap()
newBuild()
setMods("+1000 Intelligence\n+100 mana\nAttribute Requirements of Gems can be satisified by your highest Attribute")
build.skillsTab:PasteSocketGroup("Primal Strikes 20/0 1")
addItem(jarngreipr)
snap()
return snaps
"#;

#[test]
fn jarngreipr_strength_satisfies_melee_weapons_and_skills() {
    let warnings = rust_warnings_for(LUA_JARNGREIPR);
    assert_eq!(warnings.len(), 7);
    let first = |step: usize| warnings[step].first().cloned().unwrap_or_default();
    assert!(first(0).contains("Intelligence requirement") && first(0).contains("Chober Chaber"), "{:?}", warnings[0]);
    assert!(warnings[1].is_empty(), "melee item check int: {:?}", warnings[1]);
    assert!(first(2).contains("Dexterity requirement") && first(2).contains("Primal Strikes"), "{:?}", warnings[2]);
    assert!(warnings[3].is_empty(), "melee skill check dex: {:?}", warnings[3]);
    assert!(first(4).contains("Intelligence requirement") && first(4).contains("Fireball"), "{:?}", warnings[4]);
    assert!(warnings[5].is_empty(), "Gemling's Adaptive Capability: {:?}", warnings[5]);
    assert!(warnings[6].is_empty(), "highest attribute with Jarngreipr: {:?}", warnings[6]);
}

const LUA_SOLUS_IPSE: &str = r#"
local snaps = { }
local function snap()
    runCallback("OnFrame")
    table.insert(snaps, { xml = build:SaveDB("x"), warnings = copyTable(build.controls.warnings.lines) })
end
newBuild()
build.configTab.input.customMods = "You can Socket 2 additional copies of each Lineage Support Gem, in different Skills"
build.configTab:BuildModList()
runCallback("OnFrame")
build.skillsTab:PasteSocketGroup("Arc 20/0 1 \nZarokh's Refrain 1/0 1")
build.skillsTab:PasteSocketGroup("Ice Nova 20/0 1 \nZarokh's Refrain 1/0 1")
build.skillsTab:PasteSocketGroup("Fireball 20/0 1 \nZarokh's Refrain 1/0 1")
snap()
build.skillsTab:PasteSocketGroup("Comet 20/0 1 \nZarokh's Refrain 1/0 1")
snap()
return snaps
"#;

#[test]
fn solus_ipse_max_lineage_count() {
    let warnings = rust_warnings_for(LUA_SOLUS_IPSE);
    assert_eq!(warnings[0].len(), 2, "{:?}", warnings[0]);
    assert_eq!(warnings[1].len(), 3, "{:?}", warnings[1]);
    assert!(warnings[1][2].contains("lineage support gems allocated"), "{:?}", warnings[1]);
}

/// Runs the Lua steps, then loads each step's saved build in Rust: the side bar warnings of
/// every step, checked equal to the Lua `build.controls.warnings.lines`.
fn rust_warnings_for(lua_steps: &str) -> Vec<Vec<String>> {
    let lua = Oracle::boot(&Oracle::repo_root()).expect("boot oracle").eval_json(lua_steps).expect("Lua steps");
    let steps = lua.as_array().expect("snapshots");
    steps
        .iter()
        .enumerate()
        .map(|(step, snap)| {
            let doc = BuildDocument::load(snap["xml"].as_str().expect("xml")).expect("Lua save loads");
            let build = BuildState::from_doc(doc, None, "warnings".into(), String::new()).expect("build loads");
            assert!(build.calc_error.is_none(), "step {step}: {:?}", build.calc_error);
            let (_, warnings) = crate::stats::stat_rows(&build.stats, &NumberFormat::default());
            let want: Vec<&str> = snap["warnings"].as_array().into_iter().flatten().filter_map(Json::as_str).collect();
            assert_eq!(warnings.iter().map(|w| without_locations(w)).collect::<Vec<_>>(), want.iter().map(|w| without_locations(w)).collect::<Vec<_>>(), "step {step}");
            warnings
        })
        .collect()
}

/// The lineage warning without its group list. Lua lists the group labels
/// `GlobalGemAssignments` held when the Skills tab last refreshed its gem slots, so a group
/// pasted since then, or every group after a load, is missing; Rust lists the groups of the
/// calculated build.
fn without_locations(warning: &str) -> &str {
    warning.split_once(" Locations: ").map_or(warning, |(head, _)| head)
}

/// A build with an Items tab view of it, for tooltips and stat sorts.
pub(super) struct Fixture {
    pub build: BuildState,
    pub settings: Settings,
    model: Model,
    views: Vec<SlotView>,
    flags: EnvFlags,
}

impl Fixture {
    pub fn new(doc: BuildDocument) -> Self {
        let settings = Settings::default();
        let build = BuildState::from_doc(doc, None, "spec".into(), String::new()).expect("build loads");
        let model = Model::load(&item_context(&settings), &build.doc.items);
        let flags = env_flags(&build);
        let views = model.slot_views(&build.doc.items, &flags, Some(&build.spec()));
        Self { build, settings, model, views, flags }
    }

    pub fn with<R>(&self, f: impl FnOnce(&TipContext) -> R) -> R {
        let ctx = item_context(&self.settings);
        let cx = TipContext {
            build: &self.build,
            settings: &self.settings,
            item_ctx: &ctx,
            model: &self.model,
            views: &self.views,
            flags: self.flags,
            show_stat_differences: true,
            in_items_tab: true,
            shift: false,
        };
        f(&cx)
    }
}

/// `CreateDisplayItemFromRaw(raw)`.
pub(super) fn display_item(ctx: &ItemContext, fixture: &Fixture, raw: &str) -> Item {
    from_raw(ctx, raw, false, &fixture.model, &fixture.build.doc.items, fixture.settings.migrate_augments).expect("a supported item")
}

/// `item.baseModList:Sum("BASE", nil, name)`.
pub(super) fn base_sum(item: &Item, name: &str) -> f64 {
    let store = ModStore::new_list(None);
    store.add_mods(item.base_mod_list.iter().cloned());
    store.sum(ModType::Base, None, &[name])
}

pub(super) fn texts(tooltip: &Tooltip) -> Vec<String> {
    tooltip.flat().into_iter().filter_map(|(_, text)| text).collect()
}
