# pob-app architecture

`pob-app` is the desktop GUI of the Rust port. It builds the `pob` binary on egui/eframe
0.37 (wgpu backend). It follows the Lua UI (`src/Launch.lua`, `src/Modules/Main.lua`,
`src/Modules/BuildList.lua`, `src/Modules/Build.lua`, `src/Classes/*Tab.lua`) screen by
screen. Calculations come from the engine crates. The GUI adds no rules of its own.

## Layers

```
main.rs        argument parsing, eframe start-up, the panic hook; --apply-update runs the
               update helper instead of the app
app.rs         PobApp: settings, the current screen (list or build), window title, DPI
               override, closing over unsaved changes, dropped build files, F1 help;
               app/popups.rs routes the main box's popups, app/updates.rs runs the update
               checks (Ctrl+U) and hands a downloaded update to the helper
├─ main_bar.rs the bottom-left box of every screen: Options, About, Check for Update /
│              Update Ready, version, toasts
├─ options/    the Options popup (OpenOptionsPopup): live edits, Save, Cancel (mod.rs),
│              drawing (ui.rs)
├─ about/      the About popup (OpenAboutPopup); text.rs parses changelog.txt and help.txt
│              into rows and sections and resolves the section F1 or a caller asks for
├─ update/     the update check against the project's GitHub releases (RELEASES_URL) on a
│              worker thread (checker.rs: progress, toasts, the main box's button), the
│              release choice and version order (release.rs), HTTP (http.rs), and the
│              Update Available popup; staging and applying are the pob-update crate
├─ crash.rs    a panic while drawing a screen becomes the error prompt (ShowErrMsg)
├─ build_list/ the build browser (BuildList.lua)
│   ├─ mod.rs   toolbar, breadcrumb, list, rename/copy/folder/delete popups
│   └─ scan.rs  folder scan, build header parsing, filter, sort, natural sort
├─ build/      one open build (Build.lua)
│   ├─ state.rs    BuildState: document + engine objects, recalc, undo, save
│   ├─ mod.rs      BuildScreen: panels, shortcuts, saving, warnings
│   ├─ top_bar.rs  back/save/save-as, points, level, class and ascendancy
│   ├─ exit.rs     CanExit and the "Save Changes" prompt (back to the list, closing)
│   ├─ loadouts/   the loadouts dropdown (SyncLoadouts, SetActiveLoadout) and its
│   │              Manage popup (new, rename, copy, delete, custom loadouts, drag to
│   │              reorder: reorder.rs, ReorderLoadout)
│   ├─ sidebar/    tab buttons, main skill selectors, stat list (stat_list.rs,
│   │              TextListControl), warnings, and the stat breakdown popup hovering
│   │              or clicking a stat shows (breakdown.rs, SetDisplayStat)
│   ├─ spectre_library/ the Spectre / Beast Library popup (OpenSpectreLibrary,
│   │              MinionListControl, MinionSearchListControl, SpawnListControl)
│   ├─ save_as.rs  the Save As dialog
│   ├─ save.rs     <PlayerStat>/<MinionStat>/<Buffs> output nodes written on save
│   └─ progress.rs EstimatePlayerProgress (acts from data/quest_rewards.json)
├─ tabs/       one module per build tab, behind the Tab trait
│   ├─ compare/        the Compare tab (CompareTab.lua and its helpers)
│   ├─ item_tips.rs    the Items tab's full item tooltip for views outside it (tree
│   │                  sockets, Calcs breakdowns, trader listings)
│   ├─ set_name.rs     the name prompt of the item, skill and config set dialogs: Save
│   │                  stays disabled until the name changes
│   └─ tree/           the passive tree (TreeTab.lua + PassiveTreeView.lua)
├─ stats/      BuildDisplayStats.lua tables, FormatStat, AddDisplayStatList,
│              CompareStatList (tooltip stat differences), each line's breakdown key
│              (breakdown.rs, GetStatBreakdownKey)
├─ format/     colour codes, ^-escape rich text (also kept invisible in text edits),
│              formatNumSep, build planner note markup (AddBuildPlannerNote)
├─ widgets/    the Lua controls' shared behaviour, used by every screen: edit.rs
│              (EditControl: filters, +/- and wheel stepping, clear button, select on
│              focus, right-click paste), dropdown.rs + search.rs (DropDownControl with
│              SearchHost type-to-search), list.rs (ListControl keys, focus frame, drag
│              reorder, drop tint, drag label), popup.rs (modal PopupDialog, Enter/Escape),
│              slider.rs, check.rs (label toggles), tab_group.rs, bitmap_font.rs
│              (SimpleGraphic's .tgf/.tga atlases, for the planner notes' bold face), scroll.rs
│              (ScrollBarControl: held arrows repeat, track paging, knob drag; Scroll,
│              the scroll area that uses it; PageUp/PageDown), note_edit.rs
│              (OpenNoteEditPopup: build planner notes with markup buttons), input.rs (wheel steps, widget preferences), tooltip/
│              (Tooltip.lua: one renderer for every tooltip, with header art, columns
│              and the Lua placement rule)
├─ settings/   Settings.xml load/save (same file format as the Lua app) and the
│              queue of settings changes requested from build screens (changes.rs)
├─ cloud/      reading build files a cloud provider (OneDrive and the like) keeps online
│              only: GetCloudProvider (provider.rs) and OpenCloudErrorPopup (popup.rs)
├─ links.rs    opening URLs, F1 wiki lookups (OpenWikiURL); a lookup marks F1 as used so
│              it doesn't also open the help
├─ paths.rs    user folder (Documents/Path of Building (PoE2)) and builds folder
└─ smoke.rs    --smoke-test: render for a while, play --hover/--click/--right-click
               pointer steps, --drag/--drop, --key and --type text, optionally
               screenshot, exit
```

## Main screen

`PobApp` draws the screen inside `crash::run`, so a panic in a tab shows the error prompt
(copy, dismiss, back to the build list, restart) instead of closing the window. The main box
sits at the bottom of the build list and of the build screen's side bar. Its requests open the
Options, About and Update Available popups; build screens ask for the About popup on a help
section through `about::request` (the loadouts "Help >>" entry). The Options popup edits the
settings live, as Lua's controls do; Save writes `Settings.xml` and Cancel restores the values
from when it opened. Colour options replace `ColorCode::Positive`, `Negative` and `Highlight`
(`format::update_color_code`). `help.txt` and `changelog.txt` are read through
`pob_data::paths::app_text_file`.

The update check reads the GitHub releases list and takes the newest release newer than the
crate version (pre-releases with the beta option). It runs at start-up and every 12 hours,
except from a repository checkout (Lua's dev mode, which also hides "Check for Update" and
ignores Ctrl+U) and in smoke tests; Ctrl+U and the button run it on demand. The button shows
the worker's progress ("Checking...", "Downloading n/N").

When the release publishes `manifest-<platform>.xml` and the executable's folder has its own
`manifest.xml` (a release folder from `cargo xtask dist`), the `pob-update` crate stages the
update like `UpdateCheck.lua`: it diffs the manifests (and the files on disk), downloads the
release zip (size and sha256 checked), extracts only the changed files into
`<user path>/Update/` (each sha1 checked) and writes the plan. Any mismatch aborts and
removes the staging folder. The toast then says the update is ready and the popup offers
"Update", which goes through the build's "Save Changes" (`ExitMode::Update`), starts a copy
of the executable as `pob --apply-update <staging> <pid>` and closes the window. The helper
waits for the app to exit, moves the staged files in, deletes the files the new release
dropped, writes the new manifest (all or nothing: a failure puts the old files back) and
starts the app again; a failure is shown as a toast on that start. Files no manifest lists,
such as `Settings.xml` and `Builds/` in a standalone folder, are never touched. Without
those manifests the popup offers the release page ("Download") instead. All requests go
through `pob_update::Fetch`, so tests fake GitHub and the downloads.

## Build state and recalculation

`BuildState` owns:

- the `pob_build::BuildDocument`, which is the save format;
- the `pob_calc::model::CalcBuild`, made by `pob_engine::load_build`;
- the last `Env` and a snapshot of the side bar stats.

The calculation types use `Rc` and `RefCell`. They are not `Send`, so every calculation
runs on the UI thread. Each one goes through `guarded()`, which turns a panic into an error
shown in the side bar, so an unported code path in the engine can't close the app.

There are two update paths:

- **Tree edits** mutate `calc.spec` in place, push an undo state and call `modified()`,
  which recalculates.
- **Other edits** call `rebuild()`. These are the level, class, spec list and document
  edits. `rebuild()` writes the live spec back into the document, then reloads the engine
  objects from the document's XML, the same way the Lua `buildFlag` does.

Tooltip comparisons use a lazily created `MiscCalculator` and the `Override`
(`addNodes` / `removeNodes`) path of the calculator, as `PassiveTreeView` does. `revision`
is bumped after each calculation, and views drop their cached comparisons when it changes.

`recalc()` also reconciles the socket groups' weapon sets (`pob_engine::weapon_sets`,
`ReconcileSocketGroupWeaponSets`): when a group's validity for its weapon sets changes, the
groups are updated, the build is marked unsaved and the calculation reruns. Character
import reloads with `Validate::All` so every group is checked.

Edits other views make to the Items and Skills tabs' data (character import, the Compare
tab's item set switch and Copy/Equip) are recorded as `OutsideUndo` (`tabs/outside_undo.rs`)
and handed to those tabs' undo stacks after the frame; `skills_replaced` makes the Skills tab
drop the displayed group of socket groups an import replaced.

Tabs never write the settings. A tab that changes a value Lua saves with
`main:SaveSettings` (API tokens, shared item sets) calls `settings::request(ctx, change)`.
After the frame, `PobApp` applies the queued changes and saves `Settings.xml`.

Saving writes the live spec, the tree view position and the side bar stats into the
document, then calls `BuildDocument::save()`.

## Tabs

```rust
pub trait Tab {
    fn ui(&mut self, ui: &mut Ui, ctx: &AppContext, build: &mut BuildState);
}
```

`TabId` maps tabs to the Lua `viewMode` strings, so the open tab is saved in the build.
Every `TabId` is routed in `build/mod.rs`. The Compare tab takes extra arguments instead of
implementing `Tab`: it draws trees with the Tree tab's view and artwork, and reads the builds
folder for "Import from Folder".

## Passive tree

| Module           | Responsibility |
|------------------|----------------|
| `dds.rs`         | Reads the zstd-compressed DDS texture arrays in `TreeData/<ver>/` under the asset root (BC1/BC7/RGBA/BGRA; see `docs/standalone-layout.md`). |
| `assets.rs`      | Sprite catalog from the tree data (`assets`, `ddsCoords`) plus the `Assets/` rings under the asset root. `TextureCache` decodes layers on a worker thread, cheapest first, and uploads them as they arrive. |
| `render_data.rs` | Per-tree geometry, built once per tree version: node positions and art sizes (`GetNodeTargetSize`), connector quads for straight lines and orbit arcs (`BuildConnector`/`BuildArc`), class and ascendancy backgrounds. |
| `draw.rs`        | Layered quad list, batched into one `egui::Mesh` per run of the same layer and texture (the SimpleGraphic `SetDrawLayer` model). |
| `view.rs`        | `TreeView`: zoom and pan, hover hit test, path and dependency preview, Shift path tracing, click rules (alloc/dealloc, attribute hotkeys, weapon-set limits, ascendancy switching). |
| `paint.rs`       | Draw order and colours of `PassiveTreeView:Draw`: backgrounds, connector state and colour, node frames and tints, search rings, alloc mode banner, tooltip. `paint_tree` draws without the banner and tooltip, for previews. |
| `paint/jewels.rs`| Socketed jewel art, the hovered socket's radius preview (Thread of Hope annuli, upgraded radii), the rings of socketed radius jewels in both compared specs (From Nothing, conquerors), intuitive-leap keystone rings. |
| `tooltip.rs`     | Node tooltip lines, including stat differences from the calculator; allocated sockets show the jewel's item tooltip (and the compared build's jewel) and the attribute thresholds of their radius; granted skills' gem tooltips (level 1-20 ranges) beside it; the node's build planner note, edited with Shift+right-click. |
| `node_mods.rs`   | A node's stat lines as shown: Time-Lost jewel lines merged in, and the small passive (Hulking Form) and radius jewel effect increases applied (`addModInfoToTooltip`). |
| `artwork.rs`     | `Artwork`: the window's `TreeResources` per tree version, shared through egui's context data so any view can draw a tree. |
| `preview.rs`     | A non-interactive tree centred on a node: the Calcs breakdown's node viewer and `ItemSlotHelper.DrawViewer`. |
| `convert.rs`     | Tree versions: the version dropdown, the banner for trees older than the latest, `ConvertToVersion` / `ConvertAllToVersion` and their popups. |
| `import_link.rs` | `OpenImportPopup`'s link handling: official, poeskilltree.com and poeplanner.com links, `validateTreeVersion`. |
| `search.rs`      | `prepSearch`, `matchOrPattern` and node matching. |
| `popups.rs`      | Bottom bar: spec select, import/export link, reset, search. Dialogs: manage trees, choose attribute, class change. |
| `spec_tooltip.rs`| The tree dropdown's tooltip: class, points, sockets, and for another tree its stat differences and respec gold. |
| `history.rs`     | The undo histories of the inactive trees, so each tree keeps its own across switches (Up/Down switch trees). |
| `overlay.rs`     | What is painted over the allocation state: a compared spec (`CompareSpec`, `GetCompareNodeColor`, compared connector states) and the heat map colours. |
| `compare_spec.rs`| The "Compare:" checkbox and tree dropdown; other specs of the build are loaded from a document copy. |
| `power/`         | Node power (`CalcsTab:PowerBuilder`) as an incremental job with a per-frame budget, then the deferred whole-path pass (`PathPowerBuilder`) while the report is open, `powerStatList`, the power report (`BuildPowerReportList`, `PowerReportListControl`) and the bottom bar's node power controls. `list_ui.rs` is the sortable table shared with the Compare tab. |
| `notable_db.rs`  | `NotableDBControl`: anointable notables filtered and sorted by a caller-supplied power, hosted by the Items tab's anoint popup. |

`Artwork` keeps `TreeResources` per tree version, so the Compare tab can draw a build of
another version next to the open one (`show_primary`, `show_other`) and the Calcs and
Compare tabs can draw previews. The timeless jewel search is not ported: PoE2's `TreeTab`
has it commented out. Neither are the mastery popup (no PoE2 tree has masteries) and an
anoint view (PoE2's `TreeTab` has none; anointing is in the Items tab).

## Compare tab

`CompareEntry` wraps a full `BuildState` for each compared build. Sub-views: Summary
(`stat_list.rs` rows, the compare power report in `power.rs`), Tree (overlay or side by
side), Skills, Items (slot pairing and equip/copy in `items/slots.rs`, the Items tab's full tooltip on
hover, and Buy Similar URLs built with `pob-trade`'s category, URL and
`trade_hash::find_trade_hash` mod lookups), Calcs (the Calcs tab's sections and selectors, filtered to
rows that differ, in `calcs/`) and Config. The power report measures tree nodes and items with the open build's calculator, and socket
groups, support gems and config options by recalculating an edited copy of its document.
The top bar's skill row (`skill_select.rs`) edits the compared build's main skill like the
`cmp*` controls. The Calcs view's selector changes to the open build join the Calcs tab's undo
history, because both edit the same inputs. Buy Similar fetches the realm's leagues on a
worker thread (`buy_similar/leagues.rs`). The power report's row tooltips (`power_tips.rs`) are
the open build's node and item tooltips; the Config view's controls show the Config tab's
tooltips (`config::OptionTips`); the tree footer's search boxes edit the trees' own search
text. "Import from Folder" (`import_folder.rs`) is a build list with a breadcrumb, selection
and Open. A loaded entry starts its Calcs view on its main skill (`SyncCalcsSkillSelection`).

## Config tab

The option table, defaults, placeholders and `BuildModList` live in `pob_build::config`.
The tab only draws them and edits `doc.config`.

| Module           | Responsibility |
|------------------|----------------|
| `visibility.rs`  | The `shown` rule of each option: the `if*` gates against `build.env` (`env.used` tables, main skill flags, active skills, allocated nodes), the search, "Show All Configurations", and options kept visible because they hold a value (shown as invalid). |
| `layout.rs`      | Row stacking inside sections and section placement into 370-px columns (`ConfigTab:Draw`). |
| `page.rs`        | The scrolled section area, collapse buttons, routing rows to widgets. |
| `widgets.rs`     | Label plus check box, number edit, list or text control per option; changed-value borders. |
| `tooltip.rs`     | Option tooltips: static text, build-derived text (Low/Full Life, boss skills), the invalid warning. |
| `sources.rs`     | `GetConditionSources`: "Already active from" for checks whose conditions the build already has. |
| `compare.rs`     | Stat differences of toggling a check, picking a list entry or flipping a custom mod group. The changed config is applied to a copy of the document, which is loaded and calculated. Results are cached per revision. |
| `custom_mods.rs` | Custom modifier groups: text boxes resized with their corner handle (`ResizableEditControl`), lines coloured by whether they parse while the box isn't being edited, stripped of colour codes while Alt is held. |
| `mod_browser.rs` | The "Add Mod" browser (tree node and item mod lines). |
| `sets.rs`        | Config set selection and the Manage popup (new, copy, rename, delete, reorder). |
| `edit.rs`        | Every change goes to `doc.config`, then `build_config_mod_list` and `BuildState::rebuild()`. Also the tab's own undo stack (Ctrl+Z / Ctrl+Y). |

## Skills tab

The live socket groups are the calculation model's (`calc.skills_tab.socket_group_list`),
as in Lua: the MAIN calculation adds and removes generated groups (Default Attack, item and
tree skills, Explode) there. Edits change those groups, run `process_socket_group`, write
every group into the active skill set of the document and call `BuildState::modified()`.
`DocLink` (`pob_engine::doc_sync`) carries the saved values the live groups have no field for (gem
notes, an unset `includeInFullDPS`, unset level or quality) by object identity, and
`sync_spec_to_doc()` writes the groups before every save and reload.

| Module             | Responsibility |
|--------------------|----------------|
| `edit.rs`          | Group and gem changes: add, delete, move, enable, Full DPS, main group, level, quality, count, corruption, gem selection. |
| `sets.rs`          | Skill set selector and the Manage popup. |
| `group_list.rs`    | Socket group list: Ctrl+click, right-click main group, Ctrl+right-click Full DPS, drag reorder, confirmations. |
| `group_detail.rs`  | Displayed group: label, weapon sets, toggles with stat-difference tooltips, gem rows. |
| `gem_select.rs`    | Gem name field (`GemSelectControl`). Typing previews the top match in the slot and arrows the highlighted one (`UpdateGem`); Escape and losing focus restore the slot (`CancelSelection`); F1 opens the gem's wiki page. |
| `gem_dropdown.rs`  | Its open list: DPS marks, `ScrollSelIntoView`, PageUp/PageDown, and the "Selecting this gem" comparison once the hovered row settles (`IsHoverSelectionReady`). |
| `gem_search.rs`    | `PopulateGemList`, `FilterSupport`, `BuildList`, `SortGemList`. |
| `gem_sort.rs`      | Sort cache: supports that apply, and DPS per candidate from a `MiscCalculator`, spread over frames. |
| `gem_tooltip.rs`   | `GemTooltip.AddGemTooltip` (with the passive tree's level 1-20 ranges) and the 20% quality tooltip. |
| `group_tooltip.rs` | `AddSocketGroupTooltip`. |
| `clipboard.rs`     | Ctrl+C / Ctrl+V of groups in the Lua text format. |
| `main_skill.rs`    | Side bar stat set, stage, mine and minion selectors (with "<No spectres in build>"), "Manage Spectres/Beasts...". |
| `context.rs`       | Shared lookups, `EnsureSocketGroupDisplaySkills`, and the gem tooltips of item-granted skills. |
| `undo.rs`          | Ctrl+Z / Ctrl+Y over skill sets, the main group and the Calcs tab's socket group. |

## Items tab

`doc.items` stays the source of truth. The tab parses its entries into its own
`pob_items::Item`s (`Model`, reparsed when the section's fingerprint changes), because the
calculation's items are opaque views. Controls queue `Action`s; after the frame they edit
`doc.items` (and the live spec's jewels), entries are regenerated as `ItemsTab:Save` writes
them, sets are normalised to Lua's layout, and `BuildState::rebuild()` recalculates.
Tooltips compare stored items by id so "Removing" and active-flask checks see the same
object Lua does.

| Module            | Responsibility |
|-------------------|----------------|
| `model.rs`        | Parsed items, slot views, `AddItem` (ids, auto-equip), `DeleteItem`, `PopulateSlots`, `SortItemList`, item entries with `ModRange`. |
| `slots.rs`        | Slot list (`orderedSlots`), tree sockets, `IsItemValidForSlot`. |
| `sets.rs`         | Item set edits and the saved set layout. |
| `runes.rs`        | Rune choices for items and character rune slots. |
| `migrate.rs`      | `CopyAnointsAndAugments`. |
| `db.rs`           | Unique and rare template databases, loaded once on a worker thread; the item parse context. |
| `actions.rs`      | Every edit, applied to the document. |
| `tooltip/`        | `AddItemTooltip`: base info, mod lines, requirements, flask/charm effective stats and slot comparisons. |
| `tooltip_ui.rs`   | Drawing tooltips, cached per item, slot and revision. |
| `slots_ui.rs`     | Item set selector, weapon set buttons, slot dropdowns (drop target, "~" planner note, tree socket preview), rune slots, tree selector with "Manage...". |
| `list_ui.rs`      | "All items": loadout filter (top bar loadouts, item sets, `{link}`s), sort, delete, drag reorder, Ctrl+click equip. |
| `db_ui.rs`        | Uniques / rare templates lists and filters; both stacked when the tab is at least 980 px tall. |
| `shared_list.rs`  | "Shared items" (`SharedItemListControl`): the settings' shared items, drag in from the build's lists, out to slots and lists, reorder, delete. |
| `db_sort.rs`      | The unique database's stat sort: the best gain over the slots an item fits, measured a slice per frame. |
| `stat_sort.rs`    | `buildModSortList`, `getSortedModValue`, `GetComparisonSlotNameForItem`: sorting mods by what they add. |
| `build_tooltips.rs` | `BuildTooltips`: the full item tooltip for another build (the Compare tab's items view). |
| `trader.rs`       | The trader window hook: `ItemsHost` (the `TraderHost` over the tab's items) and its events turned into actions. |
| `display.rs`, `display_craft.rs` | The display item: variants, sockets, quality, catalysts, runes (with tooltips), "Buy similar", the "Modifier sorting" of crafted affixes and their tooltips, custom mods, roll sliders. |
| `popups/`         | Confirmations, craft item, edit item text, manage item sets, add modifier (with stat sort, Rune-Influenced and Emotion sources), anoint (`notable_db.rs` of the tree tab), corrupt. |

The columns follow `ItemsTab` (slots, item list over the databases, then the display item
or the craft buttons over the shared list); when the window is taller than wide the item
list and databases go under the slots. Opening or closing the display item scrolls the
tab right or back left.

Ctrl+V creates a display item from the clipboard (Shift+Ctrl+V adds it), Ctrl+C copies the
hovered or selected list item, Ctrl+D toggles stat differences, Ctrl+Z / Ctrl+Y undo item
edits. F1 opens the wiki page of the hovered item, gem or passive node.

## Import/Export tab

| Module                    | Responsibility |
|---------------------------|----------------|
| `mod.rs`                  | Build sharing: generate and import codes and links ("Import to this build", "to a new build", "as comparison"), and "Export Support", which makes every calculation keep the party exports (`buffExports`) that the save writes as `ExportedBuffs`. |
| `api.rs`                  | OAuth login and the character endpoints, paced by one app-wide `pob_trade::RateLimiter` (`DownloadWithRateLimit`). Requests go through a `pob_trade::transport::Transport`, and the login wait takes its timeout (`LOGIN_TIMEOUT`, 60 s), so tests drive both. |
| `character_ui.rs`, `character/` | Character import; `jewel_data.rs` keeps the cluster jewel layouts of the passives for the spec. The JSON to document conversion (items, skills, jewel data) is `pob_engine::import`, which `pob import-json` shares (`loadBuildFromJSON`). |
| `planner_ui.rs`, `planner/` | Export to the in-game build planner, one loadout or all of them (`loadouts.rs`, over `pob_build::loadouts`). |

## Trader window

`tabs/trade/` is the window `TradeQuery:PriceItem` opens. The searches themselves live in
the `pob-trade` crate: the weighted query generator, the rate-limited trade API requests,
currency rates and result evaluation. The generator uses a `MiscCalculator`, which is not
`Send`, so it runs on the UI thread a slice per frame (`GeneratorJob::step`). The requests
block, so a worker thread (`worker.rs`) runs them one at a time and the window polls its
replies.

The generator's mod table (`QueryMods`) is read from `<user path>/Data/` when
`pob_trade::init_mods` wrote it there, else from the shipped `data/`. When neither has one,
a search first queues `Job::InitMods`. That job downloads the trade site's stats, rebuilds
the table (`TradeQueryGenerator:InitMods`) and writes both files to the user folder, and
the search starts when the reply arrives.

The items tab owns the `TraderWindow` (`tabs/items/trader.rs`). "Trade for these items"
queues `Action::OpenTrader`, and every frame the window is drawn with an `ItemsHost`, the
`TraderHost` over the tab's parsed items: `is_item_valid_for_slot`,
`copy_anoints_and_augments`, `remove_augments` and `item_tooltip` (the full item tooltip of
a listing, compared with the searched slot). Its events become item actions:

- `SetActiveItemSet` switches the set;
- `Import` creates the display item, adds it and equips it in the row's slot when valid;
- `Login` starts the import tab's OAuth login and saves the token through the settings
  queue;
- `Logout` clears the token the same way.

The window writes `doc.items.trade_search_weights` itself when
the weights popup is saved, and reads the login token from the settings' `Accounts`
element.

| Module        | Responsibility |
|---------------|----------------|
| `mod.rs`      | `TraderWindow`, `TraderEvent`: header controls (item set, realm, league, login, trade type, fetch pages, sort, weights), footer (total price, notice). |
| `rows.rs`     | The rows: shown slots and their jewel sockets, allocated tree sockets, Megalomaniac / Heart of the Well / Against the Darkness; per-row search state. |
| `row_ui.rs`   | A row: Find best, trade URL, Price Item; or the sorted listings, Import Item and the whisper / purchase search button. |
| `options.rs`  | Query Options popup: corrupted, mirrored, rune and anoint behaviour, jewel slot and type, max price and level, sockets, required and blocked stats. |
| `weights.rs`  | Stat Weight Multipliers popup and the saved weights. |
| `replies.rs`  | Stepping the generator, turning its query into a URL or a search, and the worker's replies. |
| `results.rs`  | Filtering, augment and anoint handling, evaluation and sorting of fetched listings. |
| `worker.rs`   | The request thread: leagues, currency rates, login check, weighted and URL searches, mod table rebuild. |
| `host.rs`     | `TraderHost`. |

## Tests

`cargo test -p pob-app` runs:

- **Lua oracle tests** (`pob-oracle`):
  - `formatNumSep` across separator settings;
  - the side bar rows, warnings and breakdown keys against `build.controls.statBox.list`
    for generated builds (spell, attack, minions);
  - the side bar breakdown popup of every stat line against `SetDisplayStat` for the same
    builds (`tabs/calcs/breakdown/sidebar/tests.rs`), and the `TestBuildDisplayStats` specs;
  - the scroll bar's arrow, track and knob clicks against `ScrollBarControl`;
  - `string:matchOrPattern`;
  - node power (single stat and offence/defence, including notables and a keystone) and
    the queued path calculations and the power report rows against `CalcsTab:PowerBuilder`,
    `PathPowerBuilder` and `BuildPowerReportList`;
  - the Compare tab's summary rows against `CompareTab:DrawStatList` for pairs of
    generated builds, and its main skill labels (including `explodeSource` ones) against
    `cmpMainSkill.list`;
  - the loadouts list, the initial selection and each `SetActiveLoadout` against
    `SyncLoadouts` for a build with sets linked by name and by `{n}`.
  - item tooltips and item set edits against `ItemsTab`; deleting a jewel socketed in a
    non-active tree, `ValidateWeaponSlots`, crafting a base with a variant list, the shared
    list's `ReceiveDrag` and the affix tier tooltip lines (`tabs/items/port_tests.rs`);
    the `TestItemsTab` specs (`tabs/items/spec_items_tab.rs`, `spec_augments.rs`,
    `spec_character_runes.rs`), the `TestItemListControl` and `TestItemDBControl` ones
    (`tabs/items/spec_item_lists.rs`), and the trade ones (`tabs/trade/spec_tests.rs`,
    `pob-trade/tests/spec_trade_helpers.rs`);
  - the anoint notable list, the corruption enchant lists (by name and by stat) and the
    unique database stat sort (`tabs/items/sort_tests.rs`);
  - socket group weapon-set reconciliation against `ReconcileSocketGroupWeaponSets`;
  - the Config tab's "Already active from" sources against `GetConditionSources` tooltips
    (`tabs/config/spec_tests.rs`, with the `TestConfigTab` and `TestCustomModControl` specs;
    `tabs/skills/spec_tests.rs` holds the `TestSkillsTab` and `TestGemSelectControl` ones);
  - the spectre and beast library lists, searches, sorts and stats panel against
    `OpenSpectreLibrary`;
  - the party exports of a generated aura, curse, warcry and banner build against the
    `ExportedBuffs` Lua saves (collected in `pob_calc`'s `perform/exports.rs`, formatted by
    `pob_engine::party::export`);
  - the Options popup: the same control changes, then Save or Cancel, against the `<Misc>`
    element Lua's `SaveSettings` writes;
  - the About popup's help rows (with and without dev lines), changelog rows, version
    positions and the section each key opens, against `OpenAboutPopup`;
  - Manage Loadouts' drag reorder against `ReorderLoadout` (tree order and active sets),
    and the `TestLoadouts` specs (`build/loadouts/spec_tests.rs`);
  - right-clicking a tree jewel socket: `ItemsTab::focus_socket` against each socket slot's
    `IsEnabled()` and `slotName`, with and without fitting jewels.
- **Ported busted specs** without an oracle: `TestPoEAPIAuth` over a fake transport
  (`tabs/import/api.rs`), `TestBuildExportPoE2` (`tabs/import/planner_ui/tests.rs`,
  `planner/mod.rs`), `TestCompareBuySimilar` (`tabs/compare/buy_similar.rs`),
  `TestCalcSectionOverlay` (`tabs/calcs/overlay.rs`) and `TestImportReimport`
  (`tabs/import/character/tests.rs`).
- **Plain unit tests:**
  - Settings parse, compose and file round trips;
  - the update check over a fixture transport: release choice, failures, toasts;
  - build list scanning, filtering and sorting;
  - natural sort.
- **A headless egui test** that drives the Tree tab with synthetic pointer events: hover
  sets the hovered node and its tooltip has stat differences, a click allocates the node, a
  second click deallocates it, and undo restores it.

`pob --smoke-test [--build <file>] [--user-path <dir>] [--screenshot <png>] [--settle <secs>] [--update-fixture <releases.json>]`
starts the real window and renders for `settle` seconds (default 8). It can save a
screenshot, then exits. Use a release build for meaningful timings. Debug builds decode the
tree textures slowly.
