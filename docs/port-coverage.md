# Port coverage: Lua to Rust

A map of the Lua application in `src/` against the Rust port in `crates/*`, as of 2026-12-10 (branch `rust-port`).
Every function in every `.lua` file under `src/` is listed, except data-only modules: `src/Data/**` and
`src/TreeData/**` are summarised in one table (which JSON each becomes and what loads it), and `src/Export/spec.lua`
(the dat schema) and `src/Export/Uniques/*.lua` (unique item text) are not broken down by function. The busted specs
under `spec/` are mapped to Rust tests at the end.

Each row was found by grepping the crates for the Lua name (ported code cites it in doc comments) and by behaviour
(labels, stat names, tooltip text), then reading the Rust. Besides functions, the tables have rows named
`behaviour: ...` for user-visible behaviours of controls, tabs and popups (tooltips, drag and drop, keyboard
shortcuts, mouse actions), and `calcs.x: <block>` rows for the labelled parts of the large calculation functions.

Statuses:

- **ported**: a Rust counterpart exists with the same behaviour; the third column gives its location.
- **not ported**: intentionally absent; the third column gives the reason (dead or commented-out Lua, dev-only, SimpleGraphic
  or Lua runtime plumbing replaced by egui / Rust std, speed-only caches, folded into another Rust function).
- **MISSING**: no Rust counterpart, or the counterpart lacks a user-visible behaviour of the Lua; the third column says what is missing.
- **in progress (main-screen agent)**: being implemented in `crates/pob-app` at the time of writing (Options and About
  popups, update check, drag and drop onto the window, close prompt, error popups, loadout reorder).

Some behaviours recur across files and so appear in several rows (in different sections), such as the cloud-file error
popup (`_SimpleGraphic.def.lua` `GetCloudProvider`, `Main.lua` `main:OpenCloudErrorPopup`, both in `crates/pob-app/src/cloud/`). The
behaviour of the generic Lua controls (dropdown type-to-search, number box `+`/`-` buttons and wheel stepping, clear
buttons, list keys and drag and drop, popup Enter/Escape, sliders, tooltip art and layout) lives once in
`crates/pob-app/src/widgets/` and is used by every tab.

## Summary

### Lua functions and behaviours

| Area | Sections | ported | not ported | MISSING | in progress (main-screen agent) | total |
|---|---|---|---|---|---|---|
| App shell: launch, main screen, build list, build screen | 16 | 330 | 75 | 0 | 0 | 405 |
| Generic UI controls | 20 | 183 | 40 | 0 | 0 | 223 |
| Calculation engine: offence, defence, triggers, perform | 4 | 295 | 3 | 0 | 0 | 298 |
| Calculation engine: setup, active skills, mod stores, mod parser | 14 | 310 | 41 | 0 | 0 | 351 |
| Data model: common helpers, data, items, passive tree, config options, build export | 14 | 298 | 57 | 0 | 0 | 355 |
| Items tab | 9 | 244 | 10 | 0 | 0 | 254 |
| Trade and PoE API | 8 | 197 | 8 | 0 | 0 | 205 |
| Skills and Config tabs | 12 | 268 | 11 | 0 | 0 | 279 |
| Calcs, Import/Export, Party and Notes tabs | 9 | 208 | 40 | 0 | 0 | 248 |
| Tree and Compare tabs | 11 | 312 | 73 | 0 | 0 | 385 |
| Data exporter (src/Export) | 44 | 357 | 84 | 0 | 0 | 441 |
| Data modules (src/Data, src/TreeData) | 1 | 34 | 6 | 0 | 0 | 40 |
| **Total** | 162 | **3036** | **448** | **0** | **0** | **3484** |

### Busted specs

| Spec files | ported | not ported | MISSING | total |
|---|---|---|---|---|
| 57 | 947 | 14 | 0 | 961 |

### MISSING items

#### App shell: launch, main screen, build list, build screen (0)

#### Generic UI controls (0)

#### Calculation engine: offence, defence, triggers, perform (0)

#### Calculation engine: setup, active skills, mod stores, mod parser (0)

#### Data model: common helpers, data, items, passive tree, config options, build export (0)

#### Items tab (0)

#### Trade and PoE API (0)

#### Skills and Config tabs (0)

#### Calcs, Import/Export, Party and Notes tabs (0)

#### Tree and Compare tabs (0)

#### Data exporter (src/Export) (0)

#### Data modules (src/Data, src/TreeData) (0)

#### Busted specs (spec/) (0)

### In progress (main-screen agent)

None: every row the main-screen agent had in progress is now ported or not ported.

## App shell: launch, main screen, build list, build screen

### src/Launch.lua

Rust counterpart: `crates/pob-app/src/main.rs` (eframe start-up) and `crates/pob-app/src/app.rs` (`PobApp`, the `eframe::App`). The SimpleGraphic callback object (`launch`) is replaced by eframe's `App` trait; sub-scripts are replaced by worker threads.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `launch` main chunk (SetWindowTitle, `vid_mode` / `vid_resizable`, SetMainObject, jit/GC tuning) | ported | `crates/pob-app/src/main.rs` `main` (`ViewportBuilder::with_title` / `with_inner_size` / `with_min_inner_size`); jit/GC options are LuaJIT-only |
| `launch:OnInit: first.run immediate update` | not ported | the release zip is a complete release folder, so there is no bootstrap install to finish on first launch; later releases arrive through the normal update check (`crates/pob-app/src/app/updates.rs`) |
| `launch:OnInit: manifest.xml version / branch / platform` | ported | the release folder's `manifest.xml` (`crates/pob-update/src/manifest.rs` `Manifest`: version, platform, file sha1s), written by `cargo xtask dist` and read by `crates/pob-app/src/update/mod.rs` `Install::current`; the version shown is `crates/pob-app/src/main_bar.rs` `APP_VERSION`, the crate version the manifest records; the branch is the beta-test setting |
| `launch:OnInit: devMode detection` | ported | `pob_data::paths::is_dev_checkout` (the repository fallback): no update checks, Ctrl+U ignored, staging untouched (`crates/pob-app/src/app/updates.rs`) and no "Check for Update" button (`crates/pob-app/src/update/checker.rs` `UpdateChecker::button`) |
| `launch:OnInit: installed.cfg / standalone detection` | ported | `crates/pob-app/src/paths.rs` `UserPaths::resolve`, `is_standalone` (program folder with `data/` and no `installed.cfg`); a repository checkout keeps Documents |
| `launch:OnInit: RenderInit, load Main, PCall(main.Init)` | ported | `crates/pob-app/src/main.rs` `main` (`eframe::run_native`, wgpu renderer) and `crates/pob-app/src/app.rs` `PobApp::new` |
| `launch:OnInit: background CheckForUpdate` | ported | `crates/pob-app/src/app/updates.rs` `PobApp::poll_updates` -> `check_for_update(ctx, true)`; skipped in dev checkouts and smoke tests as Lua's dev mode does |
| `launch:CanExit` | ported | `crates/pob-app/src/app.rs` `PobApp::close_request` (`CancelClose` while the build asks to save; not while an error prompt is up) |
| `launch:OnExit` | ported | `crates/pob-app/src/app.rs` `PobApp::on_exit` (saves settings, as `main:Shutdown`) |
| `launch:OnFrame` | ported | `crates/pob-app/src/app.rs` `PobApp::ui` (screen frame, error modal) |
| `launch:OnFrame: 12-hour update recheck` | ported | `crates/pob-app/src/update/checker.rs` `RECHECK_AFTER`, `UpdateChecker::due`, polled by `crates/pob-app/src/app/updates.rs` `PobApp::poll_updates` |
| `launch:OnFrame: doRestart overlay + Restart()` | not ported | the dev-mode F5 restart is dev-only; the error prompt's F5 relaunches with `crates/pob-app/src/crash.rs` `restart`, and applying an update closes the window while the helper restarts the app (`crates/pob-update/src/helper.rs` `run_helper`), so no overlay is drawn |
| `launch:OnKeyDown: F5 restart (dev mode)` | not ported | dev-only |
| `launch:OnKeyDown: F6 garbage collect (dev mode)` | not ported | dev-only, Lua GC |
| `launch:OnKeyDown: PAUSE profiler (dev mode)` | not ported | dev-only |
| `launch:OnKeyDown: Ctrl+U check for update` | ported | `crates/pob-app/src/app/updates.rs` `PobApp::poll_updates` (Ctrl+U -> `check_for_update(ctx, false)`, ignored in dev mode) |
| `launch:OnKeyDown: Ctrl+PrintScreen screenshot` | ported | `crates/pob-app/src/app/screenshot.rs` `Screenshots::poll` (`<user path>/Screenshots/*.png` and a toast) |
| `launch:OnKeyDown: prompt keys / forward to main` | ported | egui input routing; prompt keys belong to the error prompt (in progress) |
| `launch:OnKeyUp` | not ported | Lua runtime plumbing (egui delivers input to widgets) |
| `launch:OnChar` | not ported | Lua runtime plumbing (egui text input) |
| `launch:OnSubCall` | not ported | sub-script plumbing; its `UpdateProgress` use is the worker's progress callback (`crates/pob-app/src/update/checker.rs` `UpdateChecker::start`) |
| `launch:OnSubError` | not ported | sub-script plumbing replaced by worker threads (`crates/pob-app/src/tabs/import/task.rs` `Task`, `crates/pob-app/src/tabs/trade/worker.rs`) that return `Result`s |
| `launch:OnSubFinished` | not ported | sub-script plumbing replaced by worker threads (`crates/pob-app/src/tabs/import/task.rs` `Task::spawn`) |
| `launch:RegisterSubScript` | not ported | sub-script plumbing replaced by `crates/pob-app/src/tabs/import/task.rs` `Task::spawn` |
| `launch:DownloadPage` | ported | `reqwest` blocking clients on worker threads: `crates/pob-app/src/tabs/import/sites.rs`, `crates/pob-app/src/tabs/import/api.rs` `get_once` / `request_tokens`, `crates/pob-trade/src/transport.rs`; the proxy / IP-protocol options are under the Main.lua settings rows (in progress) |
| `launch:ApplyUpdate` | ported | `crates/pob-app/src/app/updates.rs` `PobApp::apply_update` / `launch_update` (`CanExit("UPDATE")` through `ExitMode::Update`, then `pob_update::spawn_helper` and the window closes); the helper (`pob --apply-update`, `crates/pob-update/src/helper.rs` `run_helper`) waits for the app to exit, applies and restarts it: Lua's "basic" mode, the only one a native executable has |
| `launch:CheckForUpdate` | ported | `crates/pob-app/src/update/checker.rs` `UpdateChecker::start_http` / `crates/pob-app/src/update/mod.rs` `check` (GitHub releases, prereleases with the beta-test setting, then `pob_update::stage`; proxy and IP protocol from the connection settings) |
| `launch:ShowPrompt` | ported | `crates/pob-app/src/crash.rs` `ErrorPrompt::show` |
| `launch:ShowErrMsg` | ported | `crates/pob-app/src/crash.rs` `install_hook`, `run` (a panic in a frame opens `ErrorPrompt`); calculation panics are still caught by `crates/pob-app/src/build/state.rs` `guarded` |
| `launch:RunPromptFunc` | ported | `crates/pob-app/src/crash.rs` `ErrorPrompt::show` (Ctrl+C copies, F4 returns to the build list, F5 restarts via `restart`) |
| `launch:DrawPopup` | ported | `crates/pob-app/src/crash.rs` `ErrorPrompt::show` |

### src/LaunchInstall.lua

Rust counterpart: none; the Lua file is the installer bootstrap that downloads the script files.

| Lua function | Status | Rust location / reason |
|---|---|---|
| main chunk (read manifest, download UpdateCheck/UpdateApply/Launch, Restart) | not ported | installer bootstrap for the Lua script distribution; the Rust release zip is a complete release folder, updated in place by `crates/pob-update` |

### src/LaunchServer.lua

Rust counterpart: `crates/pob-app/src/tabs/import/api.rs` (local OAuth callback server, used by `login`) and `crates/pob-app/src/tabs/import/character_ui.rs` `start_login`. `pob-cli` has no server or OAuth commands; the only "server API" LaunchServer offers is the one-shot OAuth redirect (`GET /?code=&state=` or `?error=&error_description=`), and the GUI covers it.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `bindSocket` (ports 49082-49084 on localhost, IPv4, no reuseaddr) | ported | `crates/pob-app/src/tabs/import/api.rs` `bind_callback_server` |
| main chunk: redirect URI appended to the authorize URL | ported | `crates/pob-app/src/tabs/import/api.rs` `Pkce::authorize_url` |
| main chunk: `Copy(url)` + `OpenURL(url)` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `start_login` (`copy_text` + `open_url`) |
| `handleConnection` | ported | `crates/pob-app/src/tabs/import/api.rs` `handle_connection` + `parse_request_line` (non-GET retried, query decoded, success / failure page; the page is a plainer HTML version of the Lua card) |
| main chunk: 60 s accept loop with retries | ported | `crates/pob-app/src/tabs/import/api.rs` `wait_for_callback` (same timeout message) |
| main chunk: return code, errMsg, state, port | ported | `crates/pob-app/src/tabs/import/api.rs` `login` (state check, token exchange) |

### src/UpdateCheck.lua

Rust counterpart: `crates/pob-update` (`manifest.rs`, `diff.rs`, `fetch.rs`, `stage.rs`), driven by `crates/pob-app/src/update/` (`mod.rs` `check`, `release.rs`), which finds the release through GitHub's releases list. The release ships one zip instead of one download per file (release assets can't hold the folder layout); only the changed files are extracted and replaced.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `downloadFileText` | ported | `crates/pob-update/src/fetch.rs` `get_text` (5 tries), over `crates/pob-app/src/update/http.rs` `HttpFetch` (proxy and IP protocol) |
| `downloadFile` | ported | `crates/pob-update/src/fetch.rs` `download` (5 tries, each starting the file over) |
| main chunk: local manifest parse | ported | `crates/pob-update/src/manifest.rs` `Manifest::load` / `parse`, read by `crates/pob-app/src/update/mod.rs` `Install::current`; without one the release page is offered |
| main chunk: remote manifest download / parse | ported | `crates/pob-app/src/update/release.rs` `newest_update` (the releases list picks the release) and `crates/pob-update/src/stage.rs` `stage` (its `manifest-<platform>.xml`, "Couldn't download version manifest", "Invalid remote manifest") |
| main chunk: update/delete lists (sha1 integrity) | ported | `crates/pob-update/src/diff.rs` `diff` (manifest sha1s, plus the on-disk check that re-downloads missing or changed files) |
| main chunk: changelog download | ported | `crates/pob-app/src/update/release.rs` (release notes), shown by `crates/pob-app/src/update/popup.rs` `UpdatePopup`; the new `changelog.txt` arrives with the staged files |
| main chunk: file downloads + zip extraction + UpdateProgress | ported | `crates/pob-update/src/stage.rs` `extract_changed` (the release zip, size and sha256 checked; only changed files extracted, each sha1 checked, a mismatch aborts with "One or more files couldn't be downloaded"; "Downloading n/N" on the button) |
| main chunk: opFile / opFileRuntime, return "basic"/"normal" | ported | `crates/pob-update/src/stage.rs` `Plan` (`Update/plan.json` with the files to replace and delete, plus the new `manifest.xml`); one mode, applied after the app exits |

### src/UpdateApply.lua

Rust counterpart: `crates/pob-update/src/apply.rs` and `helper.rs`, run as `pob --apply-update` (`crates/pob-app/src/main.rs`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `applyUpdate` | ported | `crates/pob-update/src/apply.rs` `apply` (moves the staged files in, deletes the dropped ones, writes the new manifest; files held open are retried; a failure puts the old files back and is shown on the next start) |

### src/HeadlessWrapper.lua

Rust counterpart: `crates/pob-engine` (`load_build`, `init_env`: the headless `build` object) and `crates/pob-cli` (`calc`, `to-code`, `to-xml`). `pob-oracle` runs this wrapper itself for parity tests, which is not a port.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `GetVirtualScreenSize` (1920x1080 stub) | not ported | headless stub for UI code; Rust has no headless UI |
| `runCallback` | not ported | Lua runtime plumbing |
| `require` override (skip lcurl) | not ported | Lua runtime plumbing |
| main chunk: OnInit/OnFrame, CI flag, startup error print | ported | `crates/pob-cli/src/main.rs` `main` (errors to stderr, exit code) |
| main chunk: `build = main.modes["BUILD"]` | ported | `crates/pob-engine/src/lib.rs` `load_build` (returns the `CalcBuild`) |
| `newBuild` | ported | `crates/pob-build/src/document.rs` `BuildDocument::new` + `pob_engine::load_build` |
| `loadBuildFromXML` | ported | `crates/pob-engine/src/lib.rs` `load_build`; CLI: `crates/pob-cli/src/input.rs` `load` (XML, build code or stdin) |
| `loadBuildFromJSON` | ported | `crates/pob-engine/src/import/headless.rs` `load_build_from_json` (items, skills, passives, jewel data and quest rewards through the same `pob_engine::import` code the import tab uses); `pob-cli` reads a character JSON from a file or stdin (`crates/pob-cli/src/input.rs` `parse`). Tests: `crates/pob-cli/tests/oracle_parity.rs` `character_json_matches_lua_load_build_from_json`, `crates/pob-cli/src/input.rs` `imports_character_json` |

### src/_SimpleGraphic.def.lua

Rust counterpart: the host API is replaced by eframe/egui (window, input, drawing, text), `std` (files, time, threads), `flate2` (Inflate/Deflate), `dirs` (user folder) and `reqwest`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SetCallback` | not ported | never called in `src/` (HeadlessWrapper plumbing) |
| `GetCallback` | not ported | never called in `src/` |
| `SetMainObject` | not ported | Lua runtime plumbing; replaced by `crates/pob-app/src/app.rs` `PobApp` (`eframe::App`) |
| `NewImageHandle` | ported | egui textures: `crates/pob-app/src/tabs/tree/assets.rs` `TextureCache` (`decode_png`, `decode_dds_layer`), `image` crate PNG loading in `tabs/calcs/breakdown/view.rs` `guide_textures` |
| `imageHandleClass:Load` | ported | `crates/pob-app/src/tabs/tree/assets.rs` `decode_worker` / `decode_png` |
| `artHandleClass:Size` | not ported | never called in `src/` |
| `imageHandleClass:LoadArtRectangle` | not ported | never called in `src/` |
| `imageHandleClass:LoadArtArcBand` | not ported | never called in `src/` |
| `imageHandleClass:Unload` | not ported | never called in `src/` |
| `imageHandleClass:IsValid` | not ported | never called in `src/` |
| `imageHandleClass:IsLoading` | not ported | never called in `src/` |
| `imageHandleClass:SetLoadingPriority` | not ported | never called in `src/` (texture cache orders loads itself) |
| `imageHandleClass:ImageSize` | ported | `egui::TextureHandle::size` / decoded `ColorImage` sizes in `crates/pob-app/src/tabs/tree/assets.rs` |
| `NewArtHandle` | not ported | never called in `src/` |
| `Texture.new` | ported | `crates/pob-export/src/dds/texture.rs` `Texture` (only `src/Export` uses it) |
| `texHandleClass:Allocate` | not ported | never called in `src/` |
| `texHandleClass:Load` | ported | `crates/pob-export/src/dds/texture.rs` `Texture::load` (`.dds` / `.dds.zst`) |
| `texHandleClass:Save` | ported | `crates/pob-export/src/dds/texture.rs` `Texture::save` (gli-style DX10 header, zstd for `.zst`) |
| `texHandleClass:Info` | ported | `crates/pob-export/src/dds/mod.rs` `info` (DDS header: size and format) |
| `texHandleClass:IsValid` | not ported | never called in `src/` |
| `texHandleClass:StackTextures` | ported | `crates/pob-export/src/dds/texture.rs` `Texture::stack` |
| `GetScreenSize` | not ported | used only by `GetVirtualScreenSize`; egui gives the available rect (`ui.available_rect_before_wrap`, `ctx.content_rect`) |
| `GetScreenScale` | not ported | egui applies `pixels_per_point` itself |
| `SetClearColor` | not ported | never called in `src/` |
| `SetDrawLayer` | ported | egui layer order / `crates/pob-app/src/tabs/tree/draw.rs` `layer` (the SimpleGraphic layer model for the tree) |
| `GetDrawLayer` | not ported | only in commented-out code (`Tooltip.lua`) |
| `SetViewport` | ported | egui clip rects (`Painter::with_clip_rect`, `ScrollArea`) |
| `SetBlendMode` | not ported | never called in `src/` |
| `SetDrawColor` (rgb and escape-string forms) | ported | egui `Color32` tints; `^` colour codes via `crates/pob-app/src/format/` (`colored_job`, `color_code`) |
| `GetDrawColor` | not ported | egui painting is stateless (no current colour to save/restore) |
| `SetDPIScaleOverridePercent` | ported | `crates/pob-app/src/app.rs` `PobApp::apply_dpi` (`set_zoom_factor`; 0 keeps the system scale) |
| `GetDPIScaleOverridePercent` | ported | `Settings::dpi_scale_override_percent`, read by `crates/pob-app/src/app.rs` `PobApp::apply_dpi` and the Options popup |
| `DrawImage` (plain, tex coords, stack index / mask forms) | ported | egui `Painter::image` / `rect_filled`; tree quads in `crates/pob-app/src/tabs/tree/draw.rs` |
| `DrawImageQuad` (all forms) | ported | `crates/pob-app/src/tabs/tree/draw.rs` (textured quads in an `egui::Mesh`), `render_data.rs` connector quads |
| `DrawString` | ported | egui text (`Label`, `Painter::text`, `LayoutJob` from `crates/pob-app/src/format/`) |
| `DrawStringWidth` | ported | egui font layout (`fonts_mut(..).layout_no_wrap(..).size()`, e.g. `crates/pob-app/src/build/sidebar/mod.rs` `tab_buttons`) |
| `DrawStringCursorIndex` | ported | egui `TextEdit` caret placement and `Label::truncate` |
| `StripEscapes` | ported | `crates/pob-app/src/format/rich.rs` `plain_text`; `crates/pob-app/src/tabs/config/custom_mods.rs` |
| `GetAsyncCount` | not ported | never called in `src/` |
| `RenderInit` | ported | `crates/pob-app/src/main.rs` (`eframe` with the wgpu backend; DPI awareness is built in) |
| `fileSearchHandleClass:NextFile` | ported | `std::fs::read_dir` iteration in `crates/pob-app/src/build_list/scan.rs` `scan_dir` |
| `fileSearchHandleClass:GetFileName` | ported | `DirEntry::file_name` in `crates/pob-app/src/build_list/scan.rs` `scan_dir` |
| `fileSearchHandleClass:GetFileSize` | not ported | never called in `src/` |
| `fileSearchHandleClass:GetFileModifiedTime` | ported | `Metadata::modified` in `crates/pob-app/src/build_list/scan.rs` `scan_dir` |
| `NewFileSearch` | ported | `std::fs::read_dir` (`crates/pob-app/src/build_list/scan.rs`, `crates/pob-app/src/build/save_as.rs` `folders`) |
| `GetCloudProvider` | ported | `crates/pob-app/src/cloud/provider.rs` `cloud_provider` (the Cloud Files API's `CfGetSyncRootInfoByPath`: provider name, version and status; `None` off Windows) and `crates/pob-app/src/cloud/mod.rs` `read_to_string` / `is_cloud_failure` (recall-on-access / offline attributes and the cloud-file error codes). Tests: `crates/pob-app/src/cloud/tests.rs` `placeholder_attributes_are_cloud_failures`, `cloud_file_errors_are_cloud_failures`, `ordinary_read_failures_keep_their_error`, `files_outside_a_sync_root_have_no_provider` |
| `SetWindowTitle` | ported | `crates/pob-app/src/app.rs` `PobApp::ui` (`ViewportCommand::Title`); title format gap is under `main:SetWindowTitleSubtext` |
| `GetCursorPos` | ported | egui pointer state (`ctx.input(\|i\| i.pointer.hover_pos())`, `Response::hover_pos`) |
| `SetCursorPos` | not ported | never called in `src/` |
| `ShowCursor` | not ported | never called in `src/` |
| `IsKeyDown` | ported | egui `InputState` (`modifiers`, `key_down`, `consume_key`) |
| `Copy` | ported | `egui::Context::copy_text` (eframe `clipboard` feature), e.g. `crates/pob-app/src/tabs/skills/mod.rs`, `tabs/items/mod.rs` |
| `Paste` | ported | `egui::Event::Paste` (`crates/pob-app/src/tabs/items/mod.rs`, `tabs/skills/mod.rs`) and `TextEdit` paste |
| `Deflate` | ported | `flate2` in `crates/pob-build/src/share.rs` `deflate`, gzip in `crates/pob-trade/src/requests/url.rs` `b64_gzip_encode` |
| `Inflate` | ported | `flate2` in `crates/pob-build/src/share.rs` `inflate` (zlib or gzip), `crates/pob-trade/src/requests/url.rs` `b64_gzip_decode` |
| `GetTime` | ported | `std::time::Instant` / `SystemTime` (e.g. `crates/pob-app/src/tabs/import/api.rs`) |
| `GetScriptPath` | ported | `crates/pob-data/src/paths.rs` (`data_root` / `asset_root`: env override, exe dir, repository) |
| `GetRuntimePath` | ported | `crates/pob-data/src/paths.rs` (exe-dir lookup) |
| `GetUserPath` | ported | `crates/pob-app/src/paths.rs` `UserPaths::resolve` (`dirs::document_dir`) |
| `MakeDir` | ported | `std::fs::create_dir_all` (`crates/pob-app/src/paths.rs` `ensure_dirs`, `build_list/mod.rs` new folder) |
| `RemoveDir` | ported | `std::fs::remove_dir_all` in `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::delete` |
| `SetWorkDir` | not ported | never called in `src/` |
| `GetWorkDir` | not ported | only passed to the update sub-script; the update works from the executable's folder and the user path (`crates/pob-app/src/update/mod.rs` `Install::current`) |
| `LaunchSubScript` | ported | `std::thread` workers: `crates/pob-app/src/tabs/import/task.rs` `Task::spawn`, `crates/pob-app/src/tabs/trade/worker.rs`, `crates/pob-app/src/tabs/items/db.rs` |
| `AbortSubScript` | not ported | never called in `src/` |
| `IsSubScriptRunning` | not ported | never called in `src/` |
| `LoadModule` | not ported | Lua runtime plumbing (Rust modules) |
| `PLoadModule` | not ported | Lua runtime plumbing |
| `PCall` | ported | `crates/pob-app/src/build/state.rs` `guarded` (`catch_unwind` around calculations) |
| `ConPrintf` | not ported | console logging; Rust uses `eprintln!` where needed |
| `ConPrintTable` | not ported | console debugging only |
| `ConExecute` | ported | only sets `vid_mode` / `vid_resizable`: `crates/pob-app/src/main.rs` `ViewportBuilder` size options |
| `ConClear` | not ported | console only (install / first-run messages) |
| `SpawnProcess` | ported | `crates/pob-update/src/helper.rs` `spawn_helper` (a copy of the executable as the update helper) and `relaunch` |
| `OpenURL` | ported | `crates/pob-app/src/links.rs` `open_url` |
| `SetProfiling` | not ported | only in commented-out code (`Build.lua`, `CalcsTab.lua`) |
| `TakeScreenshot` | ported | `crates/pob-app/src/app/screenshot.rs` (`ViewportCommand::Screenshot`) |
| `Restart` | ported | `crates/pob-app/src/crash.rs` `restart` (the error prompt's F5) and `crates/pob-update/src/helper.rs` `run_helper` (after an update); the dev-mode F5 is dev-only |
| `Exit` | ported | `crates/pob-app/src/app.rs` `ViewportCommand::Close` after the save prompt allows it (`allow_close`), and for the error prompt's restart |
| `SetForeground` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::poll` (`ViewportCommand::Focus` when the login completes) |

### src/Modules/Main.lua

Rust counterpart: `crates/pob-app/src/app.rs` (`PobApp`: screen switching, settings load/save, title, error modal), `crates/pob-app/src/settings/` (`Settings.xml`), `crates/pob-app/src/paths.rs`, `crates/pob-app/src/build_list/mod.rs` `modal` (popups). The main bar (Options/About/update/version), the About popup and the update check are being written by the main-screen agent (`crates/pob-app/src/about/`, `crates/pob-app/src/update/`, a `main_bar` module referenced from `about/mod.rs`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `main:Init: modes (LIST / BUILD), popups, shared lists` | ported | `crates/pob-app/src/app.rs` `Screen` enum, `PobApp::new` |
| `main:Init: arg[1] build link download, open imported build in the Tree tab` | ported | `crates/pob-app/src/main.rs` `parse_args` -> `crates/pob-app/src/app/link.rs` `LinkDownload`, polled by `crates/pob-app/src/app.rs` `PobApp::poll_link` |
| `main:Init: default mode "Unnamed build" before LoadSettings` | ported | `crates/pob-app/src/app.rs` `PobApp::restore_mode` (no `<Mode>` opens a new build) |
| `main:Init: user path (GetUserPath + "/Path of Building (PoE2)/")` | ported | `crates/pob-app/src/paths.rs` `UserPaths::resolve`; the dev/standalone script-path case is the Launch.lua installed.cfg row |
| `main:Init: option defaults` | ported | `crates/pob-app/src/settings/mod.rs` `Settings::default` |
| `main:Init: ModCache load / REGENERATE_MOD_CACHE (saveNewModCache)` | not ported | ModCache is a Lua parse cache; `pob-modparser` parses directly; regeneration is dev-only |
| `main:Init: LoadTree(latestTreeVersion)` | ported | `crates/pob-engine/src/tree.rs` `tree` (re-exported as `pob_engine::passive_tree`) |
| `main:Init: loadItemDBs` + `onFrameFuncs.LoadItems` coroutine | ported | `crates/pob-app/src/tabs/items/db.rs` `item_dbs` (`load` on a worker thread) |
| `main:Init: controls.options` | ported | `crates/pob-app/src/main_bar.rs` (Options button) -> `crates/pob-app/src/app/popups.rs` |
| `main:Init: controls.about` | ported | `crates/pob-app/src/main_bar.rs` (About button) -> `crates/pob-app/src/app/popups.rs` |
| `main:Init: controls.applyUpdate (+shown)` | ported | `crates/pob-app/src/main_bar.rs` (`UpdateButton::Ready` while an update is available, in dev mode too) -> `crates/pob-app/src/update/popup.rs` `UpdatePopup` |
| `main:Init: controls.checkUpdate (+shown, label, enabled)` | ported | `crates/pob-app/src/main_bar.rs` with `crates/pob-app/src/update/checker.rs` `UpdateChecker::button` ("Check for Update", or the progress text disabled while a check runs; hidden in dev mode) |
| `main:Init: controls.forkLabel / controls.versionLabel` | ported | `crates/pob-app/src/main_bar.rs` (fork label, `APP_VERSION`) |
| `main:Init: controls.devMode + developer-mode toast` | not ported | dev-only |
| `main:Init: controls.dismissToast (+shown)` | ported | `crates/pob-app/src/main_bar.rs` (Dismiss button on the toast) |
| `main:Init: onFrameFuncs.FirstFrame` | not ported | dev/console only (`printMissingMinionSkills`, startup time) |
| `main:DetectUnicodeSupport` | not ported | detects the PoeCharm `utf8` global; egui text is Unicode |
| `main:SaveModCache` | not ported | dev-only (writes `Data/ModCache.lua`) |
| `main:LoadTree` | ported | `crates/pob-engine/src/tree.rs` `tree`; `crates/pob-tree/src/spec/context.rs` `TreeSource` |
| `main:CanExit` | ported | `crates/pob-app/src/app.rs` `PobApp::close_request` -> `crates/pob-app/src/build/exit.rs` |
| `main:Shutdown` | ported | `crates/pob-app/src/app.rs` `PobApp::on_exit` (`save_settings`) |
| `main:OnFrame: mode switch (newMode, CallMode Init/Shutdown)` | ported | `crates/pob-app/src/app.rs` `PobApp::ui` (`ListAction` / `BuildAction` switch `Screen`) |
| `main:OnFrame: portraitMode` | not ported | flag only read by CalcsTab/ItemsTab layouts (covered by those tabs' audits) |
| `main:OnFrame: popups[1] input, dimmed background, draw` | ported | `crates/pob-app/src/widgets/popup.rs` `modal` / `modal_with_id` (`egui::Modal`: dims and blocks the screen; only the top dialog gets Enter/Escape) |
| `main:OnFrame: update toasts` | ported | `crates/pob-app/src/main_bar.rs` `push_toast` and the toast area; update outcomes from `crates/pob-app/src/update/checker.rs` `UpdateChecker::poll` ("An update has been downloaded and is ready to be applied", "No update available", "Update check failed!") |
| `main:OnFrame: main bar background + DrawControls` | ported | `crates/pob-app/src/main_bar.rs` |
| `main:OnFrame: showDragText` | ported | `crates/pob-app/src/widgets/list.rs` `drag_text` / `paint_drag_text` (painted over everything at the end of the frame, `crates/pob-app/src/app.rs`) |
| `main:OnFrame: F1 opens help for the current tab` | ported | `crates/pob-app/src/app.rs` `PobApp::help_key` (About popup at the open tab's help section; a wiki lookup takes F1 first) |
| `main:OnKeyDown` | not ported | Lua input queue plumbing (egui input) |
| `main:OnKeyUp` | not ported | Lua input queue plumbing |
| `main:OnChar` | not ported | Lua input queue plumbing |
| `main:SetMode` | ported | `crates/pob-app/src/app.rs` (`Screen` assignment in `open_build`, `new_build`, `PobApp::ui`) |
| `main:CallMode` | ported | `crates/pob-app/src/app.rs` `PobApp::ui` (match on `Screen`) |
| `main:LoadSettings` | ported | `crates/pob-app/src/settings/mod.rs` `Settings::load` / `parse` / `load_misc` |
| `main:LoadSettings / SaveSettings: errorReadingSettings guard` | ported | `crates/pob-app/src/settings/mod.rs` `Settings::load` -> `LoadError`; `crates/pob-app/src/app.rs` `PobApp::save_settings` stops saving after an unreadable file |
| `setting: Mode (mode + Arg number/string/boolean)` | ported | `crates/pob-app/src/settings/mod.rs` `load_mode` / `save_mode`, `crates/pob-app/src/app.rs` `restore_mode` / `current_mode` |
| `setting: Accounts lastToken / lastRefreshToken / tokenExpiry` | ported | `crates/pob-app/src/settings/accounts.rs` `api_tokens` / `set_api_tokens` |
| `setting: Accounts lastAccountName / lastRealm / Account sessionID` | not ported | written back unchanged (`other_sections`); PoE2 import uses OAuth with a single realm, no account name or session ID |
| `setting: SharedItems (Item, ItemSet)` | ported | `crates/pob-app/src/settings/shared.rs` `SharedItems` |
| `setting: Misc buildSortMode` | ported | `crates/pob-app/src/settings/mod.rs` `build_sort_mode` (build list, Compare import) |
| `setting: Misc buildPath` | ported | `crates/pob-app/src/paths.rs` `UserPaths::build_path` |
| `setting: Misc nodePowerTheme` | ported | `node_power_theme`, read in `crates/pob-app/src/tabs/tree/mod.rs` |
| `setting: Misc colorPositive / colorNegative / colorHighlight` | ported | `crates/pob-app/src/options/mod.rs` `apply_color_codes` (at start-up and on Save) |
| `setting: Misc showThousandsSeparators (+ legacy showThousandsCalcs / showThousandsSidebar), thousandsSeparator, decimalSeparator` | ported | `crates/pob-app/src/settings/mod.rs` `number_format` (`NumberFormat`) |
| `setting: Misc showTitlebarName` | ported | `crates/pob-app/src/app.rs` `PobApp::title` |
| `setting: Misc betaTest` | ported | `Settings::beta_test`, passed by `crates/pob-app/src/app/updates.rs` `check_for_update` as the prerelease switch |
| `setting: Misc edgeSearchHighlight` | ported | read in `crates/pob-app/src/tabs/tree/paint.rs` |
| `setting: Misc defaultGemQuality / defaultItemQuality / defaultItemAffixQuality` | ported | read in `tabs/skills/*`, `tabs/items/db.rs`, `tabs/items/display*.rs` |
| `setting: Misc defaultCharLevel` | ported | `crates/pob-app/src/build/state.rs` `BuildState::new_build` (Auto mode at level 1) |
| `setting: Misc lastExportWebsite` | ported | `crates/pob-app/src/settings/changes.rs` `SettingsChange::LastExportWebsite`, `Settings::last_export_website`; used by `crates/pob-app/src/tabs/import/mod.rs` |
| `setting: Misc showWarnings / slotOnlyTooltips / migrateAugments / notSupportedModTooltips / showFlavourText / showAnimations / showAllItemAffixes` | ported | typed in `Settings`, read by `build/sidebar/mod.rs`, `tabs/items/*`, `tabs/skills/*`, `tabs/tree/paint.rs` |
| `setting: Misc invertSliderScrollDirection / disableScrollControlInteraction` | ported | `crates/pob-app/src/app.rs` `PobApp::publish_widget_prefs` -> `widgets::Prefs`, read by the slider and scroll widgets |
| `setting: Misc dpiScaleOverridePercent` | ported | `crates/pob-app/src/app.rs` `PobApp::apply_dpi` |
| `setting: Misc connectionProtocol / proxyURL` | ported | `crates/pob-app/src/app/updates.rs` `check_for_update` (update check and downloads) and `crates/pob-app/src/tabs/import/sites.rs` `use_connection_settings` (build sites) |
| `setting: Misc disableDevAutoSave` | not ported | dev-only |
| `main:LoadSharedItems` | ported | `crates/pob-app/src/settings/shared.rs` `SharedItems::load` |
| `main:SaveSettings` | ported | `crates/pob-app/src/settings/mod.rs` `Settings::save` / `compose`; `crates/pob-app/src/app.rs` `save_settings`, `apply_settings_changes` |
| `main:OpenPathPopup` | ported | `crates/pob-app/src/app/path_popup.rs` `PathPopup::show`, opened by `crates/pob-app/src/app.rs` when `paths::UserPaths::resolve` finds no usable folder |
| `main:ChangeUserPath` | ported | `crates/pob-app/src/paths.rs` `UserPaths::ensure_dirs` + `Settings::load` in `PobApp::new` |
| `main:OpenOptionsPopup` (+ `nextRow`, `drawSectionHeader`, all option control callbacks, Save / Cancel, `scrollBarFunc`, `controlIsInsideScrollClip`, `popup.DrawControls`, `popup.GetMouseOverControl`) | ported | `crates/pob-app/src/options/` (`ui.rs` controls and `section_header`, `mod.rs` Save / Cancel); the body scrolls in an egui `ScrollArea` |
| `main:SetManifestBranch` | ported | the beta-test checkbox (`crates/pob-app/src/options/mod.rs` `Check::BetaTest`) picks prereleases in `crates/pob-app/src/update/mod.rs` |
| `main:OpenUpdatePopup` | ported | `crates/pob-app/src/update/popup.rs` `UpdatePopup` (release notes; "Update" applies a downloaded update, "Download" opens the release page when it can't be applied in place) |
| `main:OpenAboutPopup` | ported | `crates/pob-app/src/about/mod.rs` + `about/text.rs` |
| `main:DrawBackground` | not ported | egui panel fills replace it |
| `main:DrawArrow` | not ported | egui ComboBox / ScrollArea widgets draw their arrows |
| `main:DrawCheckMark` | not ported | egui checkbox |
| `main:WorldToScreen` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` `world_to_screen` |
| `main:RenderCircle` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` `draw_radius` (convex polygon) |
| `main:RenderRing` | not ported | only called from commented-out code in `CalcBreakdownControl.lua` |
| `main:StatColor` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `stat_color`, `crates/pob-app/src/tabs/skills/gem_tooltip.rs` |
| `main:MoveFolder` | ported | `crates/pob-app/src/build_list/transfer.rs` `move_entry` (drop on a folder row or breadcrumb, Ctrl+X / Ctrl+V) |
| `main:CopyFolder` | ported | `crates/pob-app/src/build_list/mod.rs` `copy_dir` (Copy of a folder) |
| `main:OpenPopup` | ported | `crates/pob-app/src/widgets/popup.rs` `modal` (via `crates/pob-app/src/build_list/mod.rs` `modal`) |
| `main:ClosePopup` | ported | popup state set to `None` at each call site |
| `main:OpenMessagePopup` | ported | ad hoc message modals over `crates/pob-app/src/widgets/popup.rs` `modal`: `crates/pob-app/src/app.rs` `error_popup`, `build_list` `Popup::Message`, `build/save_as.rs` `Dialog::Message` |
| `main:OpenConfirmPopup` (+ `placeButton` three-button form) | ported | per call site: `build_list/mod.rs` `Popup::ConfirmDelete`, `build/top_bar.rs` `class_change_popup` (Continue / Connect Path / Cancel), `build/loadouts/manage.rs` delete, `tabs/items/popups/mod.rs` `confirm`, `tabs/skills/group_list.rs` `confirm_popup` |
| `main:OpenNoteEditPopup` (+ `insertMarkup`) | ported | `crates/pob-app/src/widgets/note_edit.rs` `NoteEditor`, `insert_markup` (used by the Skills, Items and Tree tabs) |
| `main:OpenNewFolderPopup` | ported | `crates/pob-app/src/build_list/mod.rs` `Popup::NewFolder` (the Save As dialog lacks it; see Build.lua) |
| `main:OpenCloudErrorPopup` | ported | `crates/pob-app/src/cloud/popup.rs` `CloudErrorPopup` ("Cannot read file" text with the provider name and status, Help (web) and OK), opened by `crates/pob-app/src/app.rs` for build loads, build list scans (`cloud::report`) and `Settings.xml`. Tests: `crates/pob-app/src/cloud/tests.rs` `popup_text_without_a_provider`, `popup_text_names_the_provider_and_status`, `reports_are_taken_once` |
| `main:SetWindowTitleSubtext` | ported | `crates/pob-app/src/app.rs` `PobApp::update_title` with `crates/pob-app/src/build/mod.rs` `BuildScreen::title_subtext` ("<build> (<ascendancy or class>) - Path of Building (PoE2)") |
| `main:WrapString` | not ported | egui wraps text (`Label::wrap`, tooltip widths) |

### src/Modules/BuildList.lua

Rust counterpart: `crates/pob-app/src/build_list/mod.rs` `BuildListScreen` (toolbar, breadcrumb, list, popups) and `build_list/scan.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `listMode:Init` (re-init: reuse index, refresh, select build) | ported | `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::new` (rescans and selects the named build) |
| `listMode:Init: filter text kept for the session (main.filterBuildList)` | ported | `crates/pob-app/src/build_list/mod.rs` `ListSession`, kept by `crates/pob-app/src/app.rs` `PobApp::show_build` / `show_list` |
| `controls.new` | ported | `BuildListScreen::toolbar` "New" (`ListAction::NewBuild`) |
| `controls.newFolder` | ported | `BuildListScreen::toolbar` "New Folder" |
| `controls.open (+enabled)` | ported | `BuildListScreen::toolbar` "Open" |
| `controls.copy (+enabled)` | ported | `BuildListScreen::start_rename(true)` |
| `controls.rename (+enabled)` | ported | `BuildListScreen::start_rename(false)` |
| `controls.delete (+enabled)` | ported | `Popup::ConfirmDelete` |
| `controls.sort` | ported | `BuildListScreen::toolbar` ComboBox over `scan::SORT_MODES` |
| `controls.buildList (+height, width, x)` | ported | `BuildListScreen::list` |
| `controls.searchText (+placeholder)` | ported | `BuildListScreen::ui` (hint "Search (e.g. class:invoker myfilename)") |
| `buildListWidth` / `buildListOffset` | not ported | only differ when the public-builds panel is on (`if false`) |
| `listMode:getPublicBuilds` | not ported | disabled in Lua (`if false`, `showPublicBuilds` commented out) |
| `listMode:Shutdown` | not ported | empty in Lua |
| `listMode:GetArgs` | ported | `crates/pob-app/src/app.rs` `current_mode` (`selected_build_name`, `sub_path`) |
| `listMode:OnFrame: Ctrl+V paste copied/cut build or folder` | ported | `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::paste` + `build_list/transfer.rs` `paste` |
| `listMode:OnFrame: Ctrl+N new build` | ported | `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::shortcuts` -> `ListAction::NewBuild` |
| `listMode:OnFrame: MOUSE4 / MOUSE5 folder back/forward` | ported | `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::shortcuts` -> `build_list/history.rs` `PathHistory::undo` / `redo` |
| `listMode:OnFrame: draw` | ported | `BuildListScreen::ui` |
| `listMode:GetDestName` | ported | `crates/pob-app/src/build_list/transfer.rs` `dest_name` |
| `listMode:BuildList` | ported | `BuildListScreen::rescan` (`scan_folder`) |
| `listMode:FilterBuildList` | ported | `BuildListScreen::list` (`filter_list`) |
| `listMode:SortList` | ported | `BuildListScreen::list` (`sort_list`; selection kept) |

### src/Modules/BuildListHelpers.lua

Rust counterpart: `crates/pob-app/src/build_list/scan.rs` (also used by the Compare tab's "Import from Folder").

| Lua function | Status | Rust location / reason |
|---|---|---|
| `buildSortDropList` | ported | `crates/pob-app/src/build_list/scan.rs` `SORT_MODES` |
| `ReadBuildHeader` | ported | `crates/pob-app/src/build_list/scan.rs` `read_header` (an unreadable cloud placeholder is left out and reported through `cloud::report`, which opens the cloud error popup) |
| `ReadBuild` | ported | `crates/pob-app/src/build_list/scan.rs` `read_build` |
| `MatchEntry` | ported | `crates/pob-app/src/build_list/scan.rs` `matches_terms` |
| `ScanFolder` (+ `scanDir`) | ported | `crates/pob-app/src/build_list/scan.rs` `scan_folder` / `scan_dir` |
| `RefreshBuild` | ported | folded into `BuildListScreen::rescan` (full rescan instead of a single-entry refresh) |
| `FilterList` | ported | `crates/pob-app/src/build_list/scan.rs` `filter_list` |
| `CanMoveToSubPath` | ported | `crates/pob-app/src/build_list/transfer.rs` `can_move_to_sub_path` (tested against the Lua through the oracle) |
| `SortList` | ported | `crates/pob-app/src/build_list/scan.rs` `sort_list` / `less` / `natural_sort_less` |

### src/Modules/Build.lua

Rust counterpart: `crates/pob-app/src/build/` (`mod.rs` `BuildScreen`: shortcuts, saving, popups; `state.rs` `BuildState`; `top_bar.rs`; `sidebar/`; `loadouts/`; `save_as.rs`; `save.rs`; `progress.rs`; `spectre_library/`), `crates/pob-app/src/stats/` (stat list, FormatStat, comparisons), `crates/pob-app/src/tabs/skills/main_skill.rs` (side bar skill selectors), `crates/pob-build` (`BuildDocument`, `BuildInfo`, `Loadouts`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `firstToUpper` | ported | inlined in `crates/pob-app/src/build/spectre_library/mod.rs` `filter_controls` ("Show All Spectres/Beasts") |
| `InsertIfNew` | ported | duplicate check when merging warnings in `crates/pob-app/src/build/mod.rs` `BuildScreen::refresh` |
| `buildMode:Init` (load file or XML, defaults, acts table) | ported | `crates/pob-app/src/build/state.rs` `BuildState::load` / `new_build` / `from_doc`; acts in `crates/pob-app/src/build/progress.rs` `Acts::from_quests` |
| `buildMode:Init: section loading (savers, legacyLoaders, deferred trees, PostLoad, ImportCalcSettings)` | ported | `crates/pob-build/src/document.rs` `BuildDocument::load` (incl. `import_calc_settings`) + `crates/pob-engine/src/lib.rs` `load_build` |
| `buildMode:Init: buildName "~~temp~~" cleanup` | not ported | dev-only (dev auto-save temp file) |
| `controls.back` | ported | `crates/pob-app/src/build/top_bar.rs` ("<< Back") -> `crates/pob-app/src/build/exit.rs` save prompt |
| `controls.save (+enabled)` | ported | `crates/pob-app/src/build/top_bar.rs` `show` (`BuildScreen::save`) |
| `controls.saveAs (+enabled)` | ported | `crates/pob-app/src/build/top_bar.rs` `show` (`SaveAsPopup::new`) |
| `controls.buildName (Draw, width, x, y, tooltip)` | ported | `crates/pob-app/src/build/top_bar.rs` `build_name` |
| `controls.pointDisplay (width, Draw, tooltip)` | ported | `crates/pob-app/src/build/top_bar.rs` `point_display` (text from `progress.rs`) |
| `controls.levelScalingButton` | ported | `crates/pob-app/src/build/top_bar.rs` `level_controls` |
| `controls.characterLevel` (onChange) | ported | `crates/pob-app/src/build/top_bar.rs` `level_controls` (typing a level in Auto mode switches to Manual) |
| `controls.characterLevel.tooltipFunc` | ported | `crates/pob-app/src/build/top_bar.rs` `experience_tooltip` |
| `controls.classDrop` | ported | `crates/pob-app/src/build/top_bar.rs` `class_controls` + `class_change_popup` |
| `controls.ascendDrop` | ported | `crates/pob-app/src/build/top_bar.rs` `class_controls` |
| `controls.buildLoadouts` | ported | `crates/pob-app/src/build/loadouts/mod.rs` `LoadoutsControl::ui` / `choose` |
| `controls.modeImport / modeNotes / modeConfig / modeTree / modeSkills / modeItems / modeCalcs / modeParty / modeCompare (+locked)` | ported | `crates/pob-app/src/build/sidebar/mod.rs` `tab_buttons` |
| `controls.mainSocketGroup` (onChange) | ported | `crates/pob-app/src/build/sidebar/mod.rs` `main_skill_selectors` |
| `controls.mainSocketGroup.tooltipFunc` | ported | `crates/pob-app/src/build/sidebar/mod.rs` `main_skill_selectors` -> `crates/pob-app/src/tabs/calcs/controls.rs` `socket_group_tip` (`AddSocketGroupTooltip` on dropdown rows and the closed box) |
| `controls.mainSkill` | ported | `crates/pob-app/src/build/sidebar/mod.rs` `main_skill_selectors` |
| `controls.statSet` | ported | `crates/pob-app/src/tabs/skills/main_skill.rs` `controls` |
| `controls.mainSkillPart` | not ported | no PoE2 granted effect has `parts` (no `parts = {` in `src/Data/Skills`), so Lua never shows it |
| `controls.mainSkillStageCount (+label)` | ported | `crates/pob-app/src/tabs/skills/main_skill.rs` `count_field` "Stages:" |
| `controls.mainSkillMineCount (+label)` | ported | `crates/pob-app/src/tabs/skills/main_skill.rs` `count_field` "Active Mines:" |
| `controls.mainSkillMinion` (onChange) | ported | `crates/pob-app/src/tabs/skills/main_skill.rs` `minion_choices` / `minion_selector` / `apply` |
| `controls.mainSkillMinion.CanReceiveDrag / ReceiveDrag` | ported | `crates/pob-app/src/tabs/skills/main_skill.rs` `minion_selector` (dropdown tinted while a usable item is dragged), drop handled through `crates/pob-app/src/build/sidebar/mod.rs` and `crates/pob-app/src/tabs/items/actions.rs` `equip_in_set` |
| `controls.mainSkillMinion.tooltipFunc` | ported | `crates/pob-app/src/tabs/skills/main_skill.rs` `item_set_tip` (item set slots and the drag tip, on rows and the closed box) |
| `controls.mainSkillMinionLibrary / mainSkillBeastLibrary` | ported | `crates/pob-app/src/tabs/skills/main_skill.rs` `library_button` |
| `controls.mainSkillMinionSkill` | ported | `crates/pob-app/src/tabs/skills/main_skill.rs` `minion_skill_selectors` |
| `controls.mainSkillMinionSkillStatSet` | ported | `crates/pob-app/src/tabs/skills/main_skill.rs` `minion_skill_selectors` |
| `controls.statBox (+height)` | ported | `crates/pob-app/src/build/sidebar/stat_list.rs` `show` |
| `controls.statBox.onClick` | ported | `crates/pob-app/src/build/sidebar/breakdown.rs` `SidebarBreakdown::update` (a press on the list pins the hovered line) |
| `controls.warnings (width, Draw, hover list)` | ported | `crates/pob-app/src/build/sidebar/mod.rs` `show` (warnings listed in red below the stats instead of an "N Warnings" hover label) |
| `controls.breakdown (side bar CalcBreakdownControl) + clearDisplayFunc` | ported | `crates/pob-app/src/build/sidebar/breakdown.rs` `SidebarBreakdown` (shared `crates/pob-app/src/tabs/calcs/breakdown/popup.rs` `Popup`; a press outside clears it) |
| `buildMode:SyncLoadouts` | ported | `crates/pob-build/src/loadouts.rs` `Loadouts::sync` + `crates/pob-app/src/build/loadouts/mod.rs` `LoadoutsControl::sync` |
| `buildMode:NewLoadout` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `new_loadout` |
| `buildMode:CopyLoadout` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `copy_loadout` |
| `buildMode:CustomLoadout` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `Custom::save` |
| `buildMode:DeleteLoadout` (+ `reverseLookup`) | ported | `crates/pob-app/src/build/loadouts/manage.rs` `delete_loadout` |
| `buildMode:RenameLoadout` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `rename_loadout` |
| `buildMode:GetLoadoutByName` (+ `findSetId`, `findNamedSetId`) | ported | `crates/pob-build/src/loadouts.rs` `Loadouts::by_name` |
| `buildMode:SetActiveLoadout` | ported | `crates/pob-app/src/build/loadouts/mod.rs` `set_active_loadout` |
| `buildMode:ReorderLoadout` | ported | `crates/pob-app/src/build/loadouts/reorder.rs` `reorder_loadout` |
| `buildMode:EstimatePlayerProgress` | ported | `crates/pob-app/src/build/progress.rs` `Acts::estimate` (point display, tooltip, lab hint, warnings, auto level) |
| `buildMode:CanExit` | ported | `crates/pob-app/src/build/exit.rs` |
| `buildMode:Shutdown` | not ported | dev-only auto-save on close |
| `buildMode:GetArgs` | ported | `crates/pob-app/src/app.rs` `current_mode` |
| `buildMode:CloseBuild` | ported | `crates/pob-app/src/build/mod.rs` `BuildAction::Back` handled in `PobApp::ui` |
| `buildMode:Load` | ported | `crates/pob-build/src/sections/build_info.rs` `BuildInfo::load` |
| `buildMode:Save` | ported | `crates/pob-build/src/sections/build_info.rs` `BuildInfo::save` + `crates/pob-app/src/build/save.rs` `calc_output_nodes` |
| `buildMode:ResetModFlags` | ported | `crates/pob-app/src/build/state.rs` `save_to` (`unsaved = false`) |
| `buildMode:OnFrame: targetVersion nil (conversion pending)` | ported | `crates/pob-app/src/app.rs` `PobApp::show_build` holds the build behind `crates/pob-app/src/app/conversion.rs` until converted |
| `buildMode:OnFrame: abortSave close` | not ported | dev-mode only path |
| `behaviour: MOUSE4 (mouse back) leaves the build` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::shortcuts` |
| `behaviour: Ctrl+I opens Import/Export and focuses the code box` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::shortcuts` -> `crates/pob-app/src/tabs/import/mod.rs` `focus_code_box` |
| `behaviour: Ctrl+S saves` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::shortcuts` |
| `behaviour: Ctrl+W leaves the build` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::shortcuts` (the unsaved prompt is in progress) |
| `behaviour: Ctrl+1..7 switch tabs (Tree, Skills, Items, Calcs, Config, Notes, Party)` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::shortcuts` + `crates/pob-app/src/tabs/mod.rs` `TabId::HOTKEY_ORDER` |
| `behaviour: build shortcuts while a text box has focus` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::shortcuts` (only a modal blocks them) |
| `behaviour: click point display cycles weapon set allocation mode` | ported | `crates/pob-app/src/build/top_bar.rs` `point_display` |
| `buildMode:OnFrame: overlay pane input and drawing` | ported | `crates/pob-app/src/tabs/calcs/` `CalcsTab::overlays_ui` (called from `BuildScreen::ui`) |
| `buildMode:OnFrame: class / ascendancy dropdown sync` | ported | `crates/pob-app/src/build/top_bar.rs` `class_controls` (reads the live spec each frame) |
| `buildMode:OnFrame: buildFlag recalculation (+ pinned breakdown refresh)` | ported | `crates/pob-app/src/build/state.rs` `rebuild` / `recalc`; `BuildScreen::refresh` |
| `buildMode:OnFrame: refresh stat list on separator / title setting changes` | ported | `crates/pob-app/src/build/sidebar/mod.rs` `show` (rows rebuilt each frame with `settings.number_format`), `crates/pob-app/src/app.rs` `title` |
| `buildMode:OnFrame: RefreshSkillSelectControls, tab dispatch, unsaved flag, bars` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::ui` |
| `buildMode:SetDisplayStat` | ported | `crates/pob-app/src/build/sidebar/breakdown.rs` `SidebarBreakdown::update` / `set_display` (hover shows, a press pins, a second press clears; empty breakdowns aren't pinned) |
| `buildMode:ClearDisplayStat` | ported | `crates/pob-app/src/build/sidebar/breakdown.rs` `SidebarBreakdown::clear` |
| `buildMode:UpdateClassDropdowns` | ported | `crates/pob-app/src/build/top_bar.rs` `class_order` |
| `buildMode:OpenConversionPopup` | ported | `crates/pob-app/src/app/conversion.rs` `needs_conversion`, `convert`, `show` |
| `buildMode:OpenSavePopup` | ported | `crates/pob-app/src/build/exit.rs` (Save / Don't Save / Cancel; "before updating?" for `ExitMode::Update`) |
| `buildMode:OpenSaveAsPopup` (+ `updateBuildName`) | ported | `crates/pob-app/src/build/save_as.rs` `SaveAsPopup` ("Unnamed build" prefill, "New Folder...") |
| `buildMode:OpenSpectreLibrary` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary` (`new`, `show`, `apply`) |
| `OpenSpectreLibrary: buildSourceList` | ported | `crates/pob-app/src/build/spectre_library/lists.rs` `source_list` |
| `OpenSpectreLibrary: UpdateMinionDisplay` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `stats_panel` / `lists.rs` `minion_stats` |
| `OpenSpectreLibrary: controls.list.OnSelect / controls.source.OnSelect` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `select` |
| `OpenSpectreLibrary: monsterTypeCheckboxChange` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `filter_controls` + `refilter` |
| `OpenSpectreLibrary: getMonsterTypeImages` | ported | `crates/pob-app/src/widgets/tooltip/art.rs` `monster_category` (the category's icon from the `data.assets` atlas), drawn by the category checkboxes in `crates/pob-app/src/build/spectre_library/mod.rs`; verified by smoke screenshot |
| `OpenSpectreLibrary: stat label Draw functions (name, life, ES, armour, evasion, block, resists, movement speed)` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `stats_panel` (`stat_box`) |
| `OpenSpectreLibrary: controls.save / cancel` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `show` (`Outcome::Save` / `Cancel`, Escape) |
| `buildMode:OpenSimilarPopup` (+ `height`, `resizeFunc`) | not ported | never called in `src/` |
| `buildMode:RefreshSkillSelectControls` | ported | `crates/pob-app/src/build/sidebar/mod.rs` `main_skill_selectors` + `crates/pob-app/src/tabs/skills/main_skill.rs` (also used by the Compare tab's skill row) |
| `buildMode:FormatStat` | ported | `crates/pob-app/src/stats/format.rs` `format_stat` |
| `buildMode:BuildBreakdownIndex` | ported | `crates/pob-app/src/tabs/calcs/breakdown/sidebar.rs` `build_index` (honours `skipSideBarIndex`, `crates/pob-app/src/tabs/calcs/sections/mod.rs` `Entry::skip_sidebar_index`) |
| `buildMode:GetSidebarBreakdown` | ported | `crates/pob-app/src/tabs/calcs/breakdown/sidebar.rs` `sidebar_entries` / `sidebar_sections` (Lua comparison: `sidebar/tests.rs` `sidebar_breakdowns_match_lua`) |
| `buildMode:GetStatBreakdownKey` | ported | `crates/pob-app/src/stats/breakdown.rs` `stat_breakdown_key` (breakdown keys snapshotted per actor at recalculation: `breakdown_keys`) |
| `buildMode:AddDisplayStatList` | ported | `crates/pob-app/src/stats/rows.rs` `stat_rows` |
| `buildMode:InsertItemWarnings` | ported | `crates/pob-app/src/stats/rows.rs` (warnings collected in `stat_rows`) |
| `buildMode:RefreshStatList` | ported | `crates/pob-app/src/stats/rows.rs` `stat_rows` (oracle-tested) |
| `buildMode:CompareStatList` | ported | `crates/pob-app/src/stats/compare.rs` `compare_lines` |
| `buildMode:AddStatComparesToTooltip` | ported | `crates/pob-app/src/stats/compare.rs`; item use in `crates/pob-app/src/tabs/items/tooltip/compare.rs` |
| `buildMode:AddRequirementsToTooltip` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` (items), `crates/pob-app/src/tabs/skills/gem_tooltip.rs` (gems) |
| `buildMode:LoadDB` | ported | `crates/pob-build/src/document.rs` `BuildDocument::load` (root check, Build section, import link); the file is read through `crates/pob-app/src/cloud/mod.rs` `read_to_string`, so a cloud read failure opens the cloud error popup |
| `buildMode:LoadDBFile` | ported | `crates/pob-app/src/build/state.rs` `BuildState::load` |
| `buildMode:SaveDB` | ported | `crates/pob-build/src/document.rs` `BuildDocument::save` / `to_code` |
| `buildMode:SaveDBFile` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::save` / `save_to` + `crates/pob-app/src/build/state.rs` `save_to` (error shown in a message modal); `actionOnSave` follow-ups belong to the in-progress save prompt |
| `buildMode:OpenBuildSetManagePopup` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `ManagePopup::show` |

### src/Classes/BuildListControl.lua

Rust counterpart: `crates/pob-app/src/build_list/mod.rs` `BuildListScreen` (`list`, `path_bar`, `popup_ui`, `apply_rename`, `delete`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `BuildListClass:BuildListControl` (columns, row separators, path control) | ported | `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::list` + `path_bar` |
| `controls.path` onChange (set sub path, rebuild, clear selection) | ported | `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::set_sub_path` |
| `controls.path:CanReceiveDrag / ReceiveDrag` | ported | `crates/pob-app/src/build_list/mod.rs` (rows dragged with `crates/pob-app/src/widgets/list.rs` `drag_source`; dropped on folder rows or breadcrumbs, moved with `build_list/transfer.rs` `move_entry`) |
| `BuildListClass:SelByFullFileName` | ported | `BuildListScreen::new` / `apply_rename` (select by path) |
| `BuildListClass:LoadBuild` | ported | `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::open` |
| `BuildListClass:NewFolder` | ported | `Popup::NewFolder` in `BuildListScreen::popup_ui` |
| `BuildListClass:RenameBuild` (rename / copy, name validation) | ported | `Popup::Rename` + `rename_valid` + `apply_rename` |
| `BuildListClass:DeleteBuild` | ported | `Popup::ConfirmDelete` + `BuildListScreen::delete` (empty folders are also confirmed; Lua deletes them directly) |
| `BuildListClass:GetRowValue` | ported | `BuildListScreen::name_label` + `class_label` |
| `BuildListClass:GetRowValue: cut entry dimmed` | ported | `crates/pob-app/src/build_list/mod.rs` (cut entry drawn with `^xC0B0B0`) |
| `BuildListClass:GetDragValue` | ported | `crates/pob-app/src/build_list/mod.rs` (rows dragged with `crates/pob-app/src/widgets/list.rs` `drag_source`; dropped on folder rows or breadcrumbs, moved with `build_list/transfer.rs` `move_entry`) |
| `BuildListClass:CanReceiveDrag` | ported | `crates/pob-app/src/build_list/mod.rs` (rows dragged with `crates/pob-app/src/widgets/list.rs` `drag_source`; dropped on folder rows or breadcrumbs, moved with `build_list/transfer.rs` `move_entry`) |
| `BuildListClass:ReceiveDrag` | ported | `crates/pob-app/src/build_list/mod.rs` (rows dragged with `crates/pob-app/src/widgets/list.rs` `drag_source`; dropped on folder rows or breadcrumbs, moved with `build_list/transfer.rs` `move_entry`) |
| `BuildListClass:CanDragToValue` | ported | `crates/pob-app/src/build_list/mod.rs` (rows dragged with `crates/pob-app/src/widgets/list.rs` `drag_source`; dropped on folder rows or breadcrumbs, moved with `build_list/transfer.rs` `move_entry`) |
| `BuildListClass:OnSelClick` (double-click opens) | ported | `BuildListScreen::list` (`double_clicked` -> `open`) |
| `BuildListClass:OnSelCopy` | ported | `crates/pob-app/src/build_list/mod.rs` (Ctrl+C; pasted by `build_list/transfer.rs` `paste`) |
| `BuildListClass:OnSelCut` | ported | `crates/pob-app/src/build_list/mod.rs` (Ctrl+X; pasted by `build_list/transfer.rs` `paste`) |
| `BuildListClass:OnSelDelete` | ported | `BuildListScreen::list` (Delete key -> `Popup::ConfirmDelete`) |
| `BuildListClass:OnSelKeyDown` (Enter opens, F2 renames) | ported | `BuildListScreen::list` (Enter, F2) |
| `behaviour: Backspace deletes the selection` | ported | `crates/pob-app/src/build_list/mod.rs` via `crates/pob-app/src/widgets/list.rs` `ListKeys::delete` (Delete and Backspace) |
| `behaviour: Up/Down/Home/End move the selection` | ported | `crates/pob-app/src/widgets/list.rs` `List::keys` / `nav_target`, used in `crates/pob-app/src/build_list/mod.rs` |
| `behaviour: drag label at the cursor` | ported | `crates/pob-app/src/widgets/list.rs` `drag_text` |

### src/Classes/FolderListControl.lua

Rust counterpart: the Save As dialog's folder list, `crates/pob-app/src/build/save_as.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `FolderListClass:FolderListControl` (list + path control, onChange) | ported | `crates/pob-app/src/build/save_as.rs` (folder list with breadcrumb path, like Lua) |
| `FolderListClass:SortList` | ported | `crates/pob-app/src/build_list/folders.rs` `sort_folders` with the build list's sort mode (`build_list::sort_mode`), used by `crates/pob-app/src/build/save_as.rs` |
| `FolderListClass:BuildList` | ported | `crates/pob-app/src/build/save_as.rs` (folders of the current path in natural name order) |
| `FolderListClass:OpenFolder` | ported | `crates/pob-app/src/build/save_as.rs` (double-click opens a folder) |
| `FolderListClass:GetRowValue` | ported | `crates/pob-app/src/build/save_as.rs` (folder names) |
| `FolderListClass:OnSelClick` (double-click opens folder) | ported | `crates/pob-app/src/build/save_as.rs` |
| `FolderListClass:OnSelDelete` | ported | `crates/pob-app/src/build/save_as.rs` (Delete/Backspace removes an empty folder, else "The folder is not empty.") |

### src/Classes/PathControl.lua

Rust counterpart: the build list breadcrumb, `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::path_bar`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `PathClass:PathControl` | ported | `crates/pob-app/src/build_list/mod.rs` `BuildListScreen::path_bar` |
| `PathClass:SetSubPath` (folder buttons, onChange, undo state) | ported | `BuildListScreen::path_bar` + `set_sub_path` (undo history: see the MOUSE4/MOUSE5 row) |
| `PathClass:IsMouseOver` | not ported | Lua control plumbing (egui hit testing) |
| `PathClass:Draw` (frame, arrows between folders) | ported | `BuildListScreen::path_bar` ("/" separators between `selectable_label`s) |
| `PathClass:Draw: drop-target highlight` | ported | `crates/pob-app/src/build_list/mod.rs` (breadcrumb folders tinted green while a build can be dropped on them) |
| `PathClass:OnKeyDown` | not ported | Lua control plumbing (forwards keys to the hovered folder button) |
| `PathClass:CreateUndoState` | ported | `crates/pob-app/src/build_list/history.rs` `PathHistory::visit` |
| `PathClass:RestoreUndoState` | ported | `crates/pob-app/src/build_list/history.rs` `PathHistory::undo` / `redo` |

### src/Classes/BuildSetListControl.lua

Rust counterpart: the "Manage Loadouts" popup, `crates/pob-app/src/build/loadouts/manage.rs` `ManagePopup`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `BuildSetListClass:BuildSetListControl` (list + New / Rename / Copy / Delete / New/Copy Custom buttons) | ported | `crates/pob-app/src/build/loadouts/manage.rs` `ManagePopup::buttons` / `list` |
| `controls.rename.enabled / copy.enabled / delete.enabled` | ported | `ManagePopup::buttons` (`add_enabled`; Delete needs more than one loadout) |
| `controls.custom` onClick | ported | `ManagePopup::buttons` -> `Custom::from_selection` |
| `BuildSetListClass:RenameLoadout` | ported | `Prompt::Rename` -> `rename_loadout` |
| `BuildSetListClass:CopyLoadout` | ported | `Prompt::Copy` -> `copy_loadout` |
| `BuildSetListClass:CustomLoadout` (+ `getList`, copy-from dropdowns, save) | ported | `crates/pob-app/src/build/loadouts/manage.rs` `Custom::ui` / `set_dropdown` / `Custom::save` |
| `BuildSetListClass:NewLoadout` | ported | `Prompt::New` -> `new_loadout` |
| `BuildSetListClass:GetRowValue` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `row_label` (tree version prefix via `spec_title`, class, points, "(Current)") |
| `BuildSetListClass:OnSelClick` (double-click activates) | ported | `ManagePopup::list` (`activate` -> `take_activate`) |
| `BuildSetListClass:DeleteLoadout` | ported | `ManagePopup::sub_popups` confirm -> `delete_loadout` |
| `BuildSetListClass:OnSelKeyDown` (F2 renames) | ported | `ManagePopup::list` (F2) |
| `BuildSetListClass:OnOrderChange` | ported | `crates/pob-app/src/build/loadouts/manage.rs` (drag reorder) -> `build/loadouts/reorder.rs` `reorder_loadout` |
| `BuildSetListClass:ResetList` | ported | `Loadouts::sync` after each edit in `ManagePopup::sub_popups` |
| `BuildSetListClass:BasicLoadoutPopup` (name prompt, Save disabled for taken/blank names) | ported | `crates/pob-app/src/build/loadouts/manage.rs` `show_prompt` + `SetName::ui_where` with `spec_names` |
| `behaviour: drag to reorder loadouts` | ported | `crates/pob-app/src/build/loadouts/manage.rs` (drag reorder) -> `build/loadouts/reorder.rs` `reorder_loadout` |
| `behaviour: Up/Down/Home/End move the selection` | ported | `crates/pob-app/src/build/loadouts/manage.rs` via `crates/pob-app/src/widgets/list.rs` `List` |

### src/Classes/BuildSetService.lua

Rust counterpart: free functions in `crates/pob-app/src/build/loadouts/manage.rs` (the service layer is folded into them).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `BuildSetServiceClass:BuildSetService` | not ported | constructor only; folded into the `manage.rs` functions |
| `BuildSetServiceClass:NewLoadout` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `new_loadout` |
| `BuildSetServiceClass:CopyLoadout` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `copy_loadout` |
| `BuildSetServiceClass:RenameLoadout` (+ SyncLoadouts) | ported | `crates/pob-app/src/build/loadouts/manage.rs` `rename_loadout` + `Loadouts::sync` in `ManagePopup::sub_popups` |
| `BuildSetServiceClass:DeleteLoadout` (next loadout choice) | ported | `crates/pob-app/src/build/loadouts/manage.rs` `delete_loadout` (`next_index`) |
| `BuildSetServiceClass:CustomLoadout` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `Custom::save` |
| `BuildSetServiceClass:ReorderLoadout` | ported | `crates/pob-app/src/build/loadouts/reorder.rs` `reorder_loadout` |
| `BuildSetServiceClass:SpecNameLookup` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `spec_names` |

## Generic UI controls

### src/Classes/Control.lua

Rust counterpart: none as a class. egui widgets are placed each frame (`ui.put`, layouts); focus is egui's `Memory` focus.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ControlClass:Control` | not ported | SimpleGraphic host API replaced by egui (no retained control objects; widgets are added per frame) |
| `ControlClass:GetProperty` | not ported | Lua runtime plumbing (function-or-value properties); Rust computes values inline each frame |
| `ControlClass:SetAnchor` | not ported | SimpleGraphic host API replaced by egui layout (`ui.put` rects, horizontal/vertical layouts) |
| `ControlClass:GetPos` | not ported | SimpleGraphic host API replaced by egui layout (collapse anchors: hidden widgets are simply not added, layouts close the gap) |
| `ControlClass:GetSize` | not ported | SimpleGraphic host API replaced by egui layout |
| `ControlClass:IsShown` | not ported | SimpleGraphic host API replaced by egui (hidden controls are not added) |
| `ControlClass:IsEnabled` | not ported | SimpleGraphic host API replaced by egui `ui.add_enabled` / `add_enabled_ui` |
| `ControlClass:IsMouseInBounds` | not ported | SimpleGraphic host API replaced by egui `Response::hovered` / `contains_pointer` |
| `ControlClass:SetFocus` | ported | egui focus (`request_focus`, `gained_focus`, `lost_focus`), e.g. `crates/pob-app/src/tabs/skills/gem_select.rs` (select all on focus) |
| `ControlClass:AddToTabGroup` | ported | `crates/pob-app/src/widgets/tab_group.rs` `TabGroup::add`, used for the socket group label and each gem's name/level/quality in `crates/pob-app/src/tabs/skills/group_detail.rs` |
| `ControlClass:TabAdvance` | ported | `crates/pob-app/src/widgets/tab_group.rs` `TabGroup::finish` / `tab_advance` (Tab / Shift+Tab wrap within the group) |

### src/Classes/ControlHost.lua

Rust counterpart: none as a class; egui routes input and draws immediately.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ControlHostClass:ControlHost` | not ported | SimpleGraphic host API replaced by egui (no retained control tree) |
| `ControlHostClass:SelectControl` | ported | egui keyboard focus (one focused widget; clicking elsewhere drops it) |
| `ControlHostClass:GetMouseOverControl` | not ported | SimpleGraphic host API replaced by egui hit testing and clip rects (`mouseClipRect`) |
| `ControlHostClass:ProcessControlsInput` | not ported | SimpleGraphic host API replaced by egui input routing (focused widget gets keys and text, hovered widget gets clicks and wheel) |
| `ControlHostClass:DrawControls` | not ported | SimpleGraphic host API replaced by egui immediate-mode drawing; egui shows hover tooltips whether or not another control has focus (Lua passes `noTooltip`) |

### src/Classes/TooltipHost.lua

Rust counterpart: per-widget egui hover tooltips (`on_hover_text`, `on_hover_ui`, `show_tooltip_ui`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `TooltipHostClass:TooltipHost` | not ported | SimpleGraphic host API replaced by egui (tooltips are attached to each widget's `Response`) |
| `TooltipHostClass:DrawTooltip` | ported | `tooltipText` via `Response::on_hover_text`, `tooltipFunc` via `show_tooltip_ui` / `on_hover_ui` (e.g. `crates/pob-app/src/tabs/config/widgets.rs` `option_row`, `crates/pob-app/src/tabs/items/tooltip_ui.rs` `on_hover`); placement gaps are in Tooltip.lua |

### src/Classes/Tooltip.lua

Rust counterpart: `crates/pob-app/src/widgets/tooltip/` (one renderer for every tooltip: `mod.rs` document model, `columns.rs` layout, `header.rs` art, `placement.rs`, `draw.rs`); views build their lines in `crates/pob-app/src/tabs/skills/tooltip.rs` (`Tip`, `TipLine`), `crates/pob-app/src/tabs/items/tooltip/lines.rs` and `crates/pob-app/src/tabs/tree/tooltip.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `getCachedImage` (local) | ported | `crates/pob-app/src/widgets/tooltip/art.rs` `asset` (texture cache in egui context data) |
| `getHeaderImage` (local) | ported | `crates/pob-app/src/widgets/tooltip/header.rs` `paint` / `config_for` (rarity and passive header art, `ORACLE_` and runic variants, falling back to normal) |
| `getInfluenceIconImage` (local) | ported | `crates/pob-app/src/widgets/tooltip/header.rs` `influence_icon` (Desecrated / Mutated icons beside the title) |
| `getSeparatorImage` (local) | ported | `crates/pob-app/src/widgets/tooltip/header.rs` `separator_file`, drawn by `crates/pob-app/src/widgets/tooltip/draw.rs` |
| `getSkillAssetByName` (local) | ported | `crates/pob-app/src/widgets/tooltip/art.rs` `skill_asset` (`pob_data` skill assets, DDS arrays), drawn by `crates/pob-app/src/widgets/tooltip/header.rs` `paint_gem` |
| `TooltipClass:Tooltip` | ported | `crates/pob-app/src/widgets/tooltip/mod.rs` `Doc` (built from `crates/pob-app/src/tabs/skills/tooltip.rs` `Tip` and `crates/pob-app/src/tabs/items/tooltip/lines.rs` `Tooltip`) |
| `TooltipClass:Clear` | not ported | Lua runtime plumbing (reused tooltip objects); Rust builds a fresh line list per tooltip |
| `TooltipClass:CheckForUpdate` | not ported | Lua runtime plumbing; replaced by per-view caches keyed by revision (e.g. `crates/pob-app/src/tabs/items/tooltip_ui.rs` `TooltipCache`) |
| `TooltipClass:AddLine` | ported | `crates/pob-app/src/widgets/tooltip/columns.rs` `Sheet::add_line` (wrapping, colour carry, block breaks), line backgrounds in `crates/pob-app/src/widgets/tooltip/draw.rs`; Fontin faces map to egui's proportional font (italic faces synthesised), as elsewhere in the app |
| `TooltipClass:AddBuildPlannerNote` | ported | `crates/pob-app/src/format/planner_note.rs` `planner_note_lines` gives each line its font (`<b>` `VAR BOLD`, `<i>` `FONTIN SC ITALIC`, `<r>` reset); bold is drawn from SimpleGraphic's Liberation Sans Bold atlases (`crates/pob-app/src/widgets/bitmap_font.rs`), italic with egui's proportional font slanted; the choice is explained in `docs/standalone-layout.md`. Tests: `crates/pob-app/src/format/planner_note/tests.rs` `applies_whole_line_font_and_size_tags`, `reset_tag_and_size_tags_combine_on_a_line`; `crates/pob-app/src/widgets/bitmap_font.rs` `width_scales_and_rounds_each_glyph`, `liberation_sans_bold_loads` |
| `AddBuildPlannerNote: parse` (local) | ported | `crates/pob-app/src/format/planner_note.rs` `Parser::parse` |
| `AddBuildPlannerNote: append` (local) | ported | `crates/pob-app/src/format/planner_note.rs` `Parser::parse` (`append` closure) |
| `TooltipClass:SetRecipe` | ported | `crates/pob-app/src/tabs/tree/tooltip.rs` `node_doc` (emotion names and oil icons beside the title), laid out by `crates/pob-app/src/widgets/tooltip/columns.rs` `place_recipe_title` |
| `TooltipClass:AddSeparator` | ported | `crates/pob-app/src/widgets/tooltip/columns.rs` (separator images or lines; consecutive separators collapse) |
| `TooltipClass:GetSize` | ported | `crates/pob-app/src/widgets/tooltip/columns.rs` `GetSize` port |
| `TooltipClass:GetDynamicSize` | ported | `crates/pob-app/src/widgets/tooltip/columns.rs` `GetDynamicSize` port |
| `TooltipClass:CalculateColumns` | ported | `crates/pob-app/src/widgets/tooltip/columns.rs` `calculate_columns` (checked against the Lua through the oracle in `crates/pob-app/src/widgets/tooltip/tests.rs`) |
| `TooltipClass:Draw` | ported | `crates/pob-app/src/widgets/tooltip/draw.rs` (`hover`, `show_at`, `inline`): frame, rarity border, header art, coloured and centred lines, clickable mod lines (mapped back by `crates/pob-app/src/tabs/items/tooltip/lines.rs` `mod_line_at`) |
| `behaviour: ^ colour codes in lines` | ported | `crates/pob-app/src/format/rich.rs` `colored_job` |
| `behaviour: max width wrapping` | ported | `crates/pob-app/src/widgets/tooltip/columns.rs` (`main:WrapString` port); colours continue across wrapped lines |
| `behaviour: clickable mod lines (modLine bounds)` | ported | `crates/pob-app/src/widgets/tooltip/draw.rs` with `crates/pob-app/src/tabs/items/tooltip_ui.rs`, toggled in `crates/pob-app/src/tabs/items/display.rs` |
| `behaviour: strikethrough on disabled mod lines` | ported | `crates/pob-app/src/widgets/tooltip/draw.rs` `Laid::draw` |
| `behaviour: animated relic header colour` | ported | `crates/pob-app/src/widgets/tooltip/header.rs` `relic_tint` (repaints while shown, with Show Animations) |
| `behaviour: hover tooltip placement` | ported | `crates/pob-app/src/widgets/tooltip/placement.rs` `beside` / `fit_columns`, used by `crates/pob-app/src/widgets/tooltip/draw.rs` `hover` |
| `behaviour: child tooltips (item-granted skill gems)` | ported | `crates/pob-app/src/widgets/tooltip/placement.rs` `children` (stacked down the item tooltip's right edge, moved up as a group) |

### src/Classes/PopupDialog.lua

Rust counterpart: `crates/pob-app/src/widgets/popup.rs` (`modal`, `enter`, `escape`, `default_focus`), used by every dialog (directly or through `crates/pob-app/src/build_list/mod.rs` `modal`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `PopupDialogClass:PopupDialog` | ported | `crates/pob-app/src/widgets/popup.rs` `modal` (centred, title box on the top border); `defaultControl` via `default_focus` |
| `PopupDialogClass:Draw` | ported | `crates/pob-app/src/widgets/popup.rs` `modal_with_id` / `title_box`; `scrollBarFunc`/`resizeFunc` replaced by egui `ScrollArea` |
| `PopupDialogClass:ProcessInput` | ported | `crates/pob-app/src/widgets/popup.rs` `enter` / `escape` / `dialog_key` (Enter clicks the default button unless a dropdown is open or a multi-line box has focus; Escape clicks the escape control), wired into every dialog |
| `behaviour: modal input blocking` | ported | `crates/pob-app/src/widgets/popup.rs` `modal` (`egui::Modal` blocks input below the dialog) |

### src/Classes/UndoHandler.lua

Rust counterpart: one undo/redo stack per consumer, each capped at 100 states with redo cleared on a new edit: tree/PassiveSpec `crates/pob-app/src/build/state.rs` (`push_undo`, `undo`, `redo`, `MAX_UNDO`), Skills `crates/pob-app/src/tabs/skills/undo.rs` `Undo`, Config `crates/pob-app/src/tabs/config/edit.rs` `ConfigUndo`, Items `crates/pob-app/src/tabs/items/mod.rs` (`undo`/`redo` snapshots, `step_history`), Calcs `crates/pob-app/src/tabs/calcs/mod.rs`, and text edits through egui's `TextEditState` undoer. Ctrl+Z / Ctrl+Y are bound in `tabs/{calcs,config,items,skills,tree}/mod.rs`, skipped while a text field has focus so the field's own undo runs. Lua consumers: CalcsTab, ConfigTab, ItemsTab, SkillsTab, PassiveSpec (Tree), EditControl, PathControl; all have Rust undo except PathControl.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `UndoHandlerClass:UndoHandler` | ported | per-consumer stacks listed above |
| `UndoHandlerClass:ResetUndo` | ported | stacks start empty with each tab/`BuildState`; egui resets a text edit's undoer with its state |
| `UndoHandlerClass:AddUndoState` | ported | e.g. `crates/pob-app/src/build/state.rs` `push_undo`, `crates/pob-app/src/tabs/config/edit.rs` `ConfigUndo` (100-state cap, redo cleared) |
| `UndoHandlerClass:Undo` | ported | `BuildState::undo`, `Undo::undo` (skills), `ConfigUndo::undo`, items `step_history(undo)`, calcs shortcut handler |
| `UndoHandlerClass:Redo` | ported | `BuildState::redo`, `Undo::redo`, `ConfigUndo::redo`, items `step_history(redo)`, calcs shortcut handler |
| `behaviour: Notes tab Ctrl+Z / Ctrl+Y without focus` | ported | `crates/pob-app/src/widgets/edit.rs` `undo_redo_unfocused`, called by `crates/pob-app/src/tabs/notes/mod.rs` |
| `behaviour: build list folder history (PathControl undo)` | ported | `crates/pob-app/src/build_list/history.rs` `PathHistory` (mouse back/forward) |

### src/Classes/SearchHost.lua

Rust counterpart: `crates/pob-app/src/widgets/search.rs` (`SearchState`, `match_words`), used by every dropdown through `crates/pob-app/src/widgets/dropdown.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SearchHostClass:SearchHost` | ported | `crates/pob-app/src/widgets/search.rs` `SearchState`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `splitWords` (local) | ported | `crates/pob-app/src/widgets/search.rs` `split_words`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `letterToCaselessPattern` (local) | ported | `crates/pob-app/src/widgets/search.rs` `find_caseless` (ASCII-caseless literal search); checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `wordsToCaselessPatterns` (local) | ported | `crates/pob-app/src/widgets/search.rs` `find_caseless` (words matched literally, ASCII-caseless); checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `matchWords` (local) | ported | `crates/pob-app/src/widgets/search.rs` `match_words`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `matchTerm` (local) | ported | `crates/pob-app/src/widgets/search.rs` `match_term`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `SearchHostClass:IsSearchActive` | ported | `crates/pob-app/src/widgets/search.rs` `SearchState::is_active`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `SearchHostClass:OnSearchChar` | ported | `crates/pob-app/src/widgets/search.rs` `SearchState::on_char`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `SearchHostClass:OnSearchKeyDown` | ported | `crates/pob-app/src/widgets/search.rs` `SearchState::backspace` / `reset` (Escape clears, else closes, in `widgets/dropdown.rs` `open_keys`); checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `SearchHostClass:UpdateMatchCount` | ported | `crates/pob-app/src/widgets/search.rs` `SearchState::update`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `SearchHostClass:GetMatchCount` | ported | `crates/pob-app/src/widgets/search.rs` `SearchState::match_count`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `SearchHostClass:UpdateSearch` | ported | `crates/pob-app/src/widgets/search.rs` `SearchState::update`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `SearchHostClass:ResetSearch` | ported | `crates/pob-app/src/widgets/search.rs` `SearchState::reset`; checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |
| `SearchHostClass:GetSearchTermPretty` | ported | `crates/pob-app/src/widgets/search.rs` drawn by `widgets/dropdown.rs` `paint_box` ("Search: " with the term in red when nothing matches); checked against the Lua SearchHost through the oracle (`widgets/search/tests.rs`) |

### src/Classes/LabelControl.lua

Rust counterpart: `ui.label(colored_job(..))` at each caller (`crates/pob-app/src/format/rich.rs` `colored_job`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `LabelClass:LabelControl` | ported | egui `Label` with `colored_job` at callers (e.g. `crates/pob-app/src/tabs/config/widgets.rs` `draw_label`) |
| `LabelClass:Draw` | ported | same |

### src/Classes/SectionControl.lua

Rust counterpart: `crates/pob-app/src/tabs/config/widgets.rs` `section_frame` and `crates/pob-app/src/tabs/import/mod.rs` `section`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SectionClass:SectionControl` | ported | `crates/pob-app/src/tabs/config/widgets.rs` `section_frame`; Import tab sections in `crates/pob-app/src/tabs/import/mod.rs` `section` |
| `SectionClass:Draw` | ported | `section_frame` (frame with the title box on the top border) |

### src/Classes/RectangleOutlineControl.lua

Rust counterpart: only used by `main:OpenOptionsPopup` (section header outlines in `src/Modules/Main.lua`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `RectangleOutlineClass:RectangleOutlineControl` | ported | `crates/pob-app/src/options/ui.rs` `section_header` |
| `RectangleOutlineClass:Draw` | ported | `crates/pob-app/src/options/ui.rs` `section_header` |

### src/Classes/ButtonControl.lua

Rust counterpart: `egui::Button` at each caller.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ButtonClass:ButtonControl` | ported | `egui::Button` at callers; tooltips via `on_hover_text` |
| `ButtonClass:Click` | ported | callers run the same action from Enter/Escape where implemented (see PopupDialog.lua) |
| `ButtonClass:SetImage` | not ported | never called in `src/` |
| `ButtonClass:IsMouseOver` | not ported | SimpleGraphic host API replaced by egui hover |
| `ButtonClass:Draw` | ported | egui button; `locked` as `Button::selectable` (`crates/pob-app/src/build/sidebar/mod.rs` `tab_buttons`); "+", "-", "x" drawn as text |
| `ButtonClass:OnKeyDown` | ported | egui buttons activate on Enter/Space when focused (`enterFunc`) |
| `ButtonClass:OnKeyUp` | ported | egui `clicked()` fires on release over the button |

### src/Classes/CheckBoxControl.lua

Rust counterpart: `egui::Checkbox` at each caller; labels drawn beside a box toggle it through `crates/pob-app/src/widgets/check.rs` `label_toggles`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `CheckBoxClass:CheckBoxControl` | ported | `egui::Checkbox` at callers (e.g. `crates/pob-app/src/tabs/config/widgets.rs` `check`) |
| `CheckBoxClass:IsMouseOver` | ported | `crates/pob-app/src/widgets/check.rs` `label_toggles` / `labeled`: clicking the label toggles the box (config options in `crates/pob-app/src/tabs/config/widgets.rs` `check`, Options, Gem Options, trade query options, Show Node Power) |
| `CheckBoxClass:Draw` | ported | egui check box; `borderFunc` as the changed-value border (`widgets.rs` `option_row`); state-dependent tooltips at callers |
| `CheckBoxClass:OnKeyDown` | ported | egui click handling |
| `CheckBoxClass:OnKeyUp` | ported | egui toggles on click and reports `changed()` |
| `CheckBoxClass:SetCheckImage` | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `image_check` / `emotion_images` |

### src/Classes/EditControl.lua

Rust counterpart: `crates/pob-app/src/widgets/edit.rs` `Edit`, a wrapper over `egui::TextEdit` (0.37) used at every text box (the gem name box, Notes and custom modifier text keep their own `TextEdit`s with custom layouters). egui provides caret movement, selection, clipboard, undo/redo and word-wise editing.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `lastLine` (local) | not ported | helper of Lua caret/scroll maths; egui TextEdit tracks rows itself |
| `newlineCount` (local) | not ported | helper of Lua caret/scroll maths; egui TextEdit tracks rows itself |
| `EditClass:EditControl` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit` (`singleline` / `multiline` / `number`), used by every text box except the gem name box, Notes and custom modifier text (which keep their own layouters) |
| `EditClass:SetText` | ported | callers resync the buffer while unfocused (e.g. `crates/pob-app/src/tabs/config/widgets.rs` `number`, `crates/pob-app/src/tabs/config/custom_mods.rs` `buffer`) |
| `EditClass:SetPlaceholder` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::placeholder` (grey hint and the base `numberInc` steps from) |
| `EditClass:SetProtected` | not ported | never called in `src/` |
| `EditClass:IsMouseOver` | not ported | SimpleGraphic host API replaced by egui hover |
| `EditClass:SelectAll` | ported | egui Ctrl+A; programmatic in `crates/pob-app/src/tabs/skills/gem_select.rs` `select_all` |
| `EditClass:GetSelText` | ported | egui copy/cut of the selection |
| `EditClass:ReplaceSel` | ported | egui TextEdit replaces the selection; filters applied by callers |
| `EditClass:Insert` | ported | egui TextEdit insertion with `char_limit` |
| `EditClass:ZoomText` | ported | `crates/pob-app/src/tabs/notes/mod.rs` `NotesTab::zoom` (line height 10 to 100, Ctrl+0 resets) |
| `EditClass:UpdateScrollBars` | not ported | replaced by egui TextEdit clipping and `ScrollArea` |
| `EditClass:ScrollCaretIntoView` | ported | egui keeps the cursor visible (single-line horizontal scroll; Notes and edit-item text inside a `ScrollArea`) |
| `EditClass:MoveCaretVertically` | ported | egui ArrowUp/ArrowDown in multi-line edits (PageUp/PageDown: behaviour row) |
| `EditClass:Draw` | ported | egui TextEdit drawing, hint text, selection, blinking cursor; gaps in the behaviour rows |
| `EditClass:OnFocusGained` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::show` (selects all when focused by keyboard or `default_focus`) |
| `EditClass:OnKeyDown` | ported | egui TextEdit key handling; gaps in the behaviour rows |
| `EditClass:OnKeyUp` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::show` / `number_inc` (Up/Down while focused, wheel while hovered unless "disable control scroll"; placeholder base, floor at 0 for `%D`/`^%d.`) |
| `EditClass:OnChar` | ported | egui text input; `crates/pob-app/src/widgets/edit.rs` `Filter::apply` keeps the Lua filter's characters |
| `EditClass:CreateUndoState` | ported | egui `TextEditState` undoer |
| `EditClass:RestoreUndoState` | ported | egui `TextEditState` undoer |
| `behaviour: caret Left/Right and Up/Down` | ported | egui `CCursorRange::on_key_press` |
| `behaviour: Home/End, Ctrl+Home/Ctrl+End` | ported | egui (begin/end of row; Ctrl for begin/end of text) |
| `behaviour: Ctrl+Left/Right word jumps` | ported | egui `ccursor_previous_word` / `ccursor_next_word` |
| `behaviour: Shift selection` | ported | egui (Shift with any caret key) |
| `behaviour: mouse drag selection` | ported | egui |
| `behaviour: double-click selection` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::show` (double-click selects the whole single-line text) |
| `behaviour: Ctrl+A` | ported | egui |
| `behaviour: Ctrl+C / Ctrl+X / Ctrl+V` | ported | egui Copy/Cut/Paste events; tab-level copy/paste handlers skip while a field has focus (`crates/pob-app/src/tabs/skills/mod.rs` `shortcuts`, `crates/pob-app/src/tabs/items/mod.rs` `copy_requested`) |
| `behaviour: right-click paste` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::show` (focus and `ViewportCommand::RequestPaste`) |
| `behaviour: Ctrl+Z / Ctrl+Y` | ported | egui undoer (Ctrl+Y and Ctrl+Shift+Z redo); tab undo shortcuts yield to a focused field |
| `behaviour: Backspace/Delete and Ctrl word delete` | ported | egui (Ctrl+Backspace / Ctrl+Delete delete a word) |
| `behaviour: PageUp/PageDown caret movement` | ported | `crates/pob-app/src/widgets/edit.rs` `page_key`, `move_caret_by_page` |
| `behaviour: Ctrl+click opens URL` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::show` / `holds_url` (`crate::links::open_url`) |
| `behaviour: numeric +/- buttons` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::number` ("+"/"-" buttons over the box's right end) |
| `behaviour: filter patterns` | ported | `crates/pob-app/src/widgets/edit.rs` `Filter` (`%D`, `^%-%d`, `^%d.`), including the top bar level box (`crates/pob-app/src/build/top_bar.rs`) |
| `behaviour: limit` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::limit` (e.g. config numbers 7, quality 2, level 3) |
| `behaviour: prompt` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::prompt` (drawn inside the box, e.g. "Level:", "Fetch Pages:") |
| `behaviour: clearable "x" button` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::clearable` (Calcs, Config, Compare config/import/folder search, Import code, item DB, notable DB, spectre library, tree search, build list, mod browser) |
| `behaviour: ^ colour codes rendered in the text` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::show` layouter (`format::append_keeping_escapes`) |
| `behaviour: inactiveText` | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `colored_lines` (parse-state colours, Alt strips codes) |
| `behaviour: inactiveCol / textCol` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::show` (^8 grey unfocused, ^7 white focused, ^9 disabled) |
| `behaviour: Enter (enterFunc / newline)` | ported | multi-line inserts a newline; single-line Enter runs the action where Lua sets `enterFunc` (`crates/pob-app/src/tabs/import/mod.rs`, `crates/pob-app/src/tabs/party/mod.rs`, `crates/pob-app/src/tabs/compare/import.rs`) |
| `behaviour: Escape` | ported | egui drops focus on Escape |
| `behaviour: scroll bars on multi-line edits` | ported | custom modifier text in a `ScrollArea` (`crates/pob-app/src/tabs/config/custom_mods.rs` `draw_block`); Notes and edit-item text already were |
| `behaviour: lineHeight` | ported | Notes `line_height`, custom modifiers `text_font` |
| `behaviour: allowZoom (Ctrl +/-/0, Ctrl+wheel)` | ported | `crates/pob-app/src/tabs/notes/mod.rs` `NotesTab::zoom` |
| `behaviour: paste replaces bytes 128-255 with "?"` | not ported | egui edits hold UTF-8 text; the substitution exists because SimpleGraphic text is byte-based |
| `behaviour: pasteFilter` | not ported | folded into item parsing: `crates/pob-items/src/item/mod.rs` sanitises the raw text (`sanitise_text`) |
| `behaviour: borderFunc` | ported | config changed-value borders in `crates/pob-app/src/tabs/config/widgets.rs` `option_row` |

### src/Classes/ResizableEditControl.lua

Rust counterpart: `crates/pob-app/src/tabs/config/custom_mods.rs` (`draw_block`, `dragger`). The other Lua use (ConfigTab `text` options with `resizable`) has no option in PoE2's `ConfigOptions.lua`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ResizableEditClass:ResizableEditControl` | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `draw_block` (height 80, min 40, max 600) |
| `ResizableEditControl: draggerHeight onRightClick` | ported | `custom_mods.rs` `dragger` (right click switches between min and max height) |
| `ResizableEditClass:Draw` | ported | `custom_mods.rs` `draw_block` |
| `ResizableEditClass:SetBoundedDrag` | ported | `custom_mods.rs` `dragger` (height follows the pointer) |
| `ResizableEditClass:SetWidth` | not ported | every PoE2 use has min width = max width (344), so width never changes |
| `ResizableEditClass:SetHeight` | ported | clamp in `custom_mods.rs` `dragger` |

### src/Classes/DropDownControl.lua

Rust counterpart: `crates/pob-app/src/widgets/dropdown.rs` `Dropdown` (box, list in a foreground area, type-to-search through `widgets/search.rs`), used at every dropdown.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `drawStrikethrough` (local) | ported | trade listing dropdown `crates/pob-app/src/tabs/trade/row_ui.rs` (strikethrough on negative scores) |
| `DropDownClass:DropDownControl` | ported | `crates/pob-app/src/widgets/dropdown.rs` `Dropdown`, used for every dropdown |
| `DropDownClass:DropIndexToListIndex` | ported | `crates/pob-app/src/widgets/dropdown.rs` `SearchState::row_to_index` (`widgets/search.rs`) |
| `DropDownClass:ListIndexToDropIndex` | ported | `crates/pob-app/src/widgets/dropdown.rs` `SearchState::index_to_row` (`widgets/search.rs`) |
| `DropDownClass:GetDropCount` | ported | `crates/pob-app/src/widgets/dropdown.rs` `SearchState::row_count`; "<No matches>" in `draw_list` |
| `DropDownClass:DrawSearchHighlights` | ported | `crates/pob-app/src/widgets/dropdown.rs` `draw_row` |
| `DropDownClass:SelByValue` | not ported | Lua runtime plumbing; callers pass the current index to `Dropdown::show` |
| `DropDownClass:GetSelValueByKey` | not ported | Lua runtime plumbing; callers hold typed selections |
| `DropDownClass:GetSelValue` | not ported | Lua runtime plumbing; callers hold typed selections |
| `DropDownClass:SetSel` | ported | entry clicks produce the caller's change/action (`selFunc`) |
| `DropDownClass:ScrollSelIntoView` | ported | `crates/pob-app/src/widgets/dropdown.rs` `scroll_into_view` / `draw_list` |
| `DropDownClass:IsMouseOver` | not ported | SimpleGraphic host API replaced by egui hover |
| `DropDownClass:Draw` | ported | `crates/pob-app/src/widgets/dropdown.rs` `paint_box` / `draw_list` / `draw_row` (box, arrow, list with hover/selected highlight, opens upward when there is more room above, at most 20 rows; `detail` after the label with its colours, strikethrough) |
| `DropDownClass:OnChar` | ported | `crates/pob-app/src/widgets/dropdown.rs` `open_keys` (typing searches the open list) |
| `DropDownClass:OnKeyDown` | ported | `crates/pob-app/src/widgets/dropdown.rs` `Dropdown::show_with` / `open_keys` (click opens/closes, outside click and Escape close, Up/Down/Enter in the open list) |
| `DropDownClass:OnKeyUp` | ported | `crates/pob-app/src/widgets/dropdown.rs` `closed_keys` (wheel over a closed dropdown unless "disable control scroll", Up/Down while hovered); `step_selection` |
| `DropDownClass:GetHoverIndex` | ported | callers test entry `hovered()` (e.g. item slot entry tooltips in `crates/pob-app/src/tabs/items/slots_ui.rs`) |
| `DropDownClass:SetList` | not ported | Lua runtime plumbing; lists are rebuilt each frame |
| `DropDownClass:CheckDroppedWidth` | ported | `crates/pob-app/src/widgets/dropdown.rs` `list_width` with `Dropdown::fit_entries` / `fit_entries_up_to` (`enableDroppedWidth` / `maxDroppedWidth`), set at the 23 dropdowns Lua enables it on. Test: `dropped_width_fits_the_widest_entry_up_to_the_maximum` |
| `behaviour: per-entry tooltips (tooltipFunc "HOVER")` | ported | per caller, e.g. `crates/pob-app/src/tabs/config/widgets.rs` `list`, `crates/pob-app/src/tabs/items/slots_ui.rs` |
| `behaviour: box tooltip (tooltipFunc "BODY")` | ported | per caller, e.g. `widgets.rs` `list` (tooltip of the selected value) |
| `behaviour: drag target highlight (otherDragSource)` | ported | `crates/pob-app/src/widgets/dropdown.rs` `Dropdown::drop_target` / `paint_box`, used by `tabs/items/slots_ui.rs` and the minion item-set dropdown |

### src/Classes/ListControl.lua

Rust counterpart: `crates/pob-app/src/widgets/list.rs` (`List` keys and focus, `frame`, row drag/reorder/drop helpers, `drag_text`), used by every list; rows are drawn by each list's own egui code (e.g. `crates/pob-app/src/tabs/items/list_ui.rs`, `crates/pob-app/src/tabs/skills/group_list.rs`, `crates/pob-app/src/tabs/tree/power/list_ui.rs` `table`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ListClass:ListControl` | ported | per-list egui code listed above, rows inside `ScrollArea`s |
| `ListClass:SelectIndex` | ported | per-list selection state (e.g. `list_ui.rs` `ListState::selected`) |
| `ListClass:GetColumnProperty` | not ported | Lua runtime plumbing (function-or-value column properties) |
| `ListClass:IsMouseOver` | not ported | SimpleGraphic host API replaced by egui hover |
| `ListClass:GetRowRegion` | not ported | SimpleGraphic host API replaced by egui layout |
| `ListClass:Draw` | ported | rows with selected/hover/stripe colours, hover tooltips (`AddValueTooltip`, e.g. `list_ui.rs` `row` `on_hover`), `defaultText` (`list_ui.rs` `EMPTY_TEXT`, `db_ui.rs`), drop insertion line (`list_ui.rs`, `group_list.rs`); gaps in the behaviour rows |
| `ListClass:OnKeyDown` | ported | click selects and starts a drag (`Sense::click_and_drag`); keyboard gaps in the behaviour rows |
| `ListClass:OnKeyUp` | ported | drops complete through `dnd_release_payload`; wheel scrolling through `ScrollArea` |
| `ListClass:GetHoverIndex` | ported | per-list hovered state (e.g. `list_ui.rs` `state.hovered`) |
| `ListClass:GetHoverValue` | ported | per-list hovered state |
| `behaviour: drag reorder within a list` | ported | `crates/pob-app/src/widgets/list.rs` `reorder_row` / `reorder_target` / `apply_reorder`, in every reorderable list (items, socket groups, config/item/skill/shared sets, loadouts, passive trees, minions) |
| `behaviour: drag between lists (dragTargetList)` | ported | item DB/list to item list and slots (`db_ui.rs`, `list_ui.rs`, `slots_ui.rs` `slot_drop`), item sets and shared sets (`sets_ui.rs`, `shared_sets.rs`), spectre library lists |
| `behaviour: dragged row label at the cursor (showDragText)` | ported | `crates/pob-app/src/widgets/list.rs` `drag_text` / `paint_drag_text` |
| `behaviour: drop-target list tint` | ported | `crates/pob-app/src/widgets/list.rs` `frame` (green border and fill while the list can take the drag) |
| `behaviour: Delete / Backspace deletes the selected row` | ported | `crates/pob-app/src/widgets/list.rs` `ListKeys::delete`, wired to each list's `OnSelDelete` |
| `behaviour: Ctrl+C copies the selected row` | ported | items (`crates/pob-app/src/tabs/items/mod.rs` `copy_requested`), socket groups (`crates/pob-app/src/tabs/skills/mod.rs` `shortcuts`) |
| `behaviour: Ctrl+X / Ctrl+C / Ctrl+V cut-copy-paste of builds` | ported | `crates/pob-app/src/build_list/mod.rs` with `crates/pob-app/src/build_list/transfer.rs` `paste` |
| `behaviour: keyboard Up/Down/Home/End navigation` | ported | `crates/pob-app/src/widgets/list.rs` `List::keys` / `nav_target` (wrapping Up/Down, Home/End, selection scrolled into view), in every list |
| `behaviour: double-click (OnSelClick doubleClick)` | ported | `double_clicked()` in build list, item list/DB, config/item/skill sets, loadouts manage, spectre library, mod browser |
| `behaviour: column headers and sorting (colLabels, ReSort)` | ported | `crates/pob-app/src/tabs/tree/power/list_ui.rs` `table` (`header_clicked` on sortable columns) |
| `behaviour: wheel / Shift+wheel scrolling` | ported | egui `ScrollArea` (Shift+wheel scrolls horizontally) |

### src/Classes/ScrollBarControl.lua

Rust counterpart: `crates/pob-app/src/widgets/scroll.rs` `ScrollBar` (and `Scroll`, a scroll area drawn with it) where Lua had a `ScrollBarControl` of its own: the side bar stats, the About text, the Calcs sections and the breakdown popup; other lists keep egui `ScrollArea` bars (hidden while content fits). PageUp/PageDown in the same file.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ScrollBarClass:ScrollBarControl` | ported | `egui::ScrollArea` (auto-hidden bars match `autoHide`) |
| `ScrollBarClass:SetContentDimension` | not ported | replaced by egui `ScrollArea` content measurement |
| `ScrollBarClass:SetOffset` | ported | `ScrollArea` offsets; manual offset in `crates/pob-app/src/tabs/calcs/breakdown/view.rs` |
| `ScrollBarClass:Scroll` | ported | wheel scrolling through `ScrollArea` |
| `ScrollBarClass:ScrollIntoView` | ported | `Response::scroll_to_me` (`crates/pob-app/src/tabs/items/slots_ui.rs`) |
| `ScrollBarClass:SetOffsetFromKnobPos` | ported | egui handle dragging |
| `ScrollBarClass:GetKnobPosForOffset` | ported | egui handle position |
| `ScrollBarClass:IsMouseOver` | not ported | SimpleGraphic host API replaced by egui hover |
| `ScrollBarClass:Draw` | ported | egui scroll bar track and handle |
| `ScrollBarClass:OnKeyDown` | ported | `crates/pob-app/src/widgets/scroll.rs` `ScrollBar::press` / `repeat` (arrows step and repeat after 500 ms every 50 ms, the track pages one knob length, the knob drags), used through `Scroll` by the side bar stats, About text and Calcs sections, and by the breakdown popup; Lua comparison `widgets/scroll/tests.rs` `clicks_match_scroll_bar_control`. Other lists keep egui's bar |
| `ScrollBarClass:OnKeyUp` | ported | end of handle drag, wheel scrolling |
| `ScrollBarClass:IsScrollDownKey` | ported | `crates/pob-app/src/widgets/scroll.rs` `page_keys_to_wheel` / `inject_wheel` (an unused PageDown becomes one wheel step for the scroll area under the pointer) |
| `ScrollBarClass:IsScrollUpKey` | ported | `crates/pob-app/src/widgets/scroll.rs` `page_keys_to_wheel` / `inject_wheel` (an unused PageUp becomes one wheel step for the scroll area under the pointer) |

### src/Classes/SliderControl.lua

Rust counterpart: `crates/pob-app/src/widgets/slider.rs` `Slider`, used at every slider.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SliderClass:SliderControl` | ported | `crates/pob-app/src/widgets/slider.rs` `Slider`, at every slider (Options affix quality, item range sliders, craft affix sliders, corrupt rolls, trade weights) |
| `SliderClass:IsMouseOver` | not ported | SimpleGraphic host API replaced by egui hover |
| `SliderClass:GetKnobTravel` | not ported | replaced by egui slider geometry |
| `SliderClass:SetVal` | ported | `crates/pob-app/src/widgets/slider.rs` `Slider::show` (clamped to 0..1; callers react to `changed()`) |
| `SliderClass:GetDivVal` | ported | `crates/pob-app/src/widgets/slider.rs` `div_val` (used by `crates/pob-app/src/tabs/items/display_craft.rs` `affix_for`) |
| `SliderClass:SetValFromKnobX` | ported | `crates/pob-app/src/widgets/slider.rs` `Slider::show` (drag keeps the grab offset; a track click jumps there) |
| `SliderClass:GetKnobXForVal` | ported | `crates/pob-app/src/widgets/slider.rs` `Slider::show` / `paint` |
| `SliderClass:Draw` | ported | `crates/pob-app/src/widgets/slider.rs` `paint` (tier ticks and the up/down arrow knob with `div_count`) |
| `SliderClass:OnKeyDown` | ported | `crates/pob-app/src/widgets/slider.rs` `Slider::show` (click on the track jumps there and drags) |
| `SliderClass:OnKeyUp` | ported | `crates/pob-app/src/widgets/slider.rs` `Slider::show` (wheel 0.05 / Shift 0.25 / Ctrl 0.01, flipped by "invert slider scroll"; arrow keys while focused) |
| `behaviour: hover/drag tooltip of the value under the pointer` | ported | `crates/pob-app/src/widgets/slider.rs` `Slider::tooltip` (craft affix slider: `crates/pob-app/src/tabs/items/display_craft.rs` `affix_tooltip`) |

### src/Classes/TextListControl.lua

Rust counterpart: the side bar stat list `crates/pob-app/src/build/sidebar/stat_list.rs` `show` (label column right-aligned at 170 px, value to its right, in a `crates/pob-app/src/widgets/scroll.rs` `Scroll`), and the About popup's changelog/help text (`crates/pob-app/src/about/mod.rs`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `TextListClass:TextListControl` | ported | `crates/pob-app/src/build/sidebar/stat_list.rs` `show` |
| `TextListClass:IsMouseOver` | not ported | SimpleGraphic host API replaced by egui hover |
| `TextListClass:Draw` | ported | `crates/pob-app/src/build/sidebar/stat_list.rs` `show` (underlined breakdown values, `hoveredLine`), in `crates/pob-app/src/widgets/scroll.rs` `Scroll` |
| `TextListClass:OnKeyDown` | ported | `crates/pob-app/src/build/sidebar/breakdown.rs` `SidebarBreakdown::update` (any mouse button on a line pins its breakdown) |
| `TextListClass:OnKeyUp` | ported | wheel scrolling through `ScrollArea` |
| `behaviour: Shift+wheel jumps between sections (changelog/help)` | ported | `crates/pob-app/src/about/mod.rs` `AboutPopup::list` (also a "Jump to section" dropdown) |

### src/Classes/DraggerControl.lua

Rust counterpart: `crates/pob-app/src/tabs/config/custom_mods.rs` `dragger` (its only Lua user is ResizableEditControl).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `DraggerClass:DraggerControl` | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `dragger` |
| `DraggerClass:SetImage` | not ported | never called in `src/` |
| `DraggerClass:IsMouseOver` | not ported | SimpleGraphic host API replaced by egui hover |
| `DraggerClass:Draw` | ported | `dragger` draws the box with "//" and a white border on hover/drag |
| `DraggerClass:OnKeyDown` | ported | `Sense::click_and_drag` drag start |
| `DraggerClass:OnKeyUp` | ported | drag end; right click via `secondary_clicked` |

## Calculation engine: offence, defence, triggers, perform

### src/Modules/CalcOffence.lua

Rust counterpart: `crates/pob-calc/src/offence/` (`mod.rs` `offence` runs one module per Lua section in Lua order against a shared `Ctx` holding the Lua locals). No `todo!()`/`unimplemented!()`/"not ported" markers in pob-calc; every output/breakdown key and mod name the Lua writes or reads is present (literal or `format!`-built).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `damageStatsForTypes` (memoising metatable) | ported | `crates/pob-calc/src/offence/helpers.rs` `damage_stats_for_types` |
| `processDamageConversion` | ported | `crates/pob-calc/src/offence/helpers.rs` `process_damage_conversion` |
| `selfHitHandlers["Heartbound Loop"]` | ported | `crates/pob-calc/src/offence/self_hit.rs` `heartbound_loop` |
| `selfHitHandlers["Trauma"]` | ported | `crates/pob-calc/src/offence/self_hit.rs` `trauma` |
| `calcConvertedDamage` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_converted_damage` |
| `calcGainedDamage` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_gained_damage` |
| `calcDamage` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_damage` |
| `calcAreaMod` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_area_mod` |
| `calcRadius` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_radius` |
| `calcMoltenStrikeTertiaryRadius` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_molten_strike_tertiary_radius` |
| `calcRadiusBreakpoints` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_radius_breakpoints` |
| `setMoltenStrikeTertiaryRadiusBreakdown` (with inner `calc`, `findBreakpoint`) | ported | `crates/pob-calc/src/offence/helpers.rs` `set_molten_strike_tertiary_radius_breakdown` (closures `calc`, `find_breakpoint`) |
| `calcCrossbowReloadTime` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_crossbow_reload_time` |
| `calcCrossbowAmmoStats` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_crossbow_ammo_stats` |
| `calcSkillCooldown` (global) | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_skill_cooldown` |
| `calcWarcryCastTime` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_warcry_cast_time` |
| `calcBuffExpirationMult` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_buff_expiration_mult` |
| `calcSkillDuration` (global) | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_skill_duration` |
| `calcPenResist` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_pen_resist` |
| `calcHitResist` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_hit_resist` |
| `getEffectiveRoll` | ported | `crates/pob-calc/src/offence/leech_roll.rs` `get_effective_roll` |
| `calcEffectiveInstanceRoll` | ported | `crates/pob-calc/src/offence/leech_roll.rs` `calc_effective_instance_roll` |
| `getDmgTypeLeechPercent` | ported | `crates/pob-calc/src/offence/helpers.rs` `get_dmg_type_leech_percent` |
| `calcHandEffectiveLeech` | ported | `crates/pob-calc/src/offence/leech_roll.rs` `calc_hand_effective_leech` |
| `calcPooledDualWieldLeech` | ported | `crates/pob-calc/src/offence/leech_roll.rs` `calc_pooled_dual_wield_leech` |
| `calcs.offence` (entry, showAverage/notAverage, disabled skill) | ported | `crates/pob-calc/src/offence/mod.rs` `offence` |
| `calcs.offence: Calculate armour break` | ported | `crates/pob-calc/src/offence/setup.rs` `run` |
| `calcs.offence` local `getSkillNameFromFlag` | ported | `crates/pob-calc/src/offence/helpers.rs` `get_skill_name_from_flag` |
| `calcs.offence` local `calcAreaOfEffect` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_area_of_effect` / `calc_tertiary_radius` |
| `calcs.offence` local `calcResistForType` | ported | `crates/pob-calc/src/offence/helpers.rs` `calc_resist_for_type` |
| `calcs.offence` local `runSkillFunc` | ported | `crates/pob-calc/src/offence/pre_damage.rs` `pre_damage_func` (all 15 `preDamageFunc` skills plus EnemyExplode/MinionInstability); `initialFunc`/`preSkillTypeFunc`/`preDotFunc` call sites omitted because no granted effect defines them |
| `calcs.offence` local `modHasSkillType` | ported | `crates/pob-calc/src/offence/helpers.rs` `mod_has_skill_type` |
| `calcs.offence: skill conditions (SkillIsTriggered/Focused)` | ported | `crates/pob-calc/src/offence/setup.rs` `set_skill_conditions` |
| `calcs.offence: Update skill data` | ported | `crates/pob-calc/src/offence/setup.rs` `apply_skill_data_mods` |
| `calcs.offence: Add addition stat bonuses (Transfiguration, Nightblade)` | ported | `crates/pob-calc/src/offence/setup.rs` `add_transfiguration`, `add_nightblade` |
| `calcs.offence: set other limits / flask scaling` | ported | `crates/pob-calc/src/offence/setup.rs` `set_limits_and_flasks` |
| `calcs.offence: Energy Blade weapon data` | ported | `crates/pob-calc/src/offence/setup.rs` `apply_energy_blade` |
| `calcs.offence: account for Battlemage / Spellblade` | ported | `crates/pob-calc/src/offence/setup.rs` `apply_battlemage`, `apply_spellblade` |
| `calcs.offence: Tactician "Watch How I Do It" parent main hand damage` | ported | `crates/pob-calc/src/offence/setup.rs` `apply_parent_main_hand_damage` |
| `calcs.offence: Gemling "Integrated Efficiency"` (with local `lookupModData`) | ported | `crates/pob-calc/src/offence/setup.rs` `apply_integrated_efficiency` |
| `calcs.offence: mod conversions (Spiritual Aid/Command, Inspiring Ally, Crown of Eyes, thorns, bow mastery, Fortifying Cry, Kaltenhalt, projectile speed, Rigwald's Curse, Law of the Wilds, Corona Solaris, Wreath of Phrecia, Slavedriver's Hand, Galvanic Arrow)` | ported | `crates/pob-calc/src/offence/setup_conversions.rs` `run` |
| `calcs.offence: Barrage / projectile-count DPS multiplier` | ported | `crates/pob-calc/src/offence/setup_repeats.rs` `barrage` |
| `calcs.offence` local `repeatSkillTypesCheck` and repeat multipliers | ported | `crates/pob-calc/src/offence/setup_repeats.rs` `repeats` |
| `calcs.offence: wand/dagger base damage to spells` | ported | `crates/pob-calc/src/offence/setup.rs` `add_weapon_type_damage_to_spells` |
| `calcs.offence: Crossbow calculations (ammo stats for bolt skills)` | ported | `crates/pob-calc/src/offence/setup.rs` `apply_crossbow_ammo` |
| `calcs.offence: Grenade activate twice / Dual wield DPS multiplier` | ported | `crates/pob-calc/src/offence/setup.rs` `run` |
| `calcs.offence: seal bonuses` | ported | `crates/pob-calc/src/offence/setup.rs` `apply_seals` |
| `calcs.offence: random physical damage conversion (physMode)` | ported | `crates/pob-calc/src/offence/setup.rs` `apply_random_phys` |
| `calcs.offence: momentum stacks` | ported | `crates/pob-calc/src/offence/setup.rs` `apply_momentum` |
| `calcs.offence: Calculate skill type stats (minions, chains, projectiles, split/fork/pierce, melee range, area, auras, reservation, curses, perfect timing, minion revival, warcry effect, hazards, remnants, ice crystals)` | ported | `crates/pob-calc/src/offence/skill_stats.rs` `run` |
| `calcs.offence: skill type stats (traps, cooldowns, stored uses, mines incl. additional mine throw and trap/mine interaction, totems, brands, corpse life)` | ported | `crates/pob-calc/src/offence/deployables.rs` `run` |
| `calcs.offence: Skill duration` | ported | `crates/pob-calc/src/offence/duration.rs` `run` / `extra_duration` |
| `calcs.offence: Skill uptime` | ported | `crates/pob-calc/src/offence/duration.rs` |
| `calcs.offence: Calculate costs` | ported | `crates/pob-calc/src/offence/costs.rs` `run` |
| `calcs.offence: Eldritch Battery payable mana pool / Sacrificial Zeal` | ported | `crates/pob-calc/src/offence/costs.rs` |
| `calcs.offence: Handle corpse and enemy explosions` | ported | `crates/pob-calc/src/offence/pre_damage.rs` `run`, `enemy_explode` |
| `calcs.offence: Cache global damage disabling flags` | ported | `crates/pob-calc/src/offence/conversion.rs` `run` |
| `calcs.offence: Calculate damage conversion percentages` | ported | `crates/pob-calc/src/offence/conversion.rs` `run` |
| `calcs.offence: Configure damage passes` | ported | `crates/pob-calc/src/offence/passes.rs` `build` |
| `calcs.offence` local `combineStat` | ported | `crates/pob-calc/src/offence/passes.rs` `combine_stat` (unused `"ADD"` mode omitted) |
| `calcs.offence: Calculate how often you hit (accuracy, hit chance, enemy block, Precise Technique)` | ported | `crates/pob-calc/src/offence/accuracy.rs` `run_pass` |
| `calcs.offence: Calculate attack/cast speed (incl. crossbow reload, trauma stacks)` | ported | `crates/pob-calc/src/offence/speed.rs`, `crates/pob-calc/src/offence/trauma.rs` `sustainable_trauma` |
| `calcs.offence: Other Misc DPS multipliers / Mantra of Flames` | ported | `crates/pob-calc/src/offence/speed_combine.rs` |
| `calcs.offence: Combine hit chance and attack speed, hit time` | ported | `crates/pob-calc/src/offence/speed_combine.rs` |
| `calcs.offence: Grab quantity multiplier, movement speed while using skill` | ported | `crates/pob-calc/src/offence/speed_combine.rs` |
| `calcs.offence` local `calcAncestralBoost` | ported | `crates/pob-calc/src/offence/boost.rs` `calc_ancestral_boost` |
| `calcs.offence` local `calcCombinedAncestralBoost` | ported | `crates/pob-calc/src/offence/boost.rs` `calc_combined_ancestral_boost` |
| `calcs.offence` local `useThisResist` | ported | `crates/pob-calc/src/offence/hit_resist.rs` |
| `calcs.offence: Exerted Attack members (warcry exerts, uptimes)` | ported | `crates/pob-calc/src/offence/warcry.rs` `run_pass` |
| `calcs.offence: ruthless blows` | ported | `crates/pob-calc/src/offence/boost.rs` `ruthless_blows` |
| `calcs.offence: Empowered / Ancestrally Boosted Attack Uptime` | ported | `crates/pob-calc/src/offence/boost.rs` |
| `calcs.offence: Explosive Arrow fuses (grantedEffect.explosiveArrowFunc)` | not ported | never runs: no granted effect in `src/Data` is named "Explosive Arrow" and none defines `explosiveArrowFunc` (noted in `offence/warcry.rs`) |
| `calcs.offence: Calculate crit chance, crit multiplier, and their combined effect` | ported | `crates/pob-calc/src/offence/crit.rs` `run_pass` |
| `calcs.offence: triple / double damage chance` | ported | `crates/pob-calc/src/offence/crit.rs` |
| `calcs.offence: triggered skills overlapping for their duration` | ported | `crates/pob-calc/src/offence/crit.rs` |
| `calcs.offence: Calculate culling DPS / reservation DPS multipliers` | ported | `crates/pob-calc/src/offence/hit.rs` |
| `calcs.offence: Calculate base hit damage (gain table, converted/gained damage)` | ported | `crates/pob-calc/src/offence/hit.rs` `run_pass` |
| `calcs.offence: Calculate hit damage for each damage type (crit/non-crit passes)` | ported | `crates/pob-calc/src/offence/hit_damage.rs` |
| `calcs.offence: Apply enemy resistances and damage taken modifiers` | ported | `crates/pob-calc/src/offence/hit_resist.rs` |
| `calcs.offence: damage type percentages / highest damage type condition` | ported | `crates/pob-calc/src/offence/hit.rs` |
| `calcs.offence: Leech (per-hand): % leeched, capped leechable damage per pass, duration, instances, base leech; gain on hit, gain on kill` | ported | `crates/pob-calc/src/offence/hit_leech.rs` `run` (per-pass leechable damage in `hit_damage.rs`) |
| `calcs.offence: Enemy Regeneration Rate` | ported | `crates/pob-calc/src/offence/hit.rs` |
| `calcs.offence: Calculate average damage and final DPS` | ported | `crates/pob-calc/src/offence/hit_average.rs` |
| `calcs.offence: Calculate PvP values` | ported | `crates/pob-calc/src/offence/hit_pvp.rs` |
| `calcs.offence: Combine crit stats, average damage and DPS (DisplayDamage, TotalDPS breakdown, crossbow, summon speed)` | ported | `crates/pob-calc/src/offence/combine.rs` `run` |
| `calcs.offence: Leech (combined): combine hands, leech amount and enemy leech resistance, rates, keystones, breakdowns` | ported | `crates/pob-calc/src/offence/leech_combined.rs` `run` |
| `calcs.offence: Calculate ailment thresholds` | ported | `crates/pob-calc/src/offence/ailments/mod.rs` `run` |
| `calcs.offence` local `checkWeapon1HFlags` | ported | `crates/pob-calc/src/offence/ailments/source.rs` |
| `calcs.offence` local `canDoAilment` | ported | `crates/pob-calc/src/offence/ailments/source.rs` |
| `calcs.offence` local `calcAverageUnmitigatedSourceDamage` | ported | `crates/pob-calc/src/offence/ailments/source.rs` |
| `calcs.offence` local `calcMinMaxUnmitigatedAilmentSourceDamage` | ported | `crates/pob-calc/src/offence/ailments/source.rs` |
| `calcs.offence` local `calcMinMaxPoiseSourceDamage` | ported | `crates/pob-calc/src/offence/ailments/source.rs` |
| `calcs.offence` local `calcAilmentDamage` | ported | `crates/pob-calc/src/offence/ailments/source.rs` |
| `calcs.offence` local `calcDamagingAilmentOutputs` | ported | `crates/pob-calc/src/offence/ailments/damaging.rs` |
| `calcs.offence: Knockback, flat ailment chance on crit, poise debuffs, scaling threshold ailment chance` | ported | `crates/pob-calc/src/offence/ailments/chance.rs` |
| `calcs.offence: Apply elemental exposure from skill / user ailmentMode config` | ported | `crates/pob-calc/src/offence/ailments/chance.rs`, `crates/pob-calc/src/offence/ailments/mod.rs` |
| `calcs.offence: Calculate damaging ailment values (Bleed, Poison, Ignite)` | ported | `crates/pob-calc/src/offence/ailments/damaging.rs` |
| `nonDamagingAilmentsConfig.Chill.effect / .thresh` | ported | `crates/pob-calc/src/offence/ailments/non_damaging.rs` |
| `nonDamagingAilmentsConfig.Shock.effect / .thresh` | ported | `crates/pob-calc/src/offence/ailments/non_damaging.rs` |
| `calcs.offence: Calculate non-damaging ailments effect and duration modifiers (Freeze, Chill, Shock)` | ported | `crates/pob-calc/src/offence/ailments/non_damaging.rs` |
| `calcs.offence: knockback chance/distance, enemy stun modifiers, impale` | ported | `crates/pob-calc/src/offence/ailments/stun_impale.rs` |
| `calcs.offence: Combine secondary effect stats` | ported | `crates/pob-calc/src/offence/ailments/mod.rs` |
| `calcs.offence: Calculate DPS for Decay effect` | ported | `crates/pob-calc/src/offence/dot.rs` |
| `calcs.offence: Calculate skill DOT components (incl. burning ground)` | ported | `crates/pob-calc/src/offence/dot.rs` |
| `calcs.offence: cost per second for link skills` | ported | `crates/pob-calc/src/offence/dot.rs` |
| `calcs.offence: Self hit dmg calcs` | ported | `crates/pob-calc/src/offence/self_hit.rs` `run` |
| `calcs.offence: Calculate combined DPS estimate, including DoTs` | ported | `crates/pob-calc/src/offence/dps.rs` `run` |
| `calcs.offence: Parry Stats` | ported | `crates/pob-calc/src/offence/dps.rs` |

### src/Modules/CalcDefence.lua

Rust counterpart: `crates/pob-calc/src/defence/` (`mod.rs` `defence`, `basics.rs`, `pools.rs`, `resists.rs`, `block.rs`, `primary.rs`, `recovery.rs`, `misc.rs`) and `crates/pob-calc/src/defence/ehp/` for damage taken and `calcs.buildDefenceEstimations`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `calcs.hitChance` | ported | `crates/pob-calc/src/defence/basics.rs` `hit_chance` |
| `calcs.monsterHitChance` | ported | `crates/pob-calc/src/defence/basics.rs` `monster_hit_chance` |
| `calcs.deflectChance` | ported | `crates/pob-calc/src/defence/basics.rs` `deflect_chance` |
| `calcs.armourReductionF` | ported | `crates/pob-calc/src/defence/basics.rs` `armour_reduction_f` |
| `calcs.armourReduction` | ported | `crates/pob-calc/src/defence/basics.rs` `armour_reduction` |
| `calcs.doActorLifeManaSpirit` | ported | `crates/pob-calc/src/defence/pools.rs` `do_actor_life_mana_spirit` |
| `calcs.doActorDarkness` | ported | `crates/pob-calc/src/defence/pools.rs` `do_actor_darkness` |
| `calcs.getActiveSkillCount` | ported | `crates/pob-calc/src/defence/mod.rs` `get_active_skill_count` (Vaal gem branch omitted: PoE2 data has no Vaal gems) |
| `calcs.doActorLifeManaSpiritReservation` | ported | `crates/pob-calc/src/defence/pools.rs` `do_actor_life_mana_spirit_reservation` |
| `calcs.applyDmgTakenConversion` | ported | `crates/pob-calc/src/defence/ehp/damage_taken.rs` `apply_dmg_taken_conversion` |
| `damageMitigationMultiplierForType` | ported | `crates/pob-calc/src/defence/ehp/damage_taken.rs` `damage_mitigation_multiplier_for_type` |
| `calcs.takenHitFromDamage` | ported | `crates/pob-calc/src/defence/ehp/damage_taken.rs` `taken_hit_from_damage` |
| `calcLifeHitPoolWithLossPrevention` | ported | `crates/pob-calc/src/defence/ehp/pools.rs` `calc_life_hit_pool_with_loss_prevention` |
| `calcs.reducePoolsByDamage` | ported | `crates/pob-calc/src/defence/ehp/pools.rs` `reduce_pools_by_damage` |
| `incomingDamageBreakdown` | ported | `crates/pob-calc/src/defence/ehp/pools.rs` `incoming_damage_breakdown` |
| `calcRecoup` | ported | `crates/pob-calc/src/defence/recovery.rs` `calc_recoup` |
| `calcs.defence` (entry) | ported | `crates/pob-calc/src/defence/mod.rs` `defence` |
| `calcs.defence: Action Speed` | ported | `crates/pob-calc/src/defence/mod.rs` `defence` |
| `calcs.defence: Armour defence types for conditionals (per-item outputs)` | ported | `crates/pob-calc/src/defence/primary.rs` `armour_item_outputs` |
| `calcs.defence: Resistances (conversion mods, Melding of the Flesh, truncation, Unnatural Resilience, totems)` | ported | `crates/pob-calc/src/defence/resists.rs` `resistances` |
| `calcs.defence: Block` | ported | `crates/pob-calc/src/defence/block.rs` `block` |
| `calcs.defence: defence conversions (Armour/ES mastery, Jiquani's Thesis, Waveshaper, Kurgal's Gaze, overcapped cold res)` | ported | `crates/pob-calc/src/defence/primary.rs` `defence_conversions` |
| `calcs.defence: Primary defences (ES, evasion, armour, ward, ES recovery cap, evade/deflect chance)` | ported | `crates/pob-calc/src/defence/primary.rs` `primary_defences` |
| `calcs.defence: Dodge / spell suppression` | ported | `crates/pob-calc/src/defence/block.rs` `suppression_and_dodge` |
| `calcs.defence: Calculate life/mana pools, reservations, darkness` | ported | `crates/pob-calc/src/defence/mod.rs` `defence` (calls `pools.rs`) |
| `calcs.defence: Arcane Surge (Force of Will)` | ported | `crates/pob-calc/src/defence/recovery.rs` `arcane_surge` |
| `calcs.defence: Recovery modifiers` | ported | `crates/pob-calc/src/defence/recovery.rs` `recovery` |
| `calcs.defence: Regeneration` | ported | `crates/pob-calc/src/defence/recovery.rs` `regeneration` |
| `calcs.defence: Energy Shield Recharge` | ported | `crates/pob-calc/src/defence/recovery.rs` `energy_shield_recharge` |
| `calcs.defence: Recoup` | ported | `crates/pob-calc/src/defence/recovery.rs` `recoup`, `sacrosanctum` |
| `calcs.defence: Damage Reduction, movement/weapon swap speed, recovery on block, avoidances, ailment immunities, Ancestral Vision, ailment duration on self` | ported | `crates/pob-calc/src/defence/misc.rs` `misc` |
| `numberOfHitsToDie` | ported | `crates/pob-calc/src/defence/ehp/pools.rs` `number_of_hits_to_die` |
| `calcs.buildDefenceEstimations` (entry) | ported | `crates/pob-calc/src/defence/ehp/mod.rs` `build_defence_estimations` |
| `calcs.buildDefenceEstimations: chance to not be hit` | ported | `crates/pob-calc/src/defence/ehp/incoming.rs` `not_hit_chance` |
| `calcs.buildDefenceEstimations: Enemy damage input and modifications` | ported | `crates/pob-calc/src/defence/ehp/incoming.rs` `enemy_damage` |
| `calcs.buildDefenceEstimations: Damage Taken as` | ported | `crates/pob-calc/src/defence/ehp/incoming.rs` `damage_taken_as` |
| `calcs.buildDefenceEstimations: Damage taken multipliers/Degen calculations` | ported | `crates/pob-calc/src/defence/ehp/incoming.rs` `taken_multipliers` |
| `calcs.buildDefenceEstimations: Incoming hit damage multipliers (armour/PDR)` | ported | `crates/pob-calc/src/defence/ehp/incoming.rs` `incoming_hit_multipliers` |
| `calcs.buildDefenceEstimations: stun` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `stun` |
| `calcs.buildDefenceEstimations: Life Recoverable / Dissolution of the Flesh` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `life_recoverable` |
| `calcs.buildDefenceEstimations: Prevented life loss (Petrified Blood)` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `prevented_life_loss` |
| `calcs.buildDefenceEstimations: Energy Shield bypass` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `energy_shield_bypass` |
| `calcs.buildDefenceEstimations: Mind over Matter` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `mind_over_matter` |
| `calcs.buildDefenceEstimations: Guard` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `guard` |
| `calcs.buildDefenceEstimations: aegis` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `aegis` |
| `calcs.buildDefenceEstimations: taken from allies before you (frost shield, spectres, totems, Sentinel of Radiance, companions, allied ES)` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `allies_taken_before_you` |
| `calcs.buildDefenceEstimations: Vaal Arctic Armour` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `vaal_arctic_armour` |
| `calcs.buildDefenceEstimations: total pool` | ported | `crates/pob-calc/src/defence/ehp/pool_stats.rs` `total_pool` |
| `calcs.buildDefenceEstimations: number of hits to die, not-hit breakdown, effective hit pool, survival time` | ported | `crates/pob-calc/src/defence/ehp/survival.rs` `hits_and_ehp` (the write of `DamageIn[type.."EnergyShieldBypass"]` for Emperor's Vigilance is omitted; nothing in the Lua reads it) |
| `calcs.buildDefenceEstimations: recoup` | ported | `crates/pob-calc/src/defence/ehp/survival.rs` `recoup` |
| `calcs.buildDefenceEstimations: petrified blood "degen"` | ported | `crates/pob-calc/src/defence/ehp/survival.rs` `petrified_blood` |
| `calcs.buildDefenceEstimations: net recovery over time from enemy hits` | ported | `crates/pob-calc/src/defence/ehp/survival.rs` `net_recovery` |
| `calcs.buildDefenceEstimations: pvp` | ported | `crates/pob-calc/src/defence/ehp/survival.rs` `pvp` |
| `calcs.buildDefenceEstimations: maximum hit taken` | ported | `crates/pob-calc/src/defence/ehp/max_hit.rs` `maximum_hit_taken` |
| `calcs.buildDefenceEstimations: effective health pool vs dots` | ported | `crates/pob-calc/src/defence/ehp/degen.rs` `dot_ehp` |
| `calcs.buildDefenceEstimations: degens (build degen, enemy degen, comprehensive net regen)` | ported | `crates/pob-calc/src/defence/ehp/degen.rs` `degens` |
| `calcs.buildDefenceEstimations: Add breakdown to enemy incoming damage` | ported | `crates/pob-calc/src/defence/ehp/degen.rs` `incoming_damage_breakdowns` |

### src/Modules/CalcTriggers.lua

Rust counterpart: `crates/pob-calc/src/triggers/` (`mod.rs` entry points and `configTable`, `default.rs` `defaultTriggerHandler`, `meta_gems.rs` meta gem Energy, `energy.rs` Energy sources, `source.rs` trigger sources).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `addTriggerSkillMods` | ported | `crates/pob-calc/src/triggers/mod.rs` `add_trigger_skill_mods` |
| `isTriggered` | ported | `crates/pob-calc/src/triggers/source.rs` `is_triggered` (the `grantedEffect.triggered` check is dropped; no PoE2 skill sets it) |
| `getSkillFlags` | ported | folded into `SkillRef::has_flag(calcs, ..)` (statSet/statSetCalcs selection) |
| `calcSocketedSkillEnergy` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `calc_socketed_skill_energy` |
| `findMetaGemSkill` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `find_meta_gem_skill` |
| `calcMaxEnergy` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `calc_max_energy` |
| `canHit` | ported | `crates/pob-calc/src/triggers/source.rs` `can_hit` |
| `sumDamageTypes` | ported | `crates/pob-calc/src/triggers/energy.rs` `sum_damage_types` |
| `unmitigatedDamage` | ported | `crates/pob-calc/src/triggers/energy.rs` `unmitigated_damage` |
| `getMonsterPower` | ported | `crates/pob-calc/src/triggers/energy.rs` `get_monster_power` |
| `calcHitEnergy` | ported | `crates/pob-calc/src/triggers/energy.rs` `calc_hit_energy` |
| `calcFreezeRate` | ported | `crates/pob-calc/src/triggers/energy.rs` `calc_freeze_rate` |
| `calcAilmentEnergy` | ported | `crates/pob-calc/src/triggers/energy.rs` `calc_ailment_energy` |
| `isUseSource` | ported | `crates/pob-calc/src/triggers/source.rs` `is_use_source` |
| `isHitSource` | ported | `crates/pob-calc/src/triggers/source.rs` `is_hit_source` (`can_hit` and fake-hit checks over `is_use_source`) |
| `getSourceData` | ported | `crates/pob-calc/src/triggers/source.rs` `get_source_data` |
| `roundEnergy` | ported | `crates/pob-calc/src/triggers/energy.rs` `round_energy` |
| `hitEnergy` | ported | `crates/pob-calc/src/triggers/energy.rs` `hit_energy` |
| `blockEnergy` | ported | `crates/pob-calc/src/triggers/energy.rs` `block_energy` |
| `isMeleeAttack` | ported | `crates/pob-calc/src/triggers/mod.rs` `is_melee_attack` |
| `metaGemConfigs["SupportMetaCastOnCritPlayer"]` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `meta_gem_config` |
| `metaGemConfigs["SupportMetaCastFireSpellOnHitPlayer"]` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `meta_gem_config` |
| `metaGemConfigs["SupportMetaCastLightningSpellOnHitPlayer"]` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `meta_gem_config` |
| `metaGemConfigs["SupportMetaCastOnElementalAilmentPlayer"]` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `meta_gem_config` |
| `metaGemConfigs["SupportElementalInvocationPlayer"]` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `meta_gem_config` |
| `metaGemConfigs["SupportMetaCastOnBlockPlayer"]` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `meta_gem_config` |
| `metaGemConfigs["SupportMetaCastCurseOnBlockPlayer"]` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `meta_gem_config` |
| `metaGemConfigs["SupportMetaCastOnDodgePlayer"].energy` | ported | `crates/pob-calc/src/triggers/energy.rs` `dodge_roll_energy` |
| `metaGemConfigs["SupportMetaCastOnCharmUsePlayer"].energy` | ported | `crates/pob-calc/src/triggers/energy.rs` `charm_energy` |
| `assumeSelfCast` | ported | `crates/pob-calc/src/triggers/mod.rs` `assume_self_cast` |
| `metaGemTriggerHandler` | ported | `crates/pob-calc/src/triggers/meta_gems.rs` `meta_gem_trigger_handler` (`refund_outcomes` for the refunds table) |
| `defaultComparer` | ported | `crates/pob-calc/src/triggers/default.rs` `default_comparer` |
| `critRate` | ported | `crates/pob-calc/src/triggers/default.rs` `crit_rate` |
| `critComparer` | ported | `crates/pob-calc/src/triggers/default.rs` `crit_comparer` |
| `elementalCritComparer` | ported | `crates/pob-calc/src/triggers/default.rs` `elemental_crit_comparer` |
| `findTriggerSkill` | ported | `crates/pob-calc/src/triggers/default.rs` `find_trigger_skill` |
| `calcCooldownAlignmentImpact` | ported | `crates/pob-calc/src/triggers/default.rs` `calc_cooldown_alignment_impact` |
| `isSupportedBy` | ported | `crates/pob-calc/src/triggers/default.rs` `is_supported_by` |
| `defaultTriggerHandler` | ported | `crates/pob-calc/src/triggers/default.rs` `default_trigger_handler` / `source_trigger_rate` (`triggerOnUse` sources come from `is_use_source`; triggered skills get `add_trigger_skill_mods`) |
| `isSpell` | ported | `crates/pob-calc/src/triggers/mod.rs` `is_spell` |
| `isProjectileAttack` | ported | `crates/pob-calc/src/triggers/mod.rs` `is_projectile_attack` |
| `elementalExpressionAttributes` | ported | `crates/pob-calc/src/triggers/mod.rs` `elemental_expression_attribute` |
| `configTable["ElementalExpressionTriggeredPlayer"]` (with `rateMult`) | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config`, `elemental_expression_rate` |
| `configTable["ElementalStormPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["HollowResonancePlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["RainOfBladesTriggeredPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredManaFlarePlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredVolcanicEruptionPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredFanTheFlamesPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredFanTheFlamesPlayerTwo"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredBrambleslamPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredCraterPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["UniqueBreachLightningBoltPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["UniqueDuskVigilTriggeredBlazingClusterPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["UniqueEarthboundTriggeredSparkPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["DoomBlastPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredDecayingHexPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredCorruptingCryPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredCorruptingCryTwoPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredCorruptingCryThreePlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredFieryDeathPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredLightningDetonateDeadPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredSupportFrozenSpiteIceFragmentPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `configTable["TriggeredBoneShrapnelPlayer"]` | ported | `crates/pob-calc/src/triggers/mod.rs` `trigger_config` |
| `calcs.hasTriggerConfig` | ported | `crates/pob-calc/src/triggers/mod.rs` `has_trigger_config` |
| `calcs.triggers` | ported | `crates/pob-calc/src/triggers/mod.rs` `triggers` |

### src/Modules/CalcPerform.lua

Rust counterpart: `crates/pob-calc/src/perform/` (`mod.rs` `perform` runs the `calcs.perform` sections in Lua order against a shared `Ctx`; the per-actor helpers above `calcs.perform` live in `perform/actor/`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `getCachedOutputValue` | ported | `crates/pob-calc/src/perform/actor/buffs.rs` `get_cached_output_value` |
| `mergeBuff` | ported | `crates/pob-calc/src/perform/actor/buffs.rs` `merge_buff` |
| `legacies` (Mageblood Legacies table) | ported | `crates/pob-calc/src/perform/actor/buffs.rs` `LEGACIES` (applied in `crates/pob-calc/src/perform/items.rs` `slot_effects`) |
| `mergeKeystones` | ported | `crates/pob-calc/src/perform/actor/buffs.rs` `merge_keystones` |
| `addWeaponBaseStats` | ported | `crates/pob-calc/src/perform/actor/attribs.rs` `add_weapon_base_stats` |
| `hasActiveSkillExposureSource` | ported | `crates/pob-calc/src/perform/actor/attribs.rs` `has_active_skill_exposure_source` |
| `hasExposureSource` | ported | `crates/pob-calc/src/perform/actor/attribs.rs` `has_exposure_source` |
| `calcBuffRadius` | ported | `crates/pob-calc/src/perform/actor/attribs.rs` `calc_buff_radius` |
| `calculateAttributes` | ported | `crates/pob-calc/src/perform/actor/attribs.rs` `calculate_attributes` |
| `doActorAttribsConditions` | ported | `crates/pob-calc/src/perform/actor/attribs.rs` `do_actor_attribs_conditions` (`set_weapon_conditions`, `set_main_skill_conditions`, `add_attribute_bonuses`) |
| `determineCursePriority` | ported | `crates/pob-calc/src/perform/actor/buffs.rs` `determine_curse_priority` |
| `applyEnemyModifiers` | ported | `crates/pob-calc/src/perform/actor/misc.rs` `apply_enemy_modifiers` |
| `doActorMisc` | ported | `crates/pob-calc/src/perform/actor/misc.rs` `do_actor_misc` |
| `doActorCharges` | ported | `crates/pob-calc/src/perform/actor/charges.rs` `do_actor_charges` |
| `calcs.actionSpeedMod` | ported | `crates/pob-calc/src/perform/actor/charges.rs` `action_speed_mod` |
| `initMinionModDB` | ported | `crates/pob-calc/src/perform/actor/minion_db.rs` `init_minion_mod_db` |
| `addMinionModifiers` | ported | `crates/pob-calc/src/perform/actor/minion_db.rs` `add_minion_modifiers` |
| `setSpectreSource` | not ported | Lua reads `activeSkill.skillFlags.spectre`, but active skills have no `skillFlags` table (flags live on the stat set), so the Lua errors when reached; Rust `crates/pob-calc/src/perform/actor/buffs.rs` `set_spectre_source` is a documented no-op |
| `calcs.perform` (entry) | ported | `crates/pob-calc/src/perform/mod.rs` `perform` |
| `calcs.perform: Merge keystone modifiers, Build minion skills, outputs, party members` | ported | `crates/pob-calc/src/perform/prologue.rs` `start` |
| `calcs.perform: Initialise minion modifier database, Necromantic Talisman, Alchemist's Genius` | ported | `crates/pob-calc/src/perform/prologue.rs` `start` |
| `calcs.perform: Banners, warcry power, enemy modifiers, Abyssal Wasted conditions` | ported | `crates/pob-calc/src/perform/prologue.rs` `start` |
| `calcs.perform: per-skill pass (brands, totems, hexes, minion counts, Into the Breach, The Saviour, Umbral Well)` | ported | `crates/pob-calc/src/perform/prologue.rs` `skill_pass`, `umbral_well` |
| `calcs.perform: Stat sorting category calcs / Bisco's rarity and quantity` | ported | `crates/pob-calc/src/perform/prologue.rs` `skill_pass` |
| `calcs.perform: Initialise breakdown module` | ported | `crates/pob-calc/src/perform/prologue.rs` `init_breakdown` |
| `calcs.perform: ES to life conversion, slot bonus effects, ward conversion, Mageblood legacies` | ported | `crates/pob-calc/src/perform/items.rs` `slot_effects` |
| `calcs.perform: flask breakdown / charm breakdown outputs` | ported | `crates/pob-calc/src/perform/flasks.rs` `merge_flasks_and_charms` |
| `calcs.perform` local `calcFlaskRecovery` | ported | `crates/pob-calc/src/perform/flasks.rs` `calc_flask_recovery` |
| `calcs.perform` local `calcFlaskMods` | ported | `crates/pob-calc/src/perform/flasks.rs` `calc_flask_mods` |
| `calcs.perform` local `mergeFlasks` | ported | `crates/pob-calc/src/perform/flasks.rs` `merge_flasks` |
| `calcs.perform` local `calcCharmMods` | ported | `crates/pob-calc/src/perform/flasks.rs` `merge_charms` (inlined) |
| `calcs.perform` local `mergeCharms` | ported | `crates/pob-calc/src/perform/flasks.rs` `merge_charms` |
| `calcs.perform: Merge flask modifiers (first pass) and keystones again` | ported | `crates/pob-calc/src/perform/flasks.rs` `merge_flasks_and_charms` |
| `calcs.perform: Calculate attributes` | ported | `crates/pob-calc/src/perform/items.rs` `attributes_and_requirements` |
| `calcs.perform` local `getSourceNameTooltipFunc` | ported | `crates/pob-calc/src/perform/items.rs` `requirement_source` (`sourceItem`/`sourceGem` on `Req*Item` rows) + `crates/pob-app/src/tabs/calcs/breakdown/mod.rs` `row_with_item_tip` (item tooltip on the Source Name cell) |
| `calcs.perform: Process attribute requirements` | ported | `crates/pob-calc/src/perform/items.rs` `requirement_source`: `ReqStrItem`/`ReqDexItem`/`ReqIntItem` carry `sourceItem` (id, name, rarity) or `sourceGem` (nameSpec, colour, level, quality) for the requirement warning text |
| `calcs.perform: Calculate number of active heralds and auras affecting self` | ported | `crates/pob-calc/src/perform/buffs.rs` `heralds_and_ground` |
| `calcs.perform: Deal with Consecrated Ground, Lightning Mastery, Furious Wellspring` | ported | `crates/pob-calc/src/perform/buffs.rs` `heralds_and_ground` |
| `calcs.perform: Combine buffs/debuffs (spectre modifiers)` | ported | `crates/pob-calc/src/perform/buffs.rs` `combine`, `spectre_modifiers` |
| `calcs.perform: cached maximum sustainable stages (Blight, Penance Brand, Scorching Ray, Earthquake)` | ported | `crates/pob-calc/src/perform/buffs.rs` `cached_stage_maximums` |
| `calcs.perform: player skill buffList (Buff, Guard, Warcry, Aura, Debuff, Curse, Link)` | ported | `crates/pob-calc/src/perform/skill_buffs.rs` `apply_skill_buff` |
| `calcs.perform: Handle combustion and other per-skill side effects` | ported | `crates/pob-calc/src/perform/buffs.rs` `skill_side_effects` |
| `calcs.perform: minion skills' buffs, auras, curses, debuffs` | ported | `crates/pob-calc/src/perform/minion_buffs.rs` `minion_skill_buffs` |
| `calcs.perform: party member buffs (allyBuffs)` | ported | `crates/pob-calc/src/perform/minion_buffs.rs` `ally_buffs`, `crates/pob-calc/src/perform/party.rs` |
| `calcs.perform: second flask merge (recovery)` | ported | `crates/pob-calc/src/perform/flasks.rs` `merge_recovery_flasks` |
| `calcs.perform: Calculate charges early / alternate charges` | ported | `crates/pob-calc/src/perform/curses.rs` `process` |
| `calcs.perform: Check for extra curses` | ported | `crates/pob-calc/src/perform/curses.rs` `extra_curses`, `ally_curses` |
| `calcs.perform: Set curse limit, mark and curse slots` | ported | `crates/pob-calc/src/perform/curses.rs` `curse_slots`, `replace_or_push` |
| `calcs.perform: Process guard buffs` | ported | `crates/pob-calc/src/perform/curses.rs` `guard_slots` |
| `calcs.perform: Apply buff/debuff modifiers` | ported | `crates/pob-calc/src/perform/curses.rs` `apply` |
| `calcs.perform: Fix the configured impale stacks on the enemy` | ported | `crates/pob-calc/src/perform/late.rs` `impale_stacks` |
| `calcs.perform: Check for extra auras` | ported | `crates/pob-calc/src/perform/late.rs` `extra_auras` |
| `calcs.perform: AffectedByAuraMod for actors affected by player auras or curses` | not ported | Lua iterates `affectedByAura`, an undefined global (nil), so the loop errors or never applies; noted in `crates/pob-calc/src/perform/late.rs` `process` |
| `calcs.perform: Merge keystones again / Special handling for Dancing Dervish` | ported | `crates/pob-calc/src/perform/late.rs` `process`, `dancing_dervish` |
| `calcs.perform: Process misc buffs/modifiers` | ported | `crates/pob-calc/src/perform/late.rs` `process` |
| `ailments[...].mods` (Chill / Shock mod builders) | ported | `crates/pob-calc/src/perform/late.rs` `chill_mods`, `shock_mods` |
| `calcs.perform: Calculate maximum and apply the strongest non-damaging ailments` | ported | `crates/pob-calc/src/perform/late.rs` `ailments` |
| `calcs.perform: Update chill and shock multipliers` | ported | `crates/pob-calc/src/perform/late.rs` `effect_multipliers` |
| `calcs.perform: Handle consecrated ground effects on enemies` | ported | `crates/pob-calc/src/perform/late.rs` `process` |
| `calcs.perform` local `calcMinionLifePool` (spectre / companion life pools) | ported | `crates/pob-calc/src/perform/late.rs` `minion_life_pool`, `ally_life_pools` |
| `calcs.perform: Abyssal Wasting also grants` | ported | `crates/pob-calc/src/perform/late.rs` `abyssal_wasting` |
| `calcs.perform: Defence/offence calculations (player and minion)` | ported | `crates/pob-calc/src/perform/passes.rs` `run` |
| `calcs.perform` local `getSkillExposureEffect` (exposure on enemy) | ported | `crates/pob-calc/src/perform/passes.rs` `skill_exposure_effect`, `exposure` |
| `calcs.perform: Export modifiers to enemy conditions and stats for party tab (incl. preStack Mine auras)` | ported | `crates/pob-calc/src/perform/exports.rs` `finish` |
| `calcs.perform: calculate Gem Level of MainSkill` | ported | `crates/pob-calc/src/perform/passes.rs` `gem_level_and_quality` |
| `calcs.perform: check for warnings to add (gem group count, lineage supports)` | ported | `crates/pob-calc/src/perform/passes.rs` `gem_warnings`, `global_gem_assignments` |
| `calcs.perform: Cache skill data` | ported | `crates/pob-calc/src/perform/passes.rs` `run` (`cache_data`) |

## Calculation engine: setup, active skills, mod stores, mod parser

### src/Modules/Calcs.lua

Rust counterpart: `crates/pob-calc/src/calcs/` (`mod.rs`, `full_dps.rs`, `used.rs`, `cache.rs`). The Rust always rebuilds environments from scratch; the Lua accelerated `initEnv` paths and the Full DPS per-skill result cache are performance-only and are documented as intentionally skipped (`calc_full_dps` / `init_env` doc comments).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `module setup (require CalcSetup/CalcPerform/CalcActiveSkill/CalcDefence/CalcOffence/CalcTriggers, calcs.breakdownModule)` | not ported | Lua runtime plumbing (no Rust equivalent needed); the breakdown factory is `crates/pob-calc/src/breakdown.rs` `Breakdown::new_ref` |
| `math.average` | not ported | never called in Lua (comment says unused; no callers in `src/`) |
| `infoDump` | not ported | dev-only console dump; its only call site is commented out (`-- infoDump(env)`) |
| `calcs.getMiscCalculator` | ported | `crates/pob-calc/src/calcs/mod.rs` `MiscCalculator::new` / `MiscCalculator::calc` / `MiscCalculator::calc_skip_ehp` (the `skipEHP` argument; Full DPS only when `useFullDPS ~= false`) |
| `calcs.getMiscCalculator: fastCalcOptions.fullDPSOnly path` | ported | `crates/pob-calc/src/calcs/mod.rs` `MiscCalculator::full_dps_only` (`{ SkillDPS, FullDPS, FullDotDPS }`; the Full DPS cache it passes only without an override is not ported, see below) |
| `calcs.getMiscCalculator: fastCalcOptions accelerated env reuse (accelerate flags, fastCalcOptions.skipEHP)` | not ported | performance only; Rust rebuilds the env on every call (same result, EHP computed unless the caller passes `skipEHP` to `MiscCalculator::calc_skip_ehp`) |
| `captureFields` | not ported | folded into `crates/pob-calc/src/calcs/full_dps.rs` `merge_pass` (reads the output directly; the snapshot only served the Lua result cache) |
| `mergeFullDPSPass` | ported | `crates/pob-calc/src/calcs/full_dps.rs` `merge_pass` |
| `modsEqual` | not ported | part of the Full DPS per-skill result cache (performance only, see `calc_full_dps` doc) |
| `modListsEqual` | not ported | part of the Full DPS per-skill result cache (performance only) |
| `captureCouplingSurface` | not ported | part of the Full DPS per-skill result cache (performance only) |
| `surfacesEqual` | not ported | part of the Full DPS per-skill result cache (performance only) |
| `getSocketGroupOverride` | ported | `crates/pob-calc/src/calcs/mod.rs` `group_override` |
| `findActiveSkillInEnv` | ported | `crates/pob-calc/src/calcs/full_dps.rs` `find_active_skill_in_env` |
| `calcs.calcFullDPS` | ported | `crates/pob-calc/src/calcs/full_dps.rs` `calc_full_dps` |
| `calcs.calcFullDPS: cross-weapon-set skill env (weaponSetEnvs / group override)` | ported | `crates/pob-calc/src/calcs/full_dps.rs` `calc_full_dps` |
| `calcs.calcFullDPS: minion pass, minion name prefix, Absolution counted-once fix` | ported | `crates/pob-calc/src/calcs/full_dps.rs` `calc_full_dps` |
| `calcs.calcFullDPS: per-skill result cache (fullDPSCache capture/reuse)` | not ported | performance only (documented in `calc_full_dps`) |
| `calcs.calcFullDPS: env rebuild before next skill (accelerated initEnv)` | ported | `crates/pob-calc/src/calcs/full_dps.rs` `calc_full_dps` (non-accelerated `init_env`, same result; the group override after a pass on the paired weapon-set env or across a set transition) |
| `calcs.calcFullDPS: Best ailment / Full Impale / Decay / DoT / Culling rows, DotDpsCap` | ported | `crates/pob-calc/src/calcs/full_dps.rs` `add_ailment_rows` |
| `calcs.buildActiveSkill` | ported | `crates/pob-calc/src/calcs/mod.rs` `build_active_skill` (the ConPrintf failure log is dev-only and omitted) |
| `calcs.buildOutput` | ported | `crates/pob-calc/src/calcs/mod.rs` `build_output` |
| `calcs.buildOutput: MAIN deferred default attacks + per-skill cache passes` | ported | `crates/pob-calc/src/calcs/mod.rs` `build_main_outputs` |
| `calcs.buildOutput: MAIN cost warnings (<Cost>Warning, WarningList, PercentCostWarningList, EternalLifeWarning)` | ported | `crates/pob-calc/src/calcs/mod.rs` `add_cost_warnings` |
| `calcs.buildOutput: MAIN ExtraPoints / WeaponSetPassivePoints / Spec:*Inc outputs` | ported | `crates/pob-calc/src/calcs/mod.rs` `build_main_outputs` |
| `calcs.buildOutput: MAIN skillsUsed` | ported | `crates/pob-calc/src/calcs/used.rs` `collect_used_tables` |
| `addTo` | ported | `crates/pob-calc/src/calcs/used.rs` `add_to` |
| `addVarTag` | ported | `crates/pob-calc/src/calcs/used.rs` `add_var_tag` |
| `addStatTag` | ported | `crates/pob-calc/src/calcs/used.rs` `add_stat_tag` (keeps the Lua varList/statList quirk) |
| `addModTags` | ported | `crates/pob-calc/src/calcs/used.rs` `add_mod_tags` |
| `calcs.buildOutput: MAIN enemyDB condition/multiplier scan` | ported | `crates/pob-calc/src/calcs/used.rs` `add_enemy_mod_tags` |
| `calcs.buildOutput: CALCS combat list (charges, Cruelty, Fortify, shrines, Elusive...)` | ported | `crates/pob-calc/src/calcs/mod.rs` `build_calcs_lists` |
| `calcs.buildOutput: CALCS buff/curse lists, stack counts, curse slots, SkillBuffs/SkillDebuffs breakdowns` | ported | `crates/pob-calc/src/calcs/mod.rs` `build_calcs_lists` / `evaluated_mods` |
| `calcs.buildOutput: CALCS minion buff/combat/curse lists` | ported | `crates/pob-calc/src/calcs/mod.rs` `build_calcs_lists` |

### src/Modules/CalcSetup.lua

Rust counterpart: `crates/pob-calc/src/setup/` (`mod.rs` `init_env`/`populate`, `mod_db.rs`, `nodes.rs`, `items.rs`, `groups.rs`, `supports.rs`, `skills.rs`, `process.rs`, `radius_jewels/`). `init_env` always builds a fresh environment, so `wipeEnv` and the `accelerate` branches have no counterpart.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `addGrantedPassiveNode` | ported | `crates/pob-calc/src/setup/mod.rs` `add_granted_passive_node` |
| `calcs.initModDB` | ported | `crates/pob-calc/src/setup/mod_db.rs` `init_mod_db` |
| `capitaliseWord` | not ported | folded into `crates/pob-calc/src/setup/items.rs` `corrupted_jewel_effect` (rarity capitalisation) |
| `getCorruptedJewelEffect` | ported | `crates/pob-calc/src/setup/items.rs` `corrupted_jewel_effect` |
| `runRadiusJewelFunc` | ported | `crates/pob-calc/src/setup/radius_jewels/mod.rs` `run_radius_jewel_func` (incl. parsedLine rescale `with_scaled_parsed_line`) |
| `refreshJewelStatCache` | ported | `crates/pob-calc/src/setup/radius_jewels/stat_cache.rs` `refresh_jewel_stat_cache` |
| `resetModList` | not ported | allocation-reuse optimisation; Rust allocates a fresh list per node |
| `calcs.buildModListForNode` | ported | `crates/pob-calc/src/setup/nodes.rs` `build_mod_list_for_node` |
| `calcs.buildModListForNode: first-pass Other radius jewels + Time-Lost/Timeless cache copy` | ported | `crates/pob-calc/src/setup/nodes.rs` `run_other_radius_jewels`, `radius_jewels/stat_cache.rs` `copy_cached_stats` |
| `calcs.buildModListForNode: PassiveSkillHasNoEffect / PassiveSkillEffect scaling / second-pass jewels / PassiveSkillHasOtherEffect / ExtraSkill / CanExplode` | ported | `crates/pob-calc/src/setup/nodes.rs` `build_mod_list_for_node` |
| `calcs.buildModListForNode: weapon-set jewel conditions and small/notable effect scaling` | ported | `crates/pob-calc/src/setup/nodes.rs` `apply_weapon_set_conditions` / `build_mod_list_for_node` |
| `calcs.buildModListForNodeList` | ported | `crates/pob-calc/src/setup/nodes.rs` `build_mod_list_for_node_list` (finalModList and jewelRadiusData recorded in `env.node_final_mod_lists` / `env.jewel_radius_data`) |
| `wipeEnv` | not ported | only used by accelerated `initEnv` reuse (performance only); Rust always builds a new env |
| `getGemModList` | not ported | folded into `crates/pob-calc/src/setup/supports.rs` `apply_gem_and_socket_mods` |
| `applyGemMods` | ported | `crates/pob-calc/src/setup/supports.rs` `apply_gem_mods` |
| `applySocketMods` | not ported | folded into `crates/pob-calc/src/setup/supports.rs` `apply_gem_and_socket_mods` |
| `addBestSupport` | ported | `crates/pob-calc/src/setup/supports.rs` `add_best_support` |
| `processGrantedEffect` | ported | `crates/pob-calc/src/setup/supports.rs` `process_granted_effect` |
| `getNormalizedSkillLevel` | ported | `crates/pob-calc/src/setup/process.rs` `normalized_skill_level` |
| `getGrantedSkillLevel` | ported | `crates/pob-calc/src/setup/process.rs` `granted_skill_level` |
| `getCharacterMeleeSkillClass` | ported | `crates/pob-calc/src/setup/groups.rs` `melee_skill_class` |
| `itemHasResistModifier` | ported | `crates/pob-calc/src/setup/items.rs` `has_resist_modifier` |
| `modDBHasThornsDamage` | ported | `crates/pob-calc/src/setup/groups.rs` `store_has_thorns_damage` |
| `defaultRadiusJewelFunc` | ported | `crates/pob-calc/src/setup/radius_jewels/funcs.rs` `default_tally` |
| `replaceWeaponSetActiveSkills` | ported | `crates/pob-calc/src/setup/mod.rs` `replace_weapon_set_active_skills` |
| `socketGroupHasGem` | ported | `crates/pob-calc/src/setup/groups.rs` `group_has_gem` |
| `migrateLegacySlotSupports` | ported | `crates/pob-calc/src/setup/groups.rs` `migrate_legacy_slot_supports` |
| `getGrantedSkillGroupKey` | ported | `crates/pob-calc/src/setup/groups.rs` `removed_group_key` |
| `cacheGrantedSkillGroupState` | ported | `crates/pob-calc/src/setup/groups.rs` `cache_group_state` |
| `calcs.initEnv` | ported | `crates/pob-calc/src/setup/mod.rs` `init_env` / `populate` (restart via returned `Override`) |
| `calcs.initEnv: env/actor creation, buff mode (EFFECTIVE/COMBAT/BUFFED)` | ported | `crates/pob-calc/src/setup/mod.rs` `new_env` / `buff_mode` |
| `calcs.initEnv: base player/enemy mod DBs, config tab and party tab mods, cached DBs` | ported | `crates/pob-calc/src/setup/mod.rs` `init_base_mod_dbs`, `mod_db.rs` `add_player_base_mods` / `add_enemy_base_mods` |
| `calcs.initEnv: override.conditions, main socket group and weapon set selection` | ported | `crates/pob-calc/src/setup/mod.rs` `populate` / `select_main_socket_group` |
| `calcs.initEnv: allocated nodes (override add/remove), Allocated* multipliers, Condition:WeaponSet#` | ported | `crates/pob-calc/src/setup/mod.rs` `set_alloc_nodes` / `AllocCounts::add_multipliers` |
| `calcs.initEnv: weapon flag state (GiantsBlood/InstrumentsOfPower/LordOfTheWilds/ArcaneArchery) in MAIN` | ported | `crates/pob-calc/src/setup/mod.rs` `populate` (saved as `Build::last_weapon_flag_state`) |
| `calcs.initEnv: item merge (Ring 3, off-hand replacement, jewel parent slots, radius jewels, flask/charm toggles, disablers, Kalandra, abyss jewels)` | ported | `crates/pob-calc/src/setup/items.rs` `merge_items` and helpers |
| `calcs.initEnv: item merge: Arcane Archery (wand beside a bow skipped without it, wand kept off hand with a compared bow, EffectOfBonusesFromWand scaling)` | ported | `crates/pob-calc/src/setup/items.rs` `is_wand_with_bow`, `allow_off_hand_with_replaced_weapon`, `merge_item_mods` |
| `calcs.initEnv: augment limit warning (augmentLimitWarning)` | ported | `crates/pob-calc/src/setup/items.rs` `warn_augment_limits` (fed the `merge_items` augment counts) |
| `calcs.initEnv: jewel limit warning (jewelLimitWarning)` | ported | `crates/pob-calc/src/setup/items.rs` `check_jewel_limit` |
| `calcs.initEnv: merge itemModDB, granted passives (anoints), granted ascendancy nodes` | ported | `crates/pob-calc/src/setup/mod.rs` `merge_db` / `add_item_granted_passives` / `add_mod_granted_passives` / `add_granted_ascendancy_nodes` |
| `calcs.initEnv: tree mod merge and ExtraJewelFunc restart` | ported | `crates/pob-calc/src/setup/mod.rs` `populate` |
| `calcs.initEnv: quiver / amulet bonus effect` | ported | `crates/pob-calc/src/setup/mod.rs` `add_bonus_effect_mods` |
| `calcs.initEnv: tree/item granted skills, generated socket groups (default attacks, explode, thorns), removed-group cache` | ported | `crates/pob-calc/src/setup/mod.rs` `collect_granted_skills`, `groups.rs` `sync_granted_skill_groups` |
| `calcs.initEnv: weapon data (unarmed, Hollow Palm, Facebreaker), cross-linked support groups` | ported | `crates/pob-calc/src/setup/skills.rs` `set_weapon_data` / `set_cross_linked_support_groups` |
| `calcs.initEnv: support collection and active skill creation, virtuous mote counts` | ported | `crates/pob-calc/src/setup/supports.rs` `collect_supports`, `skills.rs` `create_group_skills` |
| `calcs.initEnv: energy blade restart, main skill selection, group display state, default main skill` | ported | `crates/pob-calc/src/setup/skills.rs` `finish_groups` / `ensure_main_skill` |
| `calcs.initEnv: skill mod lists, other weapon-set context env` | ported | `crates/pob-calc/src/setup/skills.rs` `build_skill_mod_lists`, `mod.rs` `build_weapon_set_context` |
| `calcs.initEnv: accelerate.skills skillData wipe/re-add` | not ported | accelerated path only (performance; re-adds `SkillData` from `activeSkill.actor.modDB`, which the full rebuild already applies) |
| `calcs.initEnv: weaponSetEnvs / weaponSetValidationSkillList reset (kept when accelerate.skills)` | not ported | accelerated path only (performance); `init_env` always starts a fresh env without paired environments |
| `calcs.initEnv: support gem colour counts, Red/Green/BlueSupportGems, support gem requirements, requirementsTable` | ported | `crates/pob-calc/src/setup/mod.rs` `count_support_gem_colours` |
| `calcs.initEnv: socket limit warning (socketLimitWarning, > 5 support gems in a group)` | ported | `crates/pob-calc/src/setup/mod.rs` `count_support_gem_colours` |
| `calcs.initEnv: Majority/MostNumerous socketed supports conditions (Crystallised Immunity, Gem Studded)` | ported | `crates/pob-calc/src/setup/mod.rs` `count_support_gem_colours` |

### src/Modules/CalcActiveSkill.lua

Rust counterpart: `crates/pob-calc/src/active_skill/` (`create.rs`, `copy.rs`, `merge.rs`, `mod_list.rs`, `weapon.rs`, `buffs.rs`, `minion.rs`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `mergeLevelMod` | ported | `crates/pob-calc/src/active_skill/merge.rs` `merge_level_mod` |
| `checkForScalarMultiplier` | ported | `crates/pob-calc/src/active_skill/merge.rs` `scalar_multiplier` |
| `isGlobalEffect` | ported | `crates/pob-calc/src/active_skill/merge.rs` `is_global_effect` |
| `mergeStatSet` | ported | `crates/pob-calc/src/active_skill/merge.rs` `merge_stat_set` |
| `calcs.mergeSkillInstanceMods` | ported | `crates/pob-calc/src/active_skill/merge.rs` `merge_skill_instance_mods` |
| `calcs.createActiveSkill` | ported | `crates/pob-calc/src/active_skill/create.rs` `create_active_skill` |
| `getSourceGemPropertyInfo` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `source_gem_property_info` |
| `calcs.getActiveSkillDisplayName` | ported | `crates/pob-calc/src/active_skill/create.rs` `get_active_skill_display_name` |
| `calcs.copyActiveSkill` | ported | `crates/pob-calc/src/active_skill/copy.rs` `copy_active_skill` |
| `checkAsThoughWeaponTypes` | ported | `crates/pob-calc/src/active_skill/weapon.rs` `as_though_weapon_types` |
| `getWeaponFlags` | ported | `crates/pob-calc/src/active_skill/weapon.rs` `get_weapon_flags` |
| `getTotemBaseStats` | ported | `crates/pob-calc/src/active_skill/weapon.rs` `totem_base_stats` |
| `applyExtraEmpowerMods` | ported | `crates/pob-calc/src/active_skill/weapon.rs` `apply_extra_empower_mods` |
| `calcs.buildActiveSkillModList` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `build_active_skill_mod_list` |
| `calcs.buildActiveSkillModList: support-granted skill level inheritance` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `inherit_support_granted_level` |
| `calcs.buildActiveSkillModList: mode flags, multipart, shield requirement, weapon flags, Spectral Shield Throw` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `build_active_skill_mod_list` / `set_weapon_flags` |
| `calcs.buildActiveSkillModList: mod flag and keyword flag sets` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `skill_flag_sets` |
| `calcs.buildActiveSkillModList: totem base stats, enemy distance, skillCfg/weapon1Cfg/weapon2Cfg` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `set_totem_data` / `hand_cfg` |
| `calcs.buildActiveSkillModList: DisableSkill / EnableSkill` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `build_active_skill_mod_list` |
| `calcs.buildActiveSkillModList: support gem mods` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `add_support_mods` |
| `calcs.buildActiveSkillModList: gem level/quality, corruption, gem property mods` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `add_gem_level_mods` |
| `calcs.buildActiveSkillModList: granted effect level data (reservation, damage, attack time, cooldown, storedUses, PvP...)` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `granted_effect_level` / `apply_level_data` |
| `calcs.buildActiveSkillModList: mine count and stage counts` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `apply_mine_and_stage_counts` |
| `calcs.buildActiveSkillModList: Hollow Palm added damage` | ported | `crates/pob-calc/src/active_skill/mod_list.rs` `apply_hollow_palm` |
| `calcs.buildActiveSkillModList: create minion (level, weapons, damage fixup)` | ported | `crates/pob-calc/src/active_skill/minion.rs` `create_minion` |
| `calcs.buildActiveSkillModList: GlobalEffect mods to buff list` | ported | `crates/pob-calc/src/active_skill/buffs.rs` `separate_global_effects` |
| `calcs.createMinionSkills` | ported | `crates/pob-calc/src/active_skill/minion.rs` `create_minion_skills` |

### src/Modules/CalcTools.lua

Rust counterpart: `crates/pob-calc/src/calc_tools/` (`mod.rs`, `skill.rs`); `getGameIdFromGemName` lives on the game data in `pob-data`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `calcLib.mod` | ported | `crates/pob-calc/src/calc_tools/mod.rs` `mod_mult` |
| `calcLib.mods` | ported | `crates/pob-calc/src/calc_tools/mod.rs` `mods` |
| `calcLib.val` | ported | `crates/pob-calc/src/calc_tools/mod.rs` `val` |
| `calcLib.validateGemLevel` | ported | `crates/pob-calc/src/calc_tools/skill.rs` `validate_gem_level` / `validate_effect_level` |
| `calcLib.doesTypeExpressionMatch` | ported | `crates/pob-calc/src/calc_tools/mod.rs` `does_type_expression_match` |
| `calcLib.canGrantedEffectSupportActiveSkill` | ported | `crates/pob-calc/src/calc_tools/skill.rs` `can_granted_effect_support_active_skill` |
| `calcLib.gemIsType` | ported | `crates/pob-calc/src/calc_tools/mod.rs` `gem_is_type`, `skill.rs` `effect_is_type` |
| `calcLib.getGemStatRequirement` | ported | `crates/pob-calc/src/calc_tools/mod.rs` `gem_stat_requirement` |
| `calcLib.buildSkillInstanceStats` | ported | `crates/pob-calc/src/calc_tools/skill.rs` `build_skill_instance_stats` |
| `calcLib.getConvertedModTags` | ported | `crates/pob-calc/src/calc_tools/mod.rs` `converted_mod_tags` |
| `calcLib.getGameIdFromGemName` | ported | `crates/pob-data/src/lib.rs` `GameData::game_id_from_gem_name` |
| `calcLib.isGemIdSame` | ported | `crates/pob-calc/src/calc_tools/mod.rs` `is_gem_id_same` |

### src/Modules/CalcBreakdown.lua

Rust counterpart: `crates/pob-calc/src/breakdown.rs`, with the leech breakdowns in `crates/pob-calc/src/breakdown/leech.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `module factory (function(modDB, output, actor))` | ported | `crates/pob-calc/src/breakdown.rs` `Breakdown::new_ref` |
| `breakdown.multiChain` | ported | `crates/pob-calc/src/breakdown.rs` `multi_chain` |
| `breakdown.simple` | ported | `crates/pob-calc/src/breakdown.rs` `Breakdown::simple` |
| `breakdown.mod` | ported | `crates/pob-calc/src/breakdown.rs` `mod_breakdown` |
| `breakdown.slot` | ported | `crates/pob-calc/src/breakdown.rs` `Breakdown::slot` |
| `breakdown.area` | ported | `crates/pob-calc/src/breakdown.rs` `area` |
| `breakdown.effMult` | ported | `crates/pob-calc/src/breakdown.rs` `eff_mult` |
| `breakdown.effMult: calcPenResist` | ported | `crates/pob-calc/src/breakdown.rs` `eff_mult` (inline closure) |
| `breakdown.dot` | ported | `crates/pob-calc/src/breakdown.rs` `dot` |
| `breakdown.critDot` | ported | `crates/pob-calc/src/breakdown.rs` `crit_dot` |
| `formatLeechRange` | ported | `crates/pob-calc/src/breakdown/leech.rs` `format_leech_range` |
| `buildLeechDamageTypeTable` | ported | `crates/pob-calc/src/breakdown/leech.rs` `set_damage_type_table` |
| `appendLeechRollLines` | ported | `crates/pob-calc/src/breakdown/leech.rs` `append_roll_lines` |
| `breakdown.leechBase` | ported | `crates/pob-calc/src/breakdown/leech.rs` `leech_base` |
| `breakdown.leechDuration` | ported | `crates/pob-calc/src/breakdown/leech.rs` `leech_duration` |
| `breakdown.leechAmount` | ported | `crates/pob-calc/src/breakdown/leech.rs` `leech_amount` |
| `breakdown.leechRate` | ported | `crates/pob-calc/src/breakdown/leech.rs` `leech_rate` |
| `breakdown.leechGain` | ported | `crates/pob-calc/src/breakdown/leech.rs` `leech_gain` |

### src/Modules/CalcBase.lua

Rust counterpart: none needed as a module; the file only creates the shared `calcs` table and declares EmmyLua types, which map onto the typed structs in `crates/pob-calc/src/model/`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `calcs = {} (shared namespace other Calc modules add functions to)` | not ported | Lua runtime plumbing (no Rust equivalent needed); Rust uses modules of `pob-calc` |
| `---@class Output (field annotations)` | ported | `crates/pob-calc/src/model/output.rs` `Output` |
| `---@class Breakdown` | ported | `crates/pob-calc/src/breakdown.rs` `Breakdown` |
| `---@class PartyActor` | ported | `crates/pob-calc/src/model/actor.rs` `Actor` (party member actor, `Actor::party_members`), party state in `crates/pob-calc/src/model/party.rs` |
| `---@class Actor` | ported | `crates/pob-calc/src/model/actor.rs` `Actor` |
| `---@class ActiveSkill` | ported | `crates/pob-calc/src/model/skill.rs` `ActiveSkill` |
| `---@class Env` | ported | `crates/pob-calc/src/model/env.rs` `Env` |

### src/Modules/CalcFormat.lua

Rust counterpart: `crates/pob-app/src/tabs/calcs/format.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `formatCalcVal` | ported | `crates/pob-app/src/tabs/calcs/format.rs` `format_calc_val` |
| `formatCalcStr` | ported | `crates/pob-app/src/tabs/calcs/format.rs` `format_calc_str` (`{output:}`, `{p:output:}`, `{p:mod:}` via `combine_entries`) |

### src/Modules/CalcSections.lua

Rust counterpart: `crates/pob-app/src/tabs/calcs/sections/` (`mod.rs` `SECTIONS`, `offence_hit.rs`, `offence_stats.rs`, `ailments.rs`, `defence.rs`, `damage_taken.rs`). `crates/pob-app/src/tabs/calcs/tests.rs` `sections_match_calc_sections_module` diffs every section/subsection/row/cell/entry against the Lua table via the oracle; every label/format/modName string of the Lua is present in the Rust (the only absent ones are the commented-out Spell Suppression subsection).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `physicalHitTaken / lightningHitTaken / coldHitTaken / fireHitTaken / chaosHitTaken` | ported | `crates/pob-app/src/tabs/calcs/sections/mod.rs` `PHYSICAL_HIT_TAKEN` ... `CHAOS_HIT_TAKEN` |
| `fillConvert` | ported | `crates/pob-app/src/tabs/calcs/sections/mod.rs` `convert_list!` |
| `physicalConvert / lightningConvert / coldConvert / fireConvert / chaosConvert` | ported | `crates/pob-app/src/tabs/calcs/sections/mod.rs` `PHYSICAL_CONVERT` ... `CHAOS_CONVERT` |
| `fillLeechConvert` | ported | `crates/pob-app/src/tabs/calcs/sections/mod.rs` `leech_convert_list!` |
| `lifeLeechConvert / energyShieldLeechConvert / manaLeechConvert` | ported | `crates/pob-app/src/tabs/calcs/sections/mod.rs` `LIFE_LEECH_CONVERT` / `ENERGY_SHIELD_LEECH_CONVERT` / `MANA_LEECH_CONVERT` (the per-resource leech modifier lists the Lua repeats inline are `LIFE_LEECH_MODS` / `ENERGY_SHIELD_LEECH_MODS` / `MANA_LEECH_MODS`) |
| `---@class CalcSection* type annotations` | ported | `crates/pob-app/src/tabs/calcs/sections/mod.rs` `Section` / `SubSection` / `Row` / `Cell` / `Entry` / `Cond` |
| `section HitDamage (Skill Hit Damage)` | ported | `crates/pob-app/src/tabs/calcs/sections/offence_hit.rs` `HIT_DAMAGE` |
| `section Warcries (Empowered Stats)` | ported | `crates/pob-app/src/tabs/calcs/sections/offence_hit.rs` `WARCRIES` |
| `section Dot (Skill Damage over Time)` | ported | `crates/pob-app/src/tabs/calcs/sections/offence_hit.rs` `DOT` |
| `section Speed (Attack/Cast Rate)` | ported | `crates/pob-app/src/tabs/calcs/sections/offence_stats.rs` `SPEED` |
| `section Crit (Crits)` | ported | `crates/pob-app/src/tabs/calcs/sections/offence_stats.rs` `CRIT` |
| `section Impale` | ported | `crates/pob-app/src/tabs/calcs/sections/offence_stats.rs` `IMPALE` |
| `section SkillTypeStats (Skill type-specific Stats)` | ported | `crates/pob-app/src/tabs/calcs/sections/offence_stats.rs` `SKILL_TYPE_STATS` |
| `section HitChance (Accuracy)` | ported | `crates/pob-app/src/tabs/calcs/sections/offence_stats.rs` `HIT_CHANCE` |
| `section Bleed` | ported | `crates/pob-app/src/tabs/calcs/sections/ailments.rs` `BLEED` |
| `section Poison` | ported | `crates/pob-app/src/tabs/calcs/sections/ailments.rs` `POISON` |
| `section Ignite` | ported | `crates/pob-app/src/tabs/calcs/sections/ailments.rs` `IGNITE` |
| `section Decay` | ported | `crates/pob-app/src/tabs/calcs/sections/ailments.rs` `DECAY` |
| `section LeechGain (Leech & Gain on Hit)` | ported | `crates/pob-app/src/tabs/calcs/sections/ailments.rs` `LEECH_GAIN` (skill / MH / OH leech base with the `<Res>LeechBase` + `<Res>LeechBaseCrit` breakdowns, duration, amount, rate / per hit, gain on hit with the `<Res>OnHitRate` breakdown) |
| `section EleAilments (Non-Damaging Ailments)` | ported | `crates/pob-app/src/tabs/calcs/sections/ailments.rs` `ELE_AILMENTS` |
| `section MiscEffects (Other Effects)` | ported | `crates/pob-app/src/tabs/calcs/sections/ailments.rs` `MISC_EFFECTS` |
| `section Attributes` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `ATTRIBUTES` |
| `section Life` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `LIFE` |
| `section Mana` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `MANA` |
| `section Spirit` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `SPIRIT` |
| `section EnergyShield (Energy Shield)` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `ENERGY_SHIELD` |
| `section Ward (Runic Ward)` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `WARD` |
| `section Resist (Resists)` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `RESIST` |
| `section Armour` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `ARMOUR` |
| `section Evasion` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `EVASION` |
| `section DamageAvoidance (Damage Avoidance, Block, Dodge, Deflection)` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `DAMAGE_AVOIDANCE` (the Lua Spell Suppression subsection is commented out) |
| `section Flasks (Flasks, Utility Flasks, Life Flasks, Mana Flasks, Charms)` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `FLASKS` |
| `section Rage` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `RAGE` |
| `section Charges (Charges, Endurance, Frenzy, Power)` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `CHARGES` (subsection-level `haveOutput` is omitted; the Lua never reads it either) |
| `section MiscDefences (Other Defences, Stun Duration, Other Avoidance, Other Ailment Defences)` | ported | `crates/pob-app/src/tabs/calcs/sections/defence.rs` `MISC_DEFENCES` |
| `section DamageTaken (Damage Taken, Damaging Hits, Effective "Health" Pool, Maximum Hit Taken, Recoup and Hit Taken Over Time, Dots and Build Degens, Enemy Degens)` | ported | `crates/pob-app/src/tabs/calcs/sections/damage_taken.rs` `DAMAGE_TAKEN` |

### src/Classes/ModStore.lua

Rust counterpart: `crates/pob-calc/src/mod_store/` (`mod.rs` storage/mutation, `query.rs` aggregates, `eval.rs` `EvalMod` and tag handlers, `env.rs` actor links, `cfg.rs` query cfg).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `multiplierName / conditionName (memoised name tables)` | not ported | string-concat memoisation (performance only); Rust formats `Multiplier:`/`Condition:` names inline |
| `ModStoreClass:ModStore` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::with_storage` |
| `getActor` | ported | `crates/pob-calc/src/mod_store/env.rs` `get_actor` |
| `ModStoreClass:ScaleAddMod` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::scale_add_mod` |
| `ModStoreClass:CopyList` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::copy_list` |
| `ModStoreClass:ScaleAddList` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::scale_add_list` |
| `ModStoreClass:NewMod` | not ported | folded into `ModStore::add_mod(Mod::new(...))` (`crates/pob-core/src/modifier.rs` `Mod::new`) |
| `ModStoreClass:ReplaceMod` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::replace_mod` |
| `ModStoreClass:ConvertMod` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::convert_mod` |
| `ModStoreClass:Combine` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::combine` |
| `ModStoreClass:Sum` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::sum` |
| `ModStoreClass:SumPositiveValues` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::sum_positive_values` |
| `ModStoreClass:SumNegativeValues` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::sum_negative_values` |
| `ModStoreClass:More` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::more` |
| `ModStoreClass:Flag` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::flag` |
| `ModStoreClass:Override` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::override_value` / `override_num` |
| `ModStoreClass:List` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::list` |
| `ModStoreClass:Tabulate` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::tabulate` |
| `ModStoreClass:Max` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::max` |
| `ModStoreClass:HasMod` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::has_mod` |
| `ModStoreClass:GetCondition` | ported | `crates/pob-calc/src/mod_store/eval.rs` `ModStore::get_condition` |
| `ModStoreClass:GetMultiplier` | ported | `crates/pob-calc/src/mod_store/eval.rs` `ModStore::get_multiplier` |
| `ModStoreClass:GetStat` | ported | `crates/pob-calc/src/mod_store/eval.rs` `ModStore::get_stat` (+ `ActorEnv::reserved_percent`) |
| `upperFirst` | ported | `crates/pob-calc/src/mod_store/eval.rs` `title_case_slot` |
| `isValidSocket` | ported | folded into `crates/pob-calc/src/mod_store/eval.rs` `eval_socketed_in` |
| `ModStoreClass:EvalMod` | ported | `crates/pob-calc/src/mod_store/eval.rs` `ModStore::eval_mod` (incl. globalLimit/globalLimitKey) |
| `ModStoreClass:EvalMod: Multiplier tag (div/divVar, limit, limitTotal, actor)` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_multiplier` |
| `ModStoreClass:EvalMod: MultiplierThreshold tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_multiplier_threshold` |
| `ModStoreClass:EvalMod: PerStat tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_per_stat` |
| `ModStoreClass:EvalMod: PercentStat tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_percent_stat` |
| `ModStoreClass:EvalMod: StatThreshold tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_stat_threshold` |
| `ModStoreClass:EvalMod: DistanceRamp tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_distance_ramp` |
| `ModStoreClass:EvalMod: Limit tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `ModStore::eval_tag` |
| `ModStoreClass:EvalMod: Condition tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_condition` |
| `ModStoreClass:EvalMod: ActorCondition tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_actor_condition` |
| `ModStoreClass:EvalMod: ItemCondition tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_item_condition` |
| `ModStoreClass:EvalMod: SocketedIn tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_socketed_in` |
| `ModStoreClass:EvalMod: SkillName tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_skill_name` |
| `ModStoreClass:EvalMod: SkillId tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `ModStore::eval_tag` |
| `ModStoreClass:EvalMod: SkillPart tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_skill_part` |
| `ModStoreClass:EvalMod: SkillType tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_skill_type` |
| `ModStoreClass:EvalMod: GemTag tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_gem_tag` |
| `ModStoreClass:EvalMod: BaseFlag tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_base_flag` |
| `ModStoreClass:EvalMod: SlotName tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_slot_name` |
| `ModStoreClass:EvalMod: ModFlagOr / KeywordFlagAnd tags` | ported | `crates/pob-calc/src/mod_store/eval.rs` `ModStore::eval_tag` |
| `ModStoreClass:EvalMod: MonsterTag tag` | ported | `crates/pob-calc/src/mod_store/eval.rs` `eval_monster_tag` |

### src/Classes/ModDB.lua

Rust counterpart: `crates/pob-calc/src/mod_store/` (`StoreKind::Db` storage in `mod.rs`, queries in `query.rs`). The `*InternalMulti` variants and `nameAt` are LuaJIT varargs specialisations; Rust takes a `&[&str]` of names in the single `*_from` walker.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ModDBClass:ModDB` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::new_db` |
| `ModDBClass:AddMod` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::add_mod` |
| `ModDBClass:ReplaceModInternal` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::replace_mod_internal` |
| `ModDBClass:ConvertModInternal` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::convert_mod_internal` |
| `ModDBClass:AddList` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::add_list` |
| `ModDBClass:AddDB` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::add_db` |
| `ModDBClass:SumInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::sum_from` |
| `nameAt` | not ported | LuaJIT varargs helper; folded into the name slice of `crates/pob-calc/src/mod_store/query.rs` `for_each_match` |
| `ModDBClass:SumInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::sum_from` |
| `ModDBClass:MoreInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::more_from` |
| `ModDBClass:MoreInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::more_from` |
| `ModDBClass:FlagInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::flag_from` |
| `ModDBClass:FlagInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::flag_from` |
| `ModDBClass:OverrideInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::override_from` |
| `ModDBClass:OverrideInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::override_from` |
| `ModDBClass:ListInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::list_from` |
| `ModDBClass:ListInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::list_from` |
| `ModDBClass:TabulateInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::tabulate_from` |
| `ModDBClass:TabulateInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::tabulate_from` |
| `ModDBClass:HasModInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::has_mod` |
| `ModDBClass:HasModInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::has_mod` |
| `ModDBClass:Print` | not ported | dev-only console dump (only called from `infoDump`, whose call is commented out) |

### src/Classes/ModList.lua

Rust counterpart: `crates/pob-calc/src/mod_store/` (`StoreKind::List` storage in `mod.rs`, queries shared with ModDB in `query.rs`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ModListClass:ModList` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::new_list` |
| `ModListClass:AddMod` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::add_mod` |
| `ModListClass:ReplaceModInternal` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::replace_mod_internal` |
| `ModListClass:ConvertModInternal` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::convert_mod_internal` |
| `ModListClass:MergeMod` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::merge_mod` |
| `ModListClass:AddList` | ported | `crates/pob-calc/src/mod_store/mod.rs` `ModStore::add_list` |
| `ModListClass:MergeNewMod` | not ported | folded into `ModStore::merge_mod(Mod::new(...), false)` |
| `nameAt` | not ported | LuaJIT varargs helper; folded into the name slice of `crates/pob-calc/src/mod_store/query.rs` `for_each_match` |
| `ModListClass:SumInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::sum_from` |
| `ModListClass:SumInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::sum_from` |
| `ModListClass:MoreInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::more_from` |
| `ModListClass:MoreInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::more_from` |
| `ModListClass:FlagInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::flag_from` |
| `ModListClass:FlagInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::flag_from` |
| `ModListClass:OverrideInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::override_from` |
| `ModListClass:OverrideInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::override_from` |
| `ModListClass:ListInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::list_from` |
| `ModListClass:ListInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::list_from` |
| `ModListClass:TabulateInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::tabulate_from` |
| `ModListClass:TabulateInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::tabulate_from` |
| `ModListClass:HasModInternal` | ported | `crates/pob-calc/src/mod_store/query.rs` `ModStore::has_mod` |
| `ModListClass:HasModInternalMulti` | not ported | folded into `crates/pob-calc/src/mod_store/query.rs` `ModStore::has_mod` |
| `ModListClass:Print` | not ported | dev-only console dump (only called from `infoDump`, whose call is commented out) |

### src/Modules/ModParser.lua

Rust counterpart: `crates/pob-modparser/` (`lib.rs` `parse_mod`, `parser.rs`, `scan.rs`, `immune.rs`, `support.rs`, `skills.rs`, `lua.rs`, `create.rs`, `jewel/`, `tables/`). The tables are generated from the Lua by `tools/modparser_gen/gen.py`; entry counts match (formList 95, modNameList 783, modFlagList 207, preFlagList 217, modTagList 700, specialModList 2116 unique keys). Parity tests: `crates/pob-modparser/tests/parity.rs` (`parse_mod` vs `modLib.parseMod` on every item/unique/tree/cluster/ModCache line, no known exceptions) and `tests/jewel_funcs.rs` (every `jewelFuncList` key). Radius jewel closure bodies run in `crates/pob-calc/src/setup/radius_jewels/funcs.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `firstToUpper` | ported | `crates/pob-modparser/src/lua.rs` `first_to_upper` |
| `combineToUpper` | ported | `crates/pob-modparser/src/lua.rs` `combine_to_upper` |
| `getSimpleConv` | ported | `crates/pob-modparser/src/jewel/funcs.rs` `conv` (descriptor) + `crates/pob-calc/src/setup/radius_jewels/funcs.rs` `convert` (body) |
| `conquerorList` | ported | `crates/pob-modparser/src/tables/lookups.rs` `conqueror_list` |
| `formList` | ported | `crates/pob-modparser/src/tables/forms.rs` (generated) |
| `modNameList` | ported | `crates/pob-modparser/src/tables/mod_names.rs` (generated) |
| `modFlagList` | ported | `crates/pob-modparser/src/tables/mod_flags.rs` (generated) |
| `preFlagList` | ported | `crates/pob-modparser/src/tables/pre_flags.rs` (generated) |
| `modTagList` | ported | `crates/pob-modparser/src/tables/mod_tags.rs` (generated) |
| `mod (= modLib.createMod)` | ported | `crates/pob-modparser/src/lua.rs` `md!`, `crates/pob-modparser/src/create.rs` `create_mod` |
| `flag` | ported | `crates/pob-modparser/src/lua.rs` `fl!` |
| `gems / gemIdLookup` | ported | `crates/pob-modparser/src/support.rs` `gem_id_lookup` / `gem_ids` (`GemIds::active`: supports and unique triggered gems don't replace an active skill of the same name) |
| `triggeredGemIdLookup` | ported | `crates/pob-modparser/src/support.rs` `gem_ids` (`GemIds::triggered`) |
| `triggeredSkillVariant` | ported | `crates/pob-modparser/src/support.rs` `triggered_skill_variant`; its `nil, name` return is `Entry::FuncExtra` (`crates/pob-modparser/src/scan.rs`), emitted by `tools/modparser_gen/gen.py` |
| `grantedExtraSkill` | ported | `crates/pob-modparser/src/support.rs` `granted_extra_skill` |
| `triggerExtraSkill` | ported | `crates/pob-modparser/src/support.rs` `trigger_extra_skill` |
| `extraSupport` | ported | `crates/pob-modparser/src/support.rs` `extra_support` |
| `explodeFunc` | ported | `crates/pob-modparser/src/support.rs` `explode_func` |
| `parseLeechRateMod` | ported | `crates/pob-modparser/src/support.rs` `parse_leech_rate_mod` |
| `specialModList` | ported | `crates/pob-modparser/src/tables/special/part01.rs`..`part09.rs` (generated) |
| `specialModList: keystone entries (for name in data.keystones)` | ported | `crates/pob-modparser/src/skills.rs` `add_keystones` |
| `specialModList: anchoring pass (^...$ re-key)` | ported | `crates/pob-modparser/src/tables/mod.rs` `build` (`map_keys`) |
| `unsupportedModList` | ported | `crates/pob-modparser/src/tables/lookups.rs` `unsupported_mod_list` |
| `suffixTypes` | ported | `crates/pob-modparser/src/tables/lookups.rs` `suffix_types` |
| `dmgTypes` | ported | `crates/pob-modparser/src/tables/lookups.rs` `dmg_types`, `support.rs` `dmg_types` |
| `penTypes` | ported | `crates/pob-modparser/src/tables/lookups.rs` `pen_types` |
| `resourceTypes (+ maximum variants do-block)` | ported | `crates/pob-modparser/src/tables/lookups.rs` `resource_types`, `tables/mod.rs` `with_maximum_variants` |
| `appendMod` | ported | `crates/pob-modparser/src/tables/mod.rs` `append_mod` |
| `regenTypes / degenTypes / costTypes / baseCostTypes` | ported | `crates/pob-modparser/src/tables/mod.rs` `build` |
| `flagTypes` | ported | `crates/pob-modparser/src/tables/lookups.rs` `flag_types` |
| `statusToEffectMap` | ported | `crates/pob-modparser/src/tables/lookups.rs` `status_to_effect_map` |
| `skillNameList / preSkillNameList / deprecatedSkillNames / per-gem special lines` | ported | `crates/pob-modparser/src/skills.rs` `skill_lists` / `add_skill_specials` |
| `scan` | ported | `crates/pob-modparser/src/scan.rs` `scan` |
| `jewelFuncList` | ported | `crates/pob-modparser/src/jewel/mod.rs` `jewel_func_list` / `parse_jewel_line` |
| `parseMod` | ported | `crates/pob-modparser/src/parser.rs` `parse_line` / `parse_generic` |
| `parseMod: jewel func / unsupported / special / add-to-cluster checks` | ported | `crates/pob-modparser/src/parser.rs` `parse_line` |
| `parseMod: preFlag, skill name, form, tag, name, flag scans` | ported | `crates/pob-modparser/src/parser.rs` `parse_generic` |
| `parseMod: form handling (INC/RED/MORE/LESS/BASE/GAIN/LOSE/GRANTS/REMOVES/CHANCE/FLAG/OVERRIDE/DMG/PEN/REGEN/DEGEN/COST/...)` | ported | `crates/pob-modparser/src/parser.rs` `apply_form` |
| `parseMod: IMMUNE form (immunity word checks)` | ported | `crates/pob-modparser/src/immune.rs` `parse_immune` |
| `parseMod: DOUBLED mod (MORE + limited multiplier)` | ported | `crates/pob-modparser/src/parser.rs` `apply_doubled` |
| `parseMod: combine flags/tags and generate mod list (minion/enemy/aura/skill wrapping)` | ported | `crates/pob-modparser/src/parser.rs` `build_mods` / `wrap_mods` |
| `capitalizeWordsInString` | ported | `crates/pob-modparser/src/jewel/funcs.rs` `capitalize_words` |
| `jewelOtherFuncs` | ported | `crates/pob-modparser/src/jewel/funcs.rs` `other`, bodies in `crates/pob-calc/src/setup/radius_jewels/funcs.rs` `run` |
| `getPerStat` | ported | `crates/pob-modparser/src/jewel/per_stat.rs`, body `crates/pob-calc/src/setup/radius_jewels/funcs.rs` `run_per_stat` |
| `jewelSelfFuncs` | ported | `crates/pob-modparser/src/jewel/per_stat.rs` |
| `jewelSelfUnallocFuncs` | ported | `crates/pob-modparser/src/jewel/per_stat.rs`, body `crates/pob-calc/src/setup/radius_jewels/funcs.rs` `grant_unallocated_small` |
| `getThreshold` | ported | `crates/pob-modparser/src/jewel/thresholds.rs`, body `crates/pob-calc/src/setup/radius_jewels/funcs.rs` `run_threshold` |
| `jewelThresholdFuncs` | ported | `crates/pob-modparser/src/jewel/thresholds.rs` |
| `jewelFuncList registration loops (Other/Self/SelfUnalloc/Threshold)` | ported | `crates/pob-modparser/src/jewel/mod.rs` `jewel_func_list` |
| `returned parse function (parseMod order 1 then 2)` | ported | `crates/pob-modparser/src/lib.rs` `parse_mod` |
| `returned parse function: per-line result cache (and parseModCache export)` | not ported | memoisation only (performance); Rust re-parses each line and has no ModCache preload |
| `returned parse function: unsupported.txt logging` | not ported | dead code in Lua (`foo` is never opened; the `io.open` is commented out) |

### src/Modules/ModTools.lua

Rust counterpart: `crates/pob-core/src/modifier.rs` (mods, tags, formatting), `crates/pob-core/src/flags.rs`, `crates/pob-modparser/src/create.rs` (positional `createMod`), `crates/pob-engine/src/party/parse.rs` (formatted source mods).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `modLib.createMod` | ported | `crates/pob-core/src/modifier.rs` `Mod::new` (+ builders), `crates/pob-modparser/src/create.rs` `create_mod` (positional-argument rules) |
| `modLib.parseMod / modLib.parseModCache (LoadModule ModParser)` | ported | `crates/pob-modparser/src/lib.rs` `parse_mod` (parseModCache not ported: performance cache only) |
| `modLib.parseTags` | ported | `crates/pob-engine/src/party/parse.rs` `parse_tags` (invalid-tag ConPrintf omitted, dev log) |
| `modLib.parseFormattedSourceMod` | ported | `crates/pob-engine/src/party/parse.rs` `parse_formatted_source_mod` |
| `modLib.compareModParams` | ported | `crates/pob-core/src/modifier.rs` `compare_mod_params` |
| `modLib.formatFlags` | ported | `crates/pob-core/src/flags.rs` `format_flags` |
| `modLib.formatTag` | ported | `crates/pob-core/src/modifier.rs` `format_tag` |
| `modLib.formatTags` | ported | `crates/pob-core/src/modifier.rs` `format_tags` |
| `paramNameSort` | ported | folded into `crates/pob-core/src/modifier.rs` `format_tag_table` (numbers before strings) |
| `modLib.formatValue` | ported | `crates/pob-core/src/modifier.rs` `format_value` |
| `modLib.formatModParams` | ported | `crates/pob-core/src/modifier.rs` `format_mod_params` |
| `modLib.formatMod` | ported | `crates/pob-core/src/modifier.rs` `format_mod` |
| `modLib.formatSourceMod` | ported | `crates/pob-core/src/modifier.rs` `format_source_mod` |
| `modLib.setSource` | ported | `crates/pob-core/src/modifier.rs` `Mod::set_source` |
| `modLib.hasTag` | ported | `crates/pob-core/src/modifier.rs` `Mod::find_tag` |

### src/Modules/StatDescriber.lua

Rust counterpart: `crates/pob-data/src/stat_describer.rs` (reads the JSON dumps of `Data/StatDescriptions`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `getScope` | ported | `crates/pob-data/src/stat_describer.rs` `get_scope` (specific-skill prefix stripping, parent scope chain, cache) |
| `matchLimit` | ported | `crates/pob-data/src/stat_describer.rs` `match_limit` |
| `applySpecial` | ported | `crates/pob-data/src/stat_describer.rs` `apply_special` (all value transforms; `mod_value_to_item_class` omitted, it indexes the `ItemClasses` global that only exists in the exporter, so the Lua app cannot run it either; unknown-function ConPrintf omitted, dev log) |
| `returned describe function (describeStats)` | ported | `crates/pob-data/src/stat_describer.rs` `describe_stats` |
| `describeStats: description selection, depth/order sort, placeholder formatting, lineMap` | ported | `crates/pob-data/src/stat_describer.rs` `describe_stats` / `render` / `fmt_range` |

## Data model: common helpers, data, items, passive tree, config options, build export

### src/Modules/Common.lua

Rust counterpart: `crates/pob-core/src/common.rs` (rounding, `sanitiseText`), `crates/pob-app/src/format/num_sep.rs` (`formatNumSep`), `crates/pob-calc/src/calcs/cache.rs` (global cache), `crates/pob-trade/src/trade_hash.rs` and `crates/pob-export/src/lua_util.rs` / `dat/table.rs` (hashing and binary helpers used by the exporter). The class library and generic table helpers are replaced by Rust types and std.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `prerequire` | not ported | Lua runtime plumbing (optional `require` of lua-profiler) |
| `coroutine.create` (override) | not ported | Lua runtime plumbing (coroutine tracking); Rust has no coroutines |
| `coroutine._list` | not ported | never called in `src/` |
| `addSuperParents` | not ported | Lua runtime plumbing (class library); replaced by Rust structs/traits |
| `getClass` | not ported | Lua runtime plumbing (class library) |
| `newClass` | not ported | Lua runtime plumbing (class library) |
| `class.__call` (in `newClass`) | not ported | Lua runtime plumbing (class library) |
| `parentCall` | not ported | Lua runtime plumbing (class library) |
| `parentIndex` | not ported | Lua runtime plumbing (class library) |
| `makeUnconstructedMeta` | not ported | Lua runtime plumbing (class library) |
| `wrapConstructor` / `class[className]` constructor wrapper | not ported | Lua runtime plumbing (class library) |
| `new` | not ported | Lua runtime plumbing (class library); Rust constructors replace it |
| `codePointToUTF8` | not ported | replaced by Rust std `char`/`String` UTF-8 encoding |
| `convertUTF16to8` | ported | `crates/pob-export/src/dat/table.rs` `utf16_to_utf8` (only `src/Export` uses it) |
| `codePointToUTF16` | not ported | replaced by Rust std `str::encode_utf16` (in `utf8_to_utf16`) |
| `convertUTF8to16` | ported | `crates/pob-export/src/dat/table.rs` `utf8_to_utf16` (only `src/Export` uses it) |
| `sanitiseText` | ported | `crates/pob-core/src/common.rs` `sanitise_text` |
| `intToBytes` | ported | `crates/pob-export/src/lua_util.rs` `hash_stats` / `crates/pob-trade/src/trade_hash.rs` `hash_stats` (`u32::to_le_bytes`) |
| `toUnsigned` (local) | not ported | folded into the `u32` arithmetic of `murmur_hash2` |
| `murmurMix` (local) | not ported | folded into `murmur_hash2` (`u32::wrapping_mul`) |
| `murmurHash2` | ported | `crates/pob-trade/src/trade_hash.rs` and `crates/pob-export/src/lua_util.rs` `murmur_hash2` |
| `bits` (local) | not ported | folded into `float_from_bits` bit operations |
| `bytesToInt` | ported | `crates/pob-export/src/scripts/passivetree/psg.rs` `int` (only `src/Export` uses it) |
| `bytesToUInt` | ported | `crates/pob-export/src/dat/table.rs` `read_uint` |
| `bytesToUShort` | ported | `crates/pob-export/src/dat/table.rs` `read_value` (`DataType::UInt16`) |
| `bytesToULong` | ported | `crates/pob-export/src/dat/table.rs` `read_ulong` |
| `bytesToFloat` | ported | `crates/pob-export/src/dat/table.rs` `float_from_bits` |
| `jsonToLua` | not ported | only used by `PassiveTree`'s tree download/conversion path, which is disabled; Rust reads tree JSON with serde_json |
| `isMouseInRegion` | not ported | SimpleGraphic host API replaced by egui hit testing |
| `qFmt` (local) | ported | `crates/pob-export/src/lua_util.rs` `write_lua_table` |
| `writeLuaTable` | ported | `crates/pob-export/src/lua_util.rs` `write_lua_table` (its `main:SaveModCache` caller is dev-only; the Rust mod parser has no mod cache) |
| `copyTable` | not ported | replaced by Rust std `Clone` |
| `copyTableSafe` | not ported | replaced by Rust std `Clone` |
| `mergeDB` | ported | `crates/pob-calc/src/setup/mod.rs` `merge_db` |
| `specCopy` | ported | `crates/pob-calc/src/setup/mod.rs` `spec_copy` |
| `wipeTable` | not ported | replaced by Rust std collection `clear()` / fresh values |
| `isValueInTable` | not ported | replaced by Rust std iterator `find`/`position`/`contains` |
| `isValueInArray` | not ported | replaced by Rust std iterator `position`/`contains` |
| `isValueInArrayPred` | not ported | never called in `src/` |
| `prettyPrintTable` | not ported | dev-only (only called by `Calcs.lua` `infoDump`, whose call is commented out) |
| `tableConcat` | not ported | replaced by Rust std `Vec::extend` / `concat` |
| `tableDeepEquals` | not ported | replaced by Rust std `PartialEq` |
| `pairsYield` | not ported | Lua runtime plumbing (coroutine time-slicing of the unique/rare DB load) |
| `pairsSortByKey` | not ported | replaced by Rust std `BTreeMap` / sorted iteration (exporter copy in `crates/pob-export/src/scripts/passivetree_ggg.rs`) |
| `naturalSortCompare` | ported | `crates/pob-app/src/build_list/scan.rs` `natural_sort_less` |
| `round` | ported | `crates/pob-core/src/common.rs` `round`, `round_to` |
| `floor` | ported | `crates/pob-core/src/common.rs` `floor_to` (no-`dec` form is `f64::floor`) |
| `roundSymmetric` | ported | `crates/pob-core/src/common.rs` `round_symmetric`, `round_symmetric_to` |
| `alwaysPositiveRound` | ported | `crates/pob-core/src/common.rs` `always_positive_round` |
| `floorSymmetric` | ported | `crates/pob-core/src/common.rs` `floor_symmetric`, `floor_symmetric_to` |
| `ceilSymmetric` | ported | `crates/pob-core/src/common.rs` `ceil_symmetric` |
| `triangular` | ported | `crates/pob-core/src/common.rs` `triangular` |
| `formatNumSepInner` (local) | ported | `crates/pob-app/src/format/num_sep.rs` `format_inner` |
| `formatNumSep` | ported | `crates/pob-app/src/format/num_sep.rs` `format_num_sep` (oracle-tested) |
| `getFormatNumSep` | not ported | never called in `src/` |
| `formatRound` | ported | `crates/pob-core/src/common.rs` `format_round` |
| `getFormatRound` | not ported | never called in `src/` |
| `formatPercent` | not ported | never called in `src/` (only via `getFormatPercent`, itself never called) |
| `getFormatPercent` | not ported | never called in `src/` |
| `formatSec` | not ported | never called in `src/` (only via `getFormatSec`, itself never called) |
| `getFormatSec` | not ported | never called in `src/` |
| `copyFile` | not ported | replaced by Rust std `std::fs::copy` (`crates/pob-app/src/build_list/mod.rs`) |
| `zip` | not ported | replaced by Rust std `Iterator::zip` |
| `cacheSkillUUID` | ported | `crates/pob-calc/src/calcs/cache.rs` `cache_skill_uuid` |
| `cacheData` | ported | `crates/pob-calc/src/calcs/cache.rs` `cache_data` |
| `wipeGlobalCache` | ported | `crates/pob-calc/src/calcs/cache.rs` `wipe_global_cache` |
| `supportEnabled` | not ported | never called in `src/` |
| `string:split` | ported | `crates/pob-app/src/tabs/skills/gem_search.rs` `split_tags` (only caller splits on `:`) |
| `ceil_b` | not ported | never called in `src/` |
| `floor_b` | not ported | never called in `src/` |
| `urlEncode` (+ `charToHex`) | not ported | never called in `src/` |
| `urlDecode` (+ `hexToChar`) | not ported | never called in `src/` (the host `UrlDecode` is ported as `crates/pob-app/src/tabs/import/sites.rs` `url_decode`) |
| `string:matchOrPattern` | ported | `crates/pob-app/src/tabs/tree/search.rs` `match_or_pattern` (oracle-tested) |
| `generateOrPatterns` (local) | ported | `crates/pob-app/src/tabs/tree/search.rs` `or_patterns` |
| `ImportBuild` | ported | `crates/pob-app/src/tabs/import/code.rs` `classify` (trim, redirect unwrap, site match, code decode) + `crates/pob-app/src/tabs/import/sites.rs` `download_build`; its caller `ExtBuildListControl` is audited with that control |
| `escapeGGGString` | ported | `crates/pob-items/src/item/parse/mod.rs` `escape_ggg_string`; `crates/pob-app/src/tabs/import/character/json.rs` `escape_ggg_string` |
| `getHashFromString` | ported | `crates/pob-calc/src/setup/items.rs` `jewel_hash_text` (raw text instead of SHA-1; only compared for equality) |
| `GetVirtualScreenSize` | not ported | SimpleGraphic host API replaced by egui (DPI scaling via `pixels_per_point`) |
| `HashStats` | ported | `crates/pob-trade/src/trade_hash.rs` `hash_stats` |
| `applyDDSCoords` | ported | `crates/pob-app/src/tabs/tree/assets.rs` `Catalog::add_dds_sheet` |

### src/Modules/Utils.lua

Rust counterpart: `crates/pob-export/src/scripts/utils.rs`. The module is used by the exporter scripts and by `TradeQueryGenerator`'s data-file regeneration.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `indentFor` (local) | ported | `crates/pob-export/src/scripts/utils.rs` `stringify` |
| `strSort` (local) | ported | `crates/pob-export/src/scripts/utils.rs` `stringify` / `key_string` ordering |
| `writeStringify` (local) | ported | `crates/pob-export/src/scripts/utils.rs` `stringify`, `quote_single_line` |
| `M.stringify` | ported | `crates/pob-export/src/scripts/utils.rs` `stringify` |
| `M.saveTableToFile` | ported | `crates/pob-export/src/scripts/utils.rs` `save_table_to_file` |

### src/Modules/Data.lua

Rust counterpart: `crates/pob-data/src/lib.rs` (`GameData::load`). Literal tables became `data/constants.json` and the data modules became generated JSON (`data/README.md`); the skill/stat-map makers are evaluated by `pob-export` when generating that JSON.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `skillTypes` / `itemTypes` file lists | ported | `crates/pob-data/src/lib.rs` `SKILL_FILES`, `ITEM_TYPES` |
| `makeSkillMod` (local) | ported | `crates/pob-export/src/luadata/value.rs` `Native::SkillMod` (applied when converting data modules to JSON) |
| `makeFlagMod` (local) | ported | `crates/pob-export/src/luadata/value.rs` `Native::FlagMod` |
| `makeSkillDataMod` (local) | ported | `crates/pob-export/src/luadata/value.rs` `Native::SkillDataMod` |
| `processMod` (local) | ported | `crates/pob-data/src/lib.rs` `process_mod`, `process_skill_mods` |
| `Data/Misc` merge into `data` | ported | `data/misc.json`, `GameData::misc` |
| `data.powerStatList` table | ported | `data/constants.json` `powerStatList`; `crates/pob-app/src/tabs/tree/power/stats.rs` `power_stats` (`requiresEHP` as `requires_ehp`); test `power/tests.rs` `power_stat_list_matches_lua` |
| `data.powerStatList.GetFromOutput` | ported | `crates/pob-app/src/tabs/tree/power/stats.rs` `get_from_output`; `crates/pob-trade/src/stats.rs` `get_from_output` |
| `getEntry` (local of `GetFromOutput`) | ported | folded into `get_from_output` |
| `powerStatList` minion copies (`minionNonApplicableStats` loop) | ported | `crates/pob-app/src/tabs/tree/power/stats.rs` `power_stats` (`MINION_NON_APPLICABLE`) |
| `data.misc` | ported | `data/constants.json` `misc`, `GameData::misc_num` |
| `data.skillColorMap` | ported | `crates/pob-app/src/tabs/skills/group_tooltip.rs`, `crates/pob-app/src/build/spectre_library/lists.rs` |
| `effectiveMonsterLevel` / `data.monsterExperienceLevelMap` | ported | `crates/pob-data/src/experience.rs` `GameData::effective_monster_level` / `monster_experience_level_map` / `experience_multipliers` (the level box tooltip lines; `crates/pob-data/tests/experience_assets_parity.rs`) |
| `data.cursePriority` | ported | `data/constants.json`; `crates/pob-calc/src/perform/actor/buffs.rs` `determine_curse_priority` |
| `data.keystones`, ailment type lists, `buildupTypes`, `defaultAilmentDamageTypes`, `weaponTypeInfo`, `unarmedWeaponData` | ported | `data/constants.json`, `GameData::constant` |
| `data.defaultHighPrecision` / `data.highPrecisionMods` | ported | `crates/pob-data/src/lib.rs` `default_high_precision`, `high_precision` |
| `data.modScalability` | ported | `data/mod_scalability.json`, `GameData::mod_scalability` |
| `data.setJewelRadiiGlobally` | ported | `crates/pob-tree/src/radius.rs` `JewelRadii::for_version` (per tree version) |
| `data.jewelRadii` / `data.nonUniqueTimeLostJewelRadiusUpgrades` | ported | `data/constants.json`; `crates/pob-tree/src/radius.rs` `from_tables`, `parse_upgrades` |
| `data.resolveTimeLostRadiusIndex` | ported | `crates/pob-tree/src/radius.rs` `resolve_time_lost_radius_index` |
| `data.describeStats` load | ported | `crates/pob-data/src/stat_describer.rs` (StatDescriber audited separately) |
| `data.itemMods` load | ported | `crates/pob-data/src/lib.rs` `GameData::load` (`item_mods`) |
| Time-Lost `JewelRadius` affix prefix block | ported | `crates/pob-data/src/lib.rs` `prefix_jewel_radius_mods` |
| `data.essences` / `data.emotions` / `data.buildFileInventorySlotMap` | ported | `GameData::essences`; `data/liquid_emotions.json` (`crates/pob-app/src/tabs/items/popups/modifier_sources.rs`); `data/inventory_slots.json` (`crates/pob-app/src/tabs/import/planner/mod.rs`) |
| `data.costs` and its by-resource `__index` metatable | ported | `GameData::costs`; `crates/pob-calc/src/offence/costs.rs` `index_of` |
| `data.mapMods` | not ported | never read in `src/` outside `Data.lua` |
| `data.itemTagSpecial` / `data.itemTagSpecialExclusionPattern` | ported | `data/constants.json`; `crates/pob-items/src/item/substring.rs` `special_patterns` |
| Boss block (`data.bosses`, `bossStats`, `bossSkills`, `bossSkillsList`, `enemyIsBossTooltip`) | ported | `data/constants.json`, `data/boss_skills.json`; `crates/pob-build/src/config/options/enemy.rs` |
| `data.skills` load loop (names, ids, `modSource`, `processMod`) | ported | `crates/pob-data/src/lib.rs` `GameData::load`, `process_skill_mods` |
| `data.skillStatMapMeta.__index` | ported | `crates/pob-data/src/lib.rs` `stat_map_entry` |
| `data.gems` / `data.characterMeleeSkills` load | ported | `crates/pob-data/src/lib.rs` `GameData::load` |
| `data.assets` / `data.skillAssets` load | ported | `crates/pob-data/src/assets.rs` `AssetAtlas` (`GameData::assets` / `skill_assets`, `find`, `DdsCoord::uv`; `crates/pob-data/tests/experience_assets_parity.rs`); drawn in tooltips by `crates/pob-app/src/widgets/tooltip/art.rs` (the Spectre library art is separate GUI work) |
| `setupGem` (local) | ported | `crates/pob-data/src/lib.rs` `setup_gems` (gem `naturalMaxLevel` comes from the data; `uniqueTriggered` gems are kept out of `gemForBaseName`) |
| Vaal gem lookup loop (`gemGrantedEffectIdForVaalGemId`, `gemVaalGemIdForBaseGemId`) | ported | `crates/pob-data/src/lib.rs` `setup_gems` |
| `characterMeleeSkills` game id resolution loop | ported | `crates/pob-app/src/tabs/import/character/skills.rs` `first_melee_gem` |
| Minions / spectres load and mod sources | ported | `crates/pob-data/src/lib.rs` `load_minions` |
| `data.printMissingMinionSkills` | not ported | never called (dev helper; its output line is commented out) |
| `data.runeforgingCrafts` | ported | `GameData::runeforging_crafts` (`data/verisium_crafts.json`) |
| `data.itemBases` / `data.itemBasesByName` (sorted) | ported | `crates/pob-data/src/lib.rs` `load_item_bases` |
| `data.getItemBase` | ported | `crates/pob-data/src/lib.rs` `get_item_base` |
| `data.getItemBaseDistinction` | ported | `crates/pob-data/src/lib.rs` `item_base_distinction` |
| `data.itemBaseLists` / `data.itemBaseTypeList` | ported | `crates/pob-data/src/lib.rs` `load_item_bases` |
| `data.rares` | ported | `GameData::rares` |
| `data.uniques` (+ `race`, `Special/Generated`, `Special/New`) | ported | `GameData::load` (`uniques/*`, `uniques_race`, `uniques_generated`); `Special/New` only defines an empty `data.uniques.new` |
| `data.questRewards` | ported | `data/quest_rewards.json` (`crates/pob-build/src/config/options/quest.rs`, `crates/pob-app/src/build/progress.rs`, import quests) |
| `data.flavourText` | ported | `data/flavour_text.json` (`crates/pob-app/src/tabs/items/tooltip/mod.rs`, gem tooltip) |
| `data.worldAreas` | ported | `data/world_areas.json` (`crates/pob-app/src/build/spectre_library/lists.rs`) |
| `data.runeInfluences` | ported | `data/constants.json`; `crates/pob-app/src/tabs/items/popups/modifier_sources.rs` |

### src/Modules/DataLegionLookUpTableHelper.lua

Rust counterpart: none. The module is never loaded (no `LoadModule`/`require` of it in `src/`); its `readLUT` is only referenced by commented-out `PassiveSpec` code and by `TreeTab:FindTimelessJewel`, whose call is commented out in PoE2.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `loadJewelFile` (local) | not ported | module never loaded in `src/` (timeless jewel LUTs unused in PoE2) |
| `loadTimelessJewel` (local) | not ported | module never loaded in `src/` |
| `generateLUT` (local) | not ported | commented out in Lua |
| `repairLUTs` (local) | not ported | module never loaded in `src/` |
| `readLUT` (local) | not ported | module never loaded in `src/`; callers commented out |

### src/Modules/ItemTools.lua

Rust counterpart: `crates/pob-items/src/tools/` (`mod.rs`, `range.rs`, `format.rs`, `runeforging.rs`); `itemLib.wiki` in `crates/pob-app/src/links.rs`. `applyRange` is oracle-tested in `crates/pob-items/tests/item_parity.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `itemLib.getRuneforgedPrefix` | ported | `crates/pob-items/src/tools/mod.rs` `get_runeforged_prefix` |
| `addRuneforgingBaseMappings` (local) | ported | `crates/pob-items/src/tools/runeforging.rs` `add_base_mappings` |
| `addRuneforgingImplicits` (local) | ported | `crates/pob-items/src/tools/runeforging.rs` `add_implicits` |
| `itemLib.addRuneforgingBaseVariants` | ported | `crates/pob-items/src/tools/runeforging.rs` `add_runeforging_base_variants` |
| `itemLib.applyValueScalar` | ported | `crates/pob-items/src/tools/mod.rs` `apply_value_scalar` |
| `itemLib.formatValue` | ported | `crates/pob-items/src/tools/mod.rs` `format_value` |
| `antonymFunc` (local) | ported | `crates/pob-items/src/tools/mod.rs` `antonym`, `apply_antonyms` |
| `itemLib.isZeroValueLine` | ported | `crates/pob-items/src/tools/mod.rs` `is_zero_value_line` |
| `replaceNthInstance` (local) | ported | `crates/pob-items/src/tools/range.rs` `replace_nth_hash` |
| `checkSubstitutionCombinations` (local) | ported | `crates/pob-items/src/tools/range.rs` `check_substitution_combinations` |
| `itemLib.applyRange` | ported | `crates/pob-items/src/tools/range.rs` `apply_range` |
| `findScalableLine` (local of `applyRange`) | ported | `crates/pob-items/src/tools/range.rs` `find_scalable_line` |
| `applyRange`: scalability format table (all 33 `divide_by_*` / `per_minute_*` / `milliseconds_*` / `locations_to_metres` / `deciseconds_*` formats) | ported | `crates/pob-items/src/tools/range.rs` `format_scalable` |
| `applyRange`: fallback range anonymous functions (high-precision detection, rounding) | ported | `crates/pob-items/src/tools/range.rs` `apply_range_fallback` |
| `itemLib.formatModLine` | ported | `crates/pob-items/src/tools/format.rs` `format_mod_line` |
| `itemLib.wiki.openGem` | ported | `crates/pob-app/src/links.rs` `open_gem_wiki` |
| `itemLib.wiki.openItem` | ported | `crates/pob-app/src/links.rs` `open_item_wiki` |
| `itemLib.wiki.open` | ported | `crates/pob-app/src/links.rs` `wiki_url`, `open_wiki` |
| `itemLib.wiki.matchesKey` | ported | `crates/pob-app/src/links.rs` `wiki_key_released` (F1) |
| `itemLib.wiki.triggered` | not ported | written but never read in `src/` |

### src/Modules/ItemSlotHelper.lua

Rust counterpart: `crates/pob-app/src/tabs/tree/preview.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `M.DrawViewer` | ported | `crates/pob-app/src/tabs/tree/preview.rs` `socket_viewer`, `socket_zoom` (border, background, radius-fitting zoom, crosshair) |

### src/Classes/Item.lua

Rust counterpart: `crates/pob-items/src/item/` (`mod.rs`, `parse/*`, `base.rs`, `build_raw.rs`, `runes.rs`, `variants.rs`, `craft.rs`, `mod_list.rs`, `slot.rs`, `substring.rs`). `crates/pob-items/tests/item_parity.rs` compares every unique (and variant), the rare DB and generated items against the Lua oracle (parse, mod lines, mod lists, `BuildRaw`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `getCatalystScalar` (local) | ported | `crates/pob-items/src/item/parse/mod_line.rs` `get_catalyst_scalar` |
| `normaliseModLine` (local) | ported | `crates/pob-items/src/item/base.rs` `normalise_mod_line` |
| `sortCraftedModLines` (local) | ported | `crates/pob-items/src/item/parse/finish.rs` `sort_crafted_mod_lines` |
| `ItemClass:Item` | ported | `crates/pob-items/src/item/mod.rs` `Item::new` |
| `baseHasImplicitLine` (local) | ported | `crates/pob-items/src/item/parse/mod_line.rs` `base_has_implicit_line` |
| `getTagBasedModifiers` (local) | not ported | dev-only; its only call (in `FindModifierSubstring`) is commented out |
| `ItemClass:FindModifierSubstring` | ported | `crates/pob-items/src/item/substring.rs` `find_modifier_substring` |
| `specToNumber` (local) | ported | `crates/pob-items/src/item/parse/mod.rs` `spec_to_number` |
| `parseItemSpec` (local) | ported | `crates/pob-items/src/item/parse/mod.rs` `parse_item_spec` |
| `parseIdSpec` (local) | ported | `crates/pob-items/src/item/parse/mod.rs` `parse_id_spec` |
| `ItemClass:HasVariantGroups` | ported | `crates/pob-items/src/item/variants.rs` `has_variant_groups` |
| `ItemClass:HasIndependentVariants` | ported | `crates/pob-items/src/item/variants.rs` `has_independent_variants` |
| `ItemClass:UsesVersionedOrGroupedVariants` | ported | `crates/pob-items/src/item/variants.rs` `uses_versioned_or_grouped_variants` |
| `ItemClass:IsVariantGroupOptionEligible` | ported | `crates/pob-items/src/item/variants.rs` `is_variant_group_option_eligible` |
| `ItemClass:GetVariantGroupOptions` | ported | `crates/pob-items/src/item/variants.rs` `get_variant_group_options` |
| `ItemClass:NormaliseVariantSelections` | ported | `crates/pob-items/src/item/variants.rs` `normalise_variant_selections` |
| `ItemClass:GetUniqueDBItem` | ported | `crates/pob-items/src/item/base.rs` `get_unique_db_item` |
| `getAffixLimitChange` (local) | ported | `crates/pob-items/src/item/parse/mod.rs` `affix_limit_change` |
| `addAffixLimitChange` (local) | ported | `crates/pob-items/src/item/parse/mod.rs` `Item::add_affix_limit_change` |
| `ItemClass:ParseRaw` | ported | `crates/pob-items/src/item/parse/mod.rs` `parse_raw` |
| `ParseRaw`: header (Item Class, rarity, name, Unidentified, magic/normal base) | ported | `crates/pob-items/src/item/parse/mod.rs` `parse_header` |
| `ParseRaw`: selection tag pre-pass (variants, groups, versions) | ported | `crates/pob-items/src/item/parse/mod.rs` `read_selection_specs` |
| `ParseRaw`: main line loop (spec lines, base lines, mod lines, affixes, rolls) | ported | `crates/pob-items/src/item/parse/mod.rs` `parse_line`; `parse/spec.rs`; `parse/base_line.rs`; `parse/mod_line.rs` |
| `ParseRaw`: base candidates, runeforged base and title handling | ported | `crates/pob-items/src/item/parse/finish.rs` (`resolve_base_candidate`, `set_base`) |
| `ParseRaw`: socketed rune / soul core resolution | ported | `crates/pob-items/src/item/runes.rs` `resolve_socketed_augments`, `group_runes_by_stat` |
| `ParseRaw`: advanced-copy unique stat order, mod magnitudes, requirements, affix limits, quality, jewel radius | ported | `crates/pob-items/src/item/parse/finish.rs` (`unique_stat_order`, `apply_mod_magnitudes`, `apply_requirements`, rune affix capacity, `apply_affix_limits`) |
| `ParseRaw`: overflowing serialized crafted affixes (trim, recraft, rebuild raw) | ported | `crates/pob-items/src/item/parse/finish.rs` `finish` (`AffixTrim` from `apply_affix_limits`; `ParseState::has_serialized_crafted_affixes` set in `parse/spec.rs`) |
| `ParseRaw`: "Catalysts can be applied to this item" (`canHaveCatalyst`) | ported | `crates/pob-items/src/item/parse/mod_line.rs` `read_line_effects` |
| `getRuneLineParts` (local) | ported | `crates/pob-items/src/item/runes.rs` `rune_line_parts` |
| `compareRuneValueSets` (local) | ported | `crates/pob-items/src/item/runes.rs` `compare_value_sets` |
| `runeValueSetsEqual` (local) | ported | `crates/pob-items/src/item/runes.rs` `value_sets_equal` |
| `addRuneValueSets` (local) | ported | `crates/pob-items/src/item/runes.rs` `add_value_sets` |
| `runeValueSetExceeds` (local) | ported | `crates/pob-items/src/item/runes.rs` `value_set_exceeds` |
| `findRuneCombination` (local) | ported | `crates/pob-items/src/item/runes.rs` `find_rune_combination` |
| `search` (local of `findRuneCombination`) | ported | `crates/pob-items/src/item/runes.rs` `find_rune_combination` (`run`) |
| `addModToGroupedRunes` (local) | ported | `crates/pob-items/src/item/runes.rs` `group_runes_by_stat` |
| `ItemClass:SetBase` | ported | `crates/pob-items/src/item/base.rs` `set_base` |
| `implicitMatchKey` (local) | ported | `crates/pob-items/src/item/base.rs` `implicit_match_key` |
| `ItemClass:ResolveBaseCandidate` | ported | `crates/pob-items/src/item/base.rs` `resolve_base_candidate` |
| `ItemClass:NormaliseQuality` | ported | `crates/pob-items/src/item/base.rs` `normalise_quality` |
| `ItemClass:GetModSpawnWeight` | ported | `crates/pob-items/src/item/base.rs` `get_mod_spawn_weight` |
| `ItemClass:BuildRaw` | ported | `crates/pob-items/src/item/build_raw.rs` `build_raw` |
| `writeModLine` (local) | ported | `crates/pob-items/src/item/build_raw.rs` `write_mod_line` |
| `prependToAllLines` (local) | ported | `crates/pob-items/src/item/build_raw.rs` `write_mod_line` (`prepend_all` closure) |
| `makeIdSpec` (local) | ported | `crates/pob-items/src/item/build_raw.rs` `id_spec` |
| `ItemClass:BuildAndParseRaw` | ported | `crates/pob-items/src/item/build_raw.rs` `build_and_parse_raw` |
| `ItemClass:UpdateRunes` | ported | `crates/pob-items/src/item/runes.rs` `update_runes` |
| `addModLine` (local of `UpdateRunes`) | ported | `crates/pob-items/src/item/runes.rs` `add_rune_mod_line` |
| `ItemClass:ApplySocketedRuneDisplayScalars` | ported | `crates/pob-items/src/item/runes.rs` `apply_socketed_rune_display_scalars` |
| `ItemClass:GetActiveModListForSlotNum` | ported | `crates/pob-items/src/item/mod_list.rs` `get_active_mod_list_for_slot_num` |
| `ItemClass:Craft` | ported | `crates/pob-items/src/item/craft.rs` `craft` (keeps disabled affix-capacity lines disabled) |
| `ItemClass:CheckModLineVariant` | ported | `crates/pob-items/src/item/variants.rs` `check_mod_line_variant` |
| `ItemClass:GetModLineVariantCount` | ported | `crates/pob-items/src/item/variants.rs` `get_mod_line_variant_count` |
| `ItemClass:GetSocketedAugmentTypes` | ported | `crates/pob-items/src/item/base.rs` `get_socketed_augment_types` |
| `ItemClass:GetPrimarySlot` | ported | `crates/pob-items/src/item/base.rs` `get_primary_slot` |
| `ItemClass:GetArmourDataValue` | ported | `crates/pob-items/src/item/base.rs` `get_armour_data_value` |
| `calcLocal` (local) | ported | `crates/pob-items/src/item/mod_list.rs` `calc_local`, `calc_local_flag` |
| `ItemClass:BuildModListForSlotNum` | ported | `crates/pob-items/src/item/slot.rs` `build_mod_list_for_slot_num` (weapon/armour/flask/charm/jewel data) |
| `ItemClass:BuildModListsForSlots` | ported | `crates/pob-items/src/item/mod_list.rs` `build_mod_lists_for_slots` |
| `getRangedModList` | ported | `crates/pob-items/src/item/mod_list.rs` `get_ranged_mod_list` |
| `ItemClass:BuildModList` | ported | `crates/pob-items/src/item/mod_list.rs` `build_mod_list` (granted skills swapped for their `ExtraSkillVariant`) |
| `processModLine` (local of `BuildModList`) | ported | `crates/pob-items/src/item/mod_list.rs` `process_mod_line` |

### src/Classes/PassiveTree.lua

Rust counterpart: `crates/pob-tree/src/tree/` (`mod.rs`, `load.rs`), `crates/pob-tree/src/stats.rs`, `crates/pob-tree/src/legion.rs`; rendering data in `crates/pob-app/src/tabs/tree/assets.rs` and `render_data.rs`. `crates/pob-tree/tests/tree_parity.rs` compares every tree version against Lua.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `getFile` (local) | not ported | tree download is disabled in Lua (`main.allowTreeDownload` assignment is commented out) |
| `PassiveTreeClass:PassiveTree` | ported | `crates/pob-tree/src/tree/mod.rs` `PassiveTree::load`, `load_from` |
| `PassiveTree`: tree file read / download + `jsonToLua` conversion | not ported | download branch disabled in Lua; Rust reads `data/tree/<version>.json` |
| `PassiveTree`: class / ascendancy name maps | ported | `crates/pob-tree/src/tree/load.rs` `build_classes`, `ascendancy` |
| `PassiveTree`: assets / `ddsCoords` / `spriteCoords` image loading | ported | `crates/pob-app/src/tabs/tree/assets.rs` `Catalog::load`, `TextureCache` (no PoE2 tree data has `spriteCoords`) |
| `PassiveTree`: `nodeOverlay` art sizes | ported | `crates/pob-app/src/tabs/tree/render_data.rs` (`GetNodeTargetSize` sizes) |
| `PassiveTree`: groups (`n`, `oo`) | ported | `crates/pob-tree/src/tree/load.rs` `groups`, `group` |
| `PassiveTree`: node processing loop (types, maps, sockets, masteries, options) | ported | `crates/pob-tree/src/tree/load.rs` `build_node`, `classify`, `register_group`, `build_options` |
| `PassiveTree`: connectors (`linkedId`, `BuildConnector`, culling bounds, asset names) | ported | `crates/pob-tree/src/tree/load.rs` `link_nodes`; `crates/pob-app/src/tabs/tree/render_data.rs` |
| `PassiveTree`: socket and keystone `nodesInRadius` | ported | `crates/pob-tree/src/tree/load.rs` `compute_radii`; `crates/pob-tree/src/radius.rs` `nodes_in_radius` |
| `PassiveTree`: `ConnectedTo<Class>Start` conditions | ported | `crates/pob-tree/src/tree/load.rs` `add_class_start_conditions` |
| `PassiveTree`: legion node types and stats | ported | `crates/pob-tree/src/legion.rs` `LegionData::load`, `legion_node_type` |
| `PassiveTreeClass:ProcessStats` | ported | `crates/pob-tree/src/stats.rs` `process_stats` |
| `PassiveTreeClass:ProcessNode` | ported | `crates/pob-tree/src/tree/mod.rs` `process_node`, `position_node`; `crates/pob-tree/src/tree/load.rs` `build_node` |
| `PassiveTreeClass:LoadImage` | ported | `crates/pob-app/src/tabs/tree/assets.rs` `Catalog::add_png`, `add_dds_sheet`, `TextureCache` |
| `PassiveTreeClass:BuildConnector` | ported | `crates/pob-app/src/tabs/tree/render_data.rs` (`BuildConnector`) |
| `PassiveTreeClass:BuildArc` | ported | `crates/pob-app/src/tabs/tree/render_data.rs` (`BuildArc`) |
| `PassiveTreeClass:CalcOrbitAngles` | ported | `crates/pob-tree/src/tree/mod.rs` `calc_orbit_angles` |
| `PassiveTreeClass:GetAssetByName` | ported | `crates/pob-app/src/tabs/tree/assets.rs` `Catalog::get` |
| `PassiveTreeClass:GetNodeTargetSize` | ported | `crates/pob-app/src/tabs/tree/render_data.rs` (`GetNodeTargetSize`) |

### src/Classes/PassiveSpec.lua

Rust counterpart: `crates/pob-tree/src/spec/` (`mod.rs`, `alloc.rs`, `class.rs`, `depends.rs`, `paths.rs`, `granted.rs`, `jewels.rs`, `overrides.rs`, `cluster.rs`, `persist.rs`, `url.rs`). `crates/pob-tree/tests/spec_parity.rs` compares allocation, pathing, dependencies, links and conversion against Lua.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `PassiveSpecClass:PassiveSpec` | ported | `crates/pob-tree/src/spec/mod.rs` `PassiveSpec::new` |
| `PassiveSpecClass:Init` | ported | `crates/pob-tree/src/spec/mod.rs` `init` |
| `PassiveSpecClass:Load` | ported | `crates/pob-tree/src/spec/persist.rs` `load` (`load_sockets`, `load_notes`, `load_node_list`) |
| `PassiveSpecClass:Save` | ported | `crates/pob-tree/src/spec/persist.rs` `save`, `save_overrides` |
| `PassiveSpecClass:PostLoad` | ported | `crates/pob-tree/src/spec/cluster.rs` `post_load` |
| `PassiveSpecClass:ImportFromNodeList` | ported | `crates/pob-tree/src/spec/persist.rs` `import_from_node_list` |
| `PassiveSpecClass:AllocateDecodedNodes` | ported | `crates/pob-tree/src/spec/url.rs` `allocate_decoded_nodes` |
| `PassiveSpecClass:AllocateMasteryEffects` | ported | `crates/pob-tree/src/spec/url.rs` `allocate_mastery_effects` |
| `PassiveSpecClass:DecodePoePlannerURL` | ported | `crates/pob-tree/src/spec/url.rs` `decode_poeplanner_url` |
| `byteToInt` (local) | ported | `crates/pob-tree/src/spec/url.rs` `u16_le_at` |
| `translatePoepToGggTreeVersion` (local) | ported | `crates/pob-tree/src/spec/url.rs` `poeplanner_to_ggg_minor` |
| `PassiveSpecClass:DecodeURL` | ported | `crates/pob-tree/src/spec/url.rs` `decode_url` |
| `PassiveSpecClass:EncodeURL` | ported | `crates/pob-tree/src/spec/url.rs` `encode_url` |
| `PassiveSpecClass:SelectClass` | ported | `crates/pob-tree/src/spec/class.rs` `select_class` |
| `PassiveSpecClass:ResetAscendClass` | ported | `crates/pob-tree/src/spec/class.rs` `reset_ascend_class` |
| `PassiveSpecClass:SelectAscendClass` | ported | `crates/pob-tree/src/spec/class.rs` `select_ascend_class` |
| `PassiveSpecClass:SelectSecondaryAscendClass` | ported | `crates/pob-tree/src/spec/class.rs` `select_secondary_ascend_class` |
| `PassiveSpecClass:IsClassConnected` | ported | `crates/pob-tree/src/spec/class.rs` `is_class_connected` |
| `PassiveSpecClass:ConnectToClass` | ported | `crates/pob-tree/src/spec/class.rs` `connect_to_class` |
| `isMainTreeNode` (local of `ConnectToClass`) | ported | `crates/pob-tree/src/spec/class.rs` `connect_to_class` |
| `PassiveSpecClass:ResetNodes` | ported | `crates/pob-tree/src/spec/mod.rs` `reset_nodes` |
| `PassiveSpecClass:CanPathThroughAllocMode` | ported | `crates/pob-tree/src/spec/alloc.rs` `can_path_through_alloc_mode` |
| `isUnallocGlobalNode` (local) | ported | `crates/pob-tree/src/spec/mod.rs` `SpecNode::is_unalloc_global` |
| `pathHasUnallocGlobalNode` (local) | ported | `crates/pob-tree/src/spec/alloc.rs` `path_has_unalloc_global_node` |
| `PassiveSpecClass:GetAllocationPath` | ported | `crates/pob-tree/src/spec/alloc.rs` `get_allocation_path` |
| `PassiveSpecClass:GetEffectiveAllocationPath` | ported | `crates/pob-tree/src/spec/alloc.rs` `get_effective_allocation_path` |
| `PassiveSpecClass:AllocNode` | ported | `crates/pob-tree/src/spec/alloc.rs` `alloc_node` |
| `PassiveSpecClass:DeallocSingleNode` | ported | `crates/pob-tree/src/spec/alloc.rs` `dealloc_single_node` |
| `PassiveSpecClass:DeallocNode` | ported | `crates/pob-tree/src/spec/alloc.rs` `dealloc_node` |
| `PassiveSpecClass:CountAllocNodes` | ported | `crates/pob-tree/src/spec/alloc.rs` `count_alloc_nodes` |
| `PassiveSpecClass:FindStartFromNode` | ported | `crates/pob-tree/src/spec/depends.rs` `find_start_from_node` |
| `PassiveSpecClass:GetJewel` | ported | `crates/pob-tree/src/spec/jewels.rs` `get_jewel`; the item's `jewelData` (intuitive leap, From Nothing keystones, conqueror, cluster fields) is read by `crates/pob-tree/src/spec/context.rs` `JewelData::from_table` |
| `normalisePassiveName` (local) | ported | `crates/pob-tree/src/spec/granted.rs` `normalise_passive_name` |
| `PassiveSpecClass:ResolveGrantedPassiveNodes` | ported | `crates/pob-tree/src/spec/granted.rs` `resolve_granted_passive_nodes` |
| `getItemForGrantedPassiveSlot` (local) | ported | `crates/pob-tree/src/spec/granted.rs` `item_for_granted_slot` |
| `PassiveSpecClass:SetGrantedPassiveNodes` | ported | `crates/pob-tree/src/spec/granted.rs` `set_granted_passive_nodes` |
| `PassiveSpecClass:CollectGrantedPassiveNodesFromItems` | ported | `crates/pob-tree/src/spec/granted.rs` `collect_granted_passive_nodes_from_items` |
| `PassiveSpecClass:SetNodeDistanceToClassStart` | ported | `crates/pob-tree/src/spec/paths.rs` `set_node_distance_to_class_start` |
| `PassiveSpecClass:AddMasteryEffectOptionsToNode` | ported | `crates/pob-tree/src/spec/overrides.rs` `add_mastery_effect_options_to_node` |
| `PassiveSpecClass:NodesInIntuitiveLeapLikeRadius` | ported | `crates/pob-tree/src/spec/jewels.rs` `nodes_in_intuitive_leap_like_radius` |
| `PassiveSpecClass:BuildNodePathsToRootNodes` | ported | `crates/pob-tree/src/spec/paths.rs` `build_node_paths_to_root_nodes` |
| `PassiveSpecClass:GetJewelRadiusIndex` | ported | `crates/pob-tree/src/spec/jewels.rs` `get_jewel_radius_index` |
| `PassiveSpecClass:BuildAllDependsAndPaths` | ported | `crates/pob-tree/src/spec/depends.rs` `build_all_depends_and_paths` |
| `BuildAllDependsAndPaths`: intuitive-leap / radius mods from allocated ascendancy and jewels | ported | `crates/pob-tree/src/spec/depends.rs` `collect_ascendancy_radius_mods`, `apply_replacements_and_jewel_radii`, `jewel_effects_on` |
| `BuildAllDependsAndPaths`: attribute nodes, overrides, conquered (timeless) nodes | ported | `crates/pob-tree/src/spec/depends.rs` `apply_overrides_and_conquests` |
| `BuildAllDependsAndPaths`: mastery effect mods and counts | ported | `crates/pob-tree/src/spec/depends.rs` `refresh_mastery_and_notable_counts` |
| `BuildAllDependsAndPaths`: dependency resolution, unlock constraints, orphan pruning | ported | `crates/pob-tree/src/spec/depends.rs` `resolve_dependencies`, `record_unreachable`, `prune_orphans` |
| `BuildAllDependsAndPaths`: intuitive-leap dependencies and path rebuild | ported | `crates/pob-tree/src/spec/depends.rs` `add_intuitive_leap_dependencies`; `crates/pob-tree/src/spec/paths.rs` `rebuild_paths` |
| `replaceHelperFunc` (local) | not ported | only called from commented-out timeless LUT code |
| `PassiveSpecClass:ReplaceNode` | ported | `crates/pob-tree/src/spec/overrides.rs` `replace_node`; `crates/pob-tree/src/node.rs` `replace_with` |
| `PassiveSpecClass:ReconnectNodeToClassStart` | ported | `crates/pob-tree/src/spec/overrides.rs` `reconnect_node_to_class_start` |
| `PassiveSpecClass:BuildClusterJewelGraphs` | ported | `crates/pob-tree/src/spec/cluster.rs` `build_cluster_jewel_graphs` (no PoE2 tree has expansion sockets) |
| `PassiveSpecClass:BuildSubgraph` | ported | `crates/pob-tree/src/spec/cluster.rs` `build_subgraph` |
| `linkNodes` (local) | ported | `crates/pob-tree/src/spec/cluster.rs` `build_subgraph` (node links; subgraph connector quads are not built, unreachable in PoE2) |
| `matchGroup` (local) | ported | `crates/pob-tree/src/spec/cluster.rs` `in_imported_allocation` |
| `inExtendedHashes` (local) | ported | `crates/pob-tree/src/spec/cluster.rs` `in_imported_allocation` |
| `addToAllocatedSubgraphNodes` (local) | ported | `crates/pob-tree/src/spec/cluster.rs` `in_imported_allocation` |
| `findSocket` (local) | ported | `crates/pob-tree/src/spec/cluster.rs` `find_socket` |
| `makeJewel` (local) | ported | `crates/pob-tree/src/spec/cluster.rs` `build_subgraph` (`make_jewel` closure) |
| `translateOidx` (local) | ported | `crates/pob-tree/src/spec/cluster.rs` `translate_oidx` |
| `PassiveSpecClass:CreateUndoState` | ported | `crates/pob-tree/src/spec/persist.rs` `create_undo_state` |
| `PassiveSpecClass:RestoreUndoState` | ported | `crates/pob-tree/src/spec/persist.rs` `restore_undo_state` |
| `PassiveSpecClass:SetWindowTitleWithBuildClass` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::title_subtext`, applied by `crates/pob-app/src/app.rs` `PobApp::update_title` |
| `PassiveSpecClass:NodeAdditionOrReplacementFromString` | ported | `crates/pob-tree/src/spec/overrides.rs` `node_addition_or_replacement_from_string`; `crates/pob-tree/src/stats.rs` `add_or_replace_from_string` |
| `PassiveSpecClass:NodeInKeystoneRadius` | ported | `crates/pob-tree/src/spec/jewels.rs` `node_in_keystone_radius` |
| `PassiveSpecClass:SwitchAttributeNode` | ported | `crates/pob-tree/src/spec/overrides.rs` `switch_attribute_node` |

### src/Modules/ConfigOptions.lua

Rust counterpart: `crates/pob-build/src/config/options/` (option table, gates, `apply` closures), tooltips in `crates/pob-app/src/tabs/config/tooltip.rs`. `crates/pob-build/tests/config_parity.rs` compares every row (vars, types, labels, defaults, gates, lists) and `BuildModList` results against the Lua.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `bossSkillsTooltip` (local) | ported | `crates/pob-app/src/tabs/config/tooltip.rs` `boss_skills_tooltip` (hovered list entry or selected value) |
| `LowLifeTooltip` (local) | ported | `crates/pob-app/src/tabs/config/tooltip.rs` `dynamic_tooltip` (`conditionLowLife`) |
| `FullLifeTooltip` (local) | ported | `crates/pob-app/src/tabs/config/tooltip.rs` `dynamic_tooltip` (`conditionFullLife`) |
| `questModsRewards` (local) | ported | `crates/pob-build/src/config/options/quest.rs` `apply_mods_from_string` |
| `addQuestModsRewardsConfigOptions` (local) | ported | `crates/pob-build/src/config/options/quest.rs` `rows` (one check/list per `data.questRewards` entry, `useConfig = false` skipped) |
| `applyModsFromString` (local) | ported | `crates/pob-build/src/config/options/quest.rs` `apply_mods_from_string` |
| option `apply` handlers (524 `apply = function` entries) | ported | `crates/pob-build/src/config/options/*.rs` (524 `.apply(` closures, same order) |
| option vars: all 548 distinct `var`s of the Lua table (549 rows; `conditionEnemyExitedPresenceRecently` appears twice in both) plus the generated quest-reward vars | ported | `crates/pob-build/src/config/options/*.rs` (`check`/`count`/`count0`/`integer`/`float`/`list`/`text` rows); no Lua var is missing |
| Doom Blast options (`doomBlastSource`, `curseOverlaps`) | ported | removed upstream with the "Doom Blast:" heading; `crates/pob-build/src/config/options/skills.rs` no longer has them |

### src/Modules/BuildExportPoE2.lua

Rust counterpart: `crates/pob-app/src/tabs/import/planner/` (`mod.rs`, `paths.rs`, `loadouts.rs`), driven by `crates/pob-app/src/tabs/import/planner_ui.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `safeFilename` (local) | ported | `crates/pob-app/src/tabs/import/planner/paths.rs` `safe_filename` |
| `treeVersionSuffix` (local) | ported | `crates/pob-app/src/tabs/import/planner/paths.rs` `version_suffix` |
| `M.DefaultDir` | ported | `crates/pob-app/src/tabs/import/planner/paths.rs` `default_dir` |
| `M.BuildPath` | ported | `crates/pob-app/src/tabs/import/planner/paths.rs` `build_path` |
| `M.DisplayPath` | ported | `crates/pob-app/src/tabs/import/planner/paths.rs` `display_path` |
| `M.LoadoutPath` | ported | `crates/pob-app/src/tabs/import/planner/paths.rs` `loadout_path` |
| `buildAscendancy` (local) | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `build_table` (`ascendancy_internal_id`) |
| `buildPassives` (local) | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `passives` |
| `gemAdditionalText` (local) | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `gem_text` |
| `activeSkillGems` (local) | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` (counts every effect of `gemData.grantedEffectList`) |
| `buildSkills` (local) | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `skill_entry` (always uses the `activeSkillGems` reconstruction; Lua uses `displaySkillList` for the active skill set) |
| `stripBraces` (local) | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `item_text` |
| `itemHeader` (local) | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `item_text` |
| `M.ItemAdditionalText` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `item_text` (its other caller, the item slot note popup in `ItemSlotControl`, is audited there) |
| `appendPlain` (local of `ItemAdditionalText`) | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `item_text` |
| `buildItems` (local) | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `inventory_slots` |
| `M.ResolveSelection` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `Selection`, `build_table` |
| `M.GetLoadouts` | ported | `crates/pob-app/src/tabs/import/planner/loadouts.rs` `loadouts` |
| `M.BuildTable` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `build_table` |
| `M.Export` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `write_file` (`serde_json::to_string_pretty`) |
| `M.WriteFile` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `write_file` |
| `M.WriteAllLoadouts` | ported | `crates/pob-app/src/tabs/import/planner/loadouts.rs` `write_all` (duplicate-path check, per-loadout names) |

### src/Modules/BuildSiteTools.lua

Rust counterpart: `crates/pob-app/src/tabs/import/sites.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `buildSites.websiteList` | ported | `crates/pob-app/src/tabs/import/sites.rs` `SITES` (the `id`/`linkURL` fields, used only by the `pob2://` handler, are absent) |
| `buildSites.UploadBuild` | ported | `crates/pob-app/src/tabs/import/sites.rs` `upload_build` (proxy / IP protocol via `pob_trade::Connection::configure`, set by `use_connection_settings`) |
| `buildSites.DownloadBuild` | ported | `crates/pob-app/src/tabs/import/sites.rs` `download_build` / `download_url` (`pob2://<site>/<id>` branch, proxy / IP protocol) |
| `buildSites.ParseImportLinkFromURI` | ported | `crates/pob-app/src/tabs/import/sites.rs` `parse_import_link_from_uri`; reading a launch-argument URI belongs to the launch code (main screen) |

### src/Modules/BuildDisplayStats.lua

Rust counterpart: `crates/pob-app/src/stats/table.rs` (`DISPLAY_STATS`, `MINION_DISPLAY_STATS`, `EXTRA_SAVE_STATS`), used by `stats/rows.rs`, `stats/compare.rs` and `build/save.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `defenseIgnoredSections` | ported | `crates/pob-app/src/stats/table.rs` `DEFENCE_IGNORED` (`.ignored(...)` on the defence rows) |
| `displayStats` entries (197 rows incl. separators and the Chaos "Immune" label row; same order; the leech rows link the `<Res>LeechGain` breakdowns and add the hidden `<Res>LeechAmountTotal` / `<Res>LeechDuration` rows) | ported | `crates/pob-app/src/stats/table.rs` `DISPLAY_STATS` (the commented-out "potentially useful mods" block is not ported) |
| `displayStats` `condFunc` / `warnFunc` handlers (99 / 20) | ported | `crates/pob-app/src/stats/table.rs` `.cond(...)` / `.warn(...)` closures |
| `displayStats` `breakdown` / `modNames` / `ignoredSections` fields | ported | `crates/pob-app/src/stats/table.rs` `DisplayStat::breakdown` / `mod_names` / `ignored_sections` (`.breakdown()`, `.mods()`, `.ignored()`), carried to each line by `stats/rows.rs` `LineBreakdown` |
| `displayStats` `pool` field | not ported | never read in `src/` |
| `minionDisplayStats` entries (28 rows) | ported | `crates/pob-app/src/stats/table.rs` `MINION_DISPLAY_STATS` |
| `extraSaveStats` (8 names) | ported | `crates/pob-app/src/stats/table.rs` `EXTRA_SAVE_STATS`; written by `crates/pob-app/src/build/save.rs` |

### src/GameVersions.lua

Rust counterpart: constants in `crates/pob-build/src/sections/build_info.rs`, `crates/pob-build/src/loadouts.rs` and `crates/pob-engine/src/tree.rs`. The file has no functions; its globals are listed.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `legacyTargetVersion` | ported | `crates/pob-build/src/sections/build_info.rs` `LEGACY_TARGET_VERSION` |
| `liveTargetVersion` | ported | `crates/pob-build/src/sections/build_info.rs` `LIVE_TARGET_VERSION` |
| `treeVersionList` | ported | `crates/pob-engine/src/tree.rs` `TREE_VERSION_LIST` |
| `latestTreeVersion` | ported | `crates/pob-engine/src/tree.rs` `LATEST_TREE_VERSION` |
| `defaultTreeVersion` | ported | `crates/pob-build/src/loadouts.rs` `DEFAULT_TREE_VERSION`; `TREE_VERSION_LIST[0]` in `crates/pob-app/src/tabs/tree/import_link.rs` |
| `treeVersions` (`display`, `num`) | ported | `crates/pob-app/src/tabs/tree/import_link.rs` `version_num`; display is the version string itself (`crates/pob-engine/src/tree.rs`) |

## Items tab

### src/Classes/ItemsTab.lua

Rust counterpart: `crates/pob-app/src/tabs/items/` (`mod.rs` tab + shortcuts/undo, `model.rs`, `actions.rs`, `sets.rs`, `slots.rs`, `slots_ui.rs`, `list_ui.rs`, `db_ui.rs`, `display.rs`, `display_craft.rs`, `runes.rs`, `migrate.rs`, `stat_sort.rs`, `tooltip/`, `tooltip_ui.rs`, `popups/`); load/save in `crates/pob-build/src/sections/items.rs` and `crates/pob-engine/src/items.rs`. `doc.items` is the source of truth; controls queue `Action`s applied after the frame.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `isAnointable` (local, line 72) | ported | `crates/pob-app/src/tabs/items/migrate.rs` `is_anointable` |
| `hasAugmentSockets` (local) | ported | `crates/pob-app/src/tabs/items/display.rs` `rune_controls` (`item_socket_count > 0` guard) |
| `canHaveAugmentSockets` (local) | ported | `crates/pob-app/src/tabs/items/display.rs` `can_have_sockets` |
| `buildModSortList` (local) | ported | `crates/pob-app/src/tabs/items/stat_sort.rs` `mod_sort_options` |
| `setDefaultSortOrder` (local) | ported | folded into `crates/pob-app/src/tabs/items/stat_sort.rs` `sort_order` (indices into the default-ordered list) |
| `getSortedModValue` (local) | ported | `crates/pob-app/src/tabs/items/stat_sort.rs` `sorted_mod_value` |
| `sortModList` (local) | ported | `crates/pob-app/src/tabs/items/stat_sort.rs` `sort_order` |
| `ItemsTab:ItemsTab` (constructor) | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::new`, `Tab for ItemsTab::ui` (3-column layout) |
| `controls.setSelect` (selFunc, enabled, tooltipFunc) + `setLabel` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `set_selector` (disabled with one set, hover tooltip via `set_tooltip`) |
| `controls.setManage` onClick | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `set_selector` -> `Popup::ManageSets` |
| `controls.priceDisplayItem` (onClick, tooltipFunc) | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `show` (`Action::OpenTrader`, hover text) |
| constructor: chakra `runeList` build | ported | `crates/pob-app/src/tabs/items/runes.rs` `character_slot_runes` |
| constructor: `addSlot` / `addJewelSockets` + slot `shown` closures (weapon swap, Ring 3, item jewel sockets) | ported | `crates/pob-app/src/tabs/items/slots.rs` `equipment_slots`; `crates/pob-app/src/tabs/items/model.rs` `Model::slot_views`, `base_slot_shown` |
| constructor: character rune slots (selFunc, tooltipFunc with stat compare, shown) | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `rune_slots`, `rune_tooltip` |
| `controls.specSelect` (selFunc, enabled) + `specLabel` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `spec_selector` (`Action::SwitchSpec`) |
| `controls.specButton` onClick | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `spec_selector` ("Manage...", `Action::ManageSpecs`) opening `tabs/tree/manage_specs.rs` `ManageSpecs` from `tabs/items/mod.rs` |
| constructor: tree socket slots (`socketOrder`) | ported | `crates/pob-app/src/tabs/items/slots.rs` `tree_socket_slots` |
| `controls.weaponSwap1` / `weaponSwap2` (onClick, locked) + `weaponSwapLabel` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `show` (`Action::UseSecondWeaponSet`) |
| `controls.itemList` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `show` |
| `controls.uniqueButton` / `rareButton` (selectedDB toggle, locked) | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `show` (`DbKind` selectable buttons) |
| `controls.craftDisplayItem` / `newDisplayItem` / `displayItemTip` | ported | `crates/pob-app/src/tabs/items/display.rs` `show` (no display item branch, `TIP`) |
| `controls.sharedItemList` | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `show`, below the craft buttons while no display item is shown (`tabs/items/mod.rs`) |
| `controls.addDisplayItem` (label Save/Add to build) / `editDisplayItem` / `removeDisplayItem` | ported | `crates/pob-app/src/tabs/items/display.rs` `show` |
| `controls.displayItemBuySimilar` | ported | `crates/pob-app/src/tabs/items/display.rs` `show` (`Action::BuySimilar`) -> `tabs/items/mod.rs` `open_buy_similar` (`compare::buy_similar::BuySimilarPopup` for `GetComparisonSlotNameForItem`) |
| `displayItemSectionVariant` + `displayItemVersion` / `displayItemBaseVariant` / `displayItemVariant` / `displayItemAltVariant1-5` (selFuncs, shown/enabled wrappers) | ported | `crates/pob-app/src/tabs/items/display.rs` `variant_controls` |
| `displayItemSocketRuneEdit` / `displayItemSocketJewelEdit` | ported | `crates/pob-app/src/tabs/items/display.rs` `socket_controls`, `count_edit` |
| `displayItemAnoint` .. `displayItemAnoint4` / `displayItemCorrupt` (onClick, shown) | ported | `crates/pob-app/src/tabs/items/display.rs` `enchant_controls` |
| `displayItemQuality` / `displayItemQualityEdit` | ported | `crates/pob-app/src/tabs/items/display.rs` `quality_controls` |
| `displayItemCatalyst` / `displayItemCatalystQualityEdit` | ported | `crates/pob-app/src/tabs/items/display.rs` `quality_controls` (`CATALYSTS`); shown for `canHaveCatalyst` items too |
| `displayItemClusterJewelSkill` / `displayItemClusterJewelNodeCount` | not ported | PoE1-only dead code: `item.clusterJewel` is never set by PoE2 `Item.lua` (no cluster jewel bases) |
| `displayItemRune1-6` (selFunc, y, shown) + labels | ported | `crates/pob-app/src/tabs/items/display.rs` `rune_controls` |
| `displayItemRune1-6.tooltipFunc` | ported | `crates/pob-app/src/tabs/items/display.rs` `rune_controls` / `rune_tooltip_lines` (multi-line colouring in `runes.rs` `rune_lines_supported`; comparison via `popups::mod_compare_lines` with type Rune), cached per revision in `tooltip_ui.rs` `TooltipCache::lines` |
| `craftingSortingShown` / `controls.craftingSorting` / `craftingSortingLabel` | ported | `crates/pob-app/src/tabs/items/display_craft.rs` `sort_control` / `sorted_order` (`CraftSort`; `getSortedModValue` at `defaultItemAffixQuality`); PoE2 items have no cluster jewels, so only `crafted` gates it |
| `verifyRange` / `flipRange` / `getMinMax` (affix slider helpers) | ported | `crates/pob-app/src/tabs/items/display_craft.rs` `verify_range`, `flip_range`, `first_range` |
| `displayItemAffix1-9` (selFunc, y, shown) + prefix/suffix labels | ported | `crates/pob-app/src/tabs/items/display_craft.rs` `affix_controls`, `affix_for` |
| `displayItemAffix1-9.tooltipFunc` | ported | `crates/pob-app/src/tabs/items/display_craft.rs` `affix_entry_tooltip` / `tier_range_line` (the cluster notable section is absent: PoE2 has no "Added Passive Skill is" affixes) |
| `displayItemAffixRange1-9` slider (func, width) + "Roll:" label | ported | `crates/pob-app/src/tabs/items/display_craft.rs` `affix_controls`, `slider_value` |
| `displayItemAffixRange1-9.tooltipFunc` | ported | `crates/pob-app/src/tabs/items/display_craft.rs` `affix_tooltip` (via `crates/pob-app/src/widgets/slider.rs` `Slider::tooltip`) |
| `displayItemAddCustom` | ported | `crates/pob-app/src/tabs/items/display.rs` `custom_controls` |
| `displayItemRangeLine` / `displayItemRangeSlider` | ported | `crates/pob-app/src/tabs/items/display.rs` `range_controls` |
| `displayItemStackedRangeSlider1-20` / `displayItemStackedRangeLine1-20` | ported | `crates/pob-app/src/tabs/items/display.rs` `range_controls` (`show_all_item_affixes` branch) |
| `controls.scrollBarH` / `scrollBarV` | ported | `crates/pob-app/src/tabs/items/mod.rs` `Tab::ui` (`egui::ScrollArea::both`) |
| constructor: drag target lists | ported | `crates/pob-app/src/tabs/items/shared_list.rs` (receives `DragItem` from the item list and databases, drags `DragItem::Raw` to slots, the item list and `tabs/skills/main_skill.rs`'s minion item sets) |
| constructor: initial "Default" set, `PopulateSlots` | ported | `crates/pob-build/src/sections/items.rs` `ItemsSection::load`; `crates/pob-app/src/tabs/items/model.rs` `Model::populate` |
| `ItemsTab:Load` | ported | `crates/pob-build/src/sections/items.rs` `ItemsSection::load`; `crates/pob-engine/src/items.rs` `load_items` (ModRange, Tabula/Sekhema socket fallback, TradeSearchWeights, legacy Slot) |
| `ItemsTab:Save` | ported | `crates/pob-build/src/sections/items.rs` `ItemsSection::save`; `crates/pob-app/src/tabs/items/model.rs` `item_entry`; `crates/pob-app/src/tabs/items/sets.rs` `normalize_sets` |
| `ItemsTab:Draw` | ported | `crates/pob-app/src/tabs/items/mod.rs` `Tab::ui`, `shortcuts` (per-frame Weapon 2 re-validation: see `ValidateWeaponSlots`) |
| `ItemsTab:CreateItemSet` | ported | `crates/pob-build/src/sections/items.rs` `ItemSet::new` |
| `ItemsTab:NewItemSet` | ported | `crates/pob-app/src/tabs/items/sets.rs` `new_set` |
| `ItemsTab:CopyItemSet` | ported | `crates/pob-app/src/tabs/items/sets.rs` `copy_set` |
| `ItemsTab:RenameItemSet` | ported | `crates/pob-app/src/tabs/items/sets.rs` `rename_set` |
| `ItemsTab:DeleteItemSet` | ported | `crates/pob-app/src/tabs/items/sets.rs` `delete_set` |
| `ItemsTab:SetActiveItemSet` | ported | `crates/pob-app/src/tabs/items/sets.rs` `set_active` (loadouts are derived from the document each frame) |
| `ItemsTab:EquipItemInSet` | ported | `crates/pob-app/src/tabs/items/actions.rs` `equip_in_set` (drop on the side bar minion item-set dropdown) |
| `ItemsTab:PopulateSlots` | ported | `crates/pob-app/src/tabs/items/model.rs` `Model::populate`, `Model::slot_options` |
| `ItemsTab:UpdateSockets` | ported | `crates/pob-app/src/tabs/items/model.rs` `Model::slot_views` ("Socket #n" labels, inactive sockets) |
| `ItemsTab:GetSocketAndJewelForNodeID` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::jewel_tooltip`; `crates/pob-app/src/tabs/tree/paint/jewels.rs` |
| `ItemsTab:AddItem` | ported | `crates/pob-app/src/tabs/items/model.rs` `Model::add_item`, `Model::replace_item` |
| `ItemsTab:AddDisplayItem` | ported | `crates/pob-app/src/tabs/items/display.rs` `DisplayState::add_action`; `crates/pob-app/src/tabs/items/actions.rs` `Action::SaveDisplayItem` |
| `ItemsTab:SortItemList` | ported | `crates/pob-app/src/tabs/items/model.rs` `Model::sort` |
| `ItemsTab:DeleteItem` | ported | `crates/pob-app/src/tabs/items/model.rs` `delete_item` (active tree) and `actions.rs` `unsocket_in_trees` / `unallocate_sockets` (every saved tree: socket and its `depends` unallocated) |
| `isAnointable` (local, line 1906 redefinition) | ported | `crates/pob-app/src/tabs/items/migrate.rs` `is_anointable` |
| `isAugmentable` (local) | ported | `crates/pob-app/src/tabs/items/migrate.rs` `is_augmentable` |
| `ItemsTab:CopyAnointsAndAugments` | ported | `crates/pob-app/src/tabs/items/migrate.rs` `copy_anoints_and_augments` |
| `ItemsTab:CreateDisplayItemFromRaw` | ported | `crates/pob-app/src/tabs/items/display.rs` `from_raw` |
| `ItemsTab:SelectDisplayItemVariant` | ported | `crates/pob-app/src/tabs/items/display.rs` `variant_controls` |
| `ItemsTab:UpdateDisplayItemVariantControls` | ported | `crates/pob-app/src/tabs/items/display.rs` `variant_controls` (variant groups, max 6, "No available variants") |
| `ItemsTab:SetDisplayItem` | ported | `crates/pob-app/src/tabs/items/display.rs` `DisplayState::new`, `show_stored` |
| `ItemsTab:UpdateDisplayItemTooltip` | ported | `crates/pob-app/src/tabs/items/display.rs` `show` (`TooltipCache::get`, `tooltip_ui::framed`) |
| `ItemsTab:ToggleDisplayItemModLine` | ported | `crates/pob-app/src/tabs/items/display.rs` `show` (clicked line from `tooltip_ui::framed` toggles `disabled`) |
| `ItemsTab:UpdateClusterJewelControls` | not ported | PoE1-only dead code: `item.clusterJewel` is never set in PoE2 |
| `ItemsTab:CraftClusterJewel` | not ported | PoE1-only dead code: `item.clusterJewel` is never set in PoE2 |
| `ItemsTab:UpdateAffixControls` | ported | `crates/pob-app/src/tabs/items/display_craft.rs` `affix_controls` |
| module block: `runeModLines` build and sort | ported | `crates/pob-app/src/tabs/items/runes.rs` `rune_mod_lines`, `build_list`, `rune_option` |
| `ItemsTab:GetValidRunesForItem` | ported | `crates/pob-app/src/tabs/items/runes.rs` `valid_runes_for_item` |
| `ItemsTab:IsSocketBoundRune` | ported | `crates/pob-app/src/tabs/items/runes.rs` `is_socket_bound_rune` |
| `ItemsTab:UpdateRuneControls` | ported | `crates/pob-app/src/tabs/items/display.rs` `rune_controls` |
| `ItemsTab:UpdateAffixControl` | ported | `crates/pob-app/src/tabs/items/display_craft.rs` `affix_entries` (its stat-sort branch is the `craftingSorting` row) |
| `ItemsTab:UpdateCustomControls` + `displayItemCustomModifierRemove.onClick` | ported | `crates/pob-app/src/tabs/items/display.rs` `custom_controls`, `remove_custom_mod` |
| `ItemsTab:UpdateDisplayItemRangeLines` | ported | `crates/pob-app/src/tabs/items/display.rs` `range_controls` |
| `checkLineForAllocates` (local) | ported | `crates/pob-app/src/tabs/items/popups/mod.rs` `allocates_name` |
| `ItemsTab:AddModComparisonTooltip` | ported | `crates/pob-app/src/tabs/items/popups/mod.rs` `mod_compare_lines` |
| `ItemsTab:GetEquippedSlotForItem` | ported | `crates/pob-app/src/tabs/items/model.rs` `Model::equipped_slot` |
| `ItemsTab:GetComparisonSlotNameForItem` | ported | `crates/pob-app/src/tabs/items/stat_sort.rs` `comparison_slot` |
| `ItemsTab:IsItemValidForSlot` | ported | `crates/pob-app/src/tabs/items/slots.rs` `is_item_valid_for_slot`, `valid_off_hand`, `jewel_fits_socket` (Arcane Archery: a Wand fits beside a Bow) |
| `ItemsTab:ValidateWeaponSlots` | ported | `crates/pob-app/src/tabs/items/slots.rs` `validate_weapon_slots`, called from `build/state.rs` `recalc_validating` when `last_weapon_flag_state` loses a flag, Arcane Archery included (`CalcSetup`) |
| `ItemsTab:OpenItemSetManagePopup` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `show` |
| `ItemsTab:CraftItem` | ported | `crates/pob-app/src/tabs/items/popups/mod.rs` `Popup::craft(last)` / `CraftChoice` (kept in `ItemsTab::last_craft` on Create) |
| `CraftItem: makeItem` | ported | `crates/pob-app/src/tabs/items/popups/mod.rs` `make_item` (variant list, variant 1, no base lines) |
| `CraftItem: controls.type` selFunc / `controls.base.tooltipFunc` / save / cancel | ported | `crates/pob-app/src/tabs/items/popups/mod.rs` `craft`, `craft_follow_up` (text editor opens for non-crafted non-normal bases) |
| `ItemsTab:EditDisplayItemText` (+ `buildRaw`, `save.enabled`, `save.tooltipFunc`) | ported | `crates/pob-app/src/tabs/items/popups/mod.rs` `Popup::edit_text`, `edit_text`, `INVALID_HELP` (`alsoAddItem` is never passed in `src/`) |
| `ItemsTab:getAnoint` | ported | `crates/pob-app/src/tabs/items/popups/anoint.rs` `anoints`, `anointed_name` |
| `ItemsTab:anointItem` | ported | `crates/pob-app/src/tabs/items/popups/anoint.rs` `anoint_item` |
| `ItemsTab:AppendAnointTooltip` | ported | `crates/pob-app/src/tabs/items/popups/anoint.rs` `anoint_tooltip` |
| `ItemsTab:AppendAddedNotableTooltip` | not ported | unreachable in PoE2: only called for cluster-jewel "1 Added Passive Skill is" affixes, which no PoE2 item mod data has |
| `ItemsTab:AnointDisplayItem` (+ `saveLabel`, `saveLabelWidth`, `saveLabelX`, `save.tooltipFunc`) | ported | `crates/pob-app/src/tabs/items/popups/anoint.rs` `Anoint::new`, `show`, `update_list` |
| `ItemsTab:CorruptDisplayItem` | ported | `crates/pob-app/src/tabs/items/popups/corrupt.rs` `Corrupt::new`, `show` |
| `CorruptDisplayItem: buildEnchantList` | ported | `crates/pob-app/src/tabs/items/popups/corrupt.rs` `corruption_mods`, `sort_key` |
| `CorruptDisplayItem: buildList` | ported | `crates/pob-app/src/tabs/items/popups/corrupt.rs` `enchant_controls` (group exclusion) |
| `CorruptDisplayItem: applyCorruptionMods` | ported | `crates/pob-app/src/tabs/items/popups/corrupt.rs` `apply_corruption_mods` |
| `CorruptDisplayItem: sortEnchantList` | ported | `crates/pob-app/src/tabs/items/popups/corrupt.rs` `enchant_order` |
| `CorruptDisplayItem: rebuildEnchantControls` | ported | `crates/pob-app/src/tabs/items/popups/corrupt.rs` `enchant_controls` |
| `CorruptDisplayItem: corruptItem` | ported | `crates/pob-app/src/tabs/items/popups/corrupt.rs` `corrupt_item` |
| `CorruptDisplayItem`: roll range sliders, Enchants / Roll Ranges buttons | ported | `crates/pob-app/src/tabs/items/popups/corrupt.rs` `scalable_lines`, `roll_controls`, `show` |
| `CorruptDisplayItem`: `source` / `sort` selFuncs, `enchantN.tooltipFunc`, `save.tooltipFunc` | ported | `crates/pob-app/src/tabs/items/popups/corrupt.rs` `enchant_controls`, `show` |
| `ItemsTab:AddCustomModifierToDisplayItem` | ported | `crates/pob-app/src/tabs/items/popups/modifier.rs` `Popup::add_modifier`, `show` |
| `AddCustomModifier: applySort` | ported | `crates/pob-app/src/tabs/items/popups/modifier.rs` `display_order`, `add_lines` |
| `AddCustomModifier: modHasSpawnTag` | ported | `crates/pob-app/src/tabs/items/popups/modifier_sources.rs` `has_spawn_tag` |
| `AddCustomModifier: desecratedSortFunc` | ported | `crates/pob-app/src/tabs/items/popups/modifier_sources.rs` `stat_order_cmp` (+ specific-first in `desecrated_choices`) |
| `AddCustomModifier: buildMods` | ported | `crates/pob-app/src/tabs/items/popups/modifier_sources.rs` `affix_choices`, `essence_choices`, `emotion_choices`, `rune_influenced_choices`, `desecrated_choices` |
| `AddCustomModifier: isDesecratedMod` | ported | `crates/pob-app/src/tabs/items/popups/modifier_sources.rs` `desecrated_choices` (`desecrated_tag`) |
| `AddCustomModifier: addModifier` | ported | `crates/pob-app/src/tabs/items/popups/modifier.rs` `with_modifier` |
| `AddCustomModifier`: `source` / `sort` selFuncs, `modSelect.tooltipFunc`, `custom`, `save.tooltipFunc` | ported | `crates/pob-app/src/tabs/items/popups/modifier.rs` `source_and_sort`, `modifier_select`, `show` |
| `ItemsTab:AddItemSetTooltip` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `set_tooltip` |
| `ItemsTab:SetTooltipHeaderInfluence` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `header_influence` (Desecrated left, Mutated right) |
| `ItemsTab:FormatItemSource` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `format_item_source` |
| `ItemsTab:AddItemTooltip` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `item_tooltip` |
| `AddItemTooltip: unsupported base fallback, title/base name lines` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `item_tooltip` |
| `AddItemTooltip: dbMode lines (version/variant, league, unreleased, source, upgrade paths)` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `db_lines` |
| `AddItemTooltip: flavour text / origin lookup` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `flavour`, `flavour_entries` |
| `AddItemTooltip: weapon / armour / flask / charm / jewel base info` | ported | `crates/pob-app/src/tabs/items/tooltip/base_info.rs` `add`, `weapon_lines`, `armour_lines`, `flask_lines`, `charm_lines`, `jewel_lines` |
| `AddItemTooltip: catalyst quality, sockets, talisman tier, requirements` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `sockets_and_requirements`, `add_requirements` |
| `AddItemTooltip: Lich socket jewel effect scaling` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `jewel_effect_scale`, `scaled_mod_line` |
| `AddItemTooltip: mod lines + granted passive lines` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `mod_lines`, `granted_passive_lines` |
| `AddItemTooltip: cluster jewel notables/keystone` | not ported | PoE1-only dead code: `item.clusterJewel` is never set in PoE2 |
| `AddItemTooltip: corrupted / mirrored / sanctified / twice corrupted` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `corrupted_lines` |
| `AddItemTooltip: granted skill child tooltips (Shift)` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `item_tooltip` (`children`); `crates/pob-app/src/tabs/items/tooltip_ui.rs` `on_hover` |
| `AddItemTooltip: Ctrl+D stat difference hints` | ported | `crates/pob-app/src/tabs/items/tooltip/compare.rs` `add`, `slot_compares` |
| `AddItemTooltip: flask effective stats + toggle comparison` | ported | `crates/pob-app/src/tabs/items/tooltip/compare.rs` `flask_stats`, `add` |
| `AddItemTooltip: charm effective stats + toggle comparison` | ported | `crates/pob-app/src/tabs/items/tooltip/compare.rs` `charm_stats`, `add` |
| `AddItemTooltip: slot comparisons (getReplacedItemAndOutput, addCompareForSlot, slotOnlyTooltips, limited uniques, similar, sortFunc)` | ported | `crates/pob-app/src/tabs/items/tooltip/compare.rs` `slot_compares` |
| `AddItemTooltip: devModeAlt modifier debugging` | not ported | dev-only |
| `ItemsTab:CreateUndoState` | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::snapshot` |
| `ItemsTab:RestoreUndoState` | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::restore`, `step_history` |
| `behaviour: Ctrl+V pastes an item as the display item, Shift+Ctrl+V also adds it` | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::shortcuts` |
| `behaviour: E over an equipped slot opens its item for editing` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_hover` |
| `behaviour: Ctrl+Z / Ctrl+Y undo / redo` | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::shortcuts`, `step_history` |
| `behaviour: Ctrl+F focuses the database search` | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::shortcuts` (`focus_search`) |
| `behaviour: Ctrl+D toggles stat differences` | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::shortcuts` (`Action::ToggleStatDifferences`) |
| `behaviour: Enter adds/saves the display item` | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::shortcuts` |
| `behaviour: mouse wheel scrolls the tab (horizontal when the vertical bar is not hovered)` | ported | `crates/pob-app/src/tabs/items/mod.rs` `Tab::ui` (`ScrollArea::both`) |
| `behaviour: any mouse button on a display item mod line toggles it` | ported | `crates/pob-app/src/widgets/tooltip/draw.rs` `inline` (primary, secondary or middle click) |
| `behaviour: horizontal scroll snaps to the display item when one opens (and back when closed)` | ported | `crates/pob-app/src/tabs/items/mod.rs` `Tab::ui` (`had_display`, `horizontal_scroll_offset`) |
| `behaviour: portrait layout when the window is taller than wide` | ported | `crates/pob-app/src/tabs/items/mod.rs` `Tab::ui` (item list and databases under the slots when the window is taller than wide) |
| `behaviour: both databases shown stacked when the tab is at least 980 px tall` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `show` (`stacked`: both lists, heights `min(244, ...)` / `min(284, ...)`; else the "Import from:" buttons) |
| `behaviour: Escape closes the tab's popups` | ported | `crates/pob-app/src/widgets/popup.rs` `escape`, in each Items tab popup (`crates/pob-app/src/tabs/items/popups/`) |
| `behaviour: Enter clicks Add in the Add Modifier popup` | ported | `crates/pob-app/src/tabs/items/popups/modifier.rs` via `crates/pob-app/src/widgets/popup.rs` `enter` |
| `behaviour: Edit Item Text popup opens with the text box focused` | ported | `crates/pob-app/src/tabs/items/popups/mod.rs` `edit_text` via `crates/pob-app/src/widgets/popup.rs` `default_focus` |

### src/Classes/ItemDBControl.lua

Rust counterpart: `crates/pob-app/src/tabs/items/db_ui.rs` (list, filters, rows), `crates/pob-app/src/tabs/items/db_sort.rs` (stat sort sliced per frame), `crates/pob-app/src/tabs/items/db.rs` (databases loaded on a worker thread).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ItemDBControl:ItemDBControl` (slot/type/sort/league/requirement/obtainable/search/searchMode controls) | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `filter_controls`, `DbState` |
| `sortControl.NAME.func` | ported | `crates/pob-app/src/tabs/items/db_sort.rs` `name_cmp` |
| `ItemDBControl:LoadLeaguesAndTypes` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `types_and_leagues` |
| `ItemDBControl:DoesItemMatchFilters` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `matches`, `unique_filters`, `search_matches`, `escape` |
| `ItemDBControl:SetSortMode` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `show` (`Filters.sort` change invalidates the cache) |
| `ItemDBControl:BuildSortOrder` | ported | `crates/pob-app/src/tabs/items/db_sort.rs` `sort_options`; `crates/pob-app/src/tabs/items/db_ui.rs` `sort_stat` |
| `ItemDBControl:ListBuilder` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `show`; `crates/pob-app/src/tabs/items/db_sort.rs` `SortJob::step`, `measured_power` |
| `ItemDBControl:Draw` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `show` ("Loading...", "Sorting... (n%)", "No items found...") |
| `ItemDBControl:GetRowValue` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `row` |
| `ItemDBControl:AddValueTooltip` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `row` (db-mode `TooltipCache::get`) |
| `ItemDBControl:GetDragValue` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `row` (`DragItem::Raw`) |
| `ItemDBControl:OnSelClick` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `row` (Ctrl+click `Action::AddAndEquip`, Shift for second slot; double-click `from_raw`) |
| `ItemDBControl:OnSelCopy` | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::copy_text` (hovered or selected entry) |
| `ItemDBControl:OnHoverKeyUp` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` `row` (F1 `open_item_wiki`) |
| `behaviour: drag a database item onto a slot or the item list` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_drop`; `crates/pob-app/src/tabs/items/list_ui.rs` `dropped_on_row`, `receive_drop` |
| `behaviour: search box clear (x) button` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` via `crates/pob-app/src/widgets/edit.rs` `Edit::clearable` |
| `behaviour: Up/Down/Home/End move the list selection` | ported | `crates/pob-app/src/tabs/items/db_ui.rs` via `crates/pob-app/src/widgets/list.rs` `List` |

### src/Classes/ItemListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/items/list_ui.rs` ("All items" list).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ItemListControl:ItemListControl` (loadoutFilter, Sort, Del Unused, Del All with confirm, Delete) | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `show` |
| `ItemListControl:UpdateLoadoutList` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `loadout_filters` (fixed entries, `pob_build::loadouts::Loadouts` names, set titles) and `filter_sets` (`[version]` stripped, single set/tree, `{link}` via `Loadouts::item_link` / `tree_link`) |
| `ItemListControl:UpdateList` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `show`, `filter_matches` (non-"Any Loadout" filters disable reordering) |
| `ItemListControl:Draw` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `show` (list rebuilt every frame) |
| `ItemListControl:FindSocketedJewel` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `socketed_tree`, `tree_jewels` |
| `ItemListControl:FindEquippedItemSocket` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `equipped_set` |
| `ItemListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `row`, `used_suffix` |
| `ItemListControl:AddValueTooltip` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `row` (`on_hover`) |
| `ItemListControl:GetDragValue` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `row` (`DragItem::Stored`) |
| `ItemListControl:ReceiveDrag` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `dropped_on_row`, `receive_drop`, `add_raw` |
| `ItemListControl:OnOrderChange` | ported | `crates/pob-app/src/tabs/items/actions.rs` `Action::MoveItem` (undo snapshot in `apply_actions`) |
| `ItemListControl:OnSelClick` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `row` (Ctrl+click `Action::QuickEquip` with Shift for second slot; double-click `show_stored`) |
| `ItemListControl:OnSelCopy` | ported | `crates/pob-app/src/tabs/items/mod.rs` `ItemsTab::copy_text` |
| `ItemListControl:OnSelDelete` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `request_delete` (equipped / socket / tree confirmations) |
| `ItemListControl:OnHoverKeyUp` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `row` (F1 `open_item_wiki`) |
| `behaviour: drag to reorder with an insertion marker` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `row`, `dropped_on_row` |
| `behaviour: Delete key deletes the selected item` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` `show` |
| `behaviour: Backspace deletes the selected item` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` via `crates/pob-app/src/widgets/list.rs` `ListKeys::delete` |
| `behaviour: Up/Down/Home/End move the list selection` | ported | `crates/pob-app/src/tabs/items/list_ui.rs` via `crates/pob-app/src/widgets/list.rs` `List` |

### src/Classes/ItemSetListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/items/popups/sets_ui.rs` (left half of "Manage Item Sets"), name prompts via `crates/pob-app/src/tabs/set_name.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ItemSetListControl:ItemSetListControl` (Copy, Delete, Rename, New buttons) | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `set_list` |
| `ItemSetListControl:CreateItemSet` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `show` (`SetPrompt::New` -> `Action::NewSet`) |
| `ItemSetListControl:CopyItemSet` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `show` (`SetPrompt::Copy` -> `Action::CopySet`) |
| `ItemSetListControl:RenameItemSet` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `show` (`SetPrompt::Rename` -> `Action::RenameSet`) |
| `ItemSetListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `set_list` ("(Current)") |
| `ItemSetListControl:AddValueTooltip` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `set_list` (`set_tooltip`) |
| `ItemSetListControl:GetDragValue` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `set_list` (`SetDrag`) |
| `ItemSetListControl:CanReceiveDrag` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `set_list` (accepts `SharedDrag`) |
| `ItemSetListControl:ReceiveDrag` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `receive_shared`; `crates/pob-app/src/tabs/items/actions.rs` `add_shared_set` |
| `ItemSetListControl:OnOrderChange` | ported | `crates/pob-app/src/tabs/items/actions.rs` `Action::MoveSet`; `crates/pob-app/src/tabs/items/sets.rs` `move_set` |
| `ItemSetListControl:OnSelClick` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `set_list` (double-click activates) |
| `ItemSetListControl:OnSelDelete` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `show` (`confirm_delete`) |
| `ItemSetListControl:OnSelKeyDown` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `set_list` (F2 renames) |
| `behaviour: drag to reorder sets` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` `set_list` |
| `behaviour: Delete/Backspace key deletes the selected set` | ported | `crates/pob-app/src/tabs/items/popups/sets_ui.rs` via `crates/pob-app/src/widgets/list.rs` `ListKeys::delete` |

### src/Classes/ItemSlotControl.lua

Rust counterpart: `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_row` (one combo box per slot); selection edits in `crates/pob-app/src/tabs/items/actions.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ItemSlotControl:ItemSlotControl` (selFunc, enabled, shown, label, slotNum) | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_row`; `crates/pob-app/src/tabs/items/slots.rs` `SlotDef`, `slot_num` |
| `controls.noteButton` (onClick note popup, tooltipFunc) | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `note_button` (`widgets::note_edit::NoteEditor` with `import::planner::item_text`, `Popup::SlotNote` -> `Action::SetSlotNote` -> `sets::set_slot_note`) |
| `controls.activate` (flask/charm checkbox, enabled, tooltipText) | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_row` (`Action::SetSlotActive`) |
| `ItemSlotControl.tooltipFunc` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_row` (dropdown rows), `slot_hover` |
| `ItemSlotControl:SetSelItemId` | ported | `crates/pob-app/src/tabs/items/actions.rs` `select_slot` (tree sockets go to `spec.jewels` + `build_cluster_jewel_graphs`) |
| `ItemSlotControl:Populate` | ported | `crates/pob-app/src/tabs/items/model.rs` `Model::slot_options`, `Model::populate`, `Model::slot_views` (jewel sockets past the parent's count inactive) |
| `ItemSlotControl:CanReceiveDrag` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_drop` (`is_item_valid_for_slot`) |
| `ItemSlotControl:ReceiveDrag` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_drop` (stored item selected; database item added then equipped) |
| `ItemSlotControl:Draw` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `tree_preview` (`tree::preview::socket_viewer`, 280 px square instead of 308x280, below the box when the list opens upwards) |
| `ItemSlotControl:OnKeyDown` | not ported | SimpleGraphic input routing to the note button / checkbox / dropdown, replaced by egui |
| `ItemSlotControl:OnHoverKeyUp` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_row`, `slot_hover` (F1 `open_item_wiki`) |
| `behaviour: valid drop-target slots are highlighted while dragging an item` | ported | `crates/pob-app/src/tabs/items/slots_ui.rs` `slot_row` via `crates/pob-app/src/widgets/dropdown.rs` `Dropdown::drop_target` |

### src/Classes/SharedItemListControl.lua

Rust counterpart: none in the UI. `crates/pob-app/src/settings/shared.rs` `SharedItems` loads and saves the `items` of `<SharedItems>` in the settings file, but nothing displays or edits them.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SharedItemListControl:SharedItemListControl` (list over `main.sharedItemList`, Delete button) | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `show` (settings `shared_items.items`, `SettingsChange::SharedItems`) |
| `SharedItemListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `show` (rarity-coloured names) |
| `SharedItemListControl:AddValueTooltip` | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `show` (`TooltipCache::get`, `ItemOrigin::Other`) |
| `SharedItemListControl:GetDragValue` | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `show` (`DragItem::Raw`) |
| `SharedItemListControl:ReceiveDrag` | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `received_raw` / `normalised_raw`, inserted at the drop marker |
| `SharedItemListControl:OnSelClick` | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `show` (double-click -> `display::from_raw(.., normalise = true)`) |
| `SharedItemListControl:OnSelCopy` | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `show` (Ctrl+C, CRLF) and `mod.rs` `copy_text` (hovered shared item) |
| `SharedItemListControl:OnSelDelete` | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `confirm_delete` (Delete button or key, "Are you sure you want to remove ...") |
| `behaviour: shared items persist in Settings across builds` | ported | `crates/pob-app/src/settings/shared.rs` `SharedItems::load`, `SharedItems::save` (items only round-tripped; no `SettingsChange` edits them) |
| `behaviour: drag to reorder shared items` | ported | `crates/pob-app/src/tabs/items/shared_list.rs` `show` / `drop_marker` (`widgets::list::reorder_target`, `apply_reorder`) |

### src/Classes/SharedItemSetListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/items/popups/shared_sets.rs` (right half of "Manage Item Sets"); edits go through `crates/pob-app/src/settings/changes.rs` `SettingsChange::SharedItemSets`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SharedItemSetListControl:SharedItemSetListControl` (Delete, Rename buttons, empty text) | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `SharedState::list` |
| `SharedItemSetListControl:RenameSet` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `SharedState::dialogs` |
| `SharedItemSetListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `SharedState::list` |
| `SharedItemSetListControl:AddValueTooltip` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `set_tooltip` |
| `SharedItemSetListControl:GetDragValue` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `SharedState::list` (`SharedDrag`) |
| `SharedItemSetListControl:CanReceiveDrag` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `SharedState::list` (accepts `SetDrag`) |
| `SharedItemSetListControl:ReceiveDrag` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `share_set` |
| `SharedItemSetListControl:OnSelDelete` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `SharedState::dialogs` (confirmation) |
| `SharedItemSetListControl:OnSelKeyDown` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` `SharedState::list` (F2 renames) |
| `behaviour: shared item sets persist in Settings across builds` | ported | `crates/pob-app/src/settings/shared.rs` `SharedItems`; `crates/pob-app/src/settings/changes.rs` `SettingsChange::SharedItemSets` |
| `behaviour: drag to reorder shared sets` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` via `crates/pob-app/src/widgets/list.rs` `reorder_row` |
| `behaviour: Delete/Backspace key deletes the selected shared set` | ported | `crates/pob-app/src/tabs/items/popups/shared_sets.rs` via `crates/pob-app/src/widgets/list.rs` `ListKeys::delete` |

### src/Classes/ItemSetService.lua

Rust counterpart: `crates/pob-app/src/tabs/items/actions.rs` (`Action::NewSet` / `CopySet` / `RenameSet` / `DeleteSet`) over `crates/pob-app/src/tabs/items/sets.rs`; undo and recalculation happen in `ItemsTab::apply_actions`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ItemSetService:ItemSetService` | not ported | Lua runtime plumbing (no Rust equivalent needed); folded into `actions::apply` |
| `ItemSetService:NewItemSet` | ported | `crates/pob-app/src/tabs/items/actions.rs` `Action::NewSet` (`sets::new_set` + `sets::set_active`) |
| `ItemSetService:CopyItemSet` | ported | `crates/pob-app/src/tabs/items/actions.rs` `Action::CopySet` (`sets::copy_set` + `sets::set_active`) |
| `ItemSetService:RenameItemSet` | ported | `crates/pob-app/src/tabs/items/actions.rs` `Action::RenameSet` |
| `ItemSetService:DeleteItemSet` | ported | `crates/pob-app/src/tabs/items/sets.rs` `delete_set` (keeps one set, activates the previous one) |

### src/Classes/NotableDBControl.lua

Rust counterpart: `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb`, hosted by `crates/pob-app/src/tabs/items/popups/anoint.rs` (power supplied by `update_list`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `IsAnointableNode` (local) | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb::matches` (`recipe` non-empty) |
| `NotableDBControl:NotableDBControl` (sort, search, searchMode) | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb::ui` |
| `NotableDBControl: getEmotionImages` (local) | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `emotion_images` / `image_check` |
| `NotableDBControl: emoCheckOnChange` / `emoCheck` (local) | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb::ui` (`emotions` checkboxes, "Distilled X" hover) |
| `NotableDBControl:DoesNotableMatchFilters` | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb::matches` |
| `NotableDBControl:SetSortMode` | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb::update` (sort in the rebuild key) |
| `NotableDBControl:BuildSortOrder` | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `sort_options`, `NotableDb::sort_stat` |
| `NotableDBControl:CalculatePowerStat` | ported | `crates/pob-app/src/tabs/tree/power/stats.rs` `calculate_power_stat` (called from `crates/pob-app/src/tabs/items/popups/anoint.rs` `update_list`) |
| `NotableDBControl:ListBuilder` | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb::update`, `settle_infinites` |
| `NotableDBControl:Draw` | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb::ui`, `NotableDb::status` |
| `NotableDBControl:GetRowValue` | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb::row_label` |
| `NotableDBControl:AddValueTooltip` | ported | `crates/pob-app/src/tabs/tree/tooltip.rs` `notable_value_tooltip` and `tree/mod.rs` `notable_tooltip_doc`, with `AppendAnointTooltip` from `tabs/items/popups/anoint.rs` (`NotableDb::ui` tooltip hook, cached per revision) |
| `NotableDBControl:GetDragValue` | not ported | nothing accepts the "Node" drag (the control's `dragTargetList` is never filled in `src/`) |
| `NotableDBControl:OnSelClick` | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` `NotableDb::ui` (click selects; Lua handler is a no-op) |
| `NotableDBControl:OnSelCopy` | not ported | broken in Lua: copies `item.dn` with `item` undefined (raises an error) |
| `behaviour: search box clear (x) button` | ported | `crates/pob-app/src/tabs/tree/notable_db.rs` via `crates/pob-app/src/widgets/edit.rs` `Edit::clearable` |

## Trade and PoE API

### src/Classes/TradeQuery.lua

Rust counterpart: `crates/pob-app/src/tabs/trade/` (the Trader window: `mod.rs` header/footer, `rows.rs`, `row_ui.rs`, `results.rs`, `replies.rs`, `worker.rs`, `weights.rs`), hosted by `crates/pob-app/src/tabs/items/trader.rs`; the UI-free logic is in `crates/pob-trade/src/` (`currency.rs`, `results.rs`, `stats.rs`). The Lua modal popup is a non-modal egui window; requests run on a worker thread.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `TradeQuery:FormatOAuthLoginStatus` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::login_button` ("URL copied - Login (n)") |
| `TradeQuery:TradeQuery` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::new`; `main.api` is the saved `ApiTokens` in settings |
| `TradeQuery:PullLeagueList` | not ported | never called in `src/` (leagues come from `TradeQueryRequests:FetchLeagues`) |
| `TradeQuery:ConvertCurrencyToDivs` | ported | `crates/pob-trade/src/currency.rs` `to_divines` |
| `TradeQuery:PullCXData` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `pull_rates` (no realm: nothing; 61 min window from the last success) and `replies.rs` (`Reply::Rates { fetched_at }` recorded only on success) |
| `initStatSortSelectionList` | ported | `crates/pob-trade/src/stats.rs` `default_weights` |
| `isSameAsDefaultList` | ported | `crates/pob-trade/src/stats.rs` `is_default_list` |
| `TradeQuery:PriceItem` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::open` / `TraderWindow::show` |
| `TradeQuery:PriceItem: slot rows (baseSlots, item jewel sockets, tree sockets, Other trades)` | ported | `crates/pob-app/src/tabs/trade/rows.rs` `slot_rows` (`baseSlots` with Weapon 1/2 Swap shown with the second set, no Arm/Leg) |
| `TradeQuery:PriceItem: main.api:ValidateAuth on open` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `open` (`TraderEvent::RefreshLogin` for an expired token) and `tabs/items/trader.rs` `handle_events` / `TraderLogin::poll` (`import::refresh_tokens`; a failed refresh clears the tokens) |
| `controls.setSelect.onChange` / `.enabled` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::item_set_select` -> `TraderEvent::SetActiveItemSet` (`tabs/items/trader.rs` `handle_events`) |
| `self.loginStatus` (login button label) | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::login_button` |
| `controls.poesessidButton.onClick` (login / logout) | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::login_button` -> `TraderEvent::Login`/`Logout`; `crates/pob-app/src/tabs/items/trader.rs` `TraderLogin`, `handle_events` |
| `controls.poesessidButton.tooltipText` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `LOGIN_TIP` (section headings uncoloured) |
| `controls.tradeTypeSelection.onChange` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::header` (trade type combo, remembered) |
| `controls.fetchCountEdit.onChange` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::header`, `max_fetch` (clamped 1..10, 10 items per page) |
| `controls.fetchCountEdit:OnFocusLost` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::header` (`lost_focus` rewrites the clamped value) |
| `controls.fetchCountEdit.tooltipFunc` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::header` |
| `behaviour: Fetch Pages numeric spinner (+/- buttons, mouse wheel, Up/Down)` | ported | `crates/pob-app/src/tabs/trade/mod.rs` via `crates/pob-app/src/widgets/edit.rs` `Edit::number` (prompt "Fetch Pages", limit 3) |
| `controls.StatWeightMultipliersButton.onClick` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::header` opens `WeightsPopup` (build marked modified on Save rather than on click) |
| `controls.StatWeightMultipliersButton.tooltipFunc` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::header` |
| `controls.itemSortSelection.onChange` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::header` -> `results.rs` `resort_all` |
| `controls.itemSortSelection.tooltipText` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `SORT_TIP` |
| `controls.realm.onChange` (+ `setLeagueDropList`) / `.enabled` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `REALMS` (single realm, combo disabled as in Lua); leagues per realm via `worker.rs` `Job::Leagues` |
| `controls.league.onChange` / `.enabled` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::league_select` |
| `controls.authenticateButton.onClick` / `.shown` | not ported | dead code: anchored to ImportTab's `characterImportAnchor` and shown only when `self.charImportMode == "AUTHENTICATION"`, which TradeQuery never sets |
| `hideRowFunc` / `controls.name<n>.shown` / `controls.scrollBar` / `scrollBarFunc` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::row_list` (egui `ScrollArea`) |
| `controls.otherTradesLabel` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::row_list` |
| `controls.fullPrice` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::footer` |
| `controls.close.onClick` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::footer` ("Done") |
| `controls.pbNotice` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::footer` |
| `onRateLimit` (countdown coroutine) | ported | `crates/pob-app/src/tabs/trade/worker.rs` `Reply::RateLimited`; `mod.rs` `TraderWindow::footer` countdown notice |
| `main.onFrameFuncs["TradeQueryRequests"]` / `["TradeQueryGenerator"]` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::show` (`flush_jobs`, `handle_replies`, `step_generator`) |
| `behaviour: Escape closes the Trader popup` | ported | `crates/pob-app/src/tabs/trade/mod.rs` via `crates/pob-app/src/widgets/popup.rs` `escape` (Done) |
| `TradeQuery:SetStatWeights` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsPopup::new` / `WeightsPopup::show` |
| `SetStatWeights: controls.Slider.onChange` / `controls.SliderValue` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsPopup::slider` |
| `SetStatWeights: controls.Slider.tooltip.Draw` override | not ported | the slider never gets tooltip text, so the repositioned tooltip never draws (the override also references an undefined `stat`) |
| `SetStatWeights: controls.finalise.onClick` (Save) | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsOutcome::Save`; `mod.rs` `TraderWindow::popups` writes `doc.items.trade_search_weights` |
| `SetStatWeights: controls.cancel.onClick` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsOutcome::Cancel` |
| `SetStatWeights: controls.reset.onClick` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsOutcome::Reset`; `mod.rs` `TraderWindow::popups` |
| `behaviour: weight slider mouse wheel / Shift / Ctrl steps` | ported | `crates/pob-app/src/tabs/trade/weights.rs` via `crates/pob-app/src/widgets/slider.rs` `Slider` |
| `behaviour: Escape closes Stat Weight Multipliers` | ported | `crates/pob-app/src/tabs/trade/weights.rs` via `crates/pob-app/src/widgets/popup.rs` `escape` |
| `TradeQuery:SetNotice` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::set_notice` |
| `TradeQuery:ReduceOutput` | ported | `crates/pob-trade/src/stats.rs` `reduce_output` |
| `getTradeStatValue` | ported | `crates/pob-trade/src/stats.rs` `stat_ratio` (`value` closure with the FullDPS fallback) |
| `getTradeStatRatio` | ported | `crates/pob-trade/src/stats.rs` `stat_ratio` |
| `TradeQuery:ComputeStatDetails` | ported | `crates/pob-trade/src/stats.rs` `compute_stat_details` |
| `TradeQuery:GetResultScorePercent` | ported | `crates/pob-trade/src/stats.rs` `result_score_percent`; `results.rs` `Evaluation::score_percent` |
| `TradeQuery:GetResultEvaluation` | ported | `crates/pob-trade/src/results.rs` `evaluate` / `Evaluation::new`; `crates/pob-app/src/tabs/trade/results.rs` `evaluate_row`, `refresh_evaluations` (cached per build revision and weights) |
| `TradeQuery:UpdateDropdownList` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `entry_job` (score detail, strikethrough when negative) |
| `TradeQuery:ResetResultRow` | ported | `crates/pob-app/src/tabs/trade/rows.rs` `RowState::reset` |
| `TradeQuery:UpdateControlsWithItems` | ported | `crates/pob-app/src/tabs/trade/results.rs` `TraderWindow::resort` (rates fallback and "No compatible items" notices) |
| `TradeQuery:SetFetchResultReturn` | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::footer` (total from `RowState::selected_listing`) |
| `TradeQuery:SortFetchResults` (+ `getResultWeight`, `getPriceTable`) | ported | `crates/pob-trade/src/results.rs` `sort_results`; `crates/pob-app/src/tabs/trade/results.rs` `TraderWindow::resort` |
| `TradeQuery:FilterToSafeItems` | ported | `crates/pob-app/src/tabs/trade/results.rs` `safe_listing` |
| `TradeQuery:PriceItemRowDisplay` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::row` |
| `PriceItemRowDisplay: getSelectedSlot` | ported | `crates/pob-app/src/tabs/trade/rows.rs` `SlotRow::target_slot` |
| `controls.bestButton<n>.onClick` (+ `requestQueryHandler`) | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::open_options`; `replies.rs` `query_ready` (URL without login, else `Job::Search`); `results.rs` `results_arrived` (augment/anoint Copy Current / Remove) |
| `controls.bestButton<n>: callbackQueryId` | ported | `crates/pob-trade/src/requests/mod.rs` `Notice::QueryId`; `crates/pob-app/src/tabs/trade/replies.rs` `Reply::QueryId` |
| `controls.bestButton<n>.shown` / `.enabled` / `.tooltipText` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::search_controls`, `FIND_BEST_TIP` |
| `controls.bestButton<n>.onHover` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `search_controls` (`tree::preview::socket_viewer`, 250 px above the button) |
| `controls.uri<n>.onChange` (`validURL`) | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::search_controls` (`is_valid_search_url`) |
| `controls.uri<n>.tooltipFunc` / Ctrl+click opens URL | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::search_controls` |
| `controls.priceButton<n>.onClick` | ported | `crates/pob-app/src/tabs/trade/replies.rs` `TraderWindow::search_url` -> `Job::SearchUrl` |
| `controls.priceButton<n>.enabled` / `.tooltipFunc` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::search_controls` |
| `clampItemIndex` | not ported | defined but never called in Lua |
| `controls.changeButton<n>.onClick` / `.shown` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::results_controls` ("<< Search") |
| `controls.resultDropdown<n>.onChange` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::results_controls` |
| `controls.resultDropdown<n>.tooltipFunc` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `listing_tooltip` (item tooltip, score breakdown, price) |
| `controls.importButton<n>.onClick` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` -> `TraderEvent::Import`; `crates/pob-app/src/tabs/items/trader.rs` `import_action` |
| `controls.importButton<n>.tooltipFunc` / `.enabled` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `item_tooltip` (db mode) |
| `controls.whisperButton<n>` label function | ported | `crates/pob-trade/src/results.rs` `whisper_label` |
| `controls.whisperButton<n>.onClick` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::results_controls` (copy whisper, else `purchase_url` copied and opened) |
| `controls.whisperButton<n>.tooltipFunc` | ported | `crates/pob-app/src/tabs/trade/row_ui.rs` `TraderWindow::results_controls` |
| `TradeQuery:GetTotalPriceString` | ported | `crates/pob-trade/src/currency.rs` `total_price_string` |
| `TradeQuery:UpdateRealms` (+ `setRealmDropList`) | ported | `crates/pob-app/src/tabs/trade/mod.rs` `TraderWindow::open` (`Job::Leagues`, `Job::CheckAuth`); `replies.rs` `handle_replies` (fallback leagues notice, 403 -> logout + "Please re-authenticate") |

### src/Classes/TradeQueryGenerator.lua

Rust counterpart: `crates/pob-trade/src/generator/` (`GeneratorJob`, query building), `crates/pob-trade/src/init_mods/` (the mod table), `crates/pob-trade/src/filters.rs`, and the Query Options popup `crates/pob-app/src/tabs/trade/options.rs`. The coroutine is a `GeneratorJob` stepped with a per-frame time budget.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `tradeCategoryNames` / `tradeCategoryTags` (module tables) | ported | `crates/pob-trade/src/init_mods/categories.rs` `TRADE_CATEGORY_NAMES`, `category_tags` |
| `getStatEntries` | ported | `crates/pob-trade/src/data.rs` `stat_entries` / `stat_entries_in` |
| `logToFile` | not ported | console logging only (`ConPrintf`) |
| `TradeQueryGenerator:TradeQueryGenerator` | ported | `crates/pob-trade/src/generator/mod.rs` `GeneratorJob`; mod table from `data.rs` `query_mods`, rebuilt on demand via `crates/pob-app/src/tabs/trade/worker.rs` `Job::InitMods` |
| `canModSpawnForItemCategory` | ported | `crates/pob-trade/src/init_mods/generate.rs` `can_spawn` |
| `swapInverse` | ported | `crates/pob-trade/src/generator/mod_line.rs` `swap_inverse` |
| `TradeQueryGenerator.WeightedRatioOutputs` (+ `ratioModSums`) | ported | `crates/pob-trade/src/stats.rs` `weighted_ratio_outputs` |
| `TradeQueryGenerator:ProcessMod` (+ `getTradeMod`) | ported | `crates/pob-trade/src/init_mods/generate.rs` `Generator::process_mod`, `process_line`, `trade_mod`, `special_case`, `tokens` |
| `TradeQueryGenerator:GenerateModData` | ported | `crates/pob-trade/src/init_mods/generate.rs` `Generator::generate_mod_data` |
| `TradeQueryGenerator:InitMods` | ported | `crates/pob-trade/src/init_mods/mod.rs` `init_mods`, `download_stats`, `parse_stats`, `write_files`; `generate.rs` `generate` |
| `InitMods: breach (Genesis tree) mods` | ported | `crates/pob-trade/src/init_mods/generate.rs` `Generator::genesis_tree_mods` |
| `InitMods: essence mods (and the attribute exception)` | ported | `crates/pob-trade/src/init_mods/generate.rs` `Generator::essence_mods` |
| `InitMods: AllocatesXEnchant entries` | ported | `crates/pob-trade/src/init_mods/generate.rs` `Generator::allocates_enchants` |
| `InitMods: Heart of the Well / Against the Darkness mods` | ported | `crates/pob-trade/src/init_mods/generate.rs` `generate` (`prefixed`) |
| `InitMods: implicit mods` | ported | `crates/pob-trade/src/init_mods/generate.rs` `Generator::implicit_mods` |
| `InitMods: rune mods` | ported | `crates/pob-trade/src/init_mods/generate.rs` `Generator::rune_mods` |
| `InitMods: rune influence mods` (+ `hasSpawnTag`) | ported | `crates/pob-trade/src/init_mods/generate.rs` `Generator::rune_influence_mods` |
| `TradeQueryGenerator:GenerateModWeights` | ported | `crates/pob-trade/src/generator/mod.rs` `GeneratorJob::weigh_mod`; `mod_line.rs` `test_mod_line` |
| `TradeQueryGenerator:GeneratePassiveNodeWeights` | ported | `crates/pob-trade/src/generator/mod.rs` `GeneratorJob::weigh_node` |
| `TradeQueryGenerator:OnFrame` | ported | `crates/pob-trade/src/generator/mod.rs` `GeneratorJob::step`; `crates/pob-app/src/tabs/trade/replies.rs` `step_generator` |
| `currencyTable` | ported | `crates/pob-trade/src/generator/mod.rs` `CURRENCIES` |
| `TradeQueryGenerator:StartQuery` | ported | `crates/pob-trade/src/generator/mod.rs` `GeneratorJob::start`; `crates/pob-app/src/tabs/trade/replies.rs` `start_generator` |
| `StartQuery: "Please Wait" progress popup` | ported | progress shown on the row's Find best button (`replies.rs` `generator_progress`), other Find best buttons disabled |
| `TradeQueryGenerator:ExecuteQuery` | ported | `crates/pob-trade/src/generator/mod.rs` `work_list` |
| `TradeQueryGenerator:FinishQuery` | ported | `crates/pob-trade/src/generator/mod.rs` `GeneratorJob::finish`; `query.rs` `build_query`, `sort_weights` (`options.account` is never set in Lua) |
| `TradeQueryGenerator:RequestQuery` | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::new` / `OptionsPopup::show` |
| `RequestQuery: updateLastAnchor` | not ported | layout plumbing (egui grid) |
| `RequestQuery: controls.includeCorrupted` (+ tooltip, already-corrupted lock) | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::grid` |
| `RequestQuery: controls.includeMirrored` | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::grid` |
| `RequestQuery: controls.augmentBehaviour` (+ tooltip) | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::grid`, `AUGMENT_TIP` |
| `RequestQuery: controls.anointBehaviour` (+ tooltip) | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::grid`, `ANOINT_TIP` |
| `RequestQuery: controls.jewelSlot` | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::grid`; `rows.rs` `unique_jewel_sockets` |
| `RequestQuery: controls.jewelType.onChange` | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::stat_selectors` (stat list rebuilt, selections cleared) |
| `RequestQuery: controls.maxPrice` / `controls.maxPriceType` (+ tooltip) | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::grid` (remembered in `Remembered`) |
| `RequestQuery: controls.maxLevel` | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::grid` |
| `RequestQuery: controls.sockets` | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::grid` |
| `RequestQuery: controls.sortStatType<n>` (+ 5th label tooltip) | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::grid` ("Stat to Sort By") |
| `RequestQuery: controls.generateQuery.onClick` (Execute) | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::request`; `mod.rs` `TraderWindow::popups` |
| `RequestQuery: controls.generateQuery.enabled` / `.tooltipText` | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsPopup::show` |
| `RequestQuery: controls.cancel.onClick` | ported | `crates/pob-app/src/tabs/trade/options.rs` `OptionsOutcome::Cancel` |
| `RequestQuery: getModList` | ported | `crates/pob-trade/src/filters.rs` `stat_choices` |
| `RequestQuery: setModSelectors` / `setAllModSelectors` | ported | `crates/pob-app/src/tabs/trade/options.rs` `selector_list`, `OptionsPopup::stat_selectors` |
| `RequestQuery: createDropdownRow` (dropdown onChange, min box, clear button) | ported | `crates/pob-app/src/tabs/trade/options.rs` `selector_list` (filter box + add combo, min field, "x") |
| `RequestQuery: popup resize callback` | ported | egui auto-sizes the window |
| `behaviour: Max Price / Max Level / # of Empty Sockets numeric spinner` | ported | `crates/pob-app/src/tabs/trade/options.rs` `digits` via `crates/pob-app/src/widgets/edit.rs` `Edit::number` |
| `behaviour: Escape closes Query Options` | ported | `crates/pob-app/src/tabs/trade/options.rs` via `crates/pob-app/src/widgets/popup.rs` `escape` |

### src/Classes/TradeQueryRateLimiter.lua

Rust counterpart: `crates/pob-trade/src/rate_limiter.rs` `RateLimiter` (tests in `rate_limiter/tests.rs`). Header parsing, `Retry-After`, margin reduction, window ageing and the "blocked until limits known" sentinel all match.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `TradeQueryRateLimiter:TradeQueryRateLimiter` | ported | `crates/pob-trade/src/rate_limiter.rs` `RateLimiter::new` |
| `TradeQueryRateLimiter:GetPolicyName` | ported | `crates/pob-trade/src/rate_limiter.rs` `RateLimiter::policy_name` |
| `TradeQueryRateLimiter:ParseHeader` | ported | `crates/pob-trade/src/rate_limiter.rs` `parse_header` |
| `TradeQueryRateLimiter:ParsePolicy` | ported | `crates/pob-trade/src/rate_limiter.rs` `RateLimiter::parse_policy`, `parse_buckets` |
| `TradeQueryRateLimiter:UpdateFromHeader` | ported | `crates/pob-trade/src/rate_limiter.rs` `RateLimiter::update_from_header` |
| `TradeQueryRateLimiter:NextRequestTime` | ported | `crates/pob-trade/src/rate_limiter.rs` `RateLimiter::next_request_time` |
| `TradeQueryRateLimiter:InsertRequest` | ported | `crates/pob-trade/src/rate_limiter.rs` `RateLimiter::insert_request` |
| `TradeQueryRateLimiter:FinishRequest` | ported | `crates/pob-trade/src/rate_limiter.rs` `RateLimiter::finish_request` |
| `TradeQueryRateLimiter:AgeOutRequests` | ported | `crates/pob-trade/src/rate_limiter.rs` `RateLimiter::age_out_requests` |
| `TradeQueryRateLimiter:ReduceLimits` | ported | `crates/pob-trade/src/rate_limiter.rs` `reduce_limits` |

### src/Classes/TradeQueryRequests.lua

Rust counterpart: `crates/pob-trade/src/requests/` (`mod.rs` `TradeRequests`, `item_text.rs`, `url.rs`), run on the trader's worker thread (`crates/pob-app/src/tabs/trade/worker.rs`). Requests are blocking and serial instead of per-frame queues; 429 retry uses the same `max(min(2^attempts, 60), Retry-After)` backoff.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `TradeQueryRequests:TradeQueryRequests` | ported | `crates/pob-trade/src/requests/mod.rs` `TradeRequests::new` |
| `TradeQueryRequests:ProcessQueue` | ported | `crates/pob-trade/src/requests/mod.rs` `TradeRequests::request` (waits on the limiter, reports `Notice::RateLimited`) |
| `ProcessQueue: onComplete` (limiter update, 429 backoff/retry, 401 invalid_token reset) | ported | `crates/pob-trade/src/requests/mod.rs` `TradeRequests::request` (`Notice::AuthInvalid` -> `TraderEvent::Logout`) |
| `TradeQueryRequests:SearchWithQuery` | ported | `crates/pob-trade/src/requests/mod.rs` `TradeRequests::search_with_query` |
| `TradeQueryRequests:SearchWithQueryWeightAdjusted` (+ `resultCallback`, `performSearchCallback`) | ported | `crates/pob-trade/src/requests/mod.rs` `search_with_query_weight_adjusted`, `weight_adjusted`, `set_min_weight` |
| `TradeQueryRequests:PerformSearch` | ported | `crates/pob-trade/src/requests/mod.rs` `TradeRequests::perform_search`, `parse_search_response` |
| `TradeQueryRequests:FetchResults` | ported | `crates/pob-trade/src/requests/mod.rs` `TradeRequests::fetch_results` |
| `TradeQueryRequests:FetchResultBlock` (+ `processLine`) | ported | `crates/pob-trade/src/requests/item_text.rs` `parse_fetch_response`, `item_text`, `mod_line` |
| `TradeQueryRequests:SearchWithURL` | ported | `crates/pob-trade/src/requests/mod.rs` `search_with_url`, `prepare_url_search`; `url.rs` `parse_search_url` |
| `TradeQueryRequests:FetchLeagues` | ported | `crates/pob-trade/src/requests/mod.rs` `TradeRequests::fetch_leagues`, `parse_leagues` |
| `TradeQueryRequests:buildUrl` | ported | `crates/pob-trade/src/requests/url.rs` `build_url` |

### src/Classes/TradeHelpers.lua

Rust counterpart: `crates/pob-trade/src/` (`helpers.rs`, `trade_hash.rs`, `category.rs`, `data.rs`, `requests/url.rs`); the Compare tab drawing helpers are in `crates/pob-app/src/tabs/compare/items.rs` and `items/expanded.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `getStatDescData` | ported | `crates/pob-trade/src/trade_hash.rs` `entries`, `entry`, `form`, `line_pattern` |
| `M.getRarityColor` | ported | `crates/pob-app/src/tabs/items/mod.rs` `rarity_code` (used by `tabs/compare/items.rs` `ItemsView::item_box`) |
| `M.modLineTemplate` | ported | `crates/pob-trade/src/helpers.rs` `mod_line_template` |
| `M.modLineValue` | ported | `crates/pob-trade/src/helpers.rs` `mod_line_value` |
| `M.getTradeStats` | ported | `crates/pob-trade/src/data.rs` `trade_stats` |
| `getOptionTradeStatMap` | ported | `crates/pob-trade/src/helpers.rs` `option_stats` |
| `M.sourceTypeToCategory` | not ported | never used in `src/` |
| `M.swapInverse` | ported | `crates/pob-trade/src/helpers.rs` `swap_inverse` |
| `M.findTradeIdOption` | ported | `crates/pob-trade/src/helpers.rs` `find_trade_id_option` |
| `impliedValue` | ported | `crates/pob-trade/src/trade_hash.rs` `implied_value` |
| `insertUniqueHash` | ported | `crates/pob-trade/src/trade_hash.rs` `insert` |
| `M.findTradeHash` | ported | `crates/pob-trade/src/trade_hash.rs` `find_trade_hash`, `match_entry`, `hash_stats` |
| `M.getTradeCategory` | ported | `crates/pob-trade/src/category.rs` `trade_category` |
| `M.getTradeCategoryLabel` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::new` (`category_label`) |
| `M.buildModMap` | ported | `crates/pob-app/src/tabs/compare/items/expanded.rs` `mod_map` |
| `M.getSlotDiffLabel` | ported | `crates/pob-app/src/tabs/compare/buy_similar/trade_url.rs` `slot_diff_label` |
| `M.drawCopyButtons` (+ `drawBtn`) | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::buttons` |
| `fitItemName` | ported | `crates/pob-app/src/tabs/compare/items.rs` `paint_text` (truncates with an ellipsis) |
| `M.drawCompactSlotRow` | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::compact_row`, `ItemsView::item_box` |
| `M.newPlainNumericEdit` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `min_max_fields`; `crates/pob-app/src/tabs/trade/options.rs` `selector_list` min box |
| `M.B64GzipEncode` | ported | `crates/pob-trade/src/requests/url.rs` `b64_gzip_encode` |
| `M.B64GzipDecode` | ported | `crates/pob-trade/src/requests/url.rs` `b64_gzip_decode` |

### src/Classes/TradeStatWeightMultiplierListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/trade/weights.rs` `WeightsPopup` (the list is a scroll area of selectable labels).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `TradeStatWeightMultiplierListControl:TradeStatWeightMultiplierListControl` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsPopup::new` / `WeightsPopup::show` |
| `TradeStatWeightMultiplierListControl:Draw` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsPopup::show` |
| `TradeStatWeightMultiplierListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `row_label` |
| `TradeStatWeightMultiplierListControl:AddValueTooltip` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsPopup::show` (row hover text) |
| `TradeStatWeightMultiplierListControl:OnSelClick` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsPopup::show` (click selects the slider's stat) |
| `behaviour: Up/Down/Home/End move the highlighted row (ListControl)` | ported | `crates/pob-app/src/tabs/trade/weights.rs` via `crates/pob-app/src/widgets/list.rs` `List` |
| `behaviour: mouse wheel scrolls the list` | ported | `crates/pob-app/src/tabs/trade/weights.rs` `WeightsPopup::show` (egui `ScrollArea`) |

### src/Classes/CompareBuySimilar.lua

Rust counterpart: `crates/pob-app/src/tabs/compare/buy_similar.rs` (`BuySimilarPopup`, mod entries), `buy_similar/trade_url.rs` (URL builder), `buy_similar/leagues.rs` (league dropdown). Rust adds a "Copy URL" button and a read-only URL field.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `existingStats` (module table) | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `site_stat_texts` |
| `REALM_API_IDS` / `LISTED_STATUS_OPTIONS` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `REALM`; `buy_similar/trade_url.rs` `LISTED_STATUS` |
| `buildURL` | ported | `crates/pob-app/src/tabs/compare/buy_similar/trade_url.rs` `build_url` (empty or "Loading..." league -> Standard) |
| `buildURL: Foulborn filter` | not ported | `item.foulborn` is never set anywhere in `src/`, so the `foulborn_item` branch is dead (the "Foulborn " name prefix strip is ported in `trade_url.rs` `build_query`) |
| `buildURL: getFilter` | ported | `crates/pob-app/src/tabs/compare/buy_similar/trade_url.rs` `stat_filter` |
| `M.addModEntries` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `mod_entries`, `SiteStats` |
| `addModEntries: insertOrAddToExisting` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `insert_or_add` |
| `M.openPopup` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::new` / `BuySimilarPopup::show` |
| `openPopup: rebuildUrl` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::show` (rebuilt every frame) |
| `openPopup: fetchLeaguesForRealm` | ported | `crates/pob-app/src/tabs/compare/buy_similar/leagues.rs` `Leagues::fetch`, `Leagues::poll`, `order_leagues` |
| `controls.realmDrop.onChange` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::header` (disabled, PoE2 only, as in Lua) |
| `controls.leagueDrop.onChange` / `.enabled` | ported | `crates/pob-app/src/tabs/compare/buy_similar/leagues.rs` `Leagues::ui`, `set_sel` (`M.lastLeagueIdx` -> `TradePrefs::last_league`) |
| `controls.listedDrop.onChange` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::header` (`TradePrefs::listed`) |
| `controls.baseTypeCheck` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::item_filters` |
| `controls.ilvlMin` / `controls.ilvlMax` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::item_filters` |
| `controls.def<n>Check` / `Min` / `Max` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::item_filters`, `defence_entries` |
| `controls.mod<n>Check` / `Label` / `Min` / `Max` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::mod_rows`, `display_line` |
| `controls.search.onClick` (+ tooltip, enabled) | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::show` ("Open URL" copies and opens) |
| `controls.close.onClick` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::show` |
| `behaviour: Escape closes the popup` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `BuySimilarPopup::show` |
| `behaviour: Enter opens the URL (enter control "search")` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` via `crates/pob-app/src/widgets/popup.rs` `enter` |

### src/Classes/PoEAPI.lua

Rust counterpart: `crates/pob-app/src/tabs/import/api.rs` (OAuth PKCE login with the local callback server of `LaunchServer.lua`, token refresh, rate-limited character endpoints); the login is started from `crates/pob-app/src/tabs/import/character_ui.rs` `start_login` and tokens persist through `crates/pob-app/src/settings/accounts.rs` `ApiTokens`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `scopesOAuth` | ported | `crates/pob-app/src/tabs/import/api.rs` `SCOPES` |
| `PoEAPI:PoEAPI` | ported | `crates/pob-app/src/tabs/import/api.rs` `Tokens` (settings `ApiTokens`), `RATE_LIMITER` |
| `PoEAPI:ValidateAuth` | ported | `crates/pob-app/src/tabs/import/api.rs` `get` (refreshes an expired token), `refresh` |
| `base64_encode` | ported | `crates/pob-app/src/tabs/import/api.rs` `base64_url` |
| `PoEAPI:ResetDetails` | ported | `crate::settings::request(SettingsChange::ApiTokens(None))` (`tabs/items/trader.rs` `handle_events`, import tab `NoAuth` handling) |
| `PoEAPI:UpdateMain` | ported | `crate::settings::request(SettingsChange::ApiTokens(..))` (`tabs/items/trader.rs` `TraderLogin::poll`) |
| `PoEAPI:FetchAuthToken` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `start_login` (`ViewportCommand::Focus` after the token exchange) |
| `FetchAuthToken: LaunchServer callback server` (bind 49082-49084, copy and open URL, retry on bad connections, result page, state check) | ported | `crates/pob-app/src/tabs/import/api.rs` `login`, `Pkce`, `bind_callback_server`, `wait_for_callback`, `handle_connection`, `parse_request_line`; `character_ui.rs` `start_login` |
| `PoEAPI:DownloadWithRefresh` | ported | `crates/pob-app/src/tabs/import/api.rs` `get`, `get_once` (one refresh-and-retry on 401; the debug dump to `poe_api_response.json` is not written) |
| `PoEAPI:DownloadWithRateLimit` | ported | `crates/pob-app/src/tabs/import/api.rs` `download_with_rate_limit` |
| `PoEAPI:DownloadCharacterList` | ported | `crates/pob-app/src/tabs/import/api.rs` `character_list` |
| `PoEAPI:DownloadCharacter` | ported | `crates/pob-app/src/tabs/import/api.rs` `character` |

## Skills and Config tabs

### src/Classes/SkillsTab.lua

Rust counterpart: `crates/pob-app/src/tabs/skills/` (UI over the live calc socket groups) and `crates/pob-build/src/skills/` (document model, load/save, gem processing); weapon-set validity in `crates/pob-app/src/tabs/skills/weapon_sets.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SkillsTab:SkillsTab` (state defaults, `defaultGemLevelList` / `showSupportGemTypeList` / `corruptOption` / `sortGemTypeList`) | ported | `crates/pob-build/src/skills/mod.rs` `SkillsTab::new`, `DEFAULT_GEM_LEVEL_LIST`, `SHOW_SUPPORT_GEM_TYPE_LIST`, `CORRUPT_OPTIONS`, `SORT_GEM_TYPE_LIST` |
| `SkillsTab:SkillsTab: controls.setSelect` (+ `enabled`, `enableDroppedWidth`) | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::selector` |
| `SkillsTab:SkillsTab: controls.setLabel` / `controls.setManage` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::selector` |
| `SkillsTab:SkillsTab: controls.groupList` | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `show` |
| `SkillsTab:SkillsTab: controls.groupTip` (usage tips label) | ported | `crates/pob-app/src/tabs/skills/options.rs` `USAGE_TIPS` |
| `SkillsTab:SkillsTab: controls.optionSection` / `sortGemsByDPS` / `sortGemsByDPSFieldControl` | ported | `crates/pob-app/src/tabs/skills/options.rs` `OptionsState::ui` |
| `SkillsTab:SkillsTab: controls.defaultLevel` (+ `defaultLevelLabel`) | ported | `crates/pob-app/src/tabs/skills/options.rs` `OptionsState::ui` |
| `SkillsTab:SkillsTab: controls.defaultLevel.tooltipFunc` | ported | `crates/pob-app/src/tabs/skills/options.rs` `combo` (the closed box shows the selected entry's description on hover) |
| `SkillsTab:SkillsTab: controls.defaultQuality` (+ label) | ported | `crates/pob-app/src/tabs/skills/options.rs` `OptionsState::ui` |
| `SkillsTab:SkillsTab: controls.showSupportGemTypes` (+ label) | ported | `crates/pob-app/src/tabs/skills/options.rs` `OptionsState::ui` |
| `SkillsTab:SkillsTab: controls.showLegacyGems` | ported | `crates/pob-app/src/tabs/skills/options.rs` `OptionsState::ui` |
| `SkillsTab:SkillsTab: anchorGroupDetail` (portrait vs landscape anchor, `shown`) | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::ui` (the group editor sits below the Gem Options when the window is taller than wide) |
| `SkillsTab:SkillsTab: controls.groupLabel` | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::group_controls`, `edit.rs` `edit_group` |
| `SkillsTab:SkillsTab: updateWeaponSet` (keep at least one set) | ported | `crates/pob-app/src/tabs/skills/edit.rs` `edit_group` (`GroupEdit::Set`) |
| `SkillsTab:SkillsTab: controls.set1Enabled` / `set2Enabled` (onChange) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `weapon_set_checkbox` |
| `SkillsTab:SkillsTab: set1Enabled/set2Enabled .label / .enabled / .tooltipFunc` | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `weapon_set_checkbox`, `weapon_set_validity` |
| `SkillsTab:SkillsTab: controls.groupEnabled` (+ stat-compare `tooltipFunc`) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::group_controls`, `compare_tip` |
| `SkillsTab:SkillsTab: controls.includeInFullDPS` | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::group_controls` |
| `SkillsTab:SkillsTab: controls.groupCountLabel` / `groupCount` (+ `shown`) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::group_controls` |
| `SkillsTab:SkillsTab: controls.sourceNote` (explode sources label) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `group_controls`, `group_tooltip.rs` `explode_source_names` (each source's name in its rarity colour; Lua's `ipairs` over the keyed `explodeSources` table lists nothing) |
| `SkillsTab:SkillsTab: controls.scrollBarH` | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::ui` (`ScrollArea::both`) |
| `SkillsTab:SkillsTab: skill set init` (`CreateSkillSet(1)`, `SetActiveSkillSet(1)`) | ported | `crates/pob-build/src/skills/mod.rs` `SkillsTab::new` |
| `SkillsTab:SkillsTab: gem slot headers` (`gemNameHeader` ... `gemCountHeader`) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::gem_rows` |
| `SkillsTab:GetCorruptIndex` | ported | `crates/pob-app/src/tabs/skills/edit.rs` `corrupt_index` |
| `SkillsTab:LoadSkill` | ported | `crates/pob-build/src/skills/io.rs` `SkillsTab::load_skill`, `load_gem` |
| `SkillsTab:Load` | ported | `crates/pob-build/src/skills/io.rs` `SkillsTab::load` |
| `SkillsTab:Save` | ported | `crates/pob-build/src/skills/io.rs` `SkillsTab::save`, `save_group`, `save_gem` |
| `SkillsTab:Draw` (weapon-set reconcile of the display group) | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::reconcile_display` |
| `SkillsTab:Draw` (Ctrl+Z / Ctrl+Y / Ctrl+V) | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::shortcuts` |
| `SkillsTab:Draw` (set list refresh, `UpdateGemSlots`, `DrawControls`) | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::selector`, `group_detail.rs` `DetailState::ui` |
| `SkillsTab:CopySocketGroup` | ported | `crates/pob-app/src/tabs/skills/clipboard.rs` `copy_text` |
| `SkillsTab:PasteSocketGroup` | ported | `crates/pob-app/src/tabs/skills/clipboard.rs` `parse_paste`, `mod.rs` `SkillsTab::paste` |
| `isGeneratedSourceGem` | ported | `crates/pob-app/src/tabs/skills/edit.rs` `is_generated_source_gem` |
| `SkillsTab:CreateGemSlot` (slot row construction) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::gem_row` |
| `SkillsTab:CreateGemSlot: deleteGem` / `slot.delete` (+ `shown`, `enabled`, tooltip) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::gem_row`, `edit.rs` `edit_gem` (`GemEdit::Delete`) |
| `SkillsTab:CreateGemSlot: slot.nameSpec` (gem change callback, `enabled`) | ported | `crates/pob-app/src/tabs/skills/edit.rs` `change_gem`, `set_gem`, `new_gem` |
| `SkillsTab:CreateGemSlot: slot.level` (+ `enabled`) | ported | `crates/pob-app/src/tabs/skills/edit.rs` `edit_gem` (`GemEdit::Level`) |
| `SkillsTab:CreateGemSlot: slot.quality` (+ `enabled`) | ported | `crates/pob-app/src/tabs/skills/edit.rs` `edit_gem` (`GemEdit::Quality`) |
| `SkillsTab:CreateGemSlot: slot.quality.tooltipFunc` (+ `hasQualityStats`, `getQualityStats`, `addQualityLines`) | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `quality_tooltip`, `quality_stats`; `group_detail.rs` `DetailState::quality_tip` |
| `SkillsTab:CreateGemSlot: slot.enabled` (+ stat-compare `tooltipFunc`, `enabled`) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::gem_row`, `edit.rs` `edit_gem` (`GemEdit::Enabled`) |
| `SkillsTab:CreateGemSlot: slot.count` (+ `shown`, `tooltipFunc`, `enabled`) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::gem_row`, `edit.rs` `has_active_effect` |
| `SkillsTab:CreateGemSlot: slot.corruptLevel` (+ `shown`, `enabled`) | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::gem_row`, `edit.rs` `corruption_shown` |
| `SkillsTab:CreateGemSlot: slot.errMsg` | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::gem_row` |
| `SkillsTab:CreateGemSlot: slot.enableGlobal1` / `enableGlobal2` | not ported | only shown for `gemData.vaalGem`; no PoE2 gem in `src/Data/Gems.lua` has `vaalGem` |
| `SkillsTab:UpdateGemSlots` | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `DetailState::ui` / `gem_select.rs` `closed_ui` (gem colour) |
| `SkillsTab:FindSkillGem` | ported | `crates/pob-build/src/skills/process.rs` `find_skill_gem` |
| `SkillsTab:ProcessGemLevel` | ported | `crates/pob-build/src/skills/process.rs` `SkillsTab::process_gem_level` |
| `SkillsTab:ProcessSocketGroup` | ported | `crates/pob-build/src/skills/process.rs` `SkillsTab::process_socket_group`; live groups via `pob_calc::setup::process_socket_group` (`crates/pob-app/src/tabs/skills/edit.rs` `process`) |
| `SkillsTab:IsSocketGroupWeaponSetLocked` | ported | `crates/pob-app/src/tabs/skills/weapon_sets.rs` `is_locked` |
| `SkillsTab:GetSocketGroupWeaponSet` | ported | `crates/pob-calc/src/model/build.rs` `socket_group_weapon_set` |
| `SkillsTab:GetSocketGroupWeaponSetLabel` | ported | `crates/pob-app/src/tabs/skills/clipboard.rs` `weapon_set_label` |
| `cacheWeaponSetContext` | ported | `crates/pob-app/src/tabs/skills/weapon_sets.rs` `WeaponSetValidity::cache_context` |
| `SkillsTab:CacheSocketGroupWeaponSetValidity` | ported | `crates/pob-app/src/tabs/skills/weapon_sets.rs` `WeaponSetValidity::cache_env` |
| `SkillsTab:ApplySocketGroupWeaponSetValidity` | ported | `crates/pob-app/src/tabs/skills/weapon_sets.rs` `apply_validity` |
| `SkillsTab:ReconcileSocketGroupWeaponSets` | ported | `crates/pob-app/src/tabs/skills/weapon_sets.rs` `WeaponSetValidity::reconcile` |
| `SkillsTab:IsSocketGroupWeaponSetValid` | ported | `crates/pob-app/src/tabs/skills/weapon_sets.rs` `WeaponSetValidity::is_valid` (reconcile, and the Set N checkboxes via `group_detail.rs` `weapon_set_validity`) |
| `SkillsTab:SetDisplayGroup` | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::set_display`, `group_detail.rs` `DetailState::load` |
| `SkillsTab:EnsureSocketGroupDisplaySkills` | ported | `crates/pob-app/src/tabs/skills/context.rs` `ensure_display_skills` |
| `SkillsTab:AddSocketGroupTooltip` | ported | `crates/pob-app/src/tabs/skills/group_tooltip.rs` `group_tooltip`, `explode_source_names` (`effect_line` falls back to `colorCodes.NORMAL` for a missing gem colour) |
| `cloneSocketGroup` / `cloneSocketGroupList` | not ported | folded into cloning `pob_build::skills::SkillsTab` (`crates/pob-app/src/tabs/skills/undo.rs` `snapshot`, `crates/pob-build/src/skills/mod.rs` `copy_skill_set`) |
| `SkillsTab:CreateUndoState` / `SkillsTab:RestoreUndoState` | ported | `crates/pob-app/src/tabs/skills/undo.rs` `Undo` (skill sets, main group and the Calcs tab's `skill_number`) |
| `SkillsTab:OpenSkillSetManagePopup` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::popups` |
| `SkillsTab:CreateSkillSet` | ported | `crates/pob-build/src/skills/mod.rs` `SkillsTab::create_skill_set` |
| `SkillsTab:NewSkillSet` | ported | `crates/pob-build/src/skills/mod.rs` `SkillsTab::new_skill_set` |
| `SkillsTab:CopySkillSet` | ported | `crates/pob-build/src/skills/mod.rs` `SkillsTab::copy_skill_set` |
| `SkillsTab:RenameSkillSet` | ported | `crates/pob-build/src/skills/mod.rs` `SkillsTab::rename_skill_set` |
| `SkillsTab:DeleteSkillSet` | ported | `crates/pob-build/src/skills/mod.rs` `SkillsTab::delete_skill_set` |
| `SkillsTab:SetActiveSkillSet` | ported | `crates/pob-build/src/skills/mod.rs` `SkillsTab::set_active_skill_set`, `crates/pob-app/src/tabs/skills/sets.rs` `apply` (loadout sync via `crates/pob-app/src/build/loadouts/mod.rs` fingerprint) |
| `SkillsTab:UpdateGlobalGemCountAssignments` | ported | `crates/pob-calc/src/perform/passes.rs` `global_gem_assignments` |
| `behaviour: Ctrl+Z / Ctrl+Y undo/redo` | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::shortcuts`, `undo.rs` |
| `behaviour: Ctrl+V pastes a socket group` | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::shortcuts` / `paste` |
| `behaviour: PageUp/PageDown scroll the tab horizontally` | ported | `crates/pob-app/src/widgets/scroll.rs` `page_keys_to_wheel` (one wheel step to the scroll area under the pointer; egui turns it horizontal for a horizontal-only area) |
| `behaviour: numeric edit +/- buttons and Up/Down/wheel increments` | ported | `crates/pob-app/src/widgets/edit.rs` `Edit::number` in `crates/pob-app/src/tabs/skills/options.rs` and `crates/pob-app/src/tabs/skills/group_detail.rs` |
| `behaviour: Tab key moves between label and gem fields` (`AddToTabGroup`) | ported | `crates/pob-app/src/widgets/tab_group.rs` `TabGroup` in `crates/pob-app/src/tabs/skills/group_detail.rs`; the gem name field is focusable and opens its dropdown when tabbed into (`tabs/skills/gem_select.rs` `closed_ui`) |
| `behaviour: stat-compare tooltips on Enabled / gem Enabled / quality` | ported | `crates/pob-app/src/tabs/skills/group_detail.rs` `compare_tip`, `quality_tip` |

### src/Classes/GemSelectControl.lua

Rust counterpart: `crates/pob-app/src/tabs/skills/gem_select.rs` (field and dropdown), `gem_search.rs` (list), `gem_sort.rs` (sort cache / DPS builder).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `GemSelectControl:GemSelectControl` (scrollBar `y`/`height`/`shown`) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `dropdown_list` (`ScrollArea::show_rows`, 15 rows) |
| `GemSelectControl:GemSelectControl: changeFunc` (drop, rebuild list, `UpdateGem` on typing) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::open_ui` |
| `GemSelectControl:CalcOutputWithThisGem` | ported | `crates/pob-app/src/tabs/skills/gem_sort.rs` `calc_with_gem` |
| `GemSelectControl:PopulateGemList` | ported | `crates/pob-app/src/tabs/skills/gem_search.rs` `populate` |
| `GemSelectControl:FilterSupport` | ported | `crates/pob-app/src/tabs/skills/gem_search.rs` `filter_support` |
| `GemSelectControl:BuildList` | ported | `crates/pob-app/src/tabs/skills/gem_search.rs` `build_list`, `split_tags`, `tag_matches`, `tag_alias` |
| `GemSelectControl:UpdateSortCache` | ported | `crates/pob-app/src/tabs/skills/gem_sort.rs` `SortCache::new`, `can_support` (with the `crossLinkedSupportGroups` pass) |
| `GemSelectControl:SortGemList` | ported | `crates/pob-app/src/tabs/skills/gem_search.rs` `sort_gem_list` |
| `GemSelectControl:SyncSelection` | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `sync_selection` |
| `GemSelectControl:SortCurrentList` | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::open_ui` (re-lists when `cache.version` changes) |
| `GemSelectControl:DPSBuilder` | ported | `crates/pob-app/src/tabs/skills/gem_sort.rs` `SortCache::step` |
| `GemSelectControl:UpdateGem` | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `gem_update`, `Dropdown::update_gem` |
| `GemSelectControl:ScrollSelIntoView` | ported | `crates/pob-app/src/tabs/skills/gem_dropdown.rs` `scrolled_offset`, `dropdown_list` |
| `GemSelectControl:IsMouseOver` | not ported | SimpleGraphic hit testing replaced by egui responses (`dropdown.rect` check in `GemSelect::open_ui`) |
| `GemSelectControl:IsHoverSelectionReady` | ported | `crates/pob-app/src/tabs/skills/gem_dropdown.rs` `HoverSettle` |
| `GemSelectControl:Draw` (DPS builder coroutine start/resume) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::open_ui` (`cache.step` with frame budget) |
| `GemSelectControl:Draw` (dropdown rows, gem colours, check mark / "+" DPS marks, "Sorting n%") | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `dropdown_list`, `dps_mark` |
| `GemSelectControl:Draw` (hover tooltip: gem tooltip + "Selecting this gem will give you:") | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `hover_tooltip` |
| `GemSelectControl:Draw` (support relationship highlight) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::supports_hovered` |
| `GemSelectControl:Draw` (closed field tooltip: gem tooltip with note, or search tip) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::closed_ui` |
| `GemSelectControl:Draw` ("A"/"S" shortcut overlays and tooltips) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::tag_shortcuts` |
| `GemSelectControl:CheckSupporting` | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `supporting` |
| `GemSelectControl:AddGemTooltip` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `gem_tooltip` (called from `gem_select.rs`) |
| `GemSelectControl:OnFocusGained` | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::open` |
| `GemSelectControl:CancelSelection` | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `Dropdown::cancel` |
| `GemSelectControl:OnFocusLost` | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::open_ui` (`lost_focus` branch) |
| `GemSelectControl:OnKeyDown` (click row, Enter, Escape, Up/Down, click outside, A/S click) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::open_ui`, `tag_shortcuts` |
| `GemSelectControl:OnKeyDown` (Shift+right-click note editor) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::closed_ui` (`SelectEvent::EditNote`), `mod.rs` `SkillsTab::note_popup` |
| `GemSelectControl:OnKeyDown` (Enter / right-click open the dropdown) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::closed_ui` (click / right-click; Enter covered by the Tab-focus MISSING row of SkillsTab) |
| `GemSelectControl:OnKeyUp` (F1 wiki) | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::closed_ui` (slot gem), `open_ui` / `open_selected_wiki` (selected or top gem), `gem_dropdown.rs` `open_gem_wiki` |
| `behaviour: mouse wheel scrolls the dropdown` | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `dropdown_list` (`ScrollArea`) |
| `behaviour: PageUp/PageDown scroll the dropdown` | ported | `crates/pob-app/src/tabs/skills/gem_select.rs` `GemSelect::open_ui` (consumes PageUp/PageDown while the dropdown is open), `gem_dropdown.rs` `Scroll::Rows` |

### src/Classes/GemTooltip.lua

Rust counterpart: `crates/pob-app/src/tabs/skills/gem_tooltip.rs`; item-granted skill tooltips via `crates/pob-app/src/tabs/skills/context.rs` `item_skill_tooltip`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `getFontSizes` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `TooltipContext::big` / `title` |
| `addDescriptionLine` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `description_line` (devModeAlt stat annotations not ported: dev-only) |
| `getDisplayInstance` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `TooltipGem::shown` |
| `addGrantedEffectInfo` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `granted_effect_info`, `level_lines`, `quality_source_lines`, `support_multiplier_lines`, `spirit_reservation`, `cost_text`, `requirement_lines` (vaalStoredUses / soulPreventionDuration lines omitted: no PoE2 skill data has them) |
| `addGrantedEffectInfo: valueOrRange` (levelRange mode) | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `granted_effect_info` / `value_or_range` / `stat_set_info` (`TipOptions::level_range`), used for tree nodes by `crates/pob-app/src/tabs/skills/context.rs` `node_skill_tooltip` |
| `addStatSetInfo` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `stat_set_info` (levelRange branch: see row above) |
| `addEffectStats` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `effect_stats` |
| `addQualityRangeInfo` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `quality_range_lines`, `zero_to` |
| `GemTooltip.AddGemTooltip` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `gem_tooltip` (`TipOptions { note, quality_range }`) |
| `behaviour: gem tooltip header art and row backgrounds` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` (`GemArt`, alternating `GemHoverModBg` backgrounds) and `crates/pob-app/src/widgets/tooltip/header.rs` `paint_gem` |
| `behaviour: build planner note section` | ported | `crates/pob-app/src/tabs/skills/gem_tooltip.rs` `gem_tooltip` (`options.note`) |

### src/Classes/SkillListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/skills/group_list.rs`, actions applied in `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::list_action` and `edit.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `slot_map` (slot icons) | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `SLOT_ICONS`, `slot_icon` |
| `SkillListControl:SkillListControl: controls.delete` (+ `enabled`) | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `show` |
| `SkillListControl:SkillListControl: controls.deleteAll` (+ confirm, `enabled`) | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `show`, `confirm_popup`; `edit.rs` `delete_all_groups` |
| `SkillListControl:SkillListControl: controls.new` | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::list_action` (`ListAction::New`), `gem_select.rs` `GemSelect::focus_slot` |
| `SkillListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `row_label` |
| `SkillListControl:AddValueTooltip` | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `row` (`group_tooltip`) |
| `SkillListControl:OnOrderChange` | ported | `crates/pob-app/src/tabs/skills/edit.rs` `move_group`, `shift_selected_groups` |
| `SkillListControl:OnSelect` | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::list_action` (`ListAction::Select`) |
| `SkillListControl:OnSelCopy` | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::copy` |
| `SkillListControl:OnSelDelete` (+ `updateActiveSocketGroupIndex`, item-group message, confirm) | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::list_action` / `delete_group`, `edit.rs` `delete_group` |
| `SkillListControl:OnHoverKeyUp` (right-click main group, Ctrl+right-click Full DPS, Ctrl+click enable) | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `row`, `edit.rs` `set_main_group` / `toggle_full_dps` / `toggle_group_enabled` |
| `SkillListControl:OnHoverKeyUp` (F1 wiki for the hovered group's first gem) | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `row`, `open_first_gem_wiki` |
| `SkillListControl:Draw` | not ported | ListControl drawing replaced by egui (`crates/pob-app/src/tabs/skills/group_list.rs` `show`) |
| `SkillListControl:GetRowIcon` | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `row_icon` |
| `behaviour: drag and drop reorder` | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `row` (dnd payload) |
| `behaviour: Delete/Backspace deletes the selected group` | ported | `crates/pob-app/src/tabs/skills/group_list.rs` `show` |
| `behaviour: Ctrl+C copies the selected group` | ported | `crates/pob-app/src/tabs/skills/mod.rs` `SkillsTab::shortcuts` |
| `behaviour: Up/Down/Home/End move the selection` | ported | `crates/pob-app/src/tabs/skills/group_list.rs` via `crates/pob-app/src/widgets/list.rs` `List` |

### src/Classes/SkillSetListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/skills/sets.rs` (Manage Skill Sets popup); name prompt in `crates/pob-app/src/tabs/set_name.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SkillSetListControl:SkillSetListControl` (Copy / Delete / Rename / New buttons and `enabled`) | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::manage_list` |
| `SkillSetListControl:CreateSkillSet` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::name_dialog`, `crates/pob-app/src/tabs/set_name.rs` `SetName` |
| `SkillSetListControl:CopySkillSet` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::open_dialog` / `name_dialog` |
| `SkillSetListControl:RenameSkillSet` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::open_dialog` / `name_dialog` |
| `SkillSetListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::manage_list` ("  ^9(Current)") |
| `SkillSetListControl:OnOrderChange` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetAction::Move` via `crates/pob-app/src/widgets/list.rs` `reorder_row` |
| `SkillSetListControl:OnSelClick` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::manage_list` (double-click activates) |
| `SkillSetListControl:OnSelDelete` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::popups` (Delete button + confirmation) |
| `SkillSetListControl:OnSelKeyDown` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `SetsState::manage_list` (F2 renames) |
| `behaviour: Delete/Backspace key deletes the selected set` | ported | `crates/pob-app/src/tabs/skills/sets.rs` via `crates/pob-app/src/widgets/list.rs` `ListKeys::delete` |
| `behaviour: name prompt Enter/Escape, Save disabled until edited` | ported | `crates/pob-app/src/tabs/set_name.rs` `SetName::buttons` |
| `behaviour: Up/Down/Home/End move the selection` | ported | `crates/pob-app/src/tabs/skills/sets.rs` via `crates/pob-app/src/widgets/list.rs` `List` |

### src/Classes/SkillsSetService.lua

Rust counterpart: `crates/pob-app/src/tabs/skills/sets.rs` `apply` over `crates/pob-build/src/skills/mod.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SkillsSetService:SkillsSetService` | not ported | Lua class plumbing; the service is the free function `crates/pob-app/src/tabs/skills/sets.rs` `apply` |
| `SkillsSetService:NewSkillSet` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `apply` (`SetAction::New`) |
| `SkillsSetService:CopySkillSet` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `apply` (`SetAction::Copy`) |
| `SkillsSetService:RenameSkillSet` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `apply` (`SetAction::Rename`) |
| `SkillsSetService:DeleteSkillSet` | ported | `crates/pob-app/src/tabs/skills/sets.rs` `apply` (`SetAction::Delete`) |

### src/Classes/MinionListControl.lua

Rust counterpart: `crates/pob-app/src/build/spectre_library/mod.rs` (lists in the library popup) and `lists.rs` (tooltips, figures).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `MinionListControl:MinionListControl` (Add button for the source list, Remove button for the build list, labels) | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::dest_list`, `source_column` |
| `MinionListControl:AddSel` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::add_selected` |
| `MinionListControl:GetRowValue` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `minion_row` |
| `MinionListControl:AddValueTooltip` | ported | `crates/pob-app/src/build/spectre_library/lists.rs` `minion_tooltip` |
| `MinionListControl:GetDragValue` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `source_column` (`MinionDrag` payload) |
| `MinionListControl:CanReceiveDrag` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::dest_list` (rejects ids already listed) |
| `MinionListControl:ReceiveDrag` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` (inserted at the drop point, `crates/pob-app/src/widgets/list.rs` `dropped_on_row`) |
| `MinionListControl:OnSelClick` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `source_column` (double-click adds) |
| `MinionListControl:OnSelDelete` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::remove_selected` |
| `SpawnListControl:SpawnListControl` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::stats_panel` (Spawn Locations list) |
| `SpawnListControl:GetRowValue` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::stats_panel` |
| `SpawnListControl:AddValueTooltip` | ported | `crates/pob-app/src/build/spectre_library/lists.rs` `spawn_tooltip` |
| `behaviour: drag and drop from available list to build list` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `source_column` / `dest_list` |
| `behaviour: drag reorder within the build list` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` via `crates/pob-app/src/widgets/list.rs` `reorder_row` |
| `behaviour: Delete/Backspace removes from the build list` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::dest_list` |
| `behaviour: Up/Down/Home/End move the selection` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` via `crates/pob-app/src/widgets/list.rs` `List` |

### src/Classes/MinionSearchListControl.lua

Rust counterpart: `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::source_column` and `lists.rs` `filter_list` / `sort_list`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `MinionSearchListControl:MinionSearchListControl: controls.searchText` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::source_column` |
| `MinionSearchListControl:MinionSearchListControl: controls.searchModeDropDown` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::source_column`, `lists.rs` `SEARCH_MODES` |
| `MinionSearchListControl:MinionSearchListControl: controls.sortModeDropDown` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` `SpectreLibrary::source_column`, `lists.rs` `SORT_LABELS` |
| `MinionSearchListControl:DoesEntryMatchFilters` | ported | `crates/pob-app/src/build/spectre_library/lists.rs` `filter_list` |
| `MinionSearchListControl:ListFilterChanged` | ported | `crates/pob-app/src/build/spectre_library/lists.rs` `filter_list`, `mod.rs` `SpectreLibrary::refilter` (selects first match) |
| `MinionSearchListControl:sortSourceList` | ported | `crates/pob-app/src/build/spectre_library/lists.rs` `sort_list`, `sort_value` |
| `behaviour: search box clear (x) button` | ported | `crates/pob-app/src/build/spectre_library/mod.rs` via `crates/pob-app/src/widgets/edit.rs` `Edit::clearable` |

### src/Classes/ConfigTab.lua

Rust counterpart: `crates/pob-app/src/tabs/config/` (UI) and `crates/pob-build/src/config/` (sets, defaults, load/save, `BuildModList`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `CustomModBlockControl:CustomModBlockControl: controls.deleteBtn` | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `draw_block`, `edit.rs` `edit_custom_mods` (re-adds "Default") |
| `CustomModBlockControl:CustomModBlockControl: controls.titleEdit` | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `draw_block` |
| `CustomModBlockControl:CustomModBlockControl: controls.addModBtn` | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `draw_block` (`BlockAction::OpenBrowser`) |
| `CustomModBlockControl:CustomModBlockControl: controls.enableCheck` (+ stat-compare `tooltipFunc`) | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `draw_block`, `enable_tooltip` |
| `CustomModBlockControl:CustomModBlockControl: controls.textEdit` (ResizableEditControl) | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `draw_block`, `dragger` |
| `CustomModBlockControl:CustomModBlockControl: textEdit.inactiveText` (parse colouring, Alt strips) | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `colored_lines`, `LineSupport` |
| `CustomModBlockControl:GetSize` | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `control_heights` |
| `CustomModBlockControl:IsMouseOver` | not ported | SimpleGraphic control plumbing replaced by egui hit testing |
| `CustomModBlockControl:OnKeyDown` | not ported | SimpleGraphic control plumbing replaced by egui input routing |
| `CustomModBlockControl:Draw` | not ported | folded into `crates/pob-app/src/tabs/config/custom_mods.rs` `draw` |
| `ConfigTab:ConfigTab` (state, config set init) | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::new`, `crates/pob-app/src/tabs/config/mod.rs` `ConfigTab::new` |
| `ConfigTab:ConfigTab: controls.setSelect` / `setLabel` / `setManage` | ported | `crates/pob-app/src/tabs/config/mod.rs` `ConfigTab::toolbar` |
| `ConfigTab:ConfigTab: controls.search` | ported | `crates/pob-app/src/tabs/config/mod.rs` `ConfigTab::toolbar` |
| `ConfigTab:ConfigTab: controls.toggleConfigs` | ported | `crates/pob-app/src/tabs/config/mod.rs` `ConfigTab::toolbar` |
| `ConfigTab:ConfigTab: isCollapsed` | ported | `crates/pob-app/src/tabs/config/page.rs` `sections_ui` |
| `ConfigTab:ConfigTab: searchMatch` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `Filter::matches` |
| `ConfigTab:ConfigTab: isShowAllConfig` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `Filter::shows_all` |
| `ConfigTab:ConfigTab: implyCond` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `implied` |
| `ConfigTab:ConfigTab: listOrSingleIfOption` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `eligible` |
| `ConfigTab:ConfigTab: listOrSingleIfTooltip` | ported | `crates/pob-app/src/tabs/config/tooltip.rs` `option_text` (ifNode lines) |
| `ConfigTab:ConfigTab: section controls` (SectionControl, `height`) | ported | `crates/pob-app/src/tabs/config/layout.rs` `stack_rows`, `crates/pob-app/src/tabs/config/widgets.rs` `section_frame` |
| `ConfigTab:ConfigTab: section collapse toggle` | ported | `crates/pob-app/src/tabs/config/page.rs` `collapse_button` |
| `ConfigTab:ConfigTab: option control: check` | ported | `crates/pob-app/src/tabs/config/widgets.rs` `check` |
| `ConfigTab:ConfigTab: option control: count/integer/countAllowZero/float` (incl. placeholder path) | ported | `crates/pob-app/src/tabs/config/widgets.rs` `number`; placeholders via `crates/pob-build/src/config/apply.rs` `ApplyCtx::set_placeholder` |
| `ConfigTab:ConfigTab: option control: list` | ported | `crates/pob-app/src/tabs/config/widgets.rs` `list` |
| `ConfigTab:ConfigTab: option control: text` / resizable text | ported | `crates/pob-app/src/tabs/config/widgets.rs` `text` (no PoE2 option in `src/Modules/ConfigOptions.lua` has `type = "text"`) |
| `ConfigTab:ConfigTab: control.shown` (search + if* gates) | ported | `crates/pob-app/src/tabs/config/visibility.rs` `row_state`, `eligible`, `gate_passes` |
| `ConfigTab:ConfigTab: control.tooltipText` (tooltip funcs) | ported | `crates/pob-app/src/tabs/config/tooltip.rs` `option_text`, `option_lines` |
| `ConfigTab:ConfigTab: conditionSources` ("Already active from:") | ported | `crates/pob-app/src/tabs/config/sources.rs` `ConditionSources::get` |
| `ConfigTab:ConfigTab: ifNode` shown/tooltip | ported | `crates/pob-app/src/tabs/config/visibility.rs` `node_gate`, `tooltip.rs` `option_text` |
| `ConfigTab:ConfigTab: ifOption` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `gate_passes` (`Gate::Option`) |
| `ConfigTab:ConfigTab: ifCond` / `ifMinionCond` / `ifEnemyCond` / `ifMult` / `ifEnemyMult` / `ifStat` / `ifEnemyStat` / `ifTagType` / `ifMod` shown funcs | ported | `crates/pob-app/src/tabs/config/visibility.rs` `used_by`, `implied` |
| `ConfigTab:ConfigTab: ifCond` ... `ifMod` tooltip funcs (formatted mods \| source) | not ported | dev-only (`launch.devModeAlt`) |
| `ConfigTab:ConfigTab: ifFlag` / `ifPlayerFlag` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `main_skill_flag` |
| `ConfigTab:ConfigTab: ifMinionFlag` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `minion_flag` |
| `ConfigTab:ConfigTab: ifSkill` (incl. `includeTransfigured`) | ported | `crates/pob-app/src/tabs/config/visibility.rs` `skill_used` |
| `ConfigTab:ConfigTab: ifSkillType` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `eligible` (`if_skill_type`) |
| `ConfigTab:ConfigTab: ifSkillFlag` / `ifSkillData` / `ifGemFamily` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `active_skill_gate` |
| `ConfigTab:ConfigTab: labelControl` (shrunk long labels) | ported | `crates/pob-app/src/tabs/config/widgets.rs` `draw_label` |
| `ConfigTab:ConfigTab: defaults` (`input` / `placeholder` / `defaultState` per var) | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::create_config_set`, `default_state` |
| `ConfigTab:ConfigTab: control.borderFunc` (changed / invalid border) | ported | `crates/pob-app/src/tabs/config/widgets.rs` `option_row` |
| `ConfigTab:ConfigTab: invalid shown + red label` | ported | `crates/pob-app/src/tabs/config/visibility.rs` `row_state`, `widgets.rs` `label_text` |
| `ConfigTab:ConfigTab: control.tooltipFunc` (invalid warning, "Toggling/Selecting this option will give you:" with cache) | ported | `crates/pob-app/src/tabs/config/widgets.rs` `row_tooltip`, `tooltip.rs` `invalid_line`, `compare.rs` `CompareCache` |
| `ConfigTab:ConfigTab: control.label` (TIP colour when sources exist) | ported | `crates/pob-app/src/tabs/config/widgets.rs` `label_text` |
| `ConfigTab:ConfigTab: control.shown` (hidden while section collapsed) | ported | `crates/pob-app/src/tabs/config/page.rs` `sections_ui` |
| `ConfigTab:ConfigTab: controls.scrollBar` | ported | `crates/pob-app/src/tabs/config/page.rs` `show` (`ScrollArea::vertical`) |
| `ConfigTab:ConfigTab: controls.customModsAddBlock` (+ `shown`) | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `draw`, `mod.rs` `apply_block` |
| `ConfigTab:IsSectionCollapsed` | ported | `crates/pob-app/src/tabs/config/page.rs` `sections_ui` (collapsed unless searching) |
| `ConfigTab:Load` (+ `setInputAndPlaceholder`, legacy custom mods migration) | ported | `crates/pob-build/src/config/io.rs` `ConfigTab::load` |
| `ConfigTab:GetDefaultState` | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::default_state` |
| `ConfigTab:Save` | ported | `crates/pob-build/src/config/io.rs` `ConfigTab::save` |
| `ConfigTab:UpdateControls` | not ported | folded into the widgets reading `doc.config` every frame (`crates/pob-app/src/tabs/config/widgets.rs` buffers reload when unfocused) |
| `ConfigTab:Draw` (section column layout, set list refresh) | ported | `crates/pob-app/src/tabs/config/layout.rs` `place_sections`, `page.rs` `sections_ui`, `mod.rs` `ConfigTab::toolbar` |
| `ConfigTab:Draw` (Ctrl+Z / Ctrl+Y / Ctrl+F) | ported | `crates/pob-app/src/tabs/config/mod.rs` `ConfigTab::shortcuts`, `toolbar` |
| `ConfigTab:UpdateLevel` | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::update_level` |
| `ConfigTab:GetConditionSources` | ported | `crates/pob-app/src/tabs/config/sources.rs` `condition_sources` |
| `ConfigTab:BuildModList` | ported | `crates/pob-build/src/config/mod_list.rs` `ConfigTab::build_mod_list` |
| `ConfigTab:ImportCalcSettings` | ported | `crates/pob-build/src/document.rs` `BuildDocument::import_calc_settings` |
| `ConfigTab:CreateUndoState` / `ConfigTab:RestoreUndoState` | ported | `crates/pob-app/src/tabs/config/edit.rs` `Snapshot::of`, `ConfigUndo::restore` |
| `ConfigTab:OpenConfigSetManagePopup` | ported | `crates/pob-app/src/tabs/config/sets.rs` `ManagePopup::show` |
| `ConfigTab:CreateConfigSet` | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::create_config_set` |
| `ConfigTab:NewConfigSet` | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::new_config_set` |
| `ConfigTab:CopyConfigSet` | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::copy_config_set` |
| `ConfigTab:RenameConfigSet` | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::rename_config_set` |
| `ConfigTab:DeleteConfigSet` | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::delete_config_set` |
| `ConfigTab:UpdateCustomModsControls` | ported | `crates/pob-app/src/tabs/config/custom_mods.rs` `draw` (blocks drawn from `doc.config` each frame), `edit.rs` `edit_custom_mods` |
| `ConfigTab:SetActiveConfigSet` | ported | `crates/pob-build/src/config/mod.rs` `ConfigTab::set_active_config_set`, `crates/pob-app/src/tabs/config/edit.rs` `switch_set` |
| `behaviour: Ctrl+Z / Ctrl+Y undo/redo` | ported | `crates/pob-app/src/tabs/config/mod.rs` `ConfigTab::shortcuts`, `edit.rs` `ConfigUndo` |
| `behaviour: Ctrl+F focuses the search box` | ported | `crates/pob-app/src/tabs/config/mod.rs` `ConfigTab::toolbar` |
| `behaviour: search box clear (x) button` | ported | `crates/pob-app/src/tabs/config/mod.rs` via `crates/pob-app/src/widgets/edit.rs` `Edit::clearable` |
| `behaviour: PageUp/PageDown scroll the tab` | ported | `crates/pob-app/src/widgets/scroll.rs` `page_keys_to_wheel` (scrolls the tab while the pointer is over it) |
| `behaviour: numeric option +/- buttons and Up/Down/wheel increments` | ported | `crates/pob-app/src/tabs/config/widgets.rs` `number` via `crates/pob-app/src/widgets/edit.rs` `Edit::number` (steps from the placeholder) |
| `behaviour: list entry hover tooltips with stat comparison` | ported | `crates/pob-app/src/tabs/config/widgets.rs` `list` |

### src/Classes/ConfigSetListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/config/sets.rs` `ManagePopup`; name prompt in `crates/pob-app/src/tabs/set_name.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ConfigSetListControl:ConfigSetListControl` (Copy / Delete / Rename / New buttons and `enabled`) | ported | `crates/pob-app/src/tabs/config/sets.rs` `ManagePopup::buttons` |
| `ConfigSetListControl:CreateConfigSet` | ported | `crates/pob-app/src/tabs/config/sets.rs` `dialog_ui` (`NameAction::New`) |
| `ConfigSetListControl:CopyConfigSet` | ported | `crates/pob-app/src/tabs/config/sets.rs` `dialog_ui` (`NameAction::Copy`) |
| `ConfigSetListControl:RenameConfigSet` | ported | `crates/pob-app/src/tabs/config/sets.rs` `dialog_ui` (`NameAction::Rename`) |
| `ConfigSetListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/config/sets.rs` `ManagePopup::list` |
| `ConfigSetListControl:OnOrderChange` | ported | `crates/pob-app/src/tabs/config/sets.rs` `ManagePopup::list` (drag), `edit.rs` `move_set` |
| `ConfigSetListControl:OnSelClick` | ported | `crates/pob-app/src/tabs/config/sets.rs` `ManagePopup::list` (double-click activates) |
| `ConfigSetListControl:OnSelDelete` | ported | `crates/pob-app/src/tabs/config/sets.rs` `ManagePopup::buttons` / `dialog_ui` (button + confirmation) |
| `ConfigSetListControl:OnSelKeyDown` | ported | `crates/pob-app/src/tabs/config/sets.rs` `ManagePopup::list` (F2 renames) |
| `behaviour: Delete/Backspace key deletes the selected set` | ported | `crates/pob-app/src/tabs/config/sets.rs` via `crates/pob-app/src/widgets/list.rs` `ListKeys::delete` |
| `behaviour: Up/Down/Home/End move the selection` | ported | `crates/pob-app/src/tabs/config/sets.rs` via `crates/pob-app/src/widgets/list.rs` `List` |

### src/Classes/ConfigSetService.lua

Rust counterpart: `crates/pob-app/src/tabs/config/edit.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ConfigSetService:ConfigSetService` | not ported | Lua class plumbing; the service is free functions in `crates/pob-app/src/tabs/config/edit.rs` |
| `ConfigSetService:NewConfigSet` | ported | `crates/pob-app/src/tabs/config/edit.rs` `new_set` |
| `ConfigSetService:CopyConfigSet` | ported | `crates/pob-app/src/tabs/config/edit.rs` `copy_set` |
| `ConfigSetService:RenameConfigSet` | ported | `crates/pob-app/src/tabs/config/edit.rs` `rename_set` |
| `ConfigSetService:DeleteConfigSet` | ported | `crates/pob-app/src/tabs/config/edit.rs` `delete_set` |

### src/Modules/ConfigModBrowser.lua

Rust counterpart: `crates/pob-app/src/tabs/config/mod_browser.rs` `ModBrowser`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `fuzzyScore` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `fuzzy_score` |
| `getModTemplate` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `mod_template` |
| `addModLine` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `add_mod_line` |
| `addItemMod` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `item_lines`, `mod_lines` (`masterMods` / `veiledMods` / `beastCraft` sources are nil in PoE2 data) |
| `sortAlphabeticallyIgnoringValues` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `alphabetical` |
| `updateDisplayList` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `ModBrowser::update_display` |
| `M.OpenAddModPopup` (tree node lines, item mods, supported list) | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `ModBrowser::new`, `add_tree_lines` |
| `M.OpenAddModPopup: controls.listControl` (`GetRowValue`, `AddValueTooltip`, `OnSelClick` double-click adds) | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `ModBrowser::show` |
| `M.OpenAddModPopup: controls.search` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `ModBrowser::show` |
| `M.OpenAddModPopup: controls.search.controls.buttonClear` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` via `crates/pob-app/src/widgets/edit.rs` `Edit::clearable` (shown while hovered, as for other clearable boxes) |
| `M.OpenAddModPopup: controls.whatDoesItDo` ("?" help tooltip) | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `HELP` |
| `M.OpenAddModPopup: controls.save` (+ `enabled`) | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `ModBrowser::show`, `crates/pob-app/src/tabs/config/edit.rs` `append_line` |
| `M.OpenAddModPopup: controls.close` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `ModBrowser::show` |
| `behaviour: Enter adds, Escape cancels` | ported | `crates/pob-app/src/tabs/config/mod_browser.rs` `ModBrowser::show` |

## Calcs, Import/Export, Party and Notes tabs

### src/Classes/CalcsTab.lua

Rust counterpart: `crates/pob-app/src/tabs/calcs/` (`mod.rs` `CalcsTab`, `selectors.rs`, `controls.rs`, `layout.rs`, `view.rs`, `query.rs`); the MAIN pass and misc calculator live in `crates/pob-app/src/build/state.rs`, node power in `crates/pob-app/src/tabs/tree/power/`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `CalcsTab:CalcsTab` (input defaults `skill_number`, `misc_buffMode`, `colWidth`) | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::new`, `CalcsTab::ensure_input_defaults`; `layout.rs` `COL_WIDTH` |
| `controls.search` (EditControl "Search") | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `Tab::ui` (TextEdit with "Search" hint at 4,5 260x20) |
| `behaviour: search box clear button` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` via `crates/pob-app/src/widgets/edit.rs` `Edit::clearable` |
| `controls.mainSocketGroup.selFunc` | ported | `crates/pob-app/src/tabs/calcs/controls.rs` `control_ui` (`Control::MainSocketGroup`), `selectors.rs` `apply` (`Action::SocketGroup`) |
| `controls.mainSocketGroup.tooltipFunc` | ported | `crates/pob-app/src/tabs/calcs/controls.rs` `control_ui_with_tips` / `socket_group_tip` |
| `controls.mainSkill.selFunc` | ported | `crates/pob-app/src/tabs/calcs/selectors.rs` `apply` (`Action::MainSkill`, not undoable as in Lua) |
| `behaviour: Active Skill list labels (RefreshSkillSelectControls "Calcs")` | ported | `crates/pob-app/src/tabs/calcs/selectors.rs` `selectors` (`tabs::skills::main_skill_label`: "From <source>" in rarity colour) |
| `controls.statSet.selFunc` | ported | `crates/pob-app/src/tabs/calcs/selectors.rs` `apply` (`Action::StatSet`) |
| `controls.mainSkillPart.selFunc` | not ported | no PoE2 granted effect has `parts` (none in `src/Data/Skills`), so `RefreshSkillSelectControls` never shows it; `controls.rs` draws nothing for `Control::SkillPart` |
| `controls.mainSkillStageCount` changeFunc | ported | `crates/pob-app/src/tabs/calcs/controls.rs` `number_box`, `selectors.rs` `apply` (`Action::StageCount`) |
| `controls.mainSkillMineCount` changeFunc | ported | `crates/pob-app/src/tabs/calcs/controls.rs` `number_box`, `selectors.rs` `apply` (`Action::MineCount`) |
| `controls.showMinion` changeFunc + tooltip | ported | `crates/pob-app/src/tabs/calcs/controls.rs` `control_ui` (`Control::ShowMinion`), `selectors.rs` `apply` (`Action::ShowMinion`) |
| `controls.mainSkillMinion.selFunc` | ported | `crates/pob-app/src/tabs/calcs/selectors.rs` `apply` (`Action::Minion`, `renamed_spec`) |
| `controls.mainSkillMinionLibrary.onClick` | ported | `crates/pob-app/src/tabs/calcs/controls.rs` `control_ui` -> `build/spectre_library/mod.rs` `request_open(Library::Spectre)` |
| `controls.mainSkillBeastLibrary.onClick` | ported | `crates/pob-app/src/tabs/calcs/controls.rs` `control_ui` -> `request_open(Library::Beast)` |
| `controls.mainSkillMinionSkill.selFunc` | ported | `crates/pob-app/src/tabs/calcs/selectors.rs` `apply` (`Action::MinionSkill`) |
| `controls.mainSkillMinionSkillStatSet.selFunc` | ported | `crates/pob-app/src/tabs/calcs/selectors.rs` `apply` (`Action::MinionSkillStatSet`) |
| `controls.mode.selFunc` + mode tooltip | ported | `crates/pob-app/src/tabs/calcs/controls.rs` `control_ui` (`Control::Mode`), `selectors.rs` `BUFF_MODES`, `MODE_TOOLTIP` |
| SkillSelect section updateFunc (`RefreshSkillSelectControls`, showMinion state, mode `SelByValue`) | ported | `crates/pob-app/src/tabs/calcs/selectors.rs` `selectors` |
| CalcSections loop (`NewSection(unpack(section))`) | ported | `crates/pob-app/src/tabs/calcs/sections/mod.rs` `SECTIONS` |
| `controls.breakdown` / `controls.scrollBar` | ported | `crates/pob-app/src/tabs/calcs/breakdown/`; tab scroll via `egui::ScrollArea` in `mod.rs` `Tab::ui` |
| `CalcsTab:Load` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::new` (collapse state from `doc.calcs.sections`); inputs via `crates/pob-build/src/sections/misc.rs` `CalcsSection::load` |
| `CalcsTab:Save` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::save_collapsed`, `selectors.rs` `set_input`; `crates/pob-build/src/sections/misc.rs` `CalcsSection::save` |
| `CalcsTab:Draw: section arrangement (groups 1-3, columns, portrait fallback)` | ported | `crates/pob-app/src/tabs/calcs/layout.rs` `arrange` |
| `CalcsTab:Draw: scroll bar content size` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `Tab::ui` (ScrollArea sized to `arrange` content height) |
| `behaviour: Ctrl+Z / Ctrl+Y undo and redo` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::shortcuts` |
| `behaviour: Ctrl+F focuses search` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::shortcuts` (`focus_search`) |
| `behaviour: PageUp / PageDown scroll the tab` | ported | `crates/pob-app/src/widgets/scroll.rs` `page_keys_to_wheel` (scrolls the tab while the pointer is over it) |
| `behaviour: mouse wheel scroll` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `Tab::ui` (`egui::ScrollArea::vertical`) |
| `CalcsTab:Draw: unpinned breakdown cleared each frame, pinned breakdown selected` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::begin_frame`, `Tab::ui` |
| `CalcsTab:Draw: breakdown of an overlay cell not drawn in the tab` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `Tab::ui` (skips `show_popup` when the displayed section is an overlay) |
| `CalcsTab:NewSection` | ported | `crates/pob-app/src/tabs/calcs/sections/mod.rs` `SECTIONS`, `layout.rs` `section_width` |
| `CalcsTab:ClearDisplayStat` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::clear_display` |
| `CalcsTab:SetDisplayStat` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::set_display` |
| `CalcsTab:CheckFlag` | ported | `crates/pob-app/src/tabs/calcs/query.rs` `check_flag` |
| `CalcsTab:SearchMatch` | ported | `crates/pob-app/src/tabs/calcs/view.rs` `search_match` |
| `CalcsTab:BuildOutput` | ported | `crates/pob-app/src/build/state.rs` `BuildState::recalc_validating` (MAIN + weapon set reconcile), `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::refresh` (CALCS pass, breakdown rebuild), `CalcsTab::socket_group_label` |
| `CalcsTab:BuildPower` | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::update` (the path pass starts the frame after the first pass, only while the report is shown: `pathPowerWanted`) |
| `powerCacheKey` (local) | ported | `crates/pob-app/src/tabs/tree/power/builder.rs` `power_cache_key` |
| `CalcsTab:PowerBuilder` | ported | `crates/pob-app/src/tabs/tree/power/builder.rs` `PowerJob::new` / `with_calculator` / `step` / `calculator` (Full DPS roll-up only for Full DPS, `skipEHP` unless `requiresEHP`; whole-path calculations queued with `pathPowerPending`); tests `power/tests.rs` `node_power_matches_lua`, `power/spec_tests.rs` |
| `CalcsTab:PathPowerBuilder` | ported | `crates/pob-app/src/tabs/tree/power/builder.rs` `PowerJob::step_paths` |
| `CalcsTab:CalculatePowerStat` | ported | `crates/pob-app/src/tabs/tree/power/stats.rs` `calculate_power_stat` |
| `CalcsTab:CalculateCombinedOffDefStat` | ported | `crates/pob-app/src/tabs/tree/power/stats.rs` `combined_off_def` |
| `CalcsTab:GetMiscCalculator` | ported | `crates/pob-app/src/build/state.rs` `BuildState::compare_with` (lazy `MiscCalculator`) |
| `CalcsTab:CreateUndoState` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `CalcsTab::act` (clone of `calcs_input`) |
| `CalcsTab:RestoreUndoState` | ported | `crates/pob-app/src/tabs/calcs/selectors.rs` `restore_input` |

### src/Classes/CalcSectionControl.lua

Rust counterpart: `crates/pob-app/src/tabs/calcs/view.rs` (drawing), `layout.rs` (sizes), `overlay.rs` (pop-out panes), `format.rs` (`formatCalcStr`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `CalcSectionControl:CalcSectionControl` (subsection ids, default collapse, `hasControls`) | ported | `crates/pob-app/src/tabs/calcs/sections/mod.rs` `Section`, `sub_section_id`, `Section::has_controls`; `mod.rs` `CalcsTab::new` |
| `controls.toggle<i>.onClick` (+/- subsection toggle and its shown rule) | ported | `crates/pob-app/src/tabs/calcs/view.rs` `draw_content` (toggle rects), `mod.rs` `CalcsTab::toggle_collapsed` |
| `controls.popOut.onClick` (and shown rule) | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `Tab::ui` ("^" button) -> `overlay.rs` `Overlays::toggle` |
| `colData.control.shown` (controls hidden in collapsed/disabled rows) | ported | `crates/pob-app/src/tabs/calcs/view.rs` `draw_content` (controls only emitted for shown rows) |
| `CalcSectionControl:IsMouseOver` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `Tab::ui` (hit test of `Drawn::cells`) |
| `CalcSectionControl:UpdateSize` | ported | `crates/pob-app/src/tabs/calcs/layout.rs` `section_size` |
| `CalcSectionControl:UpdatePos` | ported | `crates/pob-app/src/tabs/calcs/view.rs` `draw_content` (cell and control rects), `controls.rs` `control_ui` (`x + 4`, centred) |
| `CalcSectionControl:FormatVal` | not ported | never called: only used by `FormatStr`, which nothing calls; the live path is `formatCalcVal` (`Modules/CalcFormat.lua`), ported as `crates/pob-app/src/tabs/calcs/format.rs` `format_calc_val` |
| `CalcSectionControl:FormatStr` | not ported | never called (grep of `src/`); superseded by `formatCalcStr`, ported as `crates/pob-app/src/tabs/calcs/format.rs` `format_calc_str` |
| `CalcSectionControl:Draw` | ported | `crates/pob-app/src/tabs/calcs/view.rs` `draw_section` |
| `CalcSectionControl:OnKeyDown` (click pins the cell breakdown) | ported | `crates/pob-app/src/tabs/calcs/mod.rs` (`mouse_button_pressed`: left, right or middle press pins the hovered cell) |
| `CalcSectionControl:OnKeyUp` | not ported | only forwards key-ups to child controls; egui widgets handle their own input |
| `CalcSectionControl:ToggleOverlay` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `Overlays::toggle` |
| `CalcSectionControl:RaiseOverlay` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `Overlays::raise` (+ `move_to_top`) |
| `CalcSectionControl:IsMouseInOverlay` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `CalcsTab::overlays_ui` (egui Area hit test) |
| `CalcSectionControl:GetOverlayHeight` | ported | `crates/pob-app/src/tabs/calcs/view.rs` `overlay_height` |
| `CalcSectionControl:HandleOverlayClick` (close, subsection toggle, pin cell, start drag, raise) | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `CalcsTab::overlays_ui` (`PaneEvent`) |
| `CalcSectionControl:HandleOverlayRelease` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `CalcsTab::overlays_ui` (`drag_stopped`) |
| `CalcSectionControl:DrawOverlay` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `CalcsTab::overlays_ui` (clamped position, header, close cross, content, breakdown) |
| `CalcSectionControl:SetOverlayDisplayStat` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `CalcsTab::overlays_ui` (`overlay_hover`, `set_display`) |
| `CalcSectionControl:DrawContent` | ported | `crates/pob-app/src/tabs/calcs/view.rs` `draw_content` |
| `behaviour: hovering a cell shows its breakdown` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `Tab::ui` (`hovered` -> `set_display(cell, false)`) |
| `behaviour: pinned cell outlined in green` | ported | `crates/pob-app/src/tabs/calcs/view.rs` `draw_content` (`SELECTED`) |
| `behaviour: search matches highlighted in subsection and row labels` | ported | `crates/pob-app/src/tabs/calcs/view.rs` `draw_content` (`HIGHLIGHT`) |
| `behaviour: overlay panes drawn over every tab` | ported | `crates/pob-app/src/build/mod.rs` (calls `calcs_tab.overlays_ui` after the active tab) |
| `behaviour: overlay pane dragged by its header` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `CalcsTab::overlays_ui` (`overlay_drag`) |

### src/Classes/CalcBreakdownControl.lua

Rust counterpart: `crates/pob-app/src/tabs/calcs/breakdown/` (`mod.rs` sections, `mods.rs` modifier tables, `view.rs` measuring and drawing); node viewer in `crates/pob-app/src/tabs/calcs/mod.rs` `node_viewer` over `tabs/tree/preview.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `CalcBreakdownControl:CalcBreakdownControl` (tooltip, node viewer, range guide images, scroll bar, colours) | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` (`PINNED`, `BORDER`, `guide_textures`, `NODE_VIEWER`) |
| `CalcBreakdownControl:IsMouseOver` | ported | `crates/pob-app/src/tabs/calcs/mod.rs` `Tab::ui` (`popup_rect` test) |
| `CalcBreakdownControl:GetActor` | ported | `crates/pob-app/src/tabs/calcs/query.rs` `shown_actor` (CALCS env, minion when "Show Minion Stats") |
| `behaviour: envName / forceActor / clearDisplayFunc (side bar breakdown host)` | ported | `crates/pob-app/src/tabs/calcs/breakdown/sidebar.rs` `sidebar_sections` (MAIN env, player or minion), shown by `crates/pob-app/src/build/sidebar/breakdown.rs` |
| `CalcBreakdownControl:SetBreakdownData` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mod.rs` `popup_sections`, `view.rs` `measure`; `mod.rs` `CalcsTab::build_popup` (empty -> clear) |
| `CalcBreakdownControl:AddBreakdownSection` (text, radius, rowList sort, reservations, damageTypes, slots/gearOnly, modList) | ported | `crates/pob-app/src/tabs/calcs/breakdown/mod.rs` `breakdown_sections`, `row_list_table`, `slots_table` |
| `CalcBreakdownControl:AddModSection` (tabulate, sort, source totals, source names, flags, tag notes) | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `mod_section`, `order`, `source_totals`, `display_row`, `source_name`, `flag_names`, `tag_notes` |
| `CalcBreakdownControl:FormatModName` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `format_mod_name` |
| `CalcBreakdownControl:FormatVarNameOrList` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `var_name_or_list` |
| `CalcBreakdownControl:FormatModBase` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `format_mod_base` |
| `CalcBreakdownControl:FormatModValue` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `format_mod_value` |
| `CalcBreakdownControl:DrawBreakdownTable` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` `draw_table`, `is_numeric` |
| `CalcBreakdownControl:DrawRadiusVisual` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` `draw_radius`, `world_to_screen` |
| `CalcBreakdownControl:Draw` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` `show` |
| `CalcBreakdownControl:OnKeyDown` (click outside unpins) | ported | `crates/pob-app/src/tabs/calcs/mod.rs` and `crates/pob-app/src/build/sidebar/breakdown.rs` (any mouse button pressed outside the pinned popup clears it) |
| `CalcBreakdownControl:OnKeyUp` (scroll keys) | ported | `crates/pob-app/src/widgets/scroll.rs` `page_keys_to_wheel` (read as wheel input by `crates/pob-app/src/tabs/calcs/breakdown/view.rs`) |
| `behaviour: hovered tooltip cell gets green lines and its tooltip ("Total from <source>:")` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` `draw_table`, `tip_ui` |
| `behaviour: Tree source name shows the node viewer (zoom 20, red ring)` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` `node_viewer`, `crates/pob-app/src/tabs/calcs/mod.rs` `node_viewer` |
| `behaviour: Item source / slot Name cells show the item tooltip` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `socket_slot`: a jewel mod's tooltip gets its tree socket (`Jewel <node>`, radius and socket info) from `sourceSlot` / `sourceSlotNum`. Test: `item_mods_carry_their_source_slot_like_lua` (oracle: type, sourceSlot, sourceSlotNum and socket of every item mod of a build with a socketed jewel) |
| `behaviour: pinned popup border colour` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` `show` (`PINNED` vs `BORDER`) |
| `behaviour: mouse wheel scrolls a tall popup` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` `show` (`smooth_scroll_delta`) |
| `behaviour: dragging the popup's scroll bar` | ported | `crates/pob-app/src/tabs/calcs/breakdown/view.rs` with `crates/pob-app/src/widgets/scroll.rs` `ScrollBar` |

### src/Classes/ImportTab.lua

Rust counterpart: `crates/pob-app/src/tabs/import/` (`mod.rs` build sharing, `code.rs` code box, `sites.rs` BuildSiteTools, `api.rs` PoE API, `character_ui.rs` + `character/` character import, `planner_ui.rs` + `planner/` build planner export); saved state in `crates/pob-build/src/sections/misc.rs` `ImportSection`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ImportTab:ImportTab` (`main.api` creation, initial mode/status) | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::new` (tokens from settings) |
| `controls.charImportStatusLabel` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::ui`, `Status::text` |
| `controls.logoutApiButton.onClick` (+ shown rule) | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::ui` (`store_tokens(None)`) |
| `controls.authenticateButton.onClick` (FetchAuthToken callback) | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::poll` (a successful login runs `download_character_list`) |
| `behaviour: "Logging in... (N)" countdown` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `Status::LoggingIn`, set by `authentication_ui` (repaints every second) |
| `behaviour: login opens the browser and copies the URL` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `start_login`, `api.rs` `login`, `Pkce` |
| `controls.accountNameHeader` / `controls.accountRealm` (PoE2 realm) | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::realm_ui` |
| `controls.accountNameGo.onClick` ("Start") | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `download_character_list` |
| `controls.charSelectLeague.selFunc` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::select_ui` -> `rebuild_list` |
| `controls.charSelect` (+ enabled rule) | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::select_ui` |
| `behaviour: character dropdown search and coloured class detail` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `character_entry` (searches name and class via `crates/pob-app/src/widgets/dropdown.rs`; detail keeps its class colour) |
| `controls.charImportTree.onClick` (confirm when nodes allocated) | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `select_ui`, `confirm_tree_ui` (tests `alloc_nodes.len() > 1`, i.e. counts the class start) |
| `controls.charImportTreeClearJewels` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `select_ui` (`ImportOptions::clear_jewels`) |
| `controls.charImportItems.onClick` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `select_ui` -> `download_character(ItemsAndSkills)` |
| `controls.charImportItemsClearSkills` / `ClearItems` / `IgnoreWeaponSwap` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `select_ui` (`ImportOptions`) |
| `controls.generateCode.onClick` | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui` (`doc.to_code()`) |
| `controls.enablePartyExportBuffs` changeFunc | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui` (`party_export_buffs`, `modified`) |
| `controls.generateCodeOut` (+ enabled rule) | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui` |
| `controls.generateCodeCopy.onClick` | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui` (`copy_text`, clears the box) |
| `getExportSitesFromImportList` (local) | ported | `crates/pob-app/src/tabs/import/sites.rs` `export_sites`, `BuildSite::can_export` |
| `controls.exportFrom.selFunc` | ported | `crates/pob-app/src/tabs/import/mod.rs` (`SettingsChange::LastExportWebsite`, restored by `initial_export_site`) |
| `controls.generateCodeByLink.onClick` ("Share") | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui`, `ImportTab::poll`; `sites.rs` `upload_build` |
| `controls.generateCodeByLink.enabled` / `controls.exportFrom.enabled` | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui` (`can_share`) |
| `importCodeHandle` (local) | ported | `crates/pob-app/src/tabs/import/code.rs` `classify`, `normalised_text` |
| `importCodeHandle: dev-mode Shift copies the decoded XML` | not ported | dev-only (`launch.devMode`) |
| `importSelectedBuild` (local: this build / new build / comparison) | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::import_selected_build`, `replace_build`, `popups`; comparison via `crates/pob-app/src/build/mod.rs` `import_compare` |
| `controls.importCodeIn` (+ enterFunc) | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui` (Enter -> `start_import`) |
| `behaviour: import code box clear button` | ported | `crates/pob-app/src/tabs/import/mod.rs` via `crates/pob-app/src/widgets/edit.rs` `Edit::clearable` |
| `behaviour: Ctrl+I focuses the import code box` | ported | `crates/pob-app/src/build/mod.rs` `BuildScreen::shortcuts` -> `crates/pob-app/src/tabs/import/mod.rs` `focus_code_box` |
| `controls.importCodeState` | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui` (`code_state.detail`) |
| `controls.importCodeMode` (+ enabled rule, forced to new build without a file) | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui` (`ImportMode`) |
| `controls.importCodeGo.onClick` (site download, JSON import, code import) | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::start_import`, `ImportTab::poll`; `sites.rs` `download_build`; `character_ui.rs` `import_pasted_character` (JSON in debug builds) |
| `controls.importCodeGo.label` / `.enabled` / `.enterFunc` | ported | `crates/pob-app/src/tabs/import/mod.rs` `ImportTab::sharing_ui`, `can_import` |
| `BuildSiteTools: Maxroll` | ported | `crates/pob-app/src/tabs/import/sites.rs` `SITES[0]` (import + export) |
| `BuildSiteTools: pob.codes` | ported | `crates/pob-app/src/tabs/import/sites.rs` `SITES[1]` (import + export) |
| `BuildSiteTools: pobb.in` | ported | `crates/pob-app/src/tabs/import/sites.rs` `SITES[2]` (import + export) |
| `BuildSiteTools: poe.ninja` | ported | `crates/pob-app/src/tabs/import/sites.rs` `SITES[3]` (import + export) |
| `BuildSiteTools: poe2db.tw` | ported | `crates/pob-app/src/tabs/import/sites.rs` `SITES[4]` (import + export) |
| `BuildSiteTools: Pastebin.com` | ported | `crates/pob-app/src/tabs/import/sites.rs` `SITES[5]` (import only) |
| `BuildSiteTools: PastebinP.com` | ported | `crates/pob-app/src/tabs/import/sites.rs` `SITES[6]` (import only) |
| `BuildSiteTools: Rentry.co` | ported | `crates/pob-app/src/tabs/import/sites.rs` `SITES[7]` (import only) |
| `updateBuildPlannerPath` (local) | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::update_path`, `planner/paths.rs` `build_path` |
| `controls.buildPlannerBuildName` changeFunc / `buildPlannerAuthorName` | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::ui` |
| `controls.buildPlannerSpec.selFunc` | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::set_pickers` |
| `controls.buildPlannerSkillSet.selFunc` / `buildPlannerItemSet.selFunc` | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::set_pickers` |
| `controls.buildPlannerUseGeneratedItemText` changeFunc + tooltip | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::ui` (`doc.import.use_generated_item_text`) |
| `controls.buildPlannerDescription` | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::ui` (multiline TextEdit) |
| `controls.poe2ExportPath` / `poe2ExportPathDisplay` / `poe2ExportShowPath` | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::ui`, `planner/paths.rs` `display_path` |
| `displayPath` (local) | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::shown_path` |
| `controls.poe2ExportOpenFolder.onClick` | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `open_folder` ("Couldn't open the folder" popup via `crates/pob-app/src/links.rs` `try_open_url`) |
| `controls.poe2ExportSave.onClick` (overwrite confirm, success/error popup) | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::export`, `popups`; `planner/mod.rs` `write_file` |
| `controls.poe2ExportSaveAll.onClick` (per-loadout files, overwrite confirm, summary) | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `start_export_all`, `export_all`; `planner/loadouts.rs` `loadouts`, `export_path`, `write_all` |
| `ImportTab:GetBuildPlannerMetadata` | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `PlannerExport::metadata` |
| `ImportTab:RefreshBuildPlannerSets` | ported | `crates/pob-app/src/tabs/import/planner_ui.rs` `refresh_sets` (on open and when `set_titles` changes; pickers default to the first set) |
| `ImportTab:RefreshAuthStatus` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `refresh_auth_status` (expired tokens are refreshed or validated before showing Authenticated) |
| `ImportTab:SaveApiSettings` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::store_tokens` (`SettingsChange::ApiTokens`) |
| `ImportTab:Load` | ported | `crates/pob-build/src/sections/misc.rs` `ImportSection::load`; `crates/pob-engine/src/lib.rs` (`party_export_buffs` from `export_party`) |
| `ImportTab:Save` | ported | `crates/pob-build/src/sections/misc.rs` `ImportSection::save` (import link < 100 chars) |
| `ImportTab:Draw` | not ported | SimpleGraphic host API replaced by egui (`ImportTab` `Tab::ui`) |
| `ImportTab:DownloadCharacterList` (error codes, league list, last league) | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `download_character_list`, `finish_character_list`, `api_error`; `character/list.rs` `characters`, `leagues`, `select_league` |
| `FindMatchingStandardLeague` (global defined in DownloadCharacterList) | ported | `crates/pob-app/src/tabs/import/character/list.rs` `matching_standard_league` |
| `ImportTab:BuildCharacterList` | ported | `crates/pob-app/src/tabs/import/character/list.rs` `character_list`, `entry`, `class_color`, `sha1_hex` |
| `ImportTab:DownloadCharacter` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `download_character`, `finish_character`; `api.rs` `character` |
| `ImportTab:DownloadPassiveTree` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `download_character(&[Target::PassiveTree])` |
| `ImportTab:DownloadItems` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `download_character(&[Target::ItemsAndSkills])` |
| `ImportTab:ImportQuestRewardConfig` (statKey, disambiguation, splitLine, matchQuest) | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `import_quest_rewards`, `stat_key`, `resolve_ambiguous`, `take_quest` |
| `ImportTab:ImportPassiveTreeAndJewels` | ported | `crates/pob-app/src/tabs/import/character/mod.rs` `import_passive_tree_and_jewels`; the "(character, class, league)" title subtext is `crates/pob-app/src/tabs/import/title.rs` `set` / `subtext` |
| `behaviour: character import is undoable (spec/items/skills AddUndoState)` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` records the Items and Skills tabs' states as `OutsideUndo` (`crates/pob-app/src/tabs/outside_undo.rs`), which `crates/pob-app/src/build/mod.rs` hands to both tabs' undo stacks; `skills_replaced` drops the stale displayed group. Test: `crates/pob-app/src/tabs/import/character/tests.rs` `character_import_is_undoable_in_the_items_and_skills_tabs` |
| `getSocketGroupReimportKey` (local) | ported | `crates/pob-app/src/tabs/import/character/skills.rs` `reimport_key` |
| `snapshotSocketGroupReimportState` (local) | ported | `crates/pob-app/src/tabs/import/character/skills.rs` `PriorSkills::take` |
| `applyGemReimportState` (local) | ported | `crates/pob-app/src/tabs/import/character/skills.rs` `apply_gem_state` |
| `applySocketGroupReimportState` (local) | ported | `crates/pob-app/src/tabs/import/character/skills.rs` `apply_group_state` |
| `ImportTab:ImportItemsAndSkills` (clear items/runes/skills, skill order, preserved state, main group) | ported | `crates/pob-app/src/tabs/import/character/mod.rs` `import_items_and_skills`; `character/skills.rs` `PriorSkills::restore`, `import_skill_groups` |
| `funcGetGemInstance` (closure: gem id, Mace Strike/Spear Stab, spectres, companions, level/quality) | ported | `crates/pob-app/src/tabs/import/character/skills.rs` `gem_instance`, `mace_strike_gem`, `spear_stab_gem`, `select_minion`, `apply_level_and_quality` |
| `ImportTab:ImportItem` | ported | `crates/pob-app/src/tabs/import/character/items.rs` `ItemImporter::import_item`, `new_item`, `apply_property`, `set_requirements`, `add_mod_lines`; `doc_items.rs` `DocItems::add_or_replace`, `equip` |
| `ImportTab:ImportSocketedItems` | ported | `crates/pob-app/src/tabs/import/character/items.rs` `ItemImporter::import_socketed_items` |
| `ImportTab:GuessMainSocketGroup` | ported | `crates/pob-app/src/tabs/import/character/skills.rs` `guess_main_socket_group` |
| `HexToChar` | ported | folded into `crates/pob-app/src/tabs/import/sites.rs` `url_decode` |
| `UrlDecode` | ported | `crates/pob-app/src/tabs/import/sites.rs` `url_decode` |

### src/Classes/PartyTab.lua

Rust counterpart: `crates/pob-app/src/tabs/party/` (`mod.rs` UI, `import.rs` finishImport/clearInputText); parsing and export in `crates/pob-engine/src/party/` (`parse.rs`, `export.rs`, `mod.rs`); boxes saved by `crates/pob-build/src/sections/misc.rs` `PartySection`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `PartyTab:PartyTab` (actor, enemyModList, buffExports, lastContent) | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::new`; state in `doc.party` and `pob_engine::party::install` |
| `theme.lineCounter` / `theme.bufferHeightLeft` (layout helpers) | not ported | SimpleGraphic layout math replaced by egui layout |
| `controls.notesDesc` (wrapped description) / `controls.importCodeHeader` | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::controls` (`DESCRIPTION`) |
| `clearInputText` (local) | ported | `crates/pob-app/src/tabs/party/import.rs` `clear`, `boxes_for` |
| `importCodeHandle` (local) | ported | `crates/pob-app/src/tabs/import/code.rs` `classify(_, false)` |
| `importCodeHandle: dev-mode Shift copies the decoded XML` | not ported | dev-only (`launch.devMode`) |
| `finishImport` (local: append/replace, curse/link keep, ExportedBuffs per destination) | ported | `crates/pob-app/src/tabs/party/import.rs` `merge`; `mod.rs` `PartyTab::finish_import`, `exported_buffs` |
| `controls.importCodeIn` (+ enterFunc) | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::controls` (Enter -> `start_import`) |
| `controls.importCodeState` | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::controls` |
| `controls.importCodeDestination` + tooltip | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::controls` (`PARTY_DESTINATIONS`) |
| `controls.importCodeGo.onClick` (site download then import) / `.enabled` / `.enterFunc` | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::start_import`, `poll_download`, `can_import` |
| `controls.appendNotReplace` + tooltip | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::controls` (`doc.party.append`) |
| `controls.clear.onClick` + tooltip | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::controls` (`import::clear`, `rebuild_all`) |
| `controls.ShowAdvanceTools` + tooltip | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::controls` (`doc.party.show_advanced_tools`) |
| `controls.removeEffects.onClick` ("Disable Party Effects") + tooltip | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::controls` (`party::install` with empty effects) |
| `controls.rebuild.onClick` ("Rebuild All") + tooltip | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::rebuild_all` (`party::parse_all`, `install`) |
| `controls.editAuras` / `editWarcries` / `editLinks` / `editPartyMemberStats` / `enemyCond` / `enemyMods` / `editCurses` (advanced boxes) | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::boxes` (`LEFT_BOXES`, `RIGHT_BOXES`, multiline TextEdit) |
| `controls.simpleAuras` / `simpleWarcries` / `simpleLinks` / `simpleEnemyCond` / `simpleEnemyMods` / `simpleCurses` (summaries) | ported | `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::boxes` (`Summaries`, `SIMPLE_ENEMY_CONDITIONS`) |
| `behaviour: party text boxes grow when focused` | ported | `crates/pob-app/src/tabs/party/mod.rs` `boxes` (the focused box, else Auras/Curses, takes the free height) |
| `behaviour: Ctrl +/- / Ctrl+scroll zoom in party text boxes` | ported | `crates/pob-app/src/widgets/zoom.rs` `Zoom` (one per party box) |
| `behaviour: Ctrl+Z / Ctrl+Y undo in the focused box` | ported | egui `TextEdit` built-in undo/redo in `crates/pob-app/src/tabs/party/mod.rs` `PartyTab::boxes` |
| `PartyTab:Load` | ported | `crates/pob-build/src/sections/misc.rs` `PartySection::load`; `crates/pob-engine/src/party/mod.rs` `install_from_doc` |
| `PartyTab:Save` | ported | `crates/pob-build/src/sections/misc.rs` `PartySection::save`; `ExportedBuffs` from `crates/pob-app/src/build/state.rs` `exported_party_buffs` |
| `PartyTab:Draw` (modFlag from lastContent) | ported | `crates/pob-app/src/tabs/party/mod.rs` `Tab::ui` (`build.unsaved` on edit) |
| `PartyTab:ParseBuffs: EnemyConditions` | ported | `crates/pob-engine/src/party/parse.rs` `parse_enemy_conditions` |
| `PartyTab:ParseBuffs: EnemyMods (+ label)` | ported | `crates/pob-engine/src/party/parse.rs` `parse_enemy_mods` |
| `PartyTab:ParseBuffs: PartyMemberStats` | ported | `crates/pob-engine/src/party/parse.rs` `parse_member_stats` |
| `PartyTab:ParseBuffs: Aura / Curse / Warcry / Link lists` | ported | `crates/pob-engine/src/party/parse.rs` `parse_buff_list`, `rename_source`, `parse_formatted_source_mod` |
| `PartyTab:ParseBuffs: summary labels` | ported | `crates/pob-engine/src/party/parse.rs` `buff_label` |
| `PartyTab:setBuffExports` | ported | `crates/pob-calc/src/perform/exports.rs` `finish` |
| `PartyTab:exportBuffs` | ported | `crates/pob-engine/src/party/export.rs` `exported_buffs` |

### src/Classes/NotesTab.lua

Rust counterpart: `crates/pob-app/src/tabs/notes/` (`mod.rs` UI and zoom, `codes.rs` SetColor and colour rendering); notes saved by `crates/pob-build/src/sections/misc.rs` `load_notes` / `save_notes`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `NotesTab:NotesTab` (description label) | ported | `crates/pob-app/src/tabs/notes/mod.rs` `NotesTab::new`, `DESCRIPTION` |
| `controls.normal` / `magic` / `rare` / `unique` / `fire` / `cold` / `lightning` / `chaos` / `strength` / `dexterity` / `intelligence` / `default` .onClick | ported | `crates/pob-app/src/tabs/notes/mod.rs` `NotesTab::buttons` (`BUTTON_ROWS`) -> `set_color` |
| `controls.edit` (multiline, filter, zoomable) | ported | `crates/pob-app/src/tabs/notes/mod.rs` `Tab::ui` (TextEdit with `codes::layout`) |
| `behaviour: Ctrl +/- / Ctrl+scroll zoom, Ctrl+0 reset` | ported | `crates/pob-app/src/tabs/notes/mod.rs` `NotesTab::zoom` |
| `behaviour: edit box focused when the tab is created` | ported | `crates/pob-app/src/tabs/notes/mod.rs` (`focus_pending`) |
| `controls.edit.disableRightClickPaste` | not ported | egui text boxes have no right-click paste to disable |
| `controls.toggleColorCodes.onClick` | ported | `crates/pob-app/src/tabs/notes/mod.rs` `Tab::ui` (`show_codes`) |
| `NotesTab:SetShowColorCodes` | ported | `crates/pob-app/src/tabs/notes/codes.rs` `layout` (codes shown grey instead of rewriting the buffer to `^_`) |
| `NotesTab:SetColor` | ported | `crates/pob-app/src/tabs/notes/mod.rs` `NotesTab::set_color`, `codes.rs` `apply_color` |
| `NotesTab:Load` | ported | `crates/pob-build/src/sections/misc.rs` `load_notes` |
| `NotesTab:Save` | ported | `crates/pob-build/src/sections/misc.rs` `save_notes` (buffer always holds real codes) |
| `NotesTab:Draw: Ctrl+Z / Ctrl+Y undo and redo` | ported | egui `TextEdit` built-in undo/redo |
| `NotesTab:Draw: modFlag from lastContent` | ported | `crates/pob-app/src/tabs/notes/mod.rs` `Tab::ui` (`build.unsaved` on change) |

### src/Classes/ExtBuildListControl.lua

Rust counterpart: none. The control is dead code in PoE2: `BuildList.lua` only creates it behind `if false` (public builds disabled), `buildMode:OpenSimilarPopup` is never called, and its `Draw` returns at `if true then return end`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ExtBuildListControl:ExtBuildListControl` | not ported | dead code in PoE2 (never constructed: `getPublicBuilds` behind `if false`, `OpenSimilarPopup` never called) |
| `ExtBuildListControl:Init` (provider dropdown, list tabs, scroll bar, "See All") | not ported | dead code in PoE2 (see above) |
| `controls.sort.selFunc` | not ported | dead code in PoE2 (see above) |
| list title button `onClick` | not ported | dead code in PoE2 (see above) |
| `controls.all.onClick` ("See All") | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:SetImportCode` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:IsMouseOver` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:OnKeyDown` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:OnKeyUp` (scroll keys) | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:importBuild` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:GetAscendancyImageHandle` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:splitStringByWidth` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:DrawImage` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:DrawString` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListControl:Draw` | not ported | dead code in PoE2 (returns at `if true then return end`) |
| `importButton.onClick` / `previewButton.onClick` | not ported | dead code in PoE2 (created only inside the unreachable part of `Draw`) |

### src/Classes/ExtBuildListProvider.lua

Rust counterpart: none; abstract base of the unused `PoBArchivesProvider` (see `ExtBuildListControl.lua`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ExtBuildListProvider:ExtBuildListProvider` | not ported | dead code in PoE2 (only used by `ExtBuildListControl`, which is never created) |
| `ExtBuildListProvider:GetPageUrl` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListProvider:Activate` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListProvider:SetActiveList` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListProvider:GetActiveList` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListProvider:GetListTitles` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListProvider:GetActivePageUrl` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListProvider:GetBuilds` | not ported | dead code in PoE2 (see above) |
| `ExtBuildListProvider:SetImportCode` | not ported | dead code in PoE2 (see above) |

### src/Classes/PoBArchivesProvider.lua

Rust counterpart: none; only instantiated by `BuildList.lua` `getPublicBuilds` (behind `if false`) and `Build.lua` `OpenSimilarPopup` (never called).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `PoBArchivesProvider:PoBArchivesProvider` | not ported | dead code in PoE2 (never instantiated on a reachable path) |
| `PoBArchivesProvider:GetApiUrl` | not ported | dead code in PoE2 (see above) |
| `PoBArchivesProvider:GetPageUrl` | not ported | dead code in PoE2 (see above) |
| `PoBArchivesProvider:GetRecommendations` | not ported | dead code in PoE2 (see above) |
| `PoBArchivesProvider:ParseBuilds` | not ported | dead code in PoE2 (see above) |
| `PoBArchivesProvider:GetBuilds` | not ported | dead code in PoE2 (see above) |

## Tree and Compare tabs

### src/Classes/TreeTab.lua

Rust counterpart: `crates/pob-app/src/tabs/tree/` (`mod.rs` `TreeTab`, `popups.rs` bottom bar and dialogs, `convert.rs`, `import_link.rs`, `compare_spec.rs`, `power/`). Verified: the timeless jewel search is only reachable from the commented-out "Find Timeless Jewel" button (TreeTab.lua:192-195), `OpenMasteryPopup` has no caller in `src/` and no PoE2 `tree.json` has `masteryEffects`, and the PoE2 TreeTab has no anoint view.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `findToastIndex` (local) | not ported | the power-report toast is replaced by an inline "Building Power Report... (N%)" label in `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::controls` |
| `TreeTab:TreeTab` (constructor) | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::new` / `TreeTab::ui` |
| `controls.specSelect` (onChange: switch tree / "Manage trees... (ctrl-m)") | ported | `crates/pob-app/src/tabs/tree/popups.rs` `spec_select` |
| `controls.specSelect.tooltipFunc` | ported | `crates/pob-app/src/tabs/tree/spec_tooltip.rs` `spec_tooltip` (class, ascendancy, points used, jewel sockets; for another tree the stat differences of switching to it, the gold respec cost and refunded passive/ascendancy node counts; game version), shown over dropdown rows and the closed box from `crates/pob-app/src/tabs/tree/popups.rs` `spec_select` |
| `controls.compareCheck` (onChange) | ported | `crates/pob-app/src/tabs/tree/compare_spec.rs` `SpecCompare::controls` |
| `controls.compareSelect` (onChange) | ported | `crates/pob-app/src/tabs/tree/compare_spec.rs` (list ends with "Manage trees... (ctrl-m)", handled in `crates/pob-app/src/tabs/tree/mod.rs`) |
| `controls.reset` (onClick, Reset Tree confirmation popup) | ported | `crates/pob-app/src/tabs/tree/popups.rs` `confirm_reset` |
| `controls.versionSelect` (onChange) | ported | `crates/pob-app/src/tabs/tree/convert.rs` `version_select` |
| `controls.treeSearch` (onChange, tooltip, clear button) | ported | `crates/pob-app/src/tabs/tree/popups.rs` `bottom_bar` (Escape clears instead of the clear button) |
| `controls.findTimelessJewel` | not ported | commented out in Lua (TreeTab.lua:193-195) |
| `controls.treeHeatMap` (onChange + tooltipText) | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::controls` |
| `controls.nodePowerMaxDepthSelect` (onChange + tooltip, defaults to 5) | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::controls` / `max_depth` / `deeper` (`DEFAULT_DEPTH`) |
| `controls.nodePowerMaxDepthCustom` (onChange) | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::controls` (digits-only custom depth) |
| `controls.treeHeatMapStatSelect` (onChange) | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::controls` |
| `controls.powerReport` (Show/Hide Power Report) | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::controls` |
| `controls.powerReportList` (nodeSelectCallback: jump to node) | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::report_ui` + `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::focus_node` |
| `build.powerBuilderProgressCallback` | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::controls` (progress label instead of a toast: "Building Power Report... (n%)", then "Building Report Paths... (n%)") |
| `build.powerBuilderCallback` | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::update` (builds the report when the first pass and again when the path pass finishes) |
| `controls.specConvertText` (+ shown) | ported | `crates/pob-app/src/tabs/tree/convert.rs` `shows_banner` / `banner` |
| `getLatestTreeVersion` (local) | ported | `crates/pob-app/src/tabs/tree/convert.rs` `banner` (uses `LATEST_TREE_VERSION`; PoE2 has no ruthless suffix) |
| `buildConvertButtonLabel` (local) | ported | `crates/pob-app/src/tabs/tree/convert.rs` `banner` |
| `buildConvertAllButtonLabel` (local) | ported | `crates/pob-app/src/tabs/tree/convert.rs` `banner` |
| `controls.specConvert` (onClick) | ported | `crates/pob-app/src/tabs/tree/convert.rs` `banner` -> `convert_or_report` |
| `controls.specConvertAll` (onClick) | ported | `crates/pob-app/src/tabs/tree/convert.rs` `banner` -> `Popup::ConvertAll` |
| `TreeTab:Draw` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::ui` (fixed two-row bottom bar instead of the width-dependent anchor layout; `pathPowerWanted` is `PowerPanel::show_report`) |
| `TreeTab:GetSpecList` | ported | `crates/pob-app/src/tabs/tree/popups.rs` `spec_title` |
| `TreeTab:Load` | ported | `crates/pob-build/src/sections/tree.rs` `TreeSection` + `crates/pob-engine/src/tree.rs` `load_saved_spec` (an unknown tree version fails the load with an error rather than the "Unknown Passive Tree Version" popup) |
| `TreeTab:PostLoad` | ported | `crates/pob-tree/src/spec/cluster.rs` (`PassiveSpec:PostLoad`) |
| `TreeTab:Save` | ported | `crates/pob-build/src/sections/tree.rs` `TreeSection` + `crates/pob-app/src/build/state.rs` `sync_spec_to_doc` |
| `TreeTab:SetActiveSpec` | ported | `crates/pob-app/src/build/state.rs` `BuildState::switch_spec` (reload from the document re-sockets the spec's jewels) |
| `TreeTab:SetCompareSpec` | ported | `crates/pob-app/src/tabs/tree/compare_spec.rs` `SpecCompare::spec` |
| `TreeTab:ConvertToVersion` | ported | `crates/pob-app/src/tabs/tree/convert.rs` `convert_to_version` / `convert_or_report` |
| `TreeTab:ConvertAllToVersion` | ported | `crates/pob-app/src/tabs/tree/convert.rs` `convert_all` |
| `TreeTab:OpenSpecManagePopup` | ported | `crates/pob-app/src/tabs/tree/popups.rs` `manage_specs` (list behaviours: see PassiveSpecListControl.lua) |
| `TreeTab:CopyTree` | ported | `crates/pob-app/src/build/loadouts/manage.rs` `copy_tree` |
| `TreeTab:OpenVersionConvertPopup` | ported | `crates/pob-app/src/tabs/tree/convert.rs` `convert_popup` |
| `TreeTab:OpenVersionConvertAllPopup` | ported | `crates/pob-app/src/tabs/tree/convert.rs` `convert_all_popup` |
| `TreeTab:OpenImportPopup` | not ported | poeurl.com no longer answers (DNS resolves, HTTP and HTTPS connections time out), so PoE URL links stay rejected; other link kinds are ported in `crates/pob-app/src/tabs/tree/import_link.rs` `import_tree` / `popups.rs` `import` |
| `decodePoePlannerTreeLink` (local) | ported | `crates/pob-app/src/tabs/tree/import_link.rs` `decode_poeplanner` |
| `decodeTreeLink` (local) | ported | `crates/pob-app/src/tabs/tree/import_link.rs` `decode_official` |
| `validateTreeVersion` (local) | ported | `crates/pob-app/src/tabs/tree/import_link.rs` `validate_tree_version` |
| `TreeTab:OpenExportPopup` | not ported | the "Shrink with PoEURL" button needs poeurl.com, which no longer answers (DNS resolves, HTTP and HTTPS connections time out); link display and Copy are ported in `crates/pob-app/src/tabs/tree/popups.rs` `export` |
| `TreeTab:ModifyAttributePopup` | ported | `crates/pob-app/src/tabs/tree/popups.rs` `attribute` (attribute dropdown, Allocate/Cancel, Enter/Escape; allocates with the `allocMode` of the click) and `attribute_hotkey_hint` (`controls.hotkeyTooltip`) |
| `TreeTab:SaveMasteryPopup` | not ported | only called from PassiveMasteryControl, which only OpenMasteryPopup creates; PoE2 trees have no masteries |
| `TreeTab:OpenMasteryPopup` | not ported | never called in `src/`; no PoE2 tree.json has `masteryEffects` |
| `TreeTab:SetPowerCalc` | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::update` (stat/depth change restarts the job) |
| `TreeTab:IsPowerReportNode` | ported | `crates/pob-app/src/tabs/tree/power/report.rs` `is_power_report_node` |
| `TreeTab:BuildPowerReportList` | ported | `crates/pob-app/src/tabs/tree/power/report.rs` `build_report` ("..." per point while `pathPowerPending`) |
| `TreeTab:FindTimelessJewel` | not ported | only caller is the commented-out "Find Timeless Jewel" button (TreeTab.lua:193-195) |
| `buildMods` (local in FindTimelessJewel) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `getNodeWeights` (local in FindTimelessJewel) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `parseSearchList` (local in FindTimelessJewel) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `updateSearchList` (local in FindTimelessJewel) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `setAllocatedNodes` (local in FindTimelessJewel) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `clearProtected` (local in FindTimelessJewel) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.socketFilter.tooltipFunc` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.protectAllocatedButtonAdd.tooltipFunc` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.socketFilterAdditionalDistance.tooltipFunc` / `.tooltip.Draw` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.nodeSlider.tooltipFunc` / `.tooltip.Draw` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.nodeSlider2.tooltipFunc` / `.tooltip.Draw` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.nodeSlider3.tooltipFunc` / `.tooltip.Draw` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `updateSliders` (local in FindTimelessJewel) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.nodeSelect.tooltipFunc` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `generateFallbackWeights` (local in FindTimelessJewel) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `setupFallbackWeights` (local in FindTimelessJewel) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `replaceHelperFunc` (local in setupFallbackWeights) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.fallbackWeightsButton.tooltipFunc` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.searchListButton.tooltipFunc` / `.locked` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.searchListFallbackButton.tooltipFunc` / `.locked` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `controls.searchTradeButton.tooltipFunc` | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `formatSearchValue` (local in searchButton onClick) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| FindTimelessJewel controls (devotionSelect1/2, jewelSelect, conquerorSelect, socketSelect, socketFilter, protectAllocated*, socketFilterAdditionalDistance, nodeSlider1-3, nodeSelect, fallbackWeightsList/Button, searchList/searchListFallback, searchTradeLeagueSelect, searchTradeButton, searchButton, resetButton, closeButton callbacks) | not ported | dead code: inside FindTimelessJewel (commented-out entry point) |
| `behaviour: Ctrl+Z / Ctrl+Y undo/redo` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::shortcuts`; each tree keeps its own history across switches: `crates/pob-app/src/tabs/tree/history.rs` `ParkedHistories` parked and restored by `crates/pob-app/src/build/state.rs` `BuildState::select_spec` / `park_history`; test `crates/pob-app/src/tabs/tree/spec_tests.rs` `switching_trees_keeps_each_trees_allocations_and_undo` |
| `behaviour: Up/Down arrow switches to previous/next tree` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::step_spec` (not while a popup or dropdown is open) |
| `behaviour: Ctrl+F focuses tree search` | ported | `crates/pob-app/src/tabs/tree/popups.rs` `bottom_bar` |
| `behaviour: Ctrl+M opens Manage trees` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::shortcuts` |
| `behaviour: editing the tree search marks the build unsaved (searchFlag)` | ported | `crates/pob-app/src/tabs/tree/popups.rs` `bottom_bar` search box (unsaved while the text differs from the saved `TreeView` search) |
| `behaviour: popup Enter/Escape keys` | ported | `crates/pob-app/src/tabs/tree/popups.rs` and `crates/pob-app/src/tabs/tree/convert.rs` via `crates/pob-app/src/widgets/popup.rs` `enter` / `escape` |

### src/Classes/PassiveTreeView.lua

Rust counterpart: `crates/pob-app/src/tabs/tree/view.rs` (`TreeView`: input, hover, clicks), `paint.rs` + `paint/jewels.rs` (drawing), `tooltip.rs` + `node_mods.rs` (node tooltip), `overlay.rs` (compare colours, heat map), `search.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `PassiveTreeView:PassiveTreeView` (constructor) | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::default` |
| `PassiveTreeView:Load` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::new` (from `doc.tree_view`) |
| `PassiveTreeView:Save` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::store_view` |
| `PassiveTreeView:GetCompareJewel` | ported | `crates/pob-app/src/tabs/tree/overlay.rs` `CompareSpec::new` (`jewel_items`) |
| `PassiveTreeView:GetJewelSocketOverlay` | not ported | never called in `src/` |
| `compareJewelsEqual` (local) | ported | `crates/pob-app/src/tabs/tree/overlay.rs` `compare_node_color` (raw jewel text comparison) |
| `PassiveTreeView:GetCompareNodeColor` | ported | `crates/pob-app/src/tabs/tree/overlay.rs` `compare_node_color` |
| `PassiveTreeView:Draw` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::show` + `crates/pob-app/src/tabs/tree/paint.rs` `paint` / `paint_tree` |
| `treeToScreen` / `screenToTree` (locals in Draw) | ported | `crates/pob-app/src/tabs/tree/view.rs` `Transform::to_screen` / `to_tree` |
| `processAttributeHotkeys` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/view.rs` `attribute_hotkey` + `left_click` / `right_click` |
| `shouldBlockGlobalNodeAllocation` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/view.rs` `blocks_global_alloc` |
| `shouldBlockGlobalNodeDeallocation` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/view.rs` `blocks_global_dealloc` |
| `allocateClickedAscendancy` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/view.rs` `change_class_and_ascendancy` |
| `renderGroup` (local in Draw) | not ported | draws group backgrounds only; no group in any PoE2 `src/TreeData/*/tree.json` has a `background` |
| `nodeIsHoverPathEndpoint` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter::is_path_endpoint` |
| `nodeWillChangeAllocMode` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter::will_change_alloc_mode` |
| `nodeWillAllocateWithAllocMode` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter::will_allocate_with_alloc_mode` |
| `getState` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter::connector_state` |
| `renderConnector` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter::connectors` / `connector_color` |
| `prepSearch` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/search.rs` `prep_search` |
| `drawJewelRadius` (local in Draw) | ported | `crates/pob-app/src/tabs/tree/paint/jewels.rs` `Painter::jewel_radius` / `jewel_rings` |
| `PassiveTreeView:DrawAsset` | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter::asset` / `sprite_quad` |
| `PassiveTreeView:DrawImageRotated` | ported | `crates/pob-app/src/tabs/tree/paint/jewels.rs` `Painter::rotating` (honours `showAnimations`) |
| `rotate` (local) | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter::rotated_tree_quad` |
| `PassiveTreeView:DrawQuadAndRotate` | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter::rotated_tree_quad` |
| `PassiveTreeView:Zoom` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::zoom_by` |
| `PassiveTreeView:Focus` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::focus` |
| `PassiveTreeView:DoesNodeMatchSearchParams` | ported | `crates/pob-app/src/tabs/tree/search.rs` `node_matches` (the devMode node id match is dev-only) |
| `search` (local in DoesNodeMatchSearchParams) | ported | `crates/pob-app/src/tabs/tree/search.rs` `search` / `match_or_pattern` |
| `PassiveTreeView:AddNodeName` | ported | `crates/pob-app/src/tabs/tree/tooltip.rs` `add_node_name` / `header_kind` / `node_doc` (node-type header art, recipe), drawn by `crates/pob-app/src/widgets/tooltip/draw.rs` `show_at` |
| `PassiveTreeView:AddNodeTooltip` | ported | `crates/pob-app/src/tabs/tree/tooltip.rs` `node_tooltip` (note through `planner_note_lines` with the "Shift + Right-Click to add a build note" tip) |
| `addCompareJewelSection` (local in AddNodeTooltip) | ported | `crates/pob-app/src/tabs/tree/tooltip.rs` `node_tooltip` ("Compared build:" jewel section, or the compared jewel for sockets empty/unallocated here) with `crates/pob-app/src/tabs/tree/view.rs` `compare_jewel_id`; the Compare tab passes its build through `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::show_primary_compared` |
| `addModInfoToTooltip` (local in AddNodeTooltip) | ported | `crates/pob-app/src/tabs/tree/node_mods.rs` `node_mod_lines` / `scaled_line` + `tooltip.rs` `node_tooltip` |
| `mergeStats` (local in AddNodeTooltip) | ported | `crates/pob-app/src/tabs/tree/node_mods.rs` `merge_stats` |
| `processTimeLostModsAndGetLocalEffect` (local in AddNodeTooltip) | ported | `crates/pob-app/src/tabs/tree/node_mods.rs` `merge_time_lost_lines` |
| `isNodeInARadius` (local in AddNodeTooltip) | ported | `crates/pob-app/src/tabs/tree/node_mods.rs` `in_jewel_radius` / `radius_probes` |
| `PassiveTreeView:IsConnectedToWeaponSetNodes` | ported | `crates/pob-app/src/tabs/tree/view.rs` `is_connected_to_weapon_set_nodes` |
| `PassiveTreeView:AddGlobalNodeWarningsToTooltip` | ported | `crates/pob-app/src/tabs/tree/tooltip.rs` `add_global_node_warnings` |
| `PassiveTreeView:DrawAllocMode` | ported | `crates/pob-app/src/tabs/tree/paint.rs` `alloc_mode_bar` |
| `PassiveTreeView:checkUnlockConstraints` | ported | `crates/pob-app/src/tabs/tree/view.rs` `unlocked` + `paint.rs` (Unseen Path hover preview) |
| `behaviour: left-drag pans the tree` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::handle_input` |
| `behaviour: mouse wheel zoom (Shift = x3) around the cursor` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::handle_input` / `zoom_by` |
| `behaviour: PageUp/PageDown zoom (Shift = x3)` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::handle_input` |
| `behaviour: Ctrl+left/right click zooms in/out` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::handle_click` |
| `behaviour: Ctrl+Shift+left/right click allocates into weapon set 1 / 2 (ascendancy nodes stay global)` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::handle_click` (sets `spec.alloc_mode` around the left click), `popups.rs` `attribute` |
| `behaviour: Alt+wheel changes weapon-set allocation mode` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::handle_input` |
| `behaviour: P toggles the node power heat map` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::handle_input` |
| `behaviour: Ctrl+D toggles stat differences` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::handle_input` |
| `behaviour: Ctrl+C copies the hovered node's text` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::shortcuts` |
| `behaviour: wiki key opens the hovered node's wiki page` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::shortcuts` |
| `behaviour: Shift path tracing (not while Ctrl is held)` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::hover_state` / `extend_trace` |
| `behaviour: left click allocates/deallocates (attribute hotkeys, attribute popup, weapon-set limits)` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::left_click` |
| `behaviour: clicking another ascendancy's node switches ascendancy/class (with Class Change confirm)` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::switch_ascendancy` + `popups.rs` `class_confirm` |
| `behaviour: right-click allocated jewel socket opens its Items tab slot` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::right_click` + `crates/pob-app/src/build/mod.rs` (`ItemsTab::focus_socket`) |
| `behaviour: right-click attribute toggle / allocate with last attribute` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::right_click` |
| `behaviour: Shift+Right-click edits the node's build note` | ported | `crates/pob-app/src/tabs/tree/view.rs` `open_note` / `note_popup` with `crates/pob-app/src/widgets/note_edit.rs` `NoteEditor` (`main:OpenNoteEditPopup`: font and colour markup buttons, Save preview tooltip, empty note removes it) |
| `behaviour: node tooltip (anchoring, hidden with Ctrl / Shift on sockets, cached per revision)` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::tooltip` + `paint.rs` `draw_tooltip` |
| `behaviour: granted-skill gem tooltip beside the node tooltip (skillTooltip for ExtraSkill mods)` | ported | `crates/pob-app/src/tabs/tree/tooltip.rs` `granted_skill_ids` / `TooltipLine::Skill` with `crates/pob-app/src/tabs/skills/context.rs` `node_skill_tooltip` (level 1-20 ranges, quality range) |
| `behaviour: hover path / dependency highlighting and Unseen Path preview` | ported | `crates/pob-app/src/tabs/tree/view.rs` `TreeView::hover_state` + `paint.rs` |
| `behaviour: unallocated node art drawn half grey, except nodes sharing the hovered node's name` | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter` node base colour |
| `behaviour: search highlight rings (edgeSearchHighlight snapping)` | ported | `crates/pob-app/src/tabs/tree/paint.rs` `Painter::search_rings` |
| `behaviour: heat map node colouring by theme` | ported | `crates/pob-app/src/tabs/tree/overlay.rs` `HeatMap::color` |
| `behaviour: hovered socket radius preview / socketed jewel rings in both compared specs` | ported | `crates/pob-app/src/tabs/tree/paint/jewels.rs` |
| `behaviour: compare-only node hover (hoverCompareNode)` | not ported | dead in Lua: `hoverCompareNode` is assigned but never read |
| `behaviour: compare-only cluster subgraph connectors` | not ported | PoE2 has no cluster jewel bases (`src/Data/Bases/jewel.lua`), so `spec.subGraphs` is always empty |
| `behaviour: devModeAlt orbit rings and debug tooltip lines` | not ported | dev-only (`launch.devModeAlt`) |

### src/Classes/PassiveSpecListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/tree/popups.rs` `manage_specs` (a row list with Rename/Delete buttons and New/Done, not a ListControl).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `PassiveSpecListControl:PassiveSpecListControl` (constructor) | ported | `crates/pob-app/src/tabs/tree/manage_specs.rs` `ManageSpecs` |
| `controls.copy` (onClick + enabled) | ported | `crates/pob-app/src/tabs/tree/manage_specs.rs` `ManageSpecs::buttons` / `copy_tree` (name prompt, enabled with a selection); tests `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_*`, oracle `copy_tree_matches_lua` |
| `controls.delete` (onClick + enabled) | ported | `crates/pob-app/src/tabs/tree/popups.rs` `manage_specs` (Delete disabled with one tree) |
| `controls.rename` (onClick + enabled) | ported | `crates/pob-app/src/tabs/tree/popups.rs` `manage_specs` (inline rename) |
| `controls.new` (onClick) | ported | `crates/pob-app/src/tabs/tree/manage_specs.rs` `ManageSpecs::apply_name` / `new_tree` (name prompt, current class/ascendancies, latest version, appended without activating) |
| `PassiveSpecListControl:RenameSpec` | ported | `crates/pob-app/src/tabs/tree/manage_specs.rs` (name prompt; Save disabled until the name has a non-space character) |
| `PassiveSpecListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/tree/manage_specs.rs` (class or ascendancy, points, "(Current)") |
| `PassiveSpecListControl:OnOrderChange` | ported | `crates/pob-app/src/tabs/tree/manage_specs.rs` via `crates/pob-app/src/widgets/list.rs` `reorder_row` (the active tree stays active) |
| `PassiveSpecListControl:OnSelClick` | ported | `crates/pob-app/src/tabs/tree/manage_specs.rs` (double-click makes the tree active) |
| `PassiveSpecListControl:OnSelDelete` | ported | `crates/pob-app/src/tabs/tree/manage_specs.rs` (confirmation; Delete key) |
| `PassiveSpecListControl:OnSelKeyDown` | ported | `crates/pob-app/src/tabs/tree/manage_specs.rs` (F2 renames) |
| `PassiveSpecListControl:UpdateItemsTabPassiveTreeDropdown` | not ported | folded into the Items tab, which reads `build.doc.tree.specs` each frame (`crates/pob-app/src/tabs/items/list_ui.rs`) |

### src/Classes/PassiveMasteryControl.lua

Rust counterpart: none. Only created by `TreeTab:OpenMasteryPopup`, which nothing in `src/` calls; no PoE2 tree has mastery effects.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `PassiveMasteryControl:PassiveMasteryControl` | not ported | only constructed by TreeTab:OpenMasteryPopup, which is never called; PoE2 trees have no masteries |
| `PassiveMasteryControl:Draw` | not ported | only constructed by TreeTab:OpenMasteryPopup, which is never called; PoE2 trees have no masteries |
| `PassiveMasteryControl:GetRowValue` | not ported | only constructed by TreeTab:OpenMasteryPopup, which is never called; PoE2 trees have no masteries |
| `PassiveMasteryControl:AddValueTooltip` | not ported | only constructed by TreeTab:OpenMasteryPopup, which is never called; PoE2 trees have no masteries |
| `PassiveMasteryControl:OnSelClick` | not ported | only constructed by TreeTab:OpenMasteryPopup, which is never called; PoE2 trees have no masteries |
| `behaviour: hover previews the mastery effect tooltip, click selects it` | not ported | only constructed by TreeTab:OpenMasteryPopup, which is never called; PoE2 trees have no masteries |

### src/Classes/TimelessJewelListControl.lua

Rust counterpart: none. Only created inside `TreeTab:FindTimelessJewel` (TreeTab.lua:1928), whose only entry point is commented out.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `TimelessJewelListControl:TimelessJewelListControl` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |
| `TimelessJewelListControl:Draw` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |
| `TimelessJewelListControl:SetHighlightColor` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |
| `TimelessJewelListControl:OverrideSelectIndex` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |
| `TimelessJewelListControl:GetRowValue` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |
| `TimelessJewelListControl:AddValueTooltip` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |
| `TimelessJewelListControl:OnSelClick` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |
| `behaviour: Shift-click range highlight, double-click adds the jewel, node-list tooltip` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |

### src/Classes/TimelessJewelSocketControl.lua

Rust counterpart: none. Only created inside `TreeTab:FindTimelessJewel` (TreeTab.lua:1410), whose only entry point is commented out.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `TimelessJewelSocketControl:TimelessJewelSocketControl` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |
| `TimelessJewelSocketControl:Draw` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |
| `behaviour: hovering a socket entry shows a zoomed tree preview` | not ported | only constructed in TreeTab:FindTimelessJewel (commented-out entry point) |

### src/Classes/PowerReportListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::report_ui`, `power/report.rs` (filter/sort), `power/list_ui.rs` `table`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `PowerReportListControl:PowerReportListControl` (constructor, columns) | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::report_ui` |
| `controls.filterSelect` (onChange: relist + sort by power) | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::report_ui` / `relist` |
| `PowerReportListControl:SetReport` | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::label` / `update` |
| `PowerReportListControl:ReSort` | ported | `crates/pob-app/src/tabs/tree/power/report.rs` `sort_rows` |
| `PowerReportListControl:ReList` | ported | `crates/pob-app/src/tabs/tree/power/report.rs` `filter_rows` |
| `PowerReportListControl:OnSelClick` | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::report_ui` (returns the node to focus) |
| `PowerReportListControl:GetRowValue` | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `PowerPanel::report_ui` cell closure + `report.rs` `PathDist::label` ("Anoint") |
| `PowerReportListControl:AddValueTooltip` | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `node_tooltip` |
| `behaviour: click a sortable column header to sort` | ported | `crates/pob-app/src/tabs/tree/power/list_ui.rs` `table` + `panel.rs` `sort_column` |
| `behaviour: click a row to centre the tree on the node` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::focus_node` |
| `behaviour: row hover tooltip with the node's stats` | ported | `crates/pob-app/src/tabs/tree/power/panel.rs` `node_tooltip` |

### src/Classes/CompareTab.lua

Rust counterpart: `crates/pob-app/src/tabs/compare/` (`mod.rs` top bar and dispatch, `summary.rs`/`stat_list.rs`/`power.rs` Summary, `tree_view.rs` Tree, `skills.rs` Skills, `items.rs` + `items/` Items, `calcs.rs` + `calcs/` Calcs, `config.rs`/`config_values.rs` Config, `import.rs` popups, `skill_select.rs` the `cmp*` skill row). Lua's retained controls become immediate-mode egui widgets that each sub-view draws.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `wrapInfoLine` | ported | `crates/pob-app/src/tabs/compare/calcs/header.rs` `info_lines` (egui wrap at the column width) |
| `matchFlags` | ported | `crates/pob-app/src/tabs/compare/stat_list.rs` `flag_matches` (display stats only use single string flags; no table or `notFlag` data exists) |
| `CompareTab:CompareTab` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab` (`Default`) |
| `CompareTab:InitControls` | ported | controls drawn per frame by `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::top_bar` and the sub-view modules (rows below) |
| `controls.subTab*` (onClick, shown, locked) | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::top_bar` (`SUB_TABS`; current tab disabled; row only with a compared build) |
| `controls.compareBuildSelect` (onChange, enabled) | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::top_bar` (`compare_build_select` combo) |
| `controls.importBtn.onClick` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::top_bar` ("Import..." -> `ImportPopup::code`) |
| `controls.reimportBtn` (onClick, tooltipFunc, enabled) | ported | `crates/pob-app/src/tabs/compare/mod.rs` `reimport_button` + `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::reimport_tooltip` / `can_reimport` |
| `controls.removeBtn` (onClick, enabled) | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::remove` |
| `setsEnabled` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::top_bar` (set row drawn only with a compared build) |
| `controls.compareSpecSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `set_selectors` -> `CompareEntry::set_active_spec` (window title restore not applicable) |
| `controls.compareSkillSetSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `set_selectors` -> `CompareEntry::set_active_skill_set` |
| `controls.compareItemSetSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `set_selectors` -> `CompareEntry::set_active_item_set` |
| `controls.compareConfigSetSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `set_selectors` -> `CompareEntry::set_active_config_set` |
| `controls.cmpSocketGroup.onChange` | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `socket_group_selectors` |
| `controls.cmpMainSkill.onChange` | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `main_skill_dropdown` |
| `controls.cmpStatSet.onChange` | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `SkillSelect::skill_controls` (`Change::StatSet`) |
| `controls.cmpSkillPart.onChange` | not ported | PoE2 skill data has no `parts` (none in `src/Data/Skills`), so Lua never shows it |
| `controls.cmpStageCount` (onChange, label shown) | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `SkillSelect::stage_field` |
| `controls.cmpMineCount` (onChange, label shown) | not ported | never shown: the mine-count block of `CompareEntry:RefreshSkillSelectControls` is commented out in Lua |
| `controls.cmpMinion.onChange` | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `minion_select` |
| `controls.cmpMinionSkill.onChange` | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `minion_controls` |
| `controls.cmpMinionSkillStatSet.onChange` | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `minion_controls` / `apply` |
| `controls.primCalcs*` / `controls.cmpCalcs*` (SocketGroup, MainSkill, StatSet, StageCount, ShowMinion, Minion, MinionSkill, MinionSkillStatSet, Mode; onChange) | ported | `crates/pob-app/src/tabs/compare/calcs/header.rs` `selector_column` (Calcs tab `control_ui` / `selectors::apply`); primary changes join the Calcs undo via `CalcsView::take_primary_undo` |
| `controls.primCalcsSkillPart` / `controls.cmpCalcsSkillPart` | not ported | PoE2 skill data has no parts, so Lua never shows them |
| `controls.primCalcsMineCount` / `controls.cmpCalcsMineCount` | not ported | the Mines row is commented out in Lua `LayoutCalcsSkillControls` / `DrawCalcsSkillHeader` |
| `controls.calcsShowOnlyDifferencesCheck` (onChange, shown, tooltip) | ported | `crates/pob-app/src/tabs/compare/calcs.rs` `CalcsView::draw` (checkbox with its hover tooltip) |
| `treeFooterShown` / `treeSideBySideShown` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::ui` (header drawn only in the Tree view) |
| `controls.treeOverlayCheck.onChange` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::header` ("Overlay comparison"; the compared spec is passed only while overlaying) |
| `controls.overlayTreeSearch` (onChange, shown) | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `search_footer` (footer box editing the open build's tree search, shared with the Tree tab's box through `TreeTab::search_mut`) |
| `controls.itemsExpandedCheck` (onChange, shown) | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::ui` |
| `itemsShown` | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::ui` (set and tree dropdowns drawn only in the Items view) |
| `controls.primaryItemSetSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/items.rs` records the Items tab state as `OutsideUndo` before switching the set. Test: `crates/pob-app/src/tabs/compare/items/undo_tests.rs` `copy_equip_and_item_set_switch_are_undoable_in_the_items_tab` |
| `controls.compareItemSetSelect2.onChange` | ported | `crates/pob-app/src/tabs/compare/items.rs` `set_headers` -> `Action::CompareItemSet` |
| `controls.primaryTreeSetSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/items.rs` `tree_sets` -> `Action::PrimarySpec` |
| `controls.compareTreeSetSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/items.rs` `tree_sets` -> `Action::CompareSpec` |
| `controls.leftFooterAnchor` / `controls.rightFooterAnchor` | not ported | layout anchors only (egui layout) |
| `controls.leftSpecSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::header` (`spec_select("compare_left_spec")`) |
| `controls.leftVersionSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::header` (`convert::version_select`) + `TreeCompare::popups` (`convert_popup`) |
| `controls.leftTreeSearch.onChange` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::ui` / `search_footer` (left footer box, the open build's tree search) |
| `controls.rightSpecSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::header` -> `CompareEntry::set_active_spec` |
| `controls.rightVersionSelect.onChange` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::header` / `TreeCompare::popups` (`Side::Compared`) |
| `controls.copySpecBtn` (onClick, enabled) | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `copy_spec_to_primary(.., false)` |
| `controls.copySpecUseBtn` (onClick, enabled) | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `copy_spec_to_primary(.., true)` |
| `controls.rightTreeSearch.onChange` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::ui` / `search_footer` (right footer box, the compared build's `TreeView::search`) |
| `controls.copyConfigBtn` (onClick, shown) | ported | `crates/pob-app/src/tabs/compare/config.rs` `ConfigView::header` -> `copy_compare_config` |
| `controls.configToggleBtn` (label, onClick, shown) | ported | `crates/pob-app/src/tabs/compare/config.rs` `ConfigView::header` (`show_all`) |
| `controls.configSearchEdit` (shown) | ported | `crates/pob-app/src/tabs/compare/config.rs` `ConfigView::header` |
| `configShown` | ported | `crates/pob-app/src/tabs/compare/config.rs` `ConfigView::ui` (header drawn only in the Config view) |
| `controls.configPrimarySetSelect` (onChange, enabled) | ported | `crates/pob-app/src/tabs/compare/config.rs` `primary_set_select` |
| `powerReportShown` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::power_report` (drawn only in the Summary view) |
| `controls.comparePowerStatSelect` (onChange, tooltipFunc) | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::power_report` (metric dropdown; "Select a metric to calculate power report" while closed) |
| `controls.comparePowerTreeCheck` / `ItemsCheck` / `GemsCheck` / `SupportGemsCheck` / `ConfigCheck` (onChange) | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::power_report` (`Categories`, with the Lua tooltips) |
| `controls.comparePowerReportList` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::power_report` (`crates/pob-app/src/tabs/tree/power/list_ui.rs` `table`) |
| `controls.calcsScrollBar` / `viewScrollBar` / `itemsHScrollBar` / `skillsHScrollBar` (shown) | ported | egui `ScrollArea`s in `crates/pob-app/src/tabs/compare/calcs.rs`, `summary.rs`, `config.rs`, `items.rs` (both axes), `skills.rs` (both axes) |
| `CompareTab:GetShortBuildName` | ported | `crates/pob-app/src/tabs/compare/entry.rs` `short_build_name` |
| `CompareTab:PopulateSetDropdown` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `set_combo` / `set_title` |
| `CompareTab:FormatConfigValue` | ported | `crates/pob-app/src/tabs/compare/config_values.rs` `format_config_value` |
| `CompareTab:NormalizeConfigVals` | ported | `crates/pob-app/src/tabs/compare/config_values.rs` `normalize` |
| `makeConfigControl` | ported | `crates/pob-app/src/tabs/compare/config.rs` `ConfigView::control` (check, number and list controls) with `crates/pob-app/src/tabs/config/option_tips.rs` `OptionTips::show`: the Config tab's tooltip per build (dynamic text, "Already active from", "This option is specific to", the invalid warning, stat differences of toggling or of the hovered list entry) |
| `makeConfigControl: control.shown` | not ported | visibility plumbing; Rust draws only the rows in view |
| `CompareTab:RebuildConfigControls` | ported | `crates/pob-app/src/tabs/compare/config.rs` `section_defs` / `eligibility` |
| `CompareTab:CopyCompareConfig` | ported | `crates/pob-app/src/tabs/compare/config.rs` `copy_compare_config` |
| `CompareTab:ImportBuild` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::import` (failure -> "Import Error" modal in `CompareTab::popups`) |
| `CompareTab:ImportFromCode` | not ported | never called (grep of `src/`) |
| `CompareTab:RemoveBuild` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::remove` |
| `CompareTab:ReimportPrimary` | ported | `crates/pob-app/src/tabs/import/character_ui.rs` `CharacterImport::reimport` (sets the three clear options, downloads) |
| `CompareTab:UpdateBuildSelector` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::top_bar` (combo built from `entries` each frame) |
| `CompareTab:GetActiveCompare` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::ui` (`entries.get_mut(active)`) |
| `CompareTab:CopyCompareSpecToPrimary` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `copy_spec_to_primary` |
| `CompareTab:GetJewelComparisonSlots` | ported | `crates/pob-app/src/tabs/compare/items/slots.rs` `tree_jewel_rows` / `socket_label`; `crates/pob-app/src/tabs/compare/power.rs` `jewel_work` |
| `CompareTab:GetItemJewelComparisonSlots` | ported | `crates/pob-app/src/tabs/compare/items/slots.rs` `item_jewel_rows` / `item_jewel_shown` |
| `CompareTab:CopyCompareItemToPrimary` | ported | `crates/pob-app/src/tabs/compare/items.rs` records the Items tab state as `OutsideUndo` (`pItemsTab:AddUndoState()`) before Copy / Copy and Equip run `items/slots.rs` `copy_item_to_primary`. Test: `crates/pob-app/src/tabs/compare/items/undo_tests.rs` `copy_equip_and_item_set_switch_are_undoable_in_the_items_tab` |
| `CompareTab:OpenImportPopup` | ported | `crates/pob-app/src/tabs/compare/import.rs` `ImportPopup::code_ui` |
| `OpenImportPopup: controls.input.enterFunc` | ported | `crates/pob-app/src/tabs/compare/import.rs` `ImportPopup::code_ui` (`enter`) |
| `OpenImportPopup: controls.state.label` | ported | `crates/pob-app/src/tabs/compare/import.rs` `ImportPopup::code_ui` (state label) |
| `OpenImportPopup: controls.go.onClick` | ported | `crates/pob-app/src/tabs/compare/import.rs` `start_import` (site link download task, code decode, "Invalid build code") |
| `OpenImportPopup: controls.importFolder.onClick` | ported | `crates/pob-app/src/tabs/compare/import.rs` `ImportPopup::code_ui` (`to_folder`) |
| `OpenImportPopup: controls.cancel.onClick` | ported | `crates/pob-app/src/tabs/compare/import.rs` `ImportPopup::code_ui` |
| `behaviour: import popup keyboard (Escape, initial focus)` | ported | `crates/pob-app/src/tabs/compare/import.rs` via `crates/pob-app/src/widgets/popup.rs` `escape` / `default_focus` |
| `CompareTab:OpenImportFolderPopup` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::ui` |
| `listHost:BuildList` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::new` / `set_sub_path` (`scan_folder`) |
| `listHost:FilterBuildList` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::list` (`filter_list`) |
| `listHost:SortList` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::list` (`sort_list`; the selection is kept by entry) |
| `listHost:SelectControl` | not ported | no-op in Lua |
| `importBuildEntry` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::load` (file read, "Couldn't open" / "empty or unreadable" errors) |
| `OpenImportFolderPopup: controls.searchText.onChange` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::ui` |
| `OpenImportFolderPopup: controls.sort.onChange` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` requests `SettingsChange::BuildSortMode` (`main.buildSortMode`), saved with `Settings.xml`. Test: `crates/pob-app/src/settings/changes.rs` `saves_the_build_sort_mode` |
| `controls.buildList.width` / `controls.buildList.height` | not ported | layout only |
| `controls.buildList:LoadBuild` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::load` (enter folder or import file) |
| `controls.buildList:OnSelKeyDown` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::list` (Up/Down select, Enter opens the selected build or folder) |
| `controls.buildList:OnHoverKeyUp` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::list` (`ScrollArea` wheel scrolling) |
| `controls.buildList:CanReceiveDrag` / `OnSelCopy` / `OnSelCut` / `OnSelDelete`, `controls.buildList.controls.path:CanReceiveDrag` | not ported | they only disable BuildListControl drag/copy/cut/delete, which the Rust list never offers |
| `OpenImportFolderPopup: controls.open` (onClick, enabled) | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::ui` (a click selects; Open, enabled with a selection, Enter or a double click opens) |
| `OpenImportFolderPopup: controls.close.onClick` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::ui` (Close button) |
| `behaviour: folder breadcrumb navigation (PathControl)` | ported | `crates/pob-app/src/tabs/compare/import_folder.rs` `FolderPopup::path_bar` / `breadcrumb` (a button per folder from "Builds" down; a click rescans that folder) |
| `CompareTab:Draw` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `CompareTab::ui` (+ `empty_state`) |
| `behaviour: Ctrl+F focuses the config search` | ported | `crates/pob-app/src/tabs/compare/config.rs` `ConfigView::header` |
| `Draw: controls.compareBuildLabel.x` | not ported | layout plumbing (egui layout) |
| `CompareTab:DrawControlList` (+ `noTooltip`) | not ported | SimpleGraphic draw-order plumbing; egui draws the header controls inline |
| `CompareTab:LayoutTreeView` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::ui` / `TreeCompare::header` (search syncing: see the search rows) |
| `syncControlValue` | ported | `crates/pob-app/src/tabs/compare/config.rs` `ConfigView::control` (values read every frame; number buffers kept while focused) |
| `CompareTab:LayoutConfigView` | ported | `crates/pob-app/src/tabs/compare/config.rs` `visible_sections` / `place_sections` |
| `LayoutConfigView: shown closures (hide-all, shownFn)` | not ported | control visibility plumbing; Rust paints only the visible rows |
| `LayoutConfigView: searchMatch` | ported | `crates/pob-app/src/tabs/compare/config.rs` `visible_sections` (`matches`, `match_or_pattern`) |
| `CompareTab:UpdateSetSelectors` | ported | `crates/pob-app/src/tabs/compare/mod.rs` `set_selectors` + `crates/pob-app/src/tabs/compare/skill_select.rs` `SkillSelect::ui` |
| `CompareTab:RefreshCalcsSkillControls` | ported | `crates/pob-app/src/tabs/compare/calcs/header.rs` `selector_column` (`selectors()`) |
| `RefreshCalcsSkillControls: ctrl.shown wrapper` | not ported | visibility plumbing |
| `CompareTab:LayoutCalcsSkillControls` | ported | `crates/pob-app/src/tabs/compare/calcs/header.rs` `show` |
| `LayoutCalcsSkillControls: layoutRow` | ported | `crates/pob-app/src/tabs/compare/calcs/header.rs` `selector_column` / `control_shown` |
| `CompareTab:HandleScrollInput` | ported | egui `ScrollArea` wheel scrolling per view; the power list scrolls itself when hovered |
| `CompareTab:GetGemGrantedEffect` | ported | `crates/pob-app/src/tabs/compare/power.rs` `is_support` |
| `CompareTab:GetSocketGroupSignature` | ported | `crates/pob-app/src/tabs/compare/power.rs` `group_signature` |
| `CompareTab:GetSocketGroupLabel` | ported | `crates/pob-app/src/tabs/compare/power.rs` `group_label` |
| `CompareTab:ComparePowerBuilder` | ported | `crates/pob-app/src/tabs/compare/power.rs` `ComparePowerJob` (tree nodes, items, tree jewels named by socket label "Socket #N" via `crates/pob-app/src/tabs/compare/items/slots.rs` `socket_label`, skill gems, support gems, config) |
| `ComparePowerBuilder: formatImpact` | ported | `crates/pob-app/src/tabs/compare/power.rs` `ComparePowerJob::format_impact` |
| `ComparePowerBuilder: stripColors` | ported | `crates/pob-app/src/tabs/compare/power.rs` `ComparePowerJob::config` (`plain_text`) |
| `CompareTab:RunComparePowerReport` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::run` (`ComparePowerJob::step_frame`, per-frame budget) |
| `CompareTab:DrawSummary` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::ui` |
| `CompareTab:DrawStatList` | ported | `crates/pob-app/src/tabs/compare/stat_list.rs` `stat_rows` / `summary_actors` |
| `CompareTab:DrawTree` | ported | `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::ui` -> `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::show_primary` / `show_other` |
| `DrawTree: GetCursorPos patches` | not ported | SimpleGraphic cursor-offset plumbing; each `TreeView` gets its own rect |
| `behaviour: tree pan/zoom/hover/click/tooltips in the Compare trees` | ported | `crates/pob-app/src/tabs/tree/mod.rs` `TreeTab::show_primary` / `show_other` (`TreeView::show`; side-by-side views take only their own pointer input) |
| `behaviour: overlay colouring of the compared spec` | ported | `crates/pob-app/src/tabs/tree/overlay.rs` `CompareSpec`; `crates/pob-app/src/tabs/compare/tree_view.rs` `TreeCompare::compare_spec` |
| `CompareTab:DrawItemExpanded` | ported | `crates/pob-app/src/tabs/compare/items/expanded.rs` `item_lines` / `show` ("Split" omitted: PoE2 `Item.lua` has no `split`) |
| `CompareTab:ShouldShowRing3` | ported | `crates/pob-app/src/tabs/compare/items/slots.rs` `has_ring3` |
| `CompareTab:DrawItems` | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::ui` |
| `DrawItems: getSlotItems` | ported | `crates/pob-app/src/tabs/compare/items/slots.rs` `slot_rows` |
| `DrawItems: processSlotButtons` | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::buttons` / `ItemsView::apply` |
| `DrawItems: drawSlotEntry` | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::compact_row` / `expanded_row` |
| `behaviour: item hover tooltip (compact mode)` | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::item_box` -> `crates/pob-app/src/tabs/items/build_tooltips.rs` `BuildTooltips::on_hover` |
| `behaviour: Equip button hover stat comparison` | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::equip_lines` / `compute_equip_lines` |
| `behaviour: jewel socket label hover tree viewer` | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::compact_row` (`preview::socket_viewer`) |
| `behaviour: Buy / Copy / Equip buttons` | ported | `crates/pob-app/src/tabs/compare/items.rs` `ItemsView::buttons` (Buy -> `BuySimilarPopup`) |
| `CompareTab:DrawSkills` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `SkillsView::ui` |
| `DrawSkills: getGemNameSet` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `group_names` |
| `DrawSkills: groupSimilarity` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `similarity` / `match_groups` |
| `DrawSkills: checkSupporting` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `supports` |
| `DrawSkills: getGemLevelQualityString` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `level_quality` |
| `DrawSkills: buildGemDisplayString` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `gem_line` / `column` |
| `DrawSkills: getGemName` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `gem_name` |
| `DrawSkills: buildAlignedGemLists` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `align_gems` |
| `DrawSkills: collectGemEntries` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `layout_hits` |
| `DrawSkills: drawGemList` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `SkillsView::ui` (draw pass) |
| `DrawSkills: getGroupLabel` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `column` (header) |
| `DrawSkills: getGroupHeaderWidth` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `SkillsView::ui` (`max_primary`) |
| `DrawSkills: drawGroupHeader` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `SkillsView::ui` |
| `behaviour: gem hover highlights linked supports` | ported | `crates/pob-app/src/tabs/compare/skills.rs` `highlighted` |
| `CompareTab:DrawCalcsTooltip` | ported | `crates/pob-app/src/tabs/compare/calcs.rs` `CalcsView::show_row_tip` / `row_tip_lines` |
| `CompareTab:DrawCalcsSkillHeader` | ported | `crates/pob-app/src/tabs/compare/calcs/header.rs` `show` / `info_lines` |
| `DrawCalcsSkillHeader: drawLabel` | ported | `crates/pob-app/src/tabs/compare/calcs/header.rs` `selector_column` |
| `behaviour: hovering a buff/curse info line shows its breakdown panel` | ported | `crates/pob-app/src/tabs/compare/calcs/tooltip.rs` `show_skill_breakdown` |
| `calcRowMatchesBetweenBuilds` | ported | `crates/pob-app/src/tabs/compare/calcs/diff.rs` `row_matches` |
| `subSectionExtraMatches` | ported | `crates/pob-app/src/tabs/compare/calcs/diff.rs` `extra_matches` |
| `CompareTab:DrawCalcs` | ported | `crates/pob-app/src/tabs/compare/calcs.rs` `CalcsView::draw` + `crates/pob-app/src/tabs/compare/calcs/grid.rs` `cards` / `paint` |
| `behaviour: calcs row hover tooltip and click-to-pin` | ported | `crates/pob-app/src/tabs/compare/calcs.rs` `CalcsView::handle_click` / `show_row_tip` |
| `CompareTab:DrawConfig` | ported | `crates/pob-app/src/tabs/compare/config.rs` `ConfigView::ui` / `ConfigView::section` |

### src/Classes/CompareEntry.lua

Rust counterpart: `crates/pob-app/src/tabs/compare/entry.rs` (`CompareEntry` wraps a full `BuildState`, so the Lua stand-in "build" object and its stubs are not needed).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `CompareEntry:CompareEntry` | ported | `crates/pob-app/src/tabs/compare/entry.rs` `CompareEntry::from_xml` |
| `CompareEntry:LoadFromXML` | ported | `crates/pob-app/src/tabs/compare/entry.rs` `CompareEntry::from_xml` (`BuildDocument::load` + `BuildState::from_doc`) |
| `CompareEntry:LoadBuildSection` | ported | `crates/pob-build` `BuildDocument::load` (Build section), via `crates/pob-app/src/tabs/compare/entry.rs` `CompareEntry::from_xml` |
| `CompareEntry:GetOutput` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::ui` (`entry.state.stats`) |
| `CompareEntry:GetSpec` | not ported | never called (grep of `src/`) |
| `CompareEntry:SyncCalcsSkillSelection` | ported | `crates/pob-app/src/tabs/compare/entry.rs` `CompareEntry::sync_calcs_skill_selection` (called from `from_xml`; `skill_number` also written to the document so set switches keep it); oracle test `crates/pob-app/src/tabs/compare/tests.rs` `compared_build_calcs_selection_follows_its_main_skill` |
| `CompareEntry:Rebuild` | ported | `crates/pob-app/src/build/state.rs` `BuildState::reload` / `modified` |
| `CompareEntry:SetActiveSpec` | ported | `crates/pob-app/src/tabs/compare/entry.rs` `CompareEntry::set_active_spec` |
| `CompareEntry:SetActiveItemSet` | ported | `crates/pob-app/src/tabs/compare/entry.rs` `CompareEntry::set_active_item_set` |
| `CompareEntry:SetActiveSkillSet` | ported | `crates/pob-app/src/tabs/compare/entry.rs` `CompareEntry::set_active_skill_set` |
| `CompareEntry:RefreshStatList` | not ported | no-op stub for the Lua build interface; Rust uses a real `BuildState` |
| `CompareEntry:SetMainSocketGroup` | ported | `crates/pob-app/src/build/state.rs` `BuildState::set_main_socket_group` (called from `crates/pob-app/src/tabs/compare/skill_select.rs` `socket_group_selectors`) |
| `CompareEntry:RefreshSkillSelectControls` | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `SkillSelect::ui` (no skill parts in PoE2 data; mine count commented out in Lua); CALCS suffix via `crates/pob-app/src/tabs/compare/calcs/header.rs` `selector_column` |
| `RefreshSkillSelectControls: hideAllSkillControls` | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `SkillSelect::ui` (controls not drawn when there is no skill) |
| `CompareEntry:RefreshMinionControls` | ported | `crates/pob-app/src/tabs/compare/skill_select.rs` `minion_controls` / `minion_select` |
| `CompareEntry:UpdateClassDropdowns` | not ported | no-op stub for the Lua build interface |
| `CompareEntry:SyncLoadouts` | not ported | no-op stub for the Lua build interface |
| `CompareEntry:OpenSpectreLibrary` | not ported | no-op stub for the Lua build interface |
| `CompareEntry:AddStatComparesToTooltip` | ported | `crates/pob-app/src/tabs/items/build_tooltips.rs` `BuildTooltips::on_hover` with the compared build (`crates/pob-app/src/stats/compare.rs` `compare_lines`) |
| `CompareEntry:CompareStatList` | ported | `crates/pob-app/src/stats/compare.rs` `compare_lines` |
| `CompareEntry:AddRequirementsToTooltip` | ported | `crates/pob-app/src/tabs/items/tooltip/mod.rs` `add_requirements` (run with the compared build) |

### src/Classes/CompareCalcsHelpers.lua

Rust counterpart: `crates/pob-app/src/tabs/compare/calcs/diff.rs` and `crates/pob-app/src/tabs/compare/calcs/tooltip.rs`; value, name and source formatting reuse the Calcs tab breakdown helpers.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `M.FormatCalcModValue` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `format_mod_value` |
| `M.FormatCalcModName` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `format_mod_name` |
| `M.ResolveSourceName` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `source_name` (shared with the Calcs tab) |
| `M.GetModStoreAndCfg` | ported | `crates/pob-app/src/tabs/calcs/query.rs` `entry_store` / `entry_cfg` |
| `M.TabulateMods` | ported | `crates/pob-app/src/tabs/compare/calcs/diff.rs` `tabulate_mods` |
| `M.ModRowKey` | ported | `crates/pob-app/src/tabs/compare/calcs/diff.rs` `mod_row_key` |
| `M.FormatModRow` | ported | `crates/pob-app/src/tabs/compare/calcs/tooltip.rs` `ModRowText` / `mod_row_value` |
| `M.GetBreakdownLines` | ported | `crates/pob-app/src/tabs/compare/calcs/diff.rs` `breakdown_lines` |
| `M.DrawCalcsTooltip` | ported | `crates/pob-app/src/tabs/compare/calcs/tooltip.rs` `tooltip_lines` / `show_tip` |
| `resolveModSource` | ported | `crates/pob-app/src/tabs/calcs/breakdown/mods.rs` `source_type` / `source_name` |
| `M.DrawSkillBreakdownPanel` | ported | `crates/pob-app/src/tabs/compare/calcs/tooltip.rs` `show_skill_breakdown` / `skill_breakdown_rows` |

### src/Classes/ComparePowerReportListControl.lua

Rust counterpart: `crates/pob-app/src/tabs/compare/summary.rs` (`Summary::power_report`, `sort_rows`) and `power_tips.rs` (`PowerTips`), drawn with `crates/pob-app/src/tabs/tree/power/list_ui.rs` `table`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ComparePowerReportListClass:ComparePowerReportListControl` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::power_report` (columns: Category, Name, impact, Points, Per Point) |
| `ComparePowerReportListClass:SetReport` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::run` (results sorted by impact) / `Summary::status` |
| `ComparePowerReportListClass:SetProgress` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::status` ("Calculating... N%") |
| `ComparePowerReportListClass:Draw` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::power_report` (status text over the empty list) |
| `ComparePowerReportListClass:ReSort` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `sort_rows` |
| `ReSort: compare` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `sort_rows` (`desc`) |
| `ComparePowerReportListClass:ReList` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::run` (`rows = job.results.clone()`) |
| `ComparePowerReportListClass:AddValueTooltip` | ported | `crates/pob-app/src/tabs/compare/power_tips.rs` `PowerTips::show`: tree rows show the open build's node tooltip with stat differences (`crates/pob-app/src/tabs/tree/mod.rs` `node_tooltip_doc`), item rows the open build's full item tooltip of the compared item |
| `ComparePowerReportListClass:GetRowValue` | ported | `crates/pob-app/src/tabs/compare/summary.rs` `Summary::power_report` (cell closure) |
| `behaviour: click a sortable column header to sort` | ported | `crates/pob-app/src/tabs/tree/power/list_ui.rs` `table` (`header_clicked`) -> `sort_rows` |
| `behaviour: row selection (ListControl click highlight)` | ported | `crates/pob-app/src/tabs/compare/summary.rs` via `crates/pob-app/src/tabs/tree/power/list_ui.rs` `table` `row_selected` |
| `behaviour: mouse wheel scrolls the list` | ported | `crates/pob-app/src/tabs/tree/power/list_ui.rs` `table` (`ScrollArea::show_rows`) |

## Data exporter (src/Export)

### src/Export/Launch.lua

Rust counterpart: `crates/pob-export/src/main.rs` (clap CLI). The Lua file is the SimpleGraphic host for the "Dat View" GUI; the Rust exporter is a command-line tool, so the host callbacks have no counterpart and errors are printed to stderr.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `launch:OnInit` | ported | `crates/pob-export/src/main.rs` `main` (parses the command, then `boot`/`load_store` instead of loading `Main`) |
| `launch:CanExit` | not ported | SimpleGraphic host callback; CLI process exits when the command finishes |
| `launch:OnExit` | not ported | SimpleGraphic host callback (only forwards to `main:Shutdown`) |
| `launch:OnFrame` | not ported | SimpleGraphic frame loop / prompt drawing; no GUI in the CLI |
| `launch:OnKeyDown` | not ported | SimpleGraphic input plumbing; F5 restart and F6 GC are dev-only |
| `launch:OnKeyUp` | not ported | SimpleGraphic input plumbing |
| `launch:OnChar` | not ported | SimpleGraphic input plumbing |
| `launch:OnSubCall` | not ported | SimpleGraphic sub-script plumbing (no sub-scripts in the exporter) |
| `launch:OnSubError` | not ported | SimpleGraphic sub-script plumbing |
| `launch:OnSubFinished` | not ported | SimpleGraphic sub-script plumbing |
| `launch:RegisterSubScript` | not ported | SimpleGraphic sub-script plumbing; never called from `src/Export` |
| `launch:ShowPrompt` | not ported | GUI prompt; CLI reports errors on stderr (`crates/pob-export/src/scripts/mod.rs` `run` prints script errors/panics) |
| `launch:ShowErrMsg` | not ported | GUI error prompt; replaced by stderr reporting in `crates/pob-export/src/scripts/mod.rs` `run` and `anyhow` errors from `main` |
| `launch:RunPromptFunc` | not ported | GUI prompt key handling |
| `launch:DrawPopup` | not ported | SimpleGraphic drawing |

### src/Export/Main.lua

Rust counterpart: `crates/pob-export/src/main.rs` (commands `extract`, `run`, `dat`, `browse`, `scripts`, `compare`, `json`, `lua-ref`), `crates/pob-export/src/context.rs` (`Ctx`, the `dat`/`getFile` globals), `crates/pob-export/src/browse/` (the dat view: `model.rs` `Browser` state, `filter.rs` row filter, `rows.rs` cells and sorting, `sources.rs` data sources, `gui/` the egui window of `pob-export browse`; `dump.rs` the `dat` command), `crates/pob-export/src/scripts/mod.rs` (script registry, Run All order, `processTemplateFile`). The README's Commands table states `run` replaces the script list and Run All button, `browse` (and its text form `dat`) replaces the table browser and spec editor, and `extract` replaces Ctrl+F5 re-export.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `main:Init` | ported | `crates/pob-export/src/main.rs` `boot` / `load_store` (loads spec.lua, extraction folder, tables) |
| `main:Init: Ctrl held at startup re-exports GGPK data` | ported | `crates/pob-export/src/main.rs` `Command::Extract` (README: replaces Ctrl+F5) |
| `main:Init: scriptList from NewFileSearch("Scripts/*.lua")` | ported | `crates/pob-export/src/main.rs` `Command::Scripts`, `crates/pob-export/src/scripts/mod.rs` `expand` (`list_dir`) |
| `print` (global override into the output pane) | not ported | Lua runtime plumbing; Rust scripts print with `eprintln!` to the terminal |
| `printf` (global) | not ported | Lua runtime plumbing; `eprintln!` with `format!` |
| `processTemplateFile` (global) | ported | `crates/pob-export/src/scripts/mod.rs` `process_template_file` |
| `dat` (global) | ported | `crates/pob-export/src/context.rs` `Ctx::dat`, `crates/pob-export/src/dat/store.rs` `DatStore::dat` |
| `getFile` (global) | ported | `crates/pob-export/src/context.rs` `Ctx::get_file` (cached, "Cannot Find File" message) |
| `controls.shownLeagueLabel` / `controls.leagueLabel` | ported | `crates/pob-export/src/browse/rows.rs` `league_label`, `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::side_panel` ("Data from:") |
| `controls.addSource.onClick` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::side_panel` ("Edit Sources..." opens `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup`) |
| `controls.datSource.onChange` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::side_panel` (source dropdown), `crates/pob-export/src/browse/model.rs` `Browser::load_source` |
| `controls.scripts.onClick` | not ported | GUI navigation back to the script list; `pob-export browse` shows only the dat view and scripts run with `pob-export run` |
| `controls.scriptAll.onClick` | ported | `crates/pob-export/src/scripts/mod.rs` `expand` (`run all`: statdesc first, then the others popped from the end of the listing) |
| `controls.clearOutput.onClick` | not ported | output pane replaced by the terminal (stderr) |
| `controls.clearAutoClearOutput.onChange` | not ported | output pane replaced by the terminal (stderr) |
| `controls.helpText` | not ported | Ctrl+F5 hint; the "Re-extract" button's tooltip in `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::side_panel` names the shortcut |
| `controls.scriptList` | ported | `crates/pob-export/src/main.rs` `Command::Run` / `Command::Scripts` |
| `controls.scriptOutput` | not ported | output pane replaced by the terminal (stderr) |
| `controls.copyScriptOutput.onClick` | not ported | output pane replaced by the terminal; copying is done in the terminal |
| `controls.datSearch.onChange` | ported | `crates/pob-export/src/browse/model.rs` `Browser::table_list`, search box in `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::side_panel` |
| `controls.datList` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::table_list`; `crates/pob-export/src/browse/dump.rs` `list_tables` (`dat` with no table) |
| `controls.specEditToggle.onClick` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::main_panel` ("Edit >>" / "Done <<") |
| `controls.specColList` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `column_list` |
| `controls.colName.onChange` (+ tooltip) | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `fields`, `crates/pob-export/src/browse/model.rs` `Browser::set_col_name` |
| `controls.colType.onChange` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `fields` (`DataType::ALL`), `crates/pob-export/src/browse/model.rs` `Browser::set_col_type` |
| `controls.colIsList.onChange` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `fields`, `crates/pob-export/src/browse/model.rs` `Browser::set_col_list` |
| `controls.colRefTo.onChange` (+ tooltip) | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `fields` (enabled for reference types), `crates/pob-export/src/browse/model.rs` `Browser::set_col_ref_to` |
| `controls.colWidth.onChange` (+ tooltip, numberInc) | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `fields` / `numeric_field` (+/- by 10), `crates/pob-export/src/browse/model.rs` `Browser::set_col_width` (at least 20, 150 when empty) |
| `controls.enumBase.onChange` (+ tooltip) | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `fields` / `numeric_field` (+/- by 1), `crates/pob-export/src/browse/model.rs` `Browser::set_col_enum_base` |
| `controls.colDelete.onClick` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `fields` ("x"), `crates/pob-export/src/browse/model.rs` `Browser::delete_col` |
| `controls.filter.enterFunc` (+ tooltip, `filterError`) | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::filter_bar`, `crates/pob-export/src/browse/model.rs` `Browser::apply_filter` (per-table filter kept) |
| `controls.showRaw` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::filter_bar` ("Hold ALT to show raw data."; `--raw` forces it) |
| `controls.rowList` | ported | `crates/pob-export/src/browse/gui/grid.rs` `show`; `crates/pob-export/src/browse/dump.rs` `dump_table` (`dat <table>`) |
| `controls.addCol.onClick` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::main_panel` ("Add", enabled by `Browser::can_add_col`) |
| `main:CanExit` | not ported | always returns true; the browse window closes without a prompt |
| `main:LoadDatSource` | ported | `crates/pob-export/src/browse/model.rs` `Browser::load_source` (the source's own spec file, or the spec in use while that file does not exist yet) |
| `main:OpenPathPopup` | ported | `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::show` |
| `main:Shutdown` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::on_exit` (saves the settings, and spec.lua when edited); the "Save spec" button saves on demand |
| `main:OnFrame` | not ported | SimpleGraphic frame loop; Run All's frame-sliced script queue is a sequential loop in `crates/pob-export/src/main.rs` `Command::Run` |
| `main:OnKeyDown` | not ported | SimpleGraphic input plumbing |
| `behaviour: Ctrl+F focuses the dat search box` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::keys` |
| `behaviour: Escape returns to the script list` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::keys` (Escape closes the open table) |
| `main:OnKeyUp` | not ported | SimpleGraphic input plumbing |
| `main:OnChar` | not ported | SimpleGraphic input plumbing |
| `main:InitGGPK` | ported | `crates/pob-export/src/extract/mod.rs` `Extractor::new`, `crates/pob-export/src/main.rs` `boot` |
| `main:LoadDatFiles` | not ported | 32-bit `.dat` loader, never called (`USE_DAT64 = true`) |
| `main:LoadDat64Files` | ported | `crates/pob-export/src/dat/store.rs` `DatStore::load` |
| `main:SetCurrentDat` | ported | `crates/pob-export/src/browse/model.rs` `Browser::select_table`; `crates/pob-export/src/browse/dump.rs` `dump_table` (`dat <table>`) |
| `main:AddSpecCol` | ported | `crates/pob-export/src/browse/model.rs` `Browser::add_col` |
| `main:SetCurrentCol` | ported | `crates/pob-export/src/browse/model.rs` `Browser::select_col` |
| `main:UpdateCol` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `ColEdit::sync` |
| `main:LoadSettings` | ported | `crates/pob-export/src/browse/sources.rs` `Settings::load` (JSON at `--settings`, default `target/export-browse/settings.json`, instead of `src/Export/Settings.xml`) |
| `main:SaveSettings` | ported | `crates/pob-export/src/browse/sources.rs` `Settings::save` |
| `main:DrawArrow` | not ported | SimpleGraphic drawing helper for shared GUI controls |
| `main:DrawCheckMark` | not ported | SimpleGraphic drawing helper for shared GUI controls |
| `main:WorldToScreen` | not ported | never called in the export tool (only `CalcBreakdownControl`, not loaded) |
| `main:RenderCircle` | not ported | never called in the export tool (only `CalcBreakdownControl`, not loaded) |
| `main:RenderRing` | not ported | never called in the export tool (only `CalcBreakdownControl`, not loaded) |
| `main:MoveFolder` | not ported | never called in the export tool (only `BuildListControl`, not loaded) |
| `main:CopyFolder` | not ported | never called in the export tool (only `BuildListControl`, not loaded) |
| `main:OpenPopup` | not ported | GUI popup stack; `egui::Modal` in `crates/pob-export/src/browse/gui/sources.rs` |
| `main:ClosePopup` | not ported | GUI popup stack; `egui::Modal` in `crates/pob-export/src/browse/gui/sources.rs` |
| `main:OpenMessagePopup` | not ported | GUI popup; only callers in the export tool are the dead `MoveFolder` / `CopyFolder` |
| `main:OpenConfirmPopup` | not ported | never called in the export tool |
| `main:OpenNewFolderPopup` | not ported | never called in the export tool (only `BuildListControl`, not loaded) |
| `main:WrapString` | not ported | SimpleGraphic text measuring for `Tooltip`; no GUI |

### src/Export/browse.lua

Rust counterpart: none. Standalone interactive REPL; it `dofile`s `_common.lua` and calls `loadDat`, neither of which exists in `src/`, so the script cannot run.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `actWithType` | not ported | REPL helper of a script that cannot run (`_common.lua` / `loadDat` missing) |
| `supWithType` | not ported | REPL helper of a script that cannot run (`_common.lua` / `loadDat` missing) |
| `withType` | not ported | REPL helper of a script that cannot run (`_common.lua` / `loadDat` missing) |
| `skillWithStat` | not ported | REPL helper of a script that cannot run (`_common.lua` / `loadDat` missing) |
| `local function mod` | not ported | REPL helper of a script that cannot run (`_common.lua` / `loadDat` missing) |
| `spectre` | not ported | REPL helper of a script that cannot run (`_common.lua` / `loadDat` missing) |
| `browse.lua: read-eval loop` | not ported | script cannot run; table inspection is `pob-export browse` / `pob-export dat` (`crates/pob-export/src/browse/`) |

### src/Export/passives.lua

Rust counterpart: none. Not loaded by anything in `src/`; uses a removed dat API (`PassiveSkills.maxRow`, global table names) and writes `Data/Passives.lua`, which does not exist in the repo.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `passives.lua: write Data/Passives.lua` | not ported | dead script: never loaded, relies on a removed dat API; passive data comes from `Scripts/passivetree.lua` (`crates/pob-export/src/scripts/passivetree/`) |

### src/Export/statdesc.lua

Rust counterpart: `crates/pob-export/src/statdesc/mod.rs` (`StatDescriber`), `crates/pob-export/src/statdesc/parse.rs` (description line grammar), `crates/pob-export/src/statdesc/describe.rs` (`describeStats` and friends).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `loadStatFile` | ported | `crates/pob-export/src/statdesc/mod.rs` `StatDescriber::load` (via `Ctx::load_stat_file`) |
| `loadStatFile: processLine` (include, no_description, description, stats, lang, limits, special tokens, gem_quality) | ported | `crates/pob-export/src/statdesc/mod.rs` `process_line`, `crates/pob-export/src/statdesc/parse.rs` `parse_desc_line` / `parse_limit` |
| `statdesc.lua: print nk table at load` | not ported | runs before any file is loaded, so `nk` is always empty and nothing is printed |
| `local function matchLimit` | ported | `crates/pob-export/src/statdesc/describe.rs` `match_limit` |
| `describeModTags` | ported | `crates/pob-export/src/statdesc/describe.rs` `describe_mod_tags` |
| `describeStats` | ported | `crates/pob-export/src/statdesc/describe.rs` `StatDescriber::describe_stats` / `describe_with` |
| `describeStats: descriptor selection and order sort` | ported | `crates/pob-export/src/statdesc/describe.rs` `describe_with` |
| `describeStats: zero-range retry hack` | ported | `crates/pob-export/src/statdesc/describe.rs` `describe_with` |
| `describeStats: description functions (negate ... plus_two_hundred, "Unknown description function")` | ported | `crates/pob-export/src/statdesc/describe.rs` `apply_special` / `scale` (`mod_value_to_item_class` errors as in Lua, where `ItemClasses` is nil) |
| `describeStats: {n} / {} / {n:+d} substitution and line split` | ported | `crates/pob-export/src/statdesc/describe.rs` `format_text`, `describe_with` |
| `describeMod` | ported | `crates/pob-export/src/statdesc/describe.rs` `StatDescriber::describe_mod` |
| `describeScalability` | ported | `crates/pob-export/src/statdesc/describe.rs` `StatDescriber::describe_scalability` |
| `getStatDescriptors` | ported | `crates/pob-export/src/statdesc/mod.rs` `StatDescriber::file` (via `Ctx::ensure_stat_file`) |

### src/Export/Classes/Dat64File.lua

Rust counterpart: `crates/pob-export/src/dat/table.rs` (`DatTable`, raw layout), `crates/pob-export/src/dat/store.rs` (`DatStore`, `Table`, reference resolution), `crates/pob-export/src/dat/value.rs` (`Row`, `Value`), `crates/pob-export/src/dat/text.rs` (display text).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `dataTypes.Bool.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_value` |
| `dataTypes.Int.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_value` (-1337 sentinel) |
| `dataTypes.UInt16.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_value` |
| `dataTypes.UInt.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_value` |
| `dataTypes.Interval.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_value` |
| `dataTypes.Float.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_value` / `float_from_bits` |
| `dataTypes.String.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_string` / `utf16_to_utf8` |
| `dataTypes.Enum.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_value` |
| `dataTypes.ShortKey.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_value` |
| `dataTypes.Key.read` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_value` |
| `Dat64File:Dat64File` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::new` |
| `Dat64File: colMeta.__index` (lazy row field) | ported | `crates/pob-export/src/dat/value.rs` `Row::get`, `crates/pob-export/src/dat/store.rs` `DatStore::cell` |
| `Dat64File: rowCache.__index` | ported | `crates/pob-export/src/dat/store.rs` `Table::row` |
| `Dat64File:OnSpecChanged` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::set_spec`, `crates/pob-export/src/dat/store.rs` `DatStore::set_spec` |
| `Dat64File:GetRow` | ported | `crates/pob-export/src/dat/store.rs` `Table::get_row` |
| `Dat64File:GetRowByIndex` | ported | `crates/pob-export/src/dat/store.rs` `Table::row` |
| `Dat64File:Rows` | ported | `crates/pob-export/src/dat/store.rs` `Table::rows` |
| `Dat64File:GetRowList` | ported | `crates/pob-export/src/dat/store.rs` `Table::get_row_list` / `get_row_list_match` |
| `Dat64File:ReadCell` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::read_cell`, `crates/pob-export/src/dat/store.rs` `DatStore::cell_at` |
| `Dat64File:ReadValue` | ported | `crates/pob-export/src/dat/store.rs` `DatStore::resolve` |
| `Dat64File:ReadCellText` | ported | `crates/pob-export/src/dat/text.rs` `cell_text` (via `Table::cell_text`) |
| `Dat64File:ReadValueText` | ported | `crates/pob-export/src/dat/text.rs` `value_text` |
| `Dat64File:ReadCellRaw` | ported | `crates/pob-export/src/dat/table.rs` `DatTable::cell_raw` |

### src/Export/Classes/DatFile.lua

Rust counterpart: none. 32-bit `.dat` reader; only created by `main:LoadDatFiles`, which is never called (`USE_DAT64 = true` in `Main.lua`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `dataTypes.*.read` (Bool, Int, UInt16, UInt, Interval, Float, String, Enum, Key) | not ported | 32-bit `.dat` format, never used (`USE_DAT64 = true`) |
| `DatFile:DatFile` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile: colMeta.__index` / `rowCache.__index` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:OnSpecChanged` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:GetRow` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:GetRowByIndex` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:Rows` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:GetRowList` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:ReadCell` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:ReadValue` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:ReadCellText` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:ReadValueText` | not ported | never used (`USE_DAT64 = true`) |
| `DatFile:ReadCellRaw` | not ported | never used (`USE_DAT64 = true`) |

### src/Export/Classes/DatListControl.lua

Rust counterpart: the table list of `crates/pob-export/src/browse/gui/mod.rs` (`pob-export browse`), and `crates/pob-export/src/browse/dump.rs` `list_tables` (`pob-export dat` without a table).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `DatListClass:DatListControl` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::table_list`; `crates/pob-export/src/browse/dump.rs` `list_tables` |
| `DatListClass:BuildFilteredList` | ported | `crates/pob-export/src/browse/model.rs` `Browser::table_list` |
| `DatListClass:GetRowValue` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::table_list`; `crates/pob-export/src/browse/dump.rs` `list_tables` (also prints row counts and spec coverage) |
| `DatListClass:OnSelect` | ported | `crates/pob-export/src/browse/model.rs` `Browser::select_table`; `crates/pob-export/src/main.rs` `Command::Dat` with a table name |
| `DatListClass:OnAnyKeyDown` | ported | `crates/pob-export/src/browse/gui/mod.rs` `next_starting_with` |
| `behaviour: type a letter to jump to the next table starting with it` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::typed_letter` / `next_starting_with` |

### src/Export/Classes/GGPKData.lua

Rust counterpart: `crates/pob-export/src/extract/mod.rs` (`Extractor`, bun or native bundle reader), `crates/pob-export/src/extract/needed.rs` (needed-file lists, identical to `GetNeededFiles`), `crates/pob-export/src/dat/store.rs` (`DatStore::load`), `crates/pob-export/src/scripts/enums.rs` (`write_all`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function scanDir` | not ported | never called |
| `GGPKClass:GGPKData` | ported | `crates/pob-export/src/extract/mod.rs` `Extractor::new`, `crates/pob-export/src/main.rs` `boot` (`--data` stands in for a DAT-files source) |
| `GGPKClass:CleanDir` | ported | `crates/pob-export/src/extract/mod.rs` `Extractor::clean_dir` (`extract --clean`, and the browse window's Re-extract / Ctrl+F5) |
| `GGPKClass:ExtractFilesWithBun` | not ported | never called (only the manifest variant is used) |
| `GGPKClass:ExtractFilesWithBunFromTable` | ported | `crates/pob-export/src/extract/mod.rs` `Extractor::extract_with_bun` (manifest on stdin), plus `extract_native` when the exe is absent |
| `GGPKClass:ExtractFiles` | ported | `crates/pob-export/src/extract/mod.rs` `Extractor::extract_needed`; enum tables via `crates/pob-export/src/scripts/enums.rs` `write_all` in `main.rs` `load_store` |
| `GGPKClass:ExtractList` | ported | `crates/pob-export/src/context.rs` `Ctx::extract_list` (no per-session already-extracted cache; files are re-extracted) |
| `GGPKClass:AddDat64Files` | ported | `crates/pob-export/src/dat/store.rs` `DatStore::load` ("Skipped N missing cached GGPK data files." in `main.rs` `load_store`) |
| `GGPKClass:AddDat64Files: sort comparator` | ported | `crates/pob-export/src/dat/store.rs` `DatStore::load` (`sort_by_key` lower-case) |
| `GGPKClass:GetNeededFiles` | ported | `crates/pob-export/src/extract/needed.rs` `DAT_FILES` / `IT_FILES` / `OT_PATTERNS` / `CSD_PATTERNS` |

### src/Export/Classes/GGPKSourceListControl.lua

Rust counterpart: `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup` and `crates/pob-export/src/browse/sources.rs` (`Settings`, `DatSource`) in `pob-export browse`. The other commands take `--game` / `--data` (env `POE2_DIR`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `GGPKSourceListClass:GGPKSourceListControl` | ported | `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::list` |
| `controls.new.onClick` | ported | `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::show` ("New") |
| `controls.delete.onClick` / `enabled` | ported | `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::show`, `crates/pob-export/src/browse/sources.rs` `Settings::delete` (not the last source) |
| `GGPKSourceListClass:EditDATSource` (label/ggpk/dat edit boxes, save/cancel) | ported | `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::edit_dialog` (game path and DAT path exclusive, Save enabled by `DatSource::is_complete`) |
| `behaviour: per-source spec file path ("Spec File location")` | ported | `crates/pob-export/src/browse/sources.rs` `DatSource::spec_path`, `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::edit_dialog` |
| `GGPKSourceListClass:OnSelDelete` | ported | `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::show` (Delete button) |
| `GGPKSourceListClass:GetRowValue` | ported | `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::list` (Name, Spec File Path) |
| `GGPKSourceListClass:OnSelClick` | ported | `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::list` |
| `behaviour: double-click a source to edit it` | ported | `crates/pob-export/src/browse/gui/sources.rs` `SourcesPopup::list` |

### src/Export/Classes/RowListControl.lua

Rust counterpart: `crates/pob-export/src/browse/gui/grid.rs` (the grid of `pob-export browse`), `crates/pob-export/src/browse/rows.rs` (columns, cell text, sorting), `crates/pob-export/src/browse/filter.rs` (row filter); `crates/pob-export/src/browse/dump.rs` `dump_table` is the text form (`pob-export dat <table> [--rows a-b] [--col Name]...`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `RowListClass:RowListControl` | ported | `crates/pob-export/src/browse/gui/grid.rs` `show`; `crates/pob-export/src/browse/dump.rs` `dump_table` |
| `RowListClass:BuildRows` | ported | `crates/pob-export/src/browse/filter.rs` `build_rows` (expression evaluated by `crates/pob-export/src/luadata` with the row as its environment) |
| `RowListClass:BuildColumns` | ported | `crates/pob-export/src/browse/rows.rs` `columns`, `crates/pob-export/src/browse/gui/grid.rs` `column_widths` (trailing-bytes column) |
| `RowListClass:GetRowValue` | ported | `crates/pob-export/src/browse/rows.rs` `cell_text` |
| `RowListClass:Draw` | ported | `crates/pob-export/src/browse/gui/grid.rs` `show` (visible rows only, "..." clipping, selected row, header colours) |
| `RowListClass:ReSort` | ported | `crates/pob-export/src/browse/rows.rs` `SortState::sort` (stable; numbers before text so the order is total) |
| `RowListClass:OnKeyUp` | ported | `crates/pob-export/src/browse/gui/grid.rs` `header_input` (middle-click and wheel column sizing); scrolling by `egui::ScrollArea` |
| `RowListClass:OnKeyUp: isScrollKey` | ported | `crates/pob-export/src/browse/gui/grid.rs` `header_input` (wheel steps of 10) |
| `RowListClass:OnKeyDown` | ported | `crates/pob-export/src/browse/gui/grid.rs` `show` (PageUp/PageDown) |
| `behaviour: click a sortable column header to sort` | ported | `crates/pob-export/src/browse/gui/grid.rs` `show`, `crates/pob-export/src/browse/model.rs` `Browser::sort_by` |
| `behaviour: hold ALT to show raw hex` | ported | `crates/pob-export/src/browse/gui/mod.rs` `BrowseApp::main_panel`, `crates/pob-export/src/browse/rows.rs` `cell_text` |
| `behaviour: middle-click header toggles fit-to-content / default width` | ported | `crates/pob-export/src/browse/gui/grid.rs` `header_input` / `fit_width` |
| `behaviour: mouse wheel over header widens/narrows column` | ported | `crates/pob-export/src/browse/gui/grid.rs` `header_input` |
| `behaviour: Shift+wheel scrolls horizontally, wheel scrolls vertically` | ported | `egui::ScrollArea` in `crates/pob-export/src/browse/gui/grid.rs` `show` (Shift is egui's horizontal scroll modifier) |
| `behaviour: PageUp/PageDown scroll a page` | ported | `crates/pob-export/src/browse/gui/grid.rs` `show` |
| `behaviour: header of the selected spec column highlighted` | ported | `crates/pob-export/src/browse/gui/grid.rs` `show` |

### src/Export/Classes/ScriptListControl.lua

Rust counterpart: `crates/pob-export/src/main.rs` `Command::Run` / `Command::Scripts`, `crates/pob-export/src/scripts/mod.rs` `SCRIPTS` / `run`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `ScriptListClass:ScriptListControl` | ported | `crates/pob-export/src/main.rs` `Command::Scripts` (lists the generators) |
| `ScriptListClass:GetRowValue` | ported | `crates/pob-export/src/main.rs` `Command::Scripts` |
| `ScriptListClass:OnSelClick` | ported | `crates/pob-export/src/main.rs` `Command::Run`, `crates/pob-export/src/scripts/mod.rs` `run` (errors printed, run continues) |
| `behaviour: double-click a script to run it` | ported | `pob-export run <script>` (`crates/pob-export/src/main.rs` `Command::Run`) |
| `behaviour: auto-clear output before running` | not ported | output pane replaced by the terminal |

### src/Export/Classes/SpecColListControl.lua

Rust counterpart: `crates/pob-export/src/browse/gui/spec_editor.rs` (`pob-export browse`, "Edit >>"), with the edits in `crates/pob-export/src/browse/model.rs` and spec.lua written by `crates/pob-export/src/dat/spec_doc.rs` `SpecDoc::save`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `SpecColListClass:SpecColListControl` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `column_list`; read-only header in `crates/pob-export/src/browse/dump.rs` `dump_table` |
| `SpecColListClass:GetRowValue` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `column_list` ("???" for unnamed columns) |
| `SpecColListClass:OnSelect` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `column_list`, `crates/pob-export/src/browse/model.rs` `Browser::select_col` |
| `SpecColListClass:OnOrderChange` | ported | `crates/pob-export/src/browse/model.rs` `Browser::move_col`, `crates/pob-export/src/dat/spec_doc.rs` `move_col` |
| `SpecColListClass:OnSelDelete` | ported | `crates/pob-export/src/browse/model.rs` `Browser::delete_col` |
| `behaviour: drag a column to reorder the spec` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `drag_reorder` |
| `behaviour: Delete/Backspace removes the selected column` | ported | `crates/pob-export/src/browse/gui/spec_editor.rs` `column_list` |

### src/Export/Scripts/assets.lua

Rust counterpart: `crates/pob-export/src/scripts/assets.rs` (uses `crates/pob-export/src/scripts/asset_sheets.rs`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function isValidSkillDisplayName` | ported | `crates/pob-export/src/scripts/assets.rs` `is_valid_display_name` |
| `local function commonMetadata` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `Meta::alias` |
| `local function getSheet` | ported | `crates/pob-export/src/scripts/assets.rs` `run` (separate `icons` / `backgrounds` sheets) |
| `assets.lua: extract uiimages1.txt and parse UI images` | ported | `crates/pob-export/src/scripts/assets.rs` `run` (`extract_list`, `parse_ui_images`) |
| `assets.lua: gem icon sheet from ActiveSkills` | ported | `crates/pob-export/src/scripts/assets.rs` `run` |
| `assets.lua: gem background sheet from SkillGems.HoverImage` | ported | `crates/pob-export/src/scripts/assets.rs` `run` |
| `assets.lua: write Data/Skills/SkillAssets.lua` | ported | `crates/pob-export/src/scripts/assets.rs` `write_assets` |
| `assets.lua: stacked gem sheet textures (Data/Skills/gem-*_<w>_<h>_<fmt>.dds.zst)` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `calculate_dds_pack` / `save_stack` (via `crates/pob-export/src/scripts/assets.rs` `dds_coords`) |
| `assets.lua: monster category sheet` | ported | `crates/pob-export/src/scripts/assets.rs` `monster_categories` |
| `assets.lua: write Data/Assets.lua` | ported | `crates/pob-export/src/scripts/assets.rs` `write_assets` |
| `assets.lua: stacked monster category texture (Assets/monster-categories_*.dds.zst)` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `calculate_dds_pack` / `save_stack` |

### src/Export/Scripts/bases.lua

Rust counterpart: `crates/pob-export/src/scripts/bases/mod.rs`, `base.rs`, `it_file.rs`, `rares.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `directiveTable.type` | ported | `crates/pob-export/src/scripts/bases/mod.rs` `template` |
| `directiveTable.subType` | ported | `crates/pob-export/src/scripts/bases/mod.rs` `template` |
| `directiveTable.forceShow` | ported | `crates/pob-export/src/scripts/bases/mod.rs` `template` |
| `directiveTable.forceHide` | ported | `crates/pob-export/src/scripts/bases/mod.rs` `template` |
| `directiveTable.socketLimit` | ported | `crates/pob-export/src/scripts/bases/mod.rs` `template` |
| `directiveTable.base` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write` / `write_entry` |
| `directiveTable.base: getBaseItemTags` | ported | `crates/pob-export/src/scripts/bases/it_file.rs` `tags` |
| `directiveTable.base: getMaximumQuality` | ported | `crates/pob-export/src/scripts/bases/it_file.rs` `max_quality` |
| `directiveTable.base: name fixes, duplicate/hidden checks, charmLimit, spirit, socketLimit` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write` / `write_entry` |
| `directiveTable.base: tags (incl. genesis_tree_*)` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write_tags` |
| `directiveTable.base: tags added by implicit mods (e.g. Grasping Mail)` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write_tags` |
| `directiveTable.base: implicits, charm slots, Spear Throw, inherent skills, variants` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write_implicits` / `granted_skill` |
| `directiveTable.base: implicit sort comparator` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write_implicits` |
| `directiveTable.base: weapon block` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write_weapon` |
| `directiveTable.base: armour block` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write_armour` |
| `directiveTable.base: flask/charm block` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write_flask` |
| `directiveTable.base: requirements` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write_entry` |
| `directiveTable.base: best base per type/subtype bookkeeping` | ported | `crates/pob-export/src/scripts/bases/base.rs` `write` (`Bases::best` / `Bases::all`) |
| `directiveTable.baseMatch` | ported | `crates/pob-export/src/scripts/bases/mod.rs` `base_match` |
| `directiveTable.baseGroup` | ported | `crates/pob-export/src/scripts/bases/rares.rs` `base_group` |
| `directiveTable.setBestBase` | ported | `crates/pob-export/src/scripts/bases/rares.rs` `set_best_base` |
| `directiveTable.setBase` | ported | `crates/pob-export/src/scripts/bases/rares.rs` `set_base` |
| `bases.lua: explicit #base pre-scan and Data/Bases/*.lua per item type` | ported | `crates/pob-export/src/scripts/bases/mod.rs` `run` |
| `bases.lua: Data/Rares.lua` | ported | `crates/pob-export/src/scripts/bases/mod.rs` `run` |

### src/Export/Scripts/bossData.lua

Rust counterpart: `crates/pob-export/src/scripts/boss_data.rs` (a no-op). The Lua has `goto exit` on line 6 ("temporarily disabled due to issues with game files"), so every definition below is skipped and nothing is written.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function calcSkillDamage` | not ported | dead code after `goto exit` (line 6) |
| `local function getStat` | not ported | dead code after `goto exit` (line 6) |
| `directiveTable.monsters.boss` | not ported | dead code after `goto exit` (line 6) |
| `directiveTable.skills.boss` | not ported | dead code after `goto exit` (line 6) |
| `directiveTable.skills.skill` | not ported | dead code after `goto exit` (line 6) |
| `directiveTable.skills.tooltip` | not ported | dead code after `goto exit` (line 6) |
| `directiveTable.skills.skillList` | not ported | dead code after `goto exit` (line 6) |
| `bossData.lua: Data/BossSkills.lua and Data/Bosses.lua` | not ported | dead code after `goto exit` (line 6); the script runs as a no-op in `crates/pob-export/src/scripts/boss_data.rs` `run` |

### src/Export/Scripts/buildplanner.lua

Rust counterpart: `crates/pob-export/src/scripts/buildplanner.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `buildplanner.lua: Data/InventorySlots.lua (slot map, flask/charm x offsets, missing-slot warning)` | ported | `crates/pob-export/src/scripts/buildplanner.rs` `run` |

### src/Export/Scripts/costs.lua

Rust counterpart: `crates/pob-export/src/scripts/costs.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `costs.lua: Data/Costs.lua (CostTypes rows, Ward rename, Soul cost entry)` | ported | `crates/pob-export/src/scripts/costs.rs` `run` |

### src/Export/Scripts/enums.lua

Rust counterpart: `crates/pob-export/src/scripts/enums.rs` (also run on every `run`/`dat` by `main.rs` `load_store`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function writeNum` | ported | `crates/pob-export/src/scripts/enums.rs` `encode` |
| `len` (global) | ported | `crates/pob-export/src/scripts/enums.rs` `encode` (slice length); never called elsewhere in `src/Export` |
| `local function writeEnum` | ported | `crates/pob-export/src/scripts/enums.rs` `write_all` / `encode` |
| `enums.lua: passiveSkillTypes, modDomains, modGenerationTypes, passiveNodeTypes` | ported | `crates/pob-export/src/scripts/enums.rs` tables + `write_all` |

### src/Export/Scripts/essence.lua

Rust counterpart: `crates/pob-export/src/scripts/essence.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `essence.lua: Data/Essence.lua` | ported | `crates/pob-export/src/scripts/essence.rs` `run` |
| `essence.lua: Data/LiquidEmotions.lua` | ported | `crates/pob-export/src/scripts/essence.rs` `run` |

### src/Export/Scripts/flavourText.lua

Rust counterpart: `crates/pob-export/src/scripts/flavour_text.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function normalizeId` | ported | `crates/pob-export/src/scripts/flavour_text.rs` `normalize_id` |
| `local function cleanAndSplit` | ported | `crates/pob-export/src/scripts/flavour_text.rs` `clean_and_split` |
| `flavourText.lua: unique name/origin lookup from UniqueStashLayout/UniqueOrigins` | ported | `crates/pob-export/src/scripts/flavour_text.rs` `run` |
| `flavourText.lua: Data/FlavourText.lua` | ported | `crates/pob-export/src/scripts/flavour_text.rs` `run` (`save_table_to_file`) |
| `flavourText.lua: print unmatched uniques` | ported | `crates/pob-export/src/scripts/flavour_text.rs` `run` (sorted instead of hash order) |

### src/Export/Scripts/legionPassives.lua

Rust counterpart: `crates/pob-export/src/scripts/legion_passives.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local fixDatErrors` | ported | `crates/pob-export/src/scripts/legion_passives.rs` `fixed_id` / `DAT_ERRORS` |
| `parseStats` (global) | ported | `crates/pob-export/src/scripts/legion_passives.rs` `parse_stats` |
| `parseStats: sd sort comparator` / `sortedStats comparator` | ported | `crates/pob-export/src/scripts/legion_passives.rs` `parse_stats` (`lua_sort`) |
| `legionPassives.lua: nodes from AlternatePassiveSkills (Immortal Ambition override, random oidx)` | ported | `crates/pob-export/src/scripts/legion_passives.rs` `run` (`math_random` reproduces LuaJIT's sequence) |
| `legionPassives.lua: legion group` | ported | `crates/pob-export/src/scripts/legion_passives.rs` `run` |
| `legionPassives.lua: additions from AlternatePassiveAdditions (name builder)` | ported | `crates/pob-export/src/scripts/legion_passives.rs` `run` / `addition_name` |
| `legionPassives.lua: Data/TimelessJewelData/LegionPassives.lua` | ported | `crates/pob-export/src/scripts/legion_passives.rs` `run` |

### src/Export/Scripts/minions.lua

Rust counterpart: `crates/pob-export/src/scripts/minions/mod.rs`, `object_type.rs`, `spawn.rs`, `stat_map.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function makeSkillMod` | ported | `crates/pob-export/src/scripts/minions/stat_map.rs` `SkillStatMap::load` (evaluates `Data/SkillStatMap.lua` with `luadata`) |
| `local function makeFlagMod` | ported | `crates/pob-export/src/scripts/minions/stat_map.rs` `SkillStatMap::load` |
| `local function makeSkillDataMod` | ported | `crates/pob-export/src/scripts/minions/stat_map.rs` `SkillStatMap::load` |
| `minions.lua: dofile Data/Global.lua + LoadModule SkillStatMap` | ported | `crates/pob-export/src/scripts/minions/stat_map.rs` `SkillStatMap::load` |
| `local function tableToString` | ported | `crates/pob-export/src/scripts/minions/stat_map.rs` `table_to_string` |
| `local function getOTStats` | ported | `crates/pob-export/src/scripts/minions/object_type.rs` `ot_stats` / `collect` |
| `directiveTable.monster` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `State::monster` |
| `directiveTable.limit` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `run` |
| `directiveTable.flags` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `run` |
| `directiveTable.mod` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `run` |
| `directiveTable.skill` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `run` |
| `directiveTable.emit` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `emit` |
| `directiveTable.emit: spawn locations (packs, additional/boss monsters, world areas, endgame maps)` | ported | `crates/pob-export/src/scripts/minions/spawn.rs` `SpawnIndex::build` / `locations` / `display_name` |
| `directiveTable.emit: stats block (life, resists, crit, damageFixup, weapons, reservations, category)` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `write_stats` |
| `directiveTable.emit: modList (Mods, SpecialMods, .ot stats, skillStatMap mods)` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `mod_stats` / `write_mod`, `stat_map.rs` `mod_call` |
| `directiveTable.spectre` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `run` (`"monster" \| "spectre"`) |
| `minions.lua: Data/Spectres.lua and Data/Minions.lua` | ported | `crates/pob-export/src/scripts/minions/mod.rs` `run` |

### src/Export/Scripts/miscdata.lua

Rust counterpart: `crates/pob-export/src/scripts/miscdata.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `miscdata.lua: monster tables from DefaultMonsterStats` | ported | `crates/pob-export/src/scripts/miscdata.rs` `write_misc` |
| `miscdata.lua: minionLevelTable` | ported | `crates/pob-export/src/scripts/miscdata.rs` `write_misc` |
| `miscdata.lua: gameConstants` | ported | `crates/pob-export/src/scripts/miscdata.rs` `write_misc` |
| `miscdata.lua: characterConstants / monsterConstants from .ot files (early return when missing)` | ported | `crates/pob-export/src/scripts/miscdata.rs` `write_ot_constants` / `write_misc` |
| `miscdata.lua: playerMinionIntrinsicStats` | ported | `crates/pob-export/src/scripts/miscdata.rs` `write_misc` |
| `miscdata.lua: totemLifeMult` | ported | `crates/pob-export/src/scripts/miscdata.rs` `totem_life_mult` |
| `miscdata.lua: skillTypeMap (commented out)` | not ported | commented out in Lua |
| `miscdata.lua: monsterVarietyLifeMult` | ported | `crates/pob-export/src/scripts/miscdata.rs` `write_variety_life_mult` |
| `miscdata.lua: mapLevelLifeMult, boss life/ailment mults` | ported | `crates/pob-export/src/scripts/miscdata.rs` `write_misc` |
| `miscdata.lua: hollowPalmAddedPhys, goldRespecPrices` | ported | `crates/pob-export/src/scripts/miscdata.rs` `write_misc` |
| `miscdata.lua: Data/CurrencyNames.lua` | ported | `crates/pob-export/src/scripts/miscdata.rs` `currency_names` |
| `miscdata.lua: Data/CharacterMeleeSkills.lua` | ported | `crates/pob-export/src/scripts/miscdata.rs` `character_melee_skills` |
| `miscdata.lua: Data/VerisiumCrafts.lua` | ported | `crates/pob-export/src/scripts/miscdata.rs` `verisium_crafts` |

### src/Export/Scripts/modScalability.lua

Rust counterpart: `crates/pob-export/src/scripts/mod_scalability.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `modScalability.lua: Data/ModScalability.lua` | ported | `crates/pob-export/src/scripts/mod_scalability.rs` `run` (uses `StatDescriber::describe_scalability`) |

### src/Export/Scripts/mods.lua

Rust counterpart: `crates/pob-export/src/scripts/mods.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `table.containsId` | not ported | defined but never called (`uModsToText.lua` only tests that it exists; that check is `crates/pob-export/src/scripts/mod.rs` `has_run`) |
| `local function getSpawnWeightTag` | ported | `crates/pob-export/src/scripts/mods.rs` `spawn_weight_tag` |
| `local function writeMods` | ported | `crates/pob-export/src/scripts/mods.rs` `write_mods` |
| `writeMods: missing-stat report` | ported | `crates/pob-export/src/scripts/mods.rs` `report_missing` |
| `writeMods: entry fields (type, affix, stats, statOrder, weights, tags, modTags, nodeType)` | ported | `crates/pob-export/src/scripts/mods.rs` `write_mods` |
| `writeMods: tradeHashes (radius jewel prefixes, HashStats)` | ported | `crates/pob-export/src/scripts/mods.rs` `trade_hashes` |
| `mods.lua: ModItem/ModCorrupted/ModFlask/ModCharm/ModJewel/ModIncursionLimb/ModItemExclusive/ModVeiled filters` | ported | `crates/pob-export/src/scripts/mods.rs` filter table (ModJewel's `Domains.FlaskCharm1` clause is nil in Lua and dropped) |

### src/Export/Scripts/pantheons.lua

Rust counterpart: `crates/pob-export/src/scripts/pantheons.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `pantheons.lua: Data/Pantheons.lua` | ported | `crates/pob-export/src/scripts/pantheons.rs` `run` |

### src/Export/Scripts/passivetree.lua

Rust counterpart: `crates/pob-export/src/scripts/passivetree/mod.rs` (`run`, `Gen`), `psg.rs` (graph parser), `nodes.rs` (groups/nodes), `tree.rs` (constants, ascendancy layout, output), `lines.rs` (orbit line art).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function CalcOrbitAngles` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `orbit_angles` |
| `local function bits` | ported | `crates/pob-export/src/scripts/passivetree/psg.rs` `to_float` |
| `local function toFloat` | ported | `crates/pob-export/src/scripts/passivetree/psg.rs` `to_float` |
| `local function getInt` | ported | `crates/pob-export/src/scripts/passivetree/psg.rs` reader `int` |
| `local function getLong` | ported | `crates/pob-export/src/scripts/passivetree/psg.rs` reader `long` |
| `local function getFloat` | ported | `crates/pob-export/src/scripts/passivetree/psg.rs` reader + `to_float` |
| `local function getUint16` | ported | `crates/pob-export/src/scripts/passivetree/psg.rs` reader `uint16` |
| `local function round_to` | ported | `crates/pob-export/src/scripts/passivetree/nodes.rs` `generate_groups` (`lua_util::round`) |
| `local function print_table` | not ported | debug helper; its calls are commented out |
| `passivetree.lua: tree lookup, psg + uiimages extraction, psg parse (version 3 check)` | ported | `crates/pob-export/src/scripts/passivetree/mod.rs` `run`, `psg.rs` `parse` |
| `local function commonMetadata` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `Meta::alias` |
| `passivetree.lua: connection line files (linesFiles / linesDds)` | ported | `crates/pob-export/src/scripts/passivetree/lines.rs` `lines_files` / `dds_list` |
| `local function getSheet` | ported | `crates/pob-export/src/scripts/passivetree/mod.rs` `Gen::add` |
| `passivetree.lua: tree frames, ascendancy middle, start node, main circles` | ported | `crates/pob-export/src/scripts/passivetree/mod.rs` `Gen::add_tree_art` |
| `passivetree.lua: jewel, unique jewel and legion art` | ported | `crates/pob-export/src/scripts/passivetree/mod.rs` `Gen::add_jewel_and_legion_art` |
| `passivetree.lua: classes and ascendancies (replacements, frames)` | ported | `crates/pob-export/src/scripts/passivetree/mod.rs` `Gen::generate_classes` / `class_ascendancies` |
| `passivetree.lua: base attributes` | ported | `crates/pob-export/src/scripts/passivetree/mod.rs` `Gen::generate_attributes` |
| `passivetree.lua: groups and nodes (kinds, sinister sockets, ascendancy nodes, frame art, unlock constraints, stats + missingStats, mastery, attributes, granted skills, points, oils, class/ascendancy switches, classesStart, multiple choice, free allocate, connections, bounds)` | ported | `crates/pob-export/src/scripts/passivetree/nodes.rs` `generate_groups` / `node` / `describe_node` and helpers |
| `passivetree.lua: TreeData/0_5/missingStats.txt` | ported | `crates/pob-export/src/scripts/passivetree/mod.rs` `Gen::finish` |
| `passivetree.lua: jewel slots, skillsPerOrbit, orbit angles` | ported | `crates/pob-export/src/scripts/passivetree/mod.rs` `Gen::finish`, `tree.rs` `set_orbit_constants` |
| `passivetree.lua: ascendancy positioning` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `position_ascendancies` |
| `passivetree.lua: replaced ascendancy positions` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `fix_replacements` |
| `passivetree.lua: sprite coordinates (extractSheetFiles + calculateDDSPack)` | ported | `crates/pob-export/src/scripts/passivetree/mod.rs` `Gen::finish` |
| `passivetree.lua: stacked sheet textures (TreeData/0_5/<sheet>_<w>_<h>_<fmt>.dds.zst)` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `calculate_dds_pack` / `save_stack` (from `crates/pob-export/src/scripts/passivetree/mod.rs`) |
| `passivetree.lua: nvtt DDS-to-PNG conversion of line textures` | ported | `crates/pob-export/src/scripts/passivetree/lines.rs` `convert_dds_to_png` (decoded in Rust; `export_lines.bat` is still written) |
| `passivetree.lua: GIMP line extraction scripts (generateAssets = false)` | ported | `crates/pob-export/src/scripts/passivetree/lines.rs` `extract_lines_from_image` (written, not run, as in Lua) |
| `passivetree.lua: line assets in tree.assets` | ported | `crates/pob-export/src/scripts/passivetree/lines.rs` `add_assets` |
| `passivetree.lua: TreeData/0_5/tree.lua` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `write` |
| `passivetree.lua: TreeData/0_5/tree.json` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `write` (`dkjson::encode`) |

### src/Export/Scripts/passivetree_ggg.lua

Rust counterpart: `crates/pob-export/src/scripts/passivetree_ggg.rs` (shares `crates/pob-export/src/scripts/passivetree/tree.rs` and `lines.rs`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function sortKeyNumeric` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `position_ascendancies` (group order), `crates/pob-export/src/scripts/passivetree_ggg.rs` `sorted` |
| `local function arcDirection` | ported | `crates/pob-export/src/scripts/passivetree_ggg.rs` `arc_direction` |
| `local function CalcOrbitAngles` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `orbit_angles` |
| `local function baseTree` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `Tree` / `constants` / `node_overlays` |
| `passivetree_ggg.lua: read and decode TreeData/data.json` | ported | `crates/pob-export/src/scripts/passivetree_ggg.rs` `run` (`dkjson::decode`) |
| `passivetree_ggg.lua: jewelSlots` | ported | `crates/pob-export/src/scripts/passivetree_ggg.rs` `run` |
| `passivetree_ggg.lua: classes and ascendancies` | ported | `crates/pob-export/src/scripts/passivetree_ggg.rs` `Gen::build_classes` |
| `passivetree_ggg.lua: groups` | ported | `crates/pob-export/src/scripts/passivetree_ggg.rs` `Gen::build_groups` |
| `passivetree_ggg.lua: nodes (ascendancy start, jewel slots, flavour, stats, attributes, classesStart, connections, unlock constraints)` | ported | `crates/pob-export/src/scripts/passivetree_ggg.rs` `Gen::build_nodes` / `node_fields` / `finish_node` / `connections` |
| `passivetree_ggg.lua: isSwitchable / overridePairs` | ported | `crates/pob-export/src/scripts/passivetree_ggg.rs` `Gen::apply_overrides` / `override_pairs` |
| `passivetree_ggg.lua: skillsPerOrbit / orbit angles` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `set_orbit_constants` |
| `passivetree_ggg.lua: ascendancy positioning` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `position_ascendancies` |
| `passivetree_ggg.lua: replaced ascendancy positions` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `fix_replacements` |
| `passivetree_ggg.lua: spriteCoords from assets/*.json and copying the sheet images` | ported | `crates/pob-export/src/scripts/passivetree_ggg.rs` `sprite_coords` |
| `passivetree_ggg.lua: orbit line assets table` | ported | `crates/pob-export/src/scripts/passivetree/lines.rs` `add_orbit_assets` |
| `passivetree_ggg.lua: TreeData/0_5/tree.lua` | ported | `crates/pob-export/src/scripts/passivetree/tree.rs` `write` (no JSON, as in Lua) |

### src/Export/Scripts/skillGemList.lua

Rust counterpart: `crates/pob-export/src/scripts/skill_gem_list.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function grantedEffectString` | ported | `crates/pob-export/src/scripts/skill_gem_list.rs` `granted_effect_stub` / `entry` |
| `skillGemList.lua: per-colour active/support/disabled lists (unused filters, base gem lookup)` | ported | `crates/pob-export/src/scripts/skill_gem_list.rs` `collect` / `is_unused` / `base_skill_gem` / `gem_colour_name` |
| `skillGemList.lua: Export/Skills/SkillGems.txt` | ported | `crates/pob-export/src/scripts/skill_gem_list.rs` `run` |
| `skillGemList.lua: Export/Skills/SkillGemsExport.txt` | ported | `crates/pob-export/src/scripts/skill_gem_list.rs` `run` |

### src/Export/Scripts/skills.lua

Rust counterpart: `crates/pob-export/src/scripts/skills/mod.rs`, `skill.rs`, `stat_set.rs`, `stat_check.rs`, `gems.rs`, `row_lists.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `skills.lua: skillTypeMap from ActiveSkillType` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `map_ast` |
| `local function mapAST` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `map_ast` |
| `local function cleanAndSplit` | ported | `crates/pob-export/src/scripts/skills/skill.rs` `clean_and_split` |
| `checkModInStatDescription` (global) | ported | `crates/pob-export/src/scripts/skills/stat_check.rs` `contains` / `load` |
| `directiveTable.noGem` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `directive` |
| `directiveTable.hideFromSideBar` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `directive` |
| `directiveTable.addSkillTypes` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `directive` |
| `directiveTable.skill` | ported | `crates/pob-export/src/scripts/skills/skill.rs` `skill` (header, gem lookup, types, quality stats, levels) |
| `directiveTable.skillEnd` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `skill_end` |
| `directiveTable.set` | ported | `crates/pob-export/src/scripts/skills/stat_set.rs` `set` |
| `directiveTable.from` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `directive` |
| `directiveTable.minionList` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `directive` |
| `directiveTable.flags` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `directive` |
| `directiveTable.baseMod` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `directive` |
| `directiveTable.mods` | ported | `crates/pob-export/src/scripts/skills/stat_set.rs` `mods` / `write_stats` / `write_levels` |
| `directiveTable.mods: validate stats against stat descriptions` | ported | `crates/pob-export/src/scripts/skills/stat_set.rs` `validate_stats` |
| `skills.lua: Data/Skills/*.lua from the nine templates` | ported | `crates/pob-export/src/scripts/skills/mod.rs` `run` (`TEMPLATES`) |
| `skills.lua: Data/Gems.lua` | ported | `crates/pob-export/src/scripts/skills/gems.rs` `write` / `write_gem` / `weapon_requirement` |

### src/Export/Scripts/soulcores.lua

Rust counterpart: `crates/pob-export/src/scripts/soulcores.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `classMap` (global table) | ported | `crates/pob-export/src/scripts/soulcores.rs` `CLASS_MAP` |
| `table.containsId` | not ported | defined but never called (`uModsToText.lua` only tests that it exists; see `crates/pob-export/src/scripts/mod.rs` `has_run`) |
| `directiveTable.type` | ported | `crates/pob-export/src/scripts/soulcores.rs` `run` (state.type is never read, so ignored) |
| `directiveTable.base` | ported | `crates/pob-export/src/scripts/soulcores.rs` `write_base` / `mod_lines` / `trade_hashes` / `write_mod_line` |
| `directiveTable.baseMatch` | ported | `crates/pob-export/src/scripts/soulcores.rs` `base_match` |
| `soulcores.lua: directive loop over Bases/soulcore.txt, Data/ModRunes.lua` | ported | `crates/pob-export/src/scripts/soulcores.rs` `run` |

### src/Export/Scripts/spectreList.lua

Rust counterpart: `crates/pob-export/src/scripts/spectre_list.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `spectreList.lua: imported spectre ids from Data/Spectres.lua` | ported | `crates/pob-export/src/scripts/spectre_list.rs` `imported_spectre_ids` |
| `spectreList.lua: spectre candidate filter, duplicates, not imported` | ported | `crates/pob-export/src/scripts/spectre_list.rs` `run` / `is_spectre_candidate` |
| `spectreList.lua: Export/Minions/SpectreList.txt` | ported | `crates/pob-export/src/scripts/spectre_list.rs` `run` / `write_list` |

### src/Export/Scripts/spectreSkillCheck.lua

Rust counterpart: `crates/pob-export/src/scripts/spectre_skill_check.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function loadSkillFile` | ported | `crates/pob-export/src/scripts/spectre_skill_check.rs` `run` |
| `spectreSkillCheck.lua: parse Data/Spectres.lua skill lists` | ported | `crates/pob-export/src/scripts/spectre_skill_check.rs` `parse_spectres` |
| `spectreSkillCheck.lua: report spectres without a known skill` | ported | `crates/pob-export/src/scripts/spectre_skill_check.rs` `run` (sorted instead of hash order) |

### src/Export/Scripts/statdesc.lua

Rust counterpart: `crates/pob-export/src/scripts/statdesc.rs` (shares the line grammar in `crates/pob-export/src/statdesc/parse.rs`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function processStatFile` | ported | `crates/pob-export/src/scripts/statdesc.rs` `process_stat_file` / `to_lit` |
| `processStatFile: processLine` | ported | `crates/pob-export/src/scripts/statdesc.rs` `parse` |
| `statdesc.lua: the ten top-level stat files` | ported | `crates/pob-export/src/scripts/statdesc.rs` `STAT_FILES` / `run` |
| `statdesc.lua: specific_skill_stat_descriptions/*.csd` | ported | `crates/pob-export/src/scripts/statdesc.rs` `run` (`list_dir`) |
| `scandir` (global) | ported | `crates/pob-export/src/paths.rs` `list_dir` (directories) |
| `statdesc.lua: per-skill subfolders (Specific_Skill_Stat_Descriptions/<dir>_<file>.lua)` | ported | `crates/pob-export/src/scripts/statdesc.rs` `run` |
| `statdesc.lua: nk print loop` | not ported | its body is commented out |

### src/Export/Scripts/uModsToText.lua

Rust counterpart: `crates/pob-export/src/scripts/u_mods_to_text/mod.rs` and `unique.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `uModsToText.lua: dofile Scripts/mods.lua when table.containsId is unset` | ported | `crates/pob-export/src/scripts/u_mods_to_text/mod.rs` `run` (`has_run(["mods", "soulcores"])`) |
| `local function getCatalystTagPrefix` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `catalyst_tag_prefix` |
| `local function appendMods` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `Exporter::finish` |
| `local function stripLineTags` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `strip_line_tags` |
| `local function isGrantedSkillLine` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `is_granted_skill_line` |
| `local function writeLines` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `write_lines` |
| `uModsToText.lua: item bases by name from Data/Bases/*.lua` | ported | `crates/pob-export/src/scripts/u_mods_to_text/mod.rs` `load_item_bases` / `item_base` |
| `uModsToText.lua: load ModItemExclusive / ModVeiled` | ported | `crates/pob-export/src/scripts/u_mods_to_text/mod.rs` `load_mods` |
| `uModsToText.lua: unique finish on "]]," (req level, base implicits, variant implicits, granted skills, sorted mods, post lines)` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `Exporter::export` / `finish` (catalyst `{tags:...}` prefixes for amulets, rings and jewels) |
| `uModsToText.lua: mod-id lines (legacy ranges, unscalable/catalyst/fractured/desecrated prefixes, granted skills)` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `body_line` / `describe_legacy` / `link_variant_implicit` |
| `uModsToText.lua: literal lines (mirrored, implicits, Requires, base detection)` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `literal_line` |
| `uModsToText.lua: header specs (Requires Level, Base Implicits, Implicits)` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `Exporter::export` |
| `uModsToText.lua: Data/Uniques/*.lua` | ported | `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `Exporter::export` |

### src/Export/Scripts/worldAreas.lua

Rust counterpart: `crates/pob-export/src/scripts/world_areas.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `worldAreas.lua: imported spectre names from Data/Spectres.lua` | ported | `crates/pob-export/src/scripts/world_areas.rs` `imported_spectre_names` |
| `worldAreas.lua: pack id -> monsters` | ported | `crates/pob-export/src/scripts/world_areas.rs` `pack_monsters` |
| `local function addIfSpectre` | ported | `crates/pob-export/src/scripts/world_areas.rs` `pack_monsters` |
| `worldAreas.lua: area -> monsters, endgame maps` | ported | `crates/pob-export/src/scripts/world_areas.rs` `run` |
| `worldAreas.lua: flavour text descriptions (hideout second line dropped)` | ported | `crates/pob-export/src/scripts/world_areas.rs` `map_description` |
| `worldAreas.lua: Data/WorldAreas.lua` | ported | `crates/pob-export/src/scripts/world_areas.rs` `run` / `write_area` |

### src/Export/Scripts/ScriptResources/AssetSheets.lua

Rust counterpart: `crates/pob-export/src/scripts/asset_sheets.rs` (textures read, stacked and saved by `crates/pob-export/src/dds/texture.rs`).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `assetSheets.extractSheetFiles` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `extract_sheet_files` |
| `assetSheets.newSheet` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `new_sheet` (`startWidth` / `saturation` dropped; unused by the Lua) |
| `assetSheets.addToSheet` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `add_to_sheet` |
| `assetSheets.calculateDDSPack` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `calculate_dds_pack` (stacks with `crates/pob-export/src/dds/texture.rs` `Texture::stack` and saves `<sheet>_<w>_<h>_<fmt>.dds.zst`) |
| `assetSheets.parseUIImages` | ported | `crates/pob-export/src/scripts/asset_sheets.rs` `parse_ui_images` |

### src/Export/Scripts/ScriptResources/CorruptedModWeights.lua

Rust counterpart: none. Pure data table (corrupted mod blacklists/weights).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `CorruptedModWeights.lua` (data table) | not ported | no Lua script in `src/` loads it and no Rust script consumes it |

### src/Export/Scripts/ScriptResources/FlaskModWeights.lua

Rust counterpart: none. Pure data table (life/mana flask mod type lists).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `FlaskModWeights.lua` (data table) | not ported | no Lua script in `src/` loads it and no Rust script consumes it |

### src/Export/Scripts/ScriptResources/JewelModWeights.lua

Rust counterpart: none. Pure data table (jewel mod types per attribute).

| Lua function | Status | Rust location / reason |
|---|---|---|
| `JewelModWeights.lua` (data table) | not ported | no Lua script in `src/` loads it and no Rust script consumes it |

### src/Export/Tree/gimpbatch/gimp_batch.lua

Rust counterpart: `crates/pob-export/src/scripts/passivetree/lines.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function escape_path` | ported | `crates/pob-export/src/scripts/passivetree/lines.rs` `double_backslashes` |
| `local function standard_path` | not ported | never called |
| `module.combine_images_to_sprite` | not ported | never called |
| `module.extract_lines_from_image` | ported | `crates/pob-export/src/scripts/passivetree/lines.rs` `extract_lines_from_image` (writes the .scm files and log; GIMP is not run, matching `generateAssets = false` in `passivetree.lua`) |

### src/Export/Tree/nvtt.lua

Rust counterpart: `crates/pob-export/src/scripts/passivetree/lines.rs`.

| Lua function | Status | Rust location / reason |
|---|---|---|
| `local function escape_path` | ported | `crates/pob-export/src/scripts/passivetree/lines.rs` `backslashes` |
| `module.ExportDDSToPng` | ported | `crates/pob-export/src/scripts/passivetree/lines.rs` `export_dds_to_png` (batch file) and `convert_dds_to_png` (the conversion nvtt performs, decoded with `crates/pob-export/src/dds/decode.rs`) |

### src/Export/Uniques/*.lua

Rust counterpart: `crates/pob-export/src/scripts/u_mods_to_text/unique.rs` `Exporter::export`, which reads `Export/Uniques/<name>.lua` for every name in `crates/pob-export/src/scripts/u_mods_to_text/mod.rs` `ITEM_TYPES` (same 29 names as the Lua `itemTypes`) and writes `Data/Uniques/<name>.lua`.

| Lua file | Status | Rust location / reason |
|---|---|---|
| `amulet.lua` | ported | `u_mods_to_text` (catalyst tags) |
| `axe.lua` | ported | `u_mods_to_text` |
| `belt.lua` | ported | `u_mods_to_text` |
| `body.lua` | ported | `u_mods_to_text` |
| `boots.lua` | ported | `u_mods_to_text` |
| `bow.lua` | ported | `u_mods_to_text` |
| `claw.lua` | ported | `u_mods_to_text` |
| `crossbow.lua` | ported | `u_mods_to_text` |
| `dagger.lua` | ported | `u_mods_to_text` |
| `fishing.lua` | ported | `u_mods_to_text` |
| `flail.lua` | ported | `u_mods_to_text` |
| `flask.lua` | ported | `u_mods_to_text` |
| `focus.lua` | ported | `u_mods_to_text` |
| `gloves.lua` | ported | `u_mods_to_text` |
| `helmet.lua` | ported | `u_mods_to_text` |
| `incursionlimb.lua` | ported | `u_mods_to_text` |
| `jewel.lua` | ported | `u_mods_to_text` |
| `mace.lua` | ported | `u_mods_to_text` |
| `quiver.lua` | ported | `u_mods_to_text` |
| `ring.lua` | ported | `u_mods_to_text` (catalyst tags) |
| `sceptre.lua` | ported | `u_mods_to_text` |
| `shield.lua` | ported | `u_mods_to_text` |
| `soulcore.lua` | ported | `u_mods_to_text` |
| `spear.lua` | ported | `u_mods_to_text` |
| `staff.lua` | ported | `u_mods_to_text` |
| `sword.lua` | ported | `u_mods_to_text` |
| `talisman.lua` | ported | `u_mods_to_text` |
| `traptool.lua` | ported | `u_mods_to_text` |
| `wand.lua` | ported | `u_mods_to_text` |

## Data modules (src/Data, src/TreeData)

### src/Data/** and src/TreeData/** (data modules)

Data-only modules are covered by the data pipeline: `pob-export json` converts them into `data/*.json`
(see `data/README.md`), and `crates/pob-export/tests/json_parity.rs` checks the conversion byte for byte.
This table confirms, for each module, which JSON file it becomes and which Rust code loads that file at runtime
(the Lua loader is `src/Modules/Data.lua`).

| Lua data module | Status | JSON / Rust consumer or reason |
|---|---|---|
| `Data/Assets.lua` | ported | `crates/pob-data/src/assets.rs` `AssetAtlas::load_assets` (`GameData::assets`) |
| `Data/Bases/<type>.lua` (27 types in `Data.lua` `itemTypes`) | ported | `data/bases/<type>.json`, `crates/pob-data/src/lib.rs` `load_item_bases` |
| `Data/Bases/traptool.lua` | not ported | not in `Data.lua`'s `itemTypes`, so the Lua app never loads it either |
| `Data/BossSkills.lua` | ported | `data/boss_skills.json`, `crates/pob-build/src/config/options/enemy.rs` `boss_skills`, `crates/pob-app/src/tabs/config/tooltip.rs` `boss_skills_tooltip`; `bossSkillsList` is in `constants.json` |
| `Data/Bosses.lua` | ported | `data/bosses.json` is generated; the only Lua use is deriving `data.bossStats`, which Rust reads precomputed from the hand-maintained `data/constants.json` (`crates/pob-build/src/config/options/enemy.rs`), so it does not follow edits to `Bosses.lua` |
| `Data/CharacterMeleeSkills.lua` | ported | `data/character_melee_skills.json`, `crates/pob-data/src/lib.rs` |
| `Data/ClusterJewels.lua` | not ported | `data/cluster_jewels.json` is generated but unread; the Lua app never assigns `data.clusterJewels` either (Rust `SpecItems::cluster_notable_sort_order` returns `None`, matching the nil table) |
| `Data/Costs.lua` | ported | `data/costs.json`, `crates/pob-data/src/lib.rs` |
| `Data/CurrencyNames.lua` | ported | `data/currency_names.json`, `crates/pob-trade/src/data.rs` |
| `Data/Essence.lua` | ported | `data/essences.json`, `crates/pob-data/src/lib.rs` |
| `Data/FlavourText.lua` | ported | `data/flavour_text.json`, `crates/pob-app/src/tabs/items/tooltip/mod.rs` |
| `Data/Gems.lua` | ported | `data/gems.json`, `crates/pob-data/src/lib.rs` |
| `Data/Global.lua` | ported | `ModFlag`, `KeywordFlag`, `SkillType` constants written as Rust code in `crates/pob-core` |
| `Data/InventorySlots.lua` | ported | `data/inventory_slots.json`, `crates/pob-app/src/tabs/import/planner/mod.rs` |
| `Data/LiquidEmotions.lua` | ported | `data/liquid_emotions.json`, `crates/pob-app/src/tabs/items/popups/modifier_sources.rs` |
| `Data/Minions.lua` | ported | `data/minions.json`, `crates/pob-data/src/lib.rs` `load_minions` |
| `Data/Misc.lua` | ported | `data/misc.json`, `crates/pob-data/src/lib.rs` |
| `Data/ModCache.lua` | not ported | Lua's precomputed `modLib.parseModCache`; Rust runs `pob-modparser` directly, no cache needed |
| `Data/ModCharm.lua`, `ModCorrupted`, `ModFlask`, `ModIncursionLimb`, `ModItem`, `ModItemExclusive`, `ModJewel`, `ModMap`, `ModRunes`, `ModVeiled` | ported | `data/mods/<kind>.json`, `crates/pob-data/src/lib.rs` (`item_mods`) |
| `Data/ModScalability.lua` | ported | `data/mod_scalability.json`, `crates/pob-data/src/lib.rs` |
| `Data/Pantheons.lua` | not ported | `data/pantheons.json` is generated but unread; the Lua app never loads `Data/Pantheons` either (PoE1 leftover) |
| `Data/QueryMods.lua` | ported | `data/query_mods.json`, `crates/pob-trade/src/data.rs` |
| `Data/QuestRewards.lua` | ported | `data/quest_rewards.json`, `crates/pob-app/src/build/progress.rs`, `crates/pob-build/src/config/options/quest.rs` |
| `Data/Rares.lua` | ported | `data/rares.json`, `crates/pob-data/src/lib.rs` |
| `Data/SkillStatMap.lua` | ported | `data/skill_stat_map.json`, `crates/pob-data/src/lib.rs` |
| `Data/Skills/<file>.lua` (9 files) | ported | `data/skills/<file>.json`, `crates/pob-data/src/lib.rs` |
| `Data/Skills/SkillAssets.lua` | ported | `crates/pob-data/src/assets.rs` `AssetAtlas::load_skill_assets` (`GameData::skill_assets`) |
| `Data/Spectres.lua` | ported | `data/spectres.json`, `crates/pob-data/src/lib.rs` `load_minions` |
| `Data/StatDescriptions/**/*.lua` (764 files) | ported | `data/stat_descriptions/**` (764 files), `crates/pob-data/src/stat_describer.rs` |
| `Data/TimelessJewelData/*.lua` (3 files) | ported | `data/timeless_jewels/*.json`, `crates/pob-tree/src/tree/mod.rs` |
| `Data/TradeSiteStats.lua` | ported | `data/trade_site_stats.json`, `crates/pob-trade/src/data.rs` |
| `Data/Uniques/<type>.lua` (27 types in `itemTypes`) | ported | `data/uniques/<type>.json`, `crates/pob-data/src/lib.rs` |
| `Data/Uniques/soulcore.lua`, `tincture.lua`, `traptool.lua` | not ported | not in `itemTypes`; the Lua app never loads them (all three are empty) |
| `Data/Uniques/Special/race.lua` | ported | `data/uniques_race.json`, `crates/pob-data/src/lib.rs` |
| `Data/Uniques/Special/Generated.lua` | ported | built by code at load time in Lua; Rust reads the hand-maintained `data/uniques_generated.json` (`crates/pob-data/src/lib.rs`) |
| `Data/Uniques/Special/New.lua` | not ported | empty table (`data.uniques.new = {}`) |
| `Data/VerisiumCrafts.lua` | ported | `data/verisium_crafts.json`, `crates/pob-data/src/lib.rs` (`runeforging_crafts`) |
| `Data/WorldAreas.lua` | ported | `data/world_areas.json`, `crates/pob-app/src/build/spectre_library/lists.rs` |
| `TreeData/<version>/tree.lua` (0_1 to 0_5) | ported | `data/tree/<version>.json`, `crates/pob-tree` |
| `TreeData/legion/tree-legion.lua` | ported | `data/tree/legion.json`, `crates/pob-tree` |

## Busted specs (spec/)

### spec/System/TestAilments_spec.lua

Rust equivalent: `crates/pob-engine/tests/offence_parity.rs` (plus `crates/pob-modparser/tests/parity.rs`); ailment chances are only covered where a parity case happens to use the skill, and none of the cases has the custom mods these tests add.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestAilments > maximum shock value` | not ported | commented out in Lua (TODO, shock not supported) |
| `TestAilments > bleed is buffed by bleed chance` | not ported | commented out in Lua (TODO) |
| `TestAilments > does not double count chaos damage taken for chaos poison` | ported | `crates/pob-engine/tests/spec_ailments.rs` `does_not_double_count_chaos_damage_taken_for_chaos_poison` |
| `TestAilments > uses damage after enemy resistance for the chance to Shock` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` ("spell caster" case: Spark against a Pinnacle boss's resistances, ShockChanceOnHit compared) |
| `TestAilments > adds Flammability from other hits in the last 8 seconds to the chance to Ignite` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` ("spell caster" Fireball and "fire ailments" cases, IgniteChanceOnHit compared) |
| `TestAilments > parses magnitude of elemental ailments you inflict` | ported | `crates/pob-engine/tests/spec_ailments.rs` `parses_magnitude_of_elemental_ailments_you_inflict` |
| `TestAilments > parses minion magnitude of damaging ailments` | ported | `crates/pob-modparser/tests/parity.rs` `fn parse_mod_matches_lua` (corpus contains "Minions have (35-45)% increased Magnitude of Damaging Ailments") |
| `TestAilments > applies magnitude of elemental ailments with spells to spell ignite and shock` | ported | `crates/pob-engine/tests/spec_ailments.rs` `applies_magnitude_of_elemental_ailments_with_spells_to_spell_ignite_and_shock` |

### spec/System/TestAttacks_spec.lua

Rust equivalent: `crates/pob-engine/tests/offence_parity.rs`, `crates/pob-engine/tests/perform_parity.rs`, `crates/pob-cli/tests/oracle_parity.rs`; they cover base weapon crit and dual-wield alternating hits only. No parity case uses custom mods, crit-damage affixes, forced outcomes, Mace Strike double hits or the skills these tests pick.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestAttacks > creates an item and has the correct crit chance` | ported | `crates/pob-cli/tests/oracle_parity.rs` `fn calc_json_matches_lua_main_output` ("unarmed default" and "bow attacks" cases compare CritChance of unarmed and bow-base attacks) |
| `TestAttacks > adds attack damage of any type equal to a percentage of maximum life` | ported | `crates/pob-engine/tests/spec_attacks.rs` `adds_attack_damage_of_any_type_equal_to_a_percentage_of_maximum_life` |
| `TestAttacks > creates an item and has the correct crit multi` | ported | `crates/pob-engine/tests/spec_attacks.rs` `creates_an_item_and_has_the_correct_crit_multi` |
| `TestAttacks > local Critical Damage Bonus on a weapon does not apply to spells (issue #2199)` | ported | `crates/pob-engine/tests/spec_attacks.rs` `local_critical_damage_bonus_on_a_weapon_does_not_apply_to_spells_issue_2199` |
| `TestAttacks > Herald of Blood explosion is affected by increased Area of Effect for Attacks (issue #2573)` | ported | `crates/pob-engine/tests/spec_attacks.rs` `herald_of_blood_explosion_is_affected_by_increased_area_of_effect_for_attacks_issue_2573` |
| `TestAttacks > correctly converts spell damage per stat to attack damage` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_converts_spell_damage_per_stat_to_attack_damage` |
| `TestAttacks > correctly calculates increased damage with gemling integrated efficiency` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_calculates_increased_damage_with_gemling_integrated_efficiency` |
| `TestAttacks > correctly calculates crit chance with gemling integrated efficiency` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_calculates_crit_chance_with_gemling_integrated_efficiency` |
| `TestAttacks > correctly calculates increased skill speed with gemling integrated efficiency` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_calculates_increased_skill_speed_with_gemling_integrated_efficiency` |
| `TestAttacks > correctly calculates critical hit damage` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_calculates_critical_hit_damage` |
| `TestAttacks > correctly calculates critical hit damage with static values` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_calculates_critical_hit_damage_with_static_values` |
| `TestAttacks > matches in-game tooltip DPS for low-level spear skills` | ported | `crates/pob-engine/tests/spec_attacks.rs` `matches_in_game_tooltip_dps_for_low_level_spear_skills` |
| `TestAttacks > correctly calculates Garukhan's Resolve bifurcated critical hit damage` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_calculates_garukhan_s_resolve_bifurcated_critical_hit_damage` |
| `TestAttacks > correctly adds damage with oracle forced outcome` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_adds_damage_with_oracle_forced_outcome` |
| `TestAttacks > does not force critical hits when critical hit chance is zero` | ported | `crates/pob-engine/tests/spec_attacks.rs` `does_not_force_critical_hits_when_critical_hit_chance_is_zero` |
| `TestAttacks > correctly calculates forced outcome with bifurcated critical hits` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_calculates_forced_outcome_with_bifurcated_critical_hits` |
| `TestAttacks > correctly calculates dual wield DPS for double hits` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_calculates_dual_wield_dps_for_double_hits` |
| `TestAttacks > correctly calculates dual wield crit chance for double hits` | ported | `crates/pob-engine/tests/spec_attacks.rs` `correctly_calculates_dual_wield_crit_chance_for_double_hits` |
| `TestAttacks > correctly calculates dual wield DPS for alternating hits` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` ("dual wield and swap" case: Rolling Slam with two One Hand Maces, combined Speed/AverageDamage/TotalDPS compared) |
| `TestAttacks > correctly calculates dual wield crit chance for alternating hits` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` ("dual wield and swap" case, combined CritChance compared) |
| `TestAttacks > scales Drillneck per-pierce damage and crit chance with times pierced` | ported | `crates/pob-engine/tests/spec_attacks.rs` `scales_drillneck_per_pierce_damage_and_crit_chance_with_times_pierced` |
| `TestAttacks > correctly calculates dual wield DPS for combined hits` | not ported | commented out in Lua (no combined-hit skill exists yet) |
| `TestAttacks > correctly calculates dual wield crit chance for combined hits` | not ported | commented out in Lua (no combined-hit skill exists yet) |
| `TestAttacks > builds the accuracy breakdown for long enemy distances` | ported | `crates/pob-engine/tests/spec_attacks.rs` `builds_the_accuracy_breakdown_for_long_enemy_distances` |

### spec/System/TestBaryanicLeylines_spec.lua

Rust equivalent: none dedicated. The mod line is covered by the parser parity corpus, but no test exercises `resolve_time_lost_radius_index`.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `BaryanicLeylines > parses Non-Unique Time-Lost Jewel radius modifier` | ported | `crates/pob-tree/tests/spec_baryanic_leylines.rs` `baryanic_leylines_parses_non_unique_time_lost_jewel_radius_modifier` |
| `BaryanicLeylines > resolveTimeLostRadiusIndex returns upgraded tier at 40% and falls back otherwise` | ported | `crates/pob-tree/tests/spec_baryanic_leylines.rs` `baryanic_leylines_resolve_time_lost_radius_index_returns_upgraded_tier_at_40_and_falls_back_otherwise` |

### spec/System/TestBirthedReservation_spec.lua

Rust equivalent: `crates/pob-engine/tests/perform_parity.rs` covers ordinary spirit reservation only; no test uses a Birthed amulet or an item-granted spirit skill.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestBirthedReservation > Absent Amulet grants a reservation-free skill` | ported | `crates/pob-engine/tests/spec_birthed_reservation.rs` `absent_amulet_grants_a_reservation_free_skill` |
| `TestBirthedReservation > other Birthed amulets also grant reservation-free skills` | ported | `crates/pob-engine/tests/spec_birthed_reservation.rs` `other_birthed_amulets_also_grant_reservation_free_skills` |
| `TestBirthedReservation > support gems added to a birthed-granted skill still reserve` | ported | `crates/pob-engine/tests/spec_birthed_reservation.rs` `support_gems_added_to_a_birthed_granted_skill_still_reserve` |
| `TestBirthedReservation > support reservation conversions still apply` | ported | `crates/pob-engine/tests/spec_birthed_reservation.rs` `support_reservation_conversions_still_apply` |
| `TestBirthedReservation > a non-birthed item granting the same skill still reserves normally` | ported | `crates/pob-engine/tests/spec_birthed_reservation.rs` `a_non_birthed_item_granting_the_same_skill_still_reserves_normally` |
| `TestBirthedReservation > a socketed copy of the skill still reserves normally` | ported | `crates/pob-engine/tests/perform_parity.rs` `fn perform_matches_lua` (SpiritReserved of socketed spirit skills, e.g. "spell caster" Herald of Ice, "auras curses charges" Purity of Fire) |

### spec/System/TestBuildDisplayStats_spec.lua

Rust equivalent: `crates/pob-app/src/stats/tests.rs` `stat_rows_match_lua_stat_box` compares side bar row text and warnings only; nothing tests the sidebar breakdown links, underlines or the dual-wield/off-hand breakdown selection.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `Build display stats > only underlines sidebar stats with a visible breakdown` | ported | `crates/pob-app/src/tabs/calcs/breakdown/sidebar/spec_tests.rs` `fn only_underlines_sidebar_stats_with_a_visible_breakdown` |
| `Build display stats > links resource sidebar stats to their breakdowns` | ported | `crates/pob-app/src/tabs/calcs/breakdown/sidebar/spec_tests.rs` `fn links_resource_sidebar_stats_to_their_breakdowns` (leech rows expect the `<Res>LeechGain` breakdowns) |
| `Build display stats > shows a breakdown for life reserved by a modifier` | ported | `crates/pob-app/src/tabs/calcs/breakdown/sidebar/spec_tests.rs` `fn shows_a_breakdown_for_life_reserved_by_a_modifier` |
| `Build display stats > uses aggregate breakdowns for dual-wield attacks` | ported | `crates/pob-app/src/tabs/calcs/breakdown/sidebar/spec_tests.rs` `fn uses_aggregate_breakdowns_for_dual_wield_attacks` |
| `Build display stats > uses off-hand breakdowns for shield attacks` | ported | `crates/pob-app/src/tabs/calcs/breakdown/sidebar/spec_tests.rs` `fn uses_off_hand_breakdowns_for_shield_attacks` |

### spec/System/TestBuildExportPoE2_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/import/planner/mod.rs`, `planner/paths.rs`, `planner/loadouts.rs` (in-crate tests) and `planner_ui/tests.rs`, which drives the export popup headlessly; `WriteAllLoadouts` is oracle-compared.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `PoE2 BuildPlanner export > uses game ids for active and support gems` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `fn uses_game_ids_for_gems` |
| `PoE2 BuildPlanner export > resolves secondary active effects in inactive skill sets` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `fn resolves_secondary_active_effects_in_inactive_skill_sets` |
| `PoE2 BuildPlanner export > uses placeholder values for empty build metadata fields` | ported | `crates/pob-app/src/tabs/import/planner_ui/tests.rs` `fn empty_metadata_fields_use_their_placeholders` (also found unversioned trees missing the ` [0.5]` path suffix, fixed in `planner/mod.rs` `spec_tree_version`) |
| `PoE2 BuildPlanner export > passes export options through the selected export button without serialising them` | ported | `crates/pob-app/src/tabs/import/planner_ui/tests.rs` `fn the_export_button_passes_the_option_without_serialising_it` |
| `PoE2 BuildPlanner export > passes export options through the all-loadout export button` | ported | `crates/pob-app/src/tabs/import/planner_ui/tests.rs` `fn export_all_forwards_the_option_to_every_loadout` |
| `PoE2 BuildPlanner export > forwards the export option to every loadout` | ported | `crates/pob-app/src/tabs/import/planner_ui/tests.rs` `fn export_all_forwards_the_option_to_every_loadout` |
| `PoE2 BuildPlanner export > keeps the tree version at the end of loadout filenames` | ported | `crates/pob-app/src/tabs/import/planner/paths.rs` `fn keeps_tree_version_last`, `fn inserts_loadout_names_before_the_version` |
| `PoE2 BuildPlanner export > hides the user profile from displayed paths` | ported | `crates/pob-app/src/tabs/import/planner/paths.rs` `fn hides_the_profile_folder` |
| `PoE2 BuildPlanner export > hides the full path by default` | ported | `crates/pob-app/src/tabs/import/planner_ui/tests.rs` `fn the_full_path_is_hidden_by_default` |
| `PoE2 BuildPlanner export > exports only the selected item variant` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `fn exports_only_the_selected_item_variant` |
| `PoE2 BuildPlanner export > exports duplicate Mageblood variants` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `fn exports_duplicate_mageblood_variants` |
| `PoE2 BuildPlanner export > exports generated item text for an equipped item with a nil note when enabled` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `fn exports_item_notes_and_generated_text` |
| `PoE2 BuildPlanner export > does not export an empty item note when generated text is disabled` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `fn exports_item_notes_and_generated_text` |
| `PoE2 BuildPlanner export > uses a non-empty item note instead of generated text for either option` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `fn exports_item_notes_and_generated_text` |
| `PoE2 BuildPlanner export > exports a note even when its slot has no item` | ported | `crates/pob-app/src/tabs/import/planner/mod.rs` `fn exports_item_notes_and_generated_text` |
| `PoE2 BuildPlanner export > keeps linked loadout identifiers in filenames` | ported | `crates/pob-app/src/tabs/import/planner/loadouts.rs` `fn exports_every_loadout_like_lua` (sets linked by `{b}` / `{b,c}`; loadout names, file names and written files compared with Lua) |
| `PoE2 BuildPlanner export > rejects filename collisions before writing` | ported | `crates/pob-app/src/tabs/import/planner_ui/tests.rs` `fn colliding_loadout_files_are_rejected_before_writing` |

### spec/System/TestBuildListHelpers_spec.lua

Rust equivalent: `crates/pob-app/src/build_list/scan.rs` (`scans_filters_and_sorts`) and `build_list/tests.rs`; indexing, filtering, cloud read failures and the duplicate-name and drag-target rules are tested.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `BuildListHelpers > filters a recursive index without rescanning files` | ported | `crates/pob-app/src/build_list/scan.rs` `fn scans_filters_and_sorts` (one recursive scan, then `filter_list` by folder and `class:` on the index) |
| `BuildListHelpers > filters the startup build list without rescanning files` | ported | `crates/pob-app/src/build_list/tests.rs` `fn startup_list_filters_the_index_and_numbers_duplicate_names` (the Lua scan and file-open counts have no Rust counterpart) |
| `BuildListHelpers > reports cloud read failures` | ported | `crates/pob-app/src/build_list/tests.rs` `fn reports_cloud_read_failures` |
| `BuildListHelpers > blocks descendant folder targets and selects duplicate filenames by path` | ported | `crates/pob-app/src/build_list/tests.rs` `fn selects_duplicate_names_by_folder_and_blocks_descendant_targets` |

### spec/System/TestCalcSectionOverlay_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/calcs/overlay.rs` (unit tests and headless egui tests of the overlay panes) and `tabs/calcs/spec_tests.rs`.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestCalcSectionOverlay > initializes overlay state and pop-out controls` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `fn only_sections_without_controls_can_pop_out` |
| `TestCalcSectionOverlay > adds, raises, and removes overlay panes` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `fn panes_toggle_raise_and_close_in_order` |
| `TestCalcSectionOverlay > closes an overlay through its close button` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `fn the_close_button_puts_the_section_back` (headless egui click) |
| `TestCalcSectionOverlay > draws a populated overlay outside the Calcs tab` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `fn a_popped_out_section_draws_outside_the_calcs_tab` |
| `TestCalcSectionOverlay > routes a click only to the topmost overlay` | ported | `crates/pob-app/src/tabs/calcs/overlay.rs` `fn a_click_goes_only_to_the_topmost_overlay` |
| `TestCalcSectionOverlay > unpins a stat breakdown when its cell is clicked again` | ported | `crates/pob-app/src/tabs/calcs/spec_tests.rs` `fn unpins_a_stat_breakdown_when_its_cell_is_clicked_again` |
| `TestCalcSectionOverlay > does not attach another pane's pinned breakdown to a hovered overlay` | ported | `crates/pob-app/src/tabs/calcs/spec_tests.rs` `fn does_not_attach_another_panes_pinned_breakdown_to_a_hovered_overlay` |

### spec/System/TestCommon_spec.lua

Rust equivalent: none; these test the Lua `newClass`/`new` class system, which Rust replaces with native types.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `Common > Class creation and use > produces error when parent constructors are not called` | not ported | Lua runtime plumbing (class system), no Rust equivalent needed |
| `Common > Class creation and use > produces an error if additional arguments are passed` | not ported | Lua runtime plumbing (class system), no Rust equivalent needed |
| `Common > Class creation and use > produces an error if it calls a parent class without giving it self` | not ported | Lua runtime plumbing (class system), no Rust equivalent needed |
| `Common > Class creation and use > produces an error if its constructor doesn't return the object` | not ported | Lua runtime plumbing (class system), no Rust equivalent needed |
| `Common > Class creation and use > produces an error if its constructor has not been called` | not ported | commented out in Lua (disabled for performance) |

### spec/System/TestCompareBuySimilar_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/compare/buy_similar.rs`, `buy_similar/leagues.rs`, `buy_similar/trade_url.rs` (in-file `#[cfg(test)]`); unit tests with a stubbed stat resolver, and the mod matching cases against the real trade site stats.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `addModEntries mod matching > prefers the exact Instant Recovery trade stat over its percentage alternative` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `instant_recovery_prefers_the_exact_stat` (real trade site stats) |
| `addModEntries mod matching > keeps the numeric stat for partial instant recovery` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `partial_instant_recovery_keeps_the_numeric_stat` |
| `addModEntries mod matching > matches from nothing mods as options` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `from_nothing_matches_as_an_option` |
| `addModEntries mod matching > combines mods that are the same stat` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `mod_entries_sum_matching_stats_and_keep_unmatched` (positive sum only; the negative -100/+50 = -50 case is not asserted) |
| `addModEntries mod matching > is not case-sensitive` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `stat_matching_ignores_case` |
| `addModEntries mod matching > does not combine implicit and explicit mods` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `implicit_and_explicit_mods_stay_apart` |
| `popup URL controls > searches for Instant Recovery without a percentage minimum` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `instant_recovery_search_has_no_minimum` (decodes the query: the stat filter has no `min`) |
| `popup URL controls > rebuilds the URL when league and listed status change` | ported | `crates/pob-app/src/tabs/compare/buy_similar/trade_url.rs` `url_has_realm_encoded_league_and_query`, `unique_searches_by_name_and_inverted_ranges_flip` (league in the URL path, `/Standard/`) |
| `popup URL controls > persists popup selector choices` | ported | `crates/pob-app/src/tabs/compare/buy_similar.rs` `listed_status_persists_between_popups`, `buy_similar/leagues.rs` `the_last_pick_is_restored`; the realm list has the one PoE2 entry, so there is no realm pick to restore |

### spec/System/TestCompareCalcs_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/compare/calcs.rs` (in-file `#[cfg(test)]`), over the click and shown-row rules of the Compare Calcs view.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `CompareTab calcs > pins a calcs breakdown on click like the Calcs tab` | ported | `crates/pob-app/src/tabs/compare/calcs.rs` `pins_a_calcs_breakdown_on_click_like_the_calcs_tab` (pin/unpin on click, the pinned row's tooltip kept while other rows are hovered, `click_pin` / `shown_row`) |

### spec/System/TestCompareItemJewels_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/compare/items/slots.rs` `lists_jewels_socketed_in_items` (rows from `slot_rows`, which the Items view draws).

| Lua test | Status | Rust test / reason |
|---|---|---|
| `CompareTab item jewel sockets > lists jewels socketed in items` | ported | `crates/pob-app/src/tabs/compare/items/slots.rs` `lists_jewels_socketed_in_items` ("Jewel #1/#2" rows right after Body Armour and before Gloves, no #3, "Missing slot" when the open build lacks the parent item) |

### spec/System/TestCompareItems_spec.lua

Rust equivalent: none; Compare Items view is an egui `ScrollArea`.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `CompareTab items > keeps the items content height when scrolled` | not ported | pure Lua pixel geometry: the spec checks `itemsTotalContentHeight`, the Lua compare tab's hand-summed pixel height, and its `scrollY` bookkeeping; the egui `ScrollArea` measures its content and keeps the scroll offset itself |

### spec/System/TestConfigTab_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/config/tests.rs`, `config/spec_tests.rs`, `crates/pob-build/tests/config_parity.rs`; option visibility, a sequence of config set edits (saved `<Config>` XML) and the "Already active from" sources are oracle-compared; single-operation edge cases are unit tests.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestConfig > TestConfigTab > Show All Configurations reveals skill-gated inactive options` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn shown_and_enabled_options_match_lua` (every var's `shown` compared with Lua with show-all on and off) |
| `TestConfig > TestConfigTab > Show All Configurations keeps parent-gated child options hidden` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn shown_and_enabled_options_match_lua` |
| `TestConfig > conditions already granted elsewhere > names the source when a condition is granted unconditionally` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `condition_sources_match_lua` ("custom onslaught" and "no sources" scenarios) |
| `TestConfig > conditions already granted elsewhere > names the passive that grants the condition` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `condition_sources_match_lua` ("constant gale"; the node is allocated with its path so it survives the save/load to Rust) |
| `TestConfig > conditions already granted elsewhere > names the item that grants the condition` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `condition_sources_match_lua` ("onslaught ring") |
| `TestConfig > conditions already granted elsewhere > marks an option only when every condition it sets is already granted` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `condition_sources_match_lua` ("chilled enemies", "ignited") |
| `TestConfig > conditions already granted elsewhere > does not mark an option whose own modifiers use another source name` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `condition_sources_match_lua` ("armour broken") |
| `TestConfig > conditions already granted elsewhere > ignores sources whose own condition is not met, and the option itself` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `condition_sources_match_lua` ("low life source", "low life met, option itself") |
| `TestConfig > conditions already granted elsewhere > looks up the sources only once per calculation` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `condition_sources_are_looked_up_once_per_calculation` (per-revision cache) |
| `TestConfig > ConfigTab > NewConfigSet > Creates a new config set with specified ID` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `new_config_set_creates_a_set_with_the_given_id` |
| `TestConfig > ConfigTab > NewConfigSet > Assigns auto-incremented ID when not specified` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigTab > NewConfigSet > Adds set to order list` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigTab > NewConfigSet > Updates the mod flag` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `config_set_edits_update_the_mod_flag` |
| `TestConfig > ConfigTab > CopyConfigSet > Copies a config set with a new name` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigTab > CopyConfigSet > Copies all input and placeholder values` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` (copied set's `<Input>`/`<Placeholder>` compared with Lua) |
| `TestConfig > ConfigTab > CopyConfigSet > Returns copied config set with next ID` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigTab > CopyConfigSet > Adds copied config set to order list` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigTab > CopyConfigSet > Updates the mod flag` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `config_set_edits_update_the_mod_flag` |
| `TestConfig > ConfigTab > RenameConfigSet > Renames a config set` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigTab > RenameConfigSet > Does not rename non-existent config set` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `rename_config_set_renames_only_existing_sets` |
| `TestConfig > ConfigTab > RenameConfigSet > Updates the mod flag` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `config_set_edits_update_the_mod_flag` |
| `TestConfig > ConfigTab > DeleteConfigSet > Deletes a config set and its order entry` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigTab > DeleteConfigSet > allows deletion of the last config set` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `the_tab_level_delete_can_remove_the_last_config_set` |
| `TestConfig > ConfigTab > SetActiveConfigSet > Switches to a valid config set` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigTab > SetActiveConfigSet > Defaults to first config set if invalid ID provided` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `set_active_config_set_falls_back_to_the_first_set` |
| `TestConfig > ConfigTab > SetActiveConfigSet > Does not trigger rebuild when init is true` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `set_active_config_set_does_not_trigger_rebuild_when_init_is_true` |
| `TestConfig > ConfigSetService > NewConfigSet > Creates a new config set via service` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigSetService > NewConfigSet > Sets newly created config as active` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigSetService > NewConfigSet > Adds an undo state` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `the_config_set_service_adds_undo_states` |
| `TestConfig > ConfigSetService > CopyConfigSet > Copies a config set via service` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigSetService > CopyConfigSet > Sets copied config as active via service` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigSetService > CopyConfigSet > Adds an undo state when copying a config set` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `the_config_set_service_adds_undo_states` |
| `TestConfig > ConfigSetService > RenameConfigSet > Renames a config set via service` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigSetService > RenameConfigSet > Does not rename non-existent config set` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `the_config_set_service_adds_undo_states` |
| `TestConfig > ConfigSetService > RenameConfigSet > Adds an undo state when renaming` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `the_config_set_service_adds_undo_states` |
| `TestConfig > ConfigSetService > DeleteConfigSet > Deletes a config set via service` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigSetService > DeleteConfigSet > Switches active config set when deleting current` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` (deletes the active copied set; active id compared via the saved XML) |
| `TestConfig > ConfigSetService > DeleteConfigSet > Does not delete last config set via service` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `the_config_set_service_adds_undo_states` |
| `TestConfig > ConfigSetService > DeleteConfigSet > Adds an undo state when deleting` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `the_config_set_service_adds_undo_states` |
| `TestConfig > ConfigSetService > Integration > Completes a config set lifecycle` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigStateManagement > Input and placeholder persistence > Preserves input values across config set switches` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` (inputs of every set compared after switching) |
| `TestConfig > ConfigStateManagement > Input and placeholder persistence > Preserves placeholder values across config set switches` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |
| `TestConfig > ConfigStateManagement > Default values > Initializes new config sets with default placeholder states` | ported | `crates/pob-build/tests/config_parity.rs` `fn build_mod_list_matches_lua` (placeholders of a fresh `CreateConfigSet` compared with Lua) |
| `TestConfig > ConfigStateManagement > Default values > Copies placeholder states when copying config sets` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn edits_save_the_same_config_as_lua` |

### spec/System/TestCustomModControl_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/config/tests.rs` (mod browser oracle test), `config/spec_tests.rs` (browser interactions), `crates/pob-build/tests/config_parity.rs`, `crates/pob-modparser/tests/parity.rs`.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `Custom modifier controls > does not retain the modifier list focus after adding a mod` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `adding_a_mod_writes_it_to_the_group_and_closes_the_browser` |
| `Custom modifier controls > collapses numeric tiers into a single entry and imports it` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `numeric_tiers_collapse_into_one_entry_that_imports` |
| `Custom modifier controls > orders modifiers alphabetically while ignoring numeric values` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `modifiers_are_ordered_alphabetically_ignoring_values` |
| `Custom modifier controls > clears the modifier search with its clear button` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `clearing_the_search_restores_the_full_list` (the clear button is the shared clearable edit; the list restore is checked) |
| `Custom modifier controls > disables adding when no modifiers match the search` | ported | `crates/pob-app/src/tabs/config/tests.rs` `mod_browser_lists_the_lua_modifiers` (no-match search yields no chosen mod) |
| `Custom modifier controls > includes every supported tree modifier` | ported | `crates/pob-app/src/tabs/config/tests.rs` `mod_browser_lists_the_lua_modifiers` (tree templates equal Lua's) |
| `Custom modifier controls > only lists modifier text accepted by the parser` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `the_browser_lists_only_lines_the_parser_accepts` |
| `Custom modifier controls > distinguishes missing and empty runic ward conditions` | ported | `crates/pob-modparser/tests/parity.rs` `parse_mod_matches_lua` (both lines are in the ModItem/ModRunes/ModCache corpus) |
| `Custom modifier controls > uses the expanded browser dimensions` | not ported | pure Lua pixel geometry: the spec asserts fixed popup, list and search box sizes (720x566, 700x454, 640); egui lays the popup out |
| `Custom modifier controls > opens with the search field ready for typing` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `the_browser_opens_with_the_search_ready_for_typing` |
| `Custom modifier controls > uses the mod group title as the calculation source name` | ported | `crates/pob-build/tests/config_parity.rs` `build_mod_list_matches_lua` (custom block "Mine" compared via `formatSourceMod`, i.e. `Custom:<title>`); the breakdown row source/sourceName split is not asserted |
| `Custom modifier controls > does not flag the build for rebuilding when previewing a group toggle` | ported | `crates/pob-app/src/tabs/config/spec_tests.rs` `previewing_a_group_toggle_leaves_the_build_alone` |
| `Custom modifier controls > removes replaced custom modifier controls from the control host` | not ported | retained ControlHost bookkeeping: the spec counts the `configTab.controls` entries `UpdateCustomModsControls` replaces; egui keeps no controls between frames |

### spec/System/TestDebuffs_spec.lua

Rust equivalent: none; no parity case has "against slowed enemies" mods, Withered stacks or Critical Weakness.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestAilments > applies Chill to the enemy once, and Slowing Potency reduces the slow` | ported | `crates/pob-engine/tests/spec_debuffs.rs` `testailments_applies_chill_to_the_enemy_once_and_slowing_potency_reduces_the_slow` |
| `TestAilments > correctly applies effects dependent on 'Condition:Slowed'` | ported | `crates/pob-engine/tests/spec_debuffs.rs` `testailments_correctly_applies_effects_dependent_on_condition_slowed` |
| `TestAilments > increases damage over time against Withered enemies without scaling hits` | ported | `crates/pob-engine/tests/spec_debuffs.rs` `testailments_increases_damage_over_time_against_withered_enemies_without_scaling_hits` |
| `TestAilments > increases the Withered player's damage taken over time without scaling hits` | ported | `crates/pob-engine/tests/spec_debuffs.rs` `testailments_increases_the_withered_player_s_damage_taken_over_time_without_scaling_hits` |
| `TestAilments > adds Critical Weakness after percentage crit scaling and caps the stack count` | ported | `crates/pob-engine/tests/spec_debuffs.rs` `testailments_adds_critical_weakness_after_percentage_crit_scaling_and_caps_the_stack_count` |

### spec/System/TestDefence_spec.lua

Rust equivalent: `crates/pob-engine/tests/perform_parity.rs` compares all defence outputs (MaximumHitTaken, pools, block, EHP), but only for its fixed cases. None has these custom mods, runic ward, damage-taken conversions, ES bypass, companion/spectre redirection or the reducePoolsByDamage/takenHitFromDamage checks.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestDefence > converts total energy shield modifiers to mana` | ported | `crates/pob-engine/tests/spec_native.rs` `defence_converts_total_energy_shield_modifiers_to_mana` |
| `TestDefence > Geofri's Sanctuary mods work` | ported | `crates/pob-engine/tests/spec_defence.rs` `geofri_s_sanctuary_mods_work` |
| `TestDefence > applies energy shield modifiers to runic ward when redirected` | ported | `crates/pob-engine/tests/spec_defence.rs` `applies_energy_shield_modifiers_to_runic_ward_when_redirected` |
| `TestDefence > does not apply energy shield more modifiers to redirected runic ward` | ported | `crates/pob-engine/tests/spec_defence.rs` `does_not_apply_energy_shield_more_modifiers_to_redirected_runic_ward` |
| `TestDefence > applies mana regeneration to runic ward before mana degeneration` | ported | `crates/pob-engine/tests/spec_defence.rs` `applies_mana_regeneration_to_runic_ward_before_mana_degeneration` |
| `TestDefence > applies life flask recovery to runic ward through Warding Rune of Nourishment` | ported | `crates/pob-engine/tests/spec_defence.rs` `applies_life_flask_recovery_to_runic_ward_through_warding_rune_of_nourishment` |
| `TestDefence > includes runic ward in comprehensive net recovery` | ported | `crates/pob-engine/tests/spec_defence.rs` `includes_runic_ward_in_comprehensive_net_recovery` |
| `TestDefence > does not count fully bypassed runic ward as a hit pool` | ported | `crates/pob-engine/tests/spec_defence.rs` `does_not_count_fully_bypassed_runic_ward_as_a_hit_pool` |
| `TestDefence > adds non-bypassed runic ward to damage over time pool` | ported | `crates/pob-engine/tests/spec_defence.rs` `adds_non_bypassed_runic_ward_to_damage_over_time_pool` |
| `TestDefence > includes remaining runic ward in hit pool tracking` | ported | `crates/pob-engine/tests/spec_defence.rs` `includes_remaining_runic_ward_in_hit_pool_tracking` |
| `TestDefence > no armour max hits` | ported | `crates/pob-engine/tests/spec_defence.rs` `no_armour_max_hits` |
| `TestDefence > armoured max hits` | ported | `crates/pob-engine/tests/spec_defence.rs` `armoured_max_hits` |
| `TestDefence > damage conversion max hits` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_conversion_max_hits` |
| `TestDefence > damage conversion to different size pools` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_conversion_to_different_size_pools` |
| `TestDefence > energy shield bypass tests #pet` | ported | `crates/pob-engine/tests/spec_defence.rs` `energy_shield_bypass_tests_pet` |
| `TestDefence > uses ordinary block chance against blockable spell hits` | ported | `crates/pob-engine/tests/spec_defence.rs` `uses_ordinary_block_chance_against_blockable_spell_hits` |
| `TestDefence > uses the ordinary block cap and respects unblockable spell hits` | ported | `crates/pob-engine/tests/spec_defence.rs` `uses_the_ordinary_block_cap_and_respects_unblockable_spell_hits` |
| `TestDefence > limits EHP speedup when hit damage is delayed` | ported | `crates/pob-engine/tests/spec_defence.rs` `limits_ehp_speedup_when_hit_damage_is_delayed` |
| `TestDefence > damage taken from spectres' life before you > sums spectre life automatically` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_spectres_life_before_you_sums_spectre_life_automatically` |
| `TestDefence > damage taken from spectres' life before you > uses configured spectre life as an override` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_spectres_life_before_you_uses_configured_spectre_life_as_an_override` |
| `TestDefence > damage taken from companion's life before you > redirects damage to the configured companion life pool` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_companion_s_life_before_you_redirects_damage_to_the_configured_companion` |
| `TestDefence > damage taken from companion's life before you > stacks redirect sources additively` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_companion_s_life_before_you_stacks_redirect_sources_additively` |
| `TestDefence > damage taken from companion's life before you > scales the deflected-hits redirect by deflect chance` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_companion_s_life_before_you_scales_the_deflected_hits_redirect_by_deflec` |
| `TestDefence > damage taken from companion's life before you > sums companion life automatically and applies Loyalty's redirect and life penalty` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_companion_s_life_before_you_sums_companion_life_automatically_and_applie` |
| `TestDefence > damage taken from companion's life before you > sums companion life when the companion is not the main skill` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_companion_s_life_before_you_sums_companion_life_when_the_companion_is_no` |
| `TestDefence > damage taken from companion's life before you > stacks Loyalty's redirect from multiple companion skills` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_companion_s_life_before_you_stacks_loyalty_s_redirect_from_multiple_comp` |
| `TestDefence > damage taken from companion's life before you > does not count global companion redirect once per companion skill` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_companion_s_life_before_you_does_not_count_global_companion_redirect_onc` |
| `TestDefence > damage taken from companion's life before you > has no effect with no companions and no config override` | ported | `crates/pob-engine/tests/spec_defence.rs` `damage_taken_from_companion_s_life_before_you_has_no_effect_with_no_companions_and_no_conf` |
| `TestDefence > counts equipped items with a resistance modifier` | ported | `crates/pob-engine/tests/spec_defence.rs` `counts_equipped_items_with_a_resistance_modifier` |

### spec/System/TestFacebreaker_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/import/character/quests.rs` (quest import only); no calc test equips Facebreaker-style gloves.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestFacebreaker > grants its base Physical damage to Unarmed attacks` | ported | `crates/pob-engine/tests/spec_facebreaker.rs` `grants_its_base_physical_damage_to_unarmed_attacks` |
| `TestFacebreaker > lets you attack as though using a One Hand Mace while unarmed` | ported | `crates/pob-engine/tests/spec_facebreaker.rs` `lets_you_attack_as_though_using_a_one_hand_mace_while_unarmed` |
| `TestFacebreaker > scales its base damage per Boss's Face Broken` | ported | `crates/pob-engine/tests/spec_facebreaker.rs` `scales_its_base_damage_per_boss_s_face_broken` |
| `TestFacebreaker > matches the in-game resolved damage at 60 Boss's Faces Broken (188-252)` | ported | `crates/pob-engine/tests/spec_facebreaker.rs` `matches_the_in_game_resolved_damage_at_60_boss_s_faces_broken_188_252` |
| `TestFacebreaker > makes One Hand Mace skills usable unarmed and applies 'more Unarmed Damage per Strength' to them` | ported | `crates/pob-engine/tests/spec_facebreaker.rs` `makes_one_hand_mace_skills_usable_unarmed_and_applies_more_unarmed_damage_per_strength_to` |
| `TestFacebreaker > auto-imports the Boss's Faces Broken count from character quest stats` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn imports_broken_boss_faces_as_placeholder` |
| `TestFacebreaker > supports the Fire damage variant` | ported | `crates/pob-engine/tests/spec_facebreaker.rs` `supports_the_fire_damage_variant` |
| `TestFacebreaker > uses Facebreaker item damage instead of Hollow Palm added Physical damage for mace-compatible staff skills` | ported | `crates/pob-engine/tests/spec_facebreaker.rs` `uses_facebreaker_item_damage_instead_of_hollow_palm_added_physical_damage_for_mace_compati` |
| `TestFacebreaker > keeps Hollow Palm added Physical damage for quarterstaff-only skills` | ported | `crates/pob-engine/tests/spec_facebreaker.rs` `keeps_hollow_palm_added_physical_damage_for_quarterstaff_only_skills` |

### spec/System/TestFullDPSCache_spec.lua

Rust equivalent: `crates/pob-calc/src/calcs/full_dps.rs` `calc_full_dps`, which has no per-skill result cache: every skill is evaluated fresh, because the Lua cache only avoids work. Each cache scenario is built on the Rust model in `crates/pob-engine/tests/spec_full_dps_cache.rs`, and its Rust Full DPS is checked against a fresh Lua `calcFullDPS` of the same scenario.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestFullDPSCache > returns identical results from the cached path and a fresh calculation` | ported | `crates/pob-engine/tests/spec_full_dps_cache.rs` `returns_identical_results_from_the_cached_path_and_a_fresh_calculation` (Rust has no Full DPS cache: the scenario is built on the Rust model and its Rust Full DPS is checked against the fresh Lua `calcFullDPS`) |
| `TestFullDPSCache > reuses the other skill's result for a local support` | ported | `crates/pob-engine/tests/spec_full_dps_cache.rs` `reuses_the_other_skill_s_result_for_a_local_support` (Rust has no Full DPS cache, so the spec's per-skill perform counts have no Rust counterpart; the scenario's Rust Full DPS is checked against the fresh Lua `calcFullDPS`) |
| `TestFullDPSCache > recalculates other skills when the support can inflict exposure` | ported | `crates/pob-engine/tests/spec_full_dps_cache.rs` `recalculates_other_skills_when_the_support_can_inflict_exposure` (Rust has no Full DPS cache, so the spec's per-skill perform counts have no Rust counterpart; the scenario's Rust Full DPS is checked against the fresh Lua `calcFullDPS`) |
| `TestFullDPSCache > recalculates other skills when the support changes the buff surface` | ported | `crates/pob-engine/tests/spec_full_dps_cache.rs` `recalculates_other_skills_when_the_support_changes_the_buff_surface` (Rust has no Full DPS cache, so the spec's per-skill perform counts have no Rust counterpart; the scenario's Rust Full DPS is checked against the fresh Lua `calcFullDPS`) |
| `TestFullDPSCache > caches skills whose supports rebuild level-scaled mods each pass (Minion Mastery)` | ported | `crates/pob-engine/tests/spec_full_dps_cache.rs` `caches_skills_whose_supports_rebuild_level_scaled_mods_each_pass_minion_mastery` (Rust has no Full DPS cache: the scenario is built on the Rust model and its Rust Full DPS is checked against the fresh Lua `calcFullDPS`) |
| `TestFullDPSCache > candidate gem level changes the cached-path result like a fresh one` | ported | `crates/pob-engine/tests/spec_full_dps_cache.rs` `candidate_gem_level_changes_the_cached_path_result_like_a_fresh_one` (Rust has no Full DPS cache: the scenario is built on the Rust model and its Rust Full DPS is checked against the fresh Lua `calcFullDPS`) |
| `TestFullDPSCache > end to end: the misc calculator fast path matches the slow path` | ported | `crates/pob-engine/tests/spec_full_dps_cache.rs` `end_to_end_the_misc_calculator_fast_path_matches_the_slow_path` |
| `TestFullDPSCache > recalculates skills triggered by other skills` | ported | `crates/pob-engine/tests/spec_full_dps_cache.rs` `recalculates_skills_triggered_by_other_skills` (Rust has no Full DPS cache: the scenario is built on the Rust model and its Rust Full DPS is checked against the fresh Lua `calcFullDPS`) |
| `TestFullDPSCache > a stale cache is not reused after the build changes when recaptured` | ported | `crates/pob-engine/tests/spec_full_dps_cache.rs` `a_stale_cache_is_not_reused_after_the_build_changes_when_recaptured` (Rust has no Full DPS cache: the scenario is built on the Rust model and its Rust Full DPS is checked against the fresh Lua `calcFullDPS`) |

### spec/System/TestGemGroupCount_spec.lua

Rust equivalent: `crates/pob-engine/tests/spec_gem_group_count.rs`, over the count in `crates/pob-calc/src/perform/passes.rs` (`gem_warnings`).

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestGemGroupCount > counts a normal active skill group` | ported | `crates/pob-engine/tests/spec_gem_group_count.rs` `counts_a_normal_active_skill_group` |
| `TestGemGroupCount > does not count the default weapon attack on its own` | ported | `crates/pob-engine/tests/spec_gem_group_count.rs` `does_not_count_the_default_weapon_attack_on_its_own` |
| `TestGemGroupCount > does not count the default weapon attack when supported` | ported | `crates/pob-engine/tests/spec_gem_group_count.rs` `does_not_count_the_default_weapon_attack_when_supported` |
| `TestGemGroupCount > counts a supported normal skill exactly once` | ported | `crates/pob-engine/tests/spec_gem_group_count.rs` `counts_a_supported_normal_skill_exactly_once` |
| `TestGemGroupCount > does not count an item granted skill when supported` | ported | `crates/pob-engine/tests/spec_gem_group_count.rs` `does_not_count_an_item_granted_skill_when_supported` |
| `TestGemGroupCount > ignores a disabled group` | ported | `crates/pob-engine/tests/spec_gem_group_count.rs` `ignores_a_disabled_group` |
| `TestGemGroupCount > does not keep the previous build's count on a build with no skills` | ported | `crates/pob-engine/tests/spec_gem_group_count.rs` `does_not_keep_the_previous_build_s_count_on_a_build_with_no_skills` |

### spec/System/TestGemSelectControl_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/skills/tests.rs`, `skills/spec_tests.rs`, `skills/gem_dropdown.rs`; the cancel/preview path and the DPS sort values are oracle-compared, and the focus/hover/resort behaviours run the control headlessly in egui.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestGemSelectControl > queues DPS sorting with PoE2's fast calculation options` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `queues_dps_sorting_with_poe2_s_fast_calculation_options` (the queued sort, pending gems and base DPS checked against Lua; per-gem DPS is not compared because the Lua DPSBuilder reuses one accelerated env in `pairs()` order and Rust has no fast-calc path) |
| `TestGemSelectControl > keeps the current gem selected when the DPS list is resorted` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_current_gem_stays_selected_when_the_list_is_resorted` |
| `TestGemSelectControl > waits for the hover selection to settle before calculating its tooltip` | ported | `crates/pob-app/src/tabs/skills/gem_dropdown.rs` `the_hover_tooltip_waits_for_the_row_to_settle` |
| `TestGemSelectControl > restores the existing gem when selection is cancelled with Escape` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `fn gem_field_previews_and_cancels_like_lua` (preview then `CancelSelection`, the Escape handler, restores the slot's gem like Lua) |
| `TestGemSelectControl > restores the existing gem when the control loses focus` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `losing_focus_restores_the_slot_gem` |
| `TestGemSelectControl > restores the existing gem when clicking outside the dropdown` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `clicking_outside_the_dropdown_restores_the_slot_gem` |

### spec/System/TestIdolatry_spec.lua

Rust equivalent: none dedicated. Only the stat-line parsing is covered (parser parity corpus). No engine or item parity case has socketed runes, idols or soul cores.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestIdolatry > counts Idols and non-Idol augments across equipped items` | ported | `crates/pob-engine/tests/spec_idolatry.rs` `counts_idols_and_non_idol_augments_across_equipped_items` |
| `TestIdolatry > does not count empty sockets as augments` | ported | `crates/pob-engine/tests/spec_idolatry.rs` `does_not_count_empty_sockets_as_augments` |
| `TestIdolatry > parses Idolatry and bonded-idol stat lines` | ported | `crates/pob-modparser/tests/parity.rs` `fn parse_mod_matches_lua` (all five lines are in ModCache/ModRunes) |
| `TestIdolatry > enables only Idol Bonded modifiers from Fox Idol locally` | ported | `crates/pob-engine/tests/spec_idolatry.rs` `enables_only_idol_bonded_modifiers_from_fox_idol_locally` |
| `TestIdolatry > does not enable disabled Bonded modifiers` | ported | `crates/pob-engine/tests/spec_idolatry.rs` `does_not_enable_disabled_bonded_modifiers` (checked against the Lua oracle) |
| `TestIdolatry > processes active Bonded modifiers through local item calculations` | ported | `crates/pob-engine/tests/spec_idolatry.rs` `processes_active_bonded_modifiers_through_local_item_calculations` (physical min/max checked against the Lua oracle) |
| `TestIdolatry > enables and scales Bonded modifiers from the ascendancy flag` | ported | `crates/pob-engine/tests/spec_idolatry.rs` `enables_and_scales_bonded_modifiers_from_the_ascendancy_flag` (harness case; the in-memory values, life 150 / mana 60) |

### spec/System/TestImportReimport_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/import/character/tests.rs`, `character/reimport_tests.rs`, `pob-engine` `import/skills.rs` (in-crate tests) and `crates/pob-app/src/tabs/skills/spec_tests.rs` for the Skills tab selection.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestImportReimport > imports character runes into their Chakra slot` | ported | `crates/pob-app/src/tabs/import/character/tests.rs` `fn imports_character_runes` |
| `TestImportReimport > clears character runes when replacing imported equipment` | ported | `crates/pob-app/src/tabs/import/character/tests.rs` `fn replacing_equipment_clears_runes_and_old_items` |
| `TestImportReimport > preserves full DPS state and manually disabled gems when reimporting items and skills` | ported | `crates/pob-app/src/tabs/import/character/tests.rs` `fn reimport_preserves_group_state`; `crates/pob-app/src/tabs/import/character/skills.rs` `fn reimport_restores_group_state_and_order` |
| `TestImportReimport > preserves full DPS state and disabled gems when reimporting with deleted equipment` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn reimport_with_deleted_equipment_preserves_group_state` |
| `TestImportReimport > preserves two socket groups when reimporting items and skills` | ported | `crates/pob-app/src/tabs/import/character/skills.rs` `fn reimport_restores_group_state_and_order` |
| `TestImportReimport > clears the stale socket group selection when reimporting skills` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `fn reimporting_skills_clears_the_stale_group_selection` |
| `TestImportReimport > imports item socketed jewels using jewel socket order instead of raw socket index` | ported | `crates/pob-app/src/tabs/import/character/tests.rs` `fn imports_socketed_jewels_by_jewel_socket_order` |
| `TestImportReimport > resolves imported default attack variants from equipment when weapon requirements are absent` | ported | `crates/pob-app/src/tabs/import/character/skills.rs` `fn resolves_default_attack_variants`; `crates/pob-app/src/tabs/import/character/tests.rs` `fn default_attack_follows_imported_weapons` (group count and the swap group's `Default Attack` source/slot are not asserted) |
| `TestImportReimport > keeps an imported shield equipped with Bringer of Rain and a two-handed mace` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn bringer_of_rain_keeps_the_shield_and_two_handed_mace` |
| `TestImportReimport > imports level-one Spear Throw entries into auto-levelled default attack groups` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn spear_throw_entries_join_the_default_attack_groups` |
| `TestImportReimport > assigns imported skills to their only valid weapon set immediately` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn imported_skills_take_their_only_valid_weapon_set` |
| `TestImportReimport > attaches imported item-granted skills to their generated source group` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn item_granted_skills_join_their_source_group` |
| `TestImportReimport > downlevels item-granted skills to meet attribute requirements` | ported | `crates/pob-app/src/tabs/import/character/tests.rs` `fn downlevels_item_granted_skills_to_meet_attribute_requirements` |
| `TestImportReimport > attaches imported auto-levelled tree skills to their generated source group` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn tree_granted_skills_join_their_source_group` (allocates the node along a Spirit Walker path: a reload drops the disconnected node the Lua marks allocated) |
| `TestImportReimport > uses unique database and rune levels when importing unique items from account data` | ported | `crates/pob-app/src/tabs/import/character/tests.rs` `fn uses_unique_database_and_rune_levels` |
| `TestImportReimport > imports scaled Darkness Enthroned augments from account data without rescaling them` | ported | `crates/pob-app/src/tabs/import/character/tests.rs` `fn keeps_scaled_augment_lines` |
| `TestImportReimport > preserves skill part selection when reimporting items and skills` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn reimport_keeps_skill_part` |
| `TestImportReimport > preserves stage count when reimporting items and skills` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn reimport_keeps_stage_count` |
| `TestImportReimport > preserves minion skill when reimporting items and skills` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn reimport_keeps_minion_skill` |
| `TestImportReimport > preserves minion skill stat set when reimporting items and skills` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn reimport_keeps_minion_skill_stat_set` |
| `TestImportReimport > preserves active skill stat set when reimporting items and skills` | ported | `crates/pob-app/src/tabs/import/character/reimport_tests.rs` `fn reimport_keeps_active_skill_stat_set` |

### spec/System/TestImportTab_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/import/sites.rs`, `character/list.rs`, `character/tests.rs`, `character/quests.rs` (in-crate tests, several named after these specs); everything is covered except the BuildPlanner "generated item text" option.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `ImportTab > downloads a pob.codes build link with a query and fragment` | ported | `crates/pob-app/src/tabs/import/sites.rs` `fn pob_codes_link_with_query_and_fragment` |
| `ImportTab > builds character lists for private Ruthless league names without a Ruthless tree` | ported | `crates/pob-app/src/tabs/import/character/list.rs` `fn builds_lists_for_private_leagues_and_unknown_classes` |
| `ImportTab > falls back to the default class color for unknown character classes` | ported | `crates/pob-app/src/tabs/import/character/list.rs` `fn builds_lists_for_private_leagues_and_unknown_classes` |
| `ImportTab > imports Split Personality alternate class start from character JSON` | ported | `crates/pob-app/src/tabs/import/character/tests.rs` `fn imports_split_personality_alternate_class_start` |
| `ImportTab > imports the Runic Ward item property and same-named bases` | ported | `crates/pob-app/src/tabs/import/character/tests.rs` `fn imports_runic_ward_and_same_named_bases` |
| `ImportTab BuildPlanner export option > defaults to true and persists false and true XML values` | ported | `crates/pob-app/src/tabs/import/tests.rs` `fn generated_item_text_option_round_trips` |
| `ImportTab BuildPlanner export option > marks the build modified when toggled` | ported | `crates/pob-app/src/tabs/import/tests.rs` `fn toggling_generated_item_text_marks_the_build_modified` |
| `ImportTab quest reward import > decomposes 0.5 rolled-up totals across the contributing quests` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn decomposes_rolled_up_totals` |
| `ImportTab quest reward import > sums duplicate 0.4 per-line Spirit rewards the same as the 0.5 summed total` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn sums_duplicate_spirit_lines` |
| `ImportTab quest reward import > ticks exactly one of the interchangeable +30 Spirit quests when only one is claimed` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn disambiguates_spirit_totals` |
| `ImportTab quest reward import > disambiguates Spirit total 70 to one +30 plus Lythara, not 30+30` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn disambiguates_spirit_totals` |
| `ImportTab quest reward import > disambiguates Spirit total 40 to Lythara alone, not a +30` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn disambiguates_spirit_totals` |
| `ImportTab quest reward import > selects the correct multi-line option and leaves unclaimed option quests at None` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn selects_options` |
| `ImportTab quest reward import > credits Tribal Medicine's Kaom option, not Seven Pillars which shares the stat at 15%` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn selects_options` |
| `ImportTab quest reward import > selects Tribal Medicine's Rakiata multi-stat option` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn selects_options` |
| `ImportTab quest reward import > decomposes Global Armour, Evasion and Energy Shield shared by Tribal Medicine (30%) and Seven Pillars (15%)` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn selects_options` |
| `ImportTab quest reward import > imports Boss's Faces Broken without affecting quest reward matching` | ported | `crates/pob-app/src/tabs/import/character/quests.rs` `fn imports_broken_boss_faces_as_placeholder` (the hidden-control check is not asserted) |

### spec/System/TestItemDBControl_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/items/sort_tests.rs` (unique DB sorts by Name/Life/Intelligence against Lua); neither case here is covered.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `ItemDBControl > sorts lower-is-better stats below zero` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `sorts_lower_is_better_stats_below_zero` |
| `ItemDBControl > releases focus after opening an item with a double click` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `item_db_opens_an_item_with_a_double_click` (opening only; egui has no keyboard-focus hand-off like Lua's `OnKeyDown`) |

### spec/System/TestItemListControl_spec.lua

Rust equivalent: none; `crates/pob-app/src/tabs/items/list_ui.rs` implements the loadout filter, Del Unused and Del All with no tests.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `ItemListControl > only shows items from the active item set and passive tree` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `only_shows_items_from_the_active_item_set_and_passive_tree` |
| `ItemListControl > uses the selected item set and passive tree for named loadouts` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `uses_the_selected_item_set_and_passive_tree_for_named_loadouts` |
| `ItemListControl > matches linked sets and old passive tree display names` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `matches_linked_sets_and_old_passive_tree_display_names` |
| `ItemListControl > clears hidden selections and preserves visible selections by item ID` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `clears_hidden_selections_and_preserves_visible_selections_by_item_id` |
| `ItemListControl > only allows internal reordering in the unfiltered item list` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `only_allows_internal_reordering_in_the_unfiltered_item_list` |
| `ItemListControl > refreshes filter options when loadouts are renamed without a new output revision` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `refreshes_filter_options_when_loadouts_are_renamed_without_a_new_output_revision` |
| `ItemListControl > clears the canonical item order when deleting all from a filtered list` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `clears_the_canonical_item_order_when_deleting_all_from_a_filtered_list` |
| `ItemListControl > deletes unused items across the entire build while filtered` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `deletes_unused_items_across_the_entire_build_while_filtered` |
| `ItemListControl > keeps bulk actions enabled when the filtered list is empty` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `keeps_bulk_actions_enabled_when_the_filtered_list_is_empty` |
| `ItemListControl > releases focus after opening an item with a double click` | ported | `crates/pob-app/src/tabs/items/spec_item_lists.rs` `item_list_opens_an_item_with_a_double_click` (opening only; egui has no keyboard-focus hand-off like Lua's `OnKeyDown`) |

### spec/System/TestItemMods_spec.lua

Rust equivalent: none dedicated. Engine parity cases (`crates/pob-engine/tests/{perform,offence,radius_jewel}_parity.rs`) use no custom mods and none of these uniques. The only coverage comes from the data JSON parity and the radius jewel parity.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TetsItemMods > retains mod tags without generation weight multipliers` | ported | `crates/pob-export/tests/json_parity.rs` `fn lua_modules_match_data_json` (data/ ModItem JSON equals the Lua module, tags included) |
| `TetsItemMods > does not colour a stat as modified without a base value` | ported | `crates/pob-app/src/tabs/items/spec_item_mods.rs` `does_not_colour_a_stat_as_modified_without_a_base_value` (colours checked against Lua `main:StatColor`) |
| `TetsItemMods > shows duplicate selected variants in item tooltips when enabled` | ported | `crates/pob-app/src/tabs/items/spec_item_mods.rs` `shows_duplicate_selected_variants_in_item_tooltips_when_enabled` |
| `TetsItemMods > toggles modifiers from the display item tooltip` | ported | `crates/pob-app/src/tabs/items/spec_item_mods.rs` `toggles_modifiers_from_the_display_item_tooltip` |
| `TetsItemMods > preserves disabled rune modifiers when rebuilding an item` | ported | `crates/pob-app/src/tabs/items/spec_item_mods.rs` `preserves_disabled_rune_modifiers_when_rebuilding_an_item` |
| `TetsItemMods > shows a fallback tooltip when an item's base is no longer supported` | ported | `crates/pob-app/src/tabs/items/spec_item_mods.rs` `shows_a_fallback_tooltip_when_an_items_base_is_no_longer_supported` |
| `TetsItemMods > aggregates matching ring item rarity lines before applying ring bonus effect` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_aggregates_matching_ring_item_rarity_lines_before_applying_ring_bonus_effect` |
| `TetsItemMods > aggregates matching ring resistance lines before applying ring bonus effect` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_aggregates_matching_ring_resistance_lines_before_applying_ring_bonus_effect` |
| `TetsItemMods > sorts defensive item stats when the best score is negative` | ported | `crates/pob-app/src/tabs/items/spec_item_mods.rs` `sorts_defensive_item_stats_when_the_best_score_is_negative` (order and powers checked against the Lua oracle) |
| `TetsItemMods > sorts crafted modifier replacements without retaining the selected modifier` | ported | `crates/pob-app/src/tabs/items/spec_item_mods.rs` `sorts_crafted_modifier_replacements_without_retaining_the_selected_modifier` (labels and order checked against the Lua oracle) |
| `TetsItemMods > Both slots mod / Both slots explicit mod with mixed mod rings / Both slots explicit mod / Both slots explicit mod no rings` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_both_slots_mod_evasion_and_es_mastery` + `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_both_slots_explicit_mod_with_mixed_mod_rings_evasion_and_es_mastery` + `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_both_slots_explicit_mod_evasion_and_es_mastery` + `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_both_slots_explicit_mod_no_rings_evasion_and_es_mastery` |
| `TetsItemMods > mod if no mod on x slot` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_mod_if_no_mod_on_x_slot` |
| `TetsItemMods > globalLimit mods` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_globallimit_mods` |
| `TetsItemMods > negative limit mods after scaling` | ported | `crates/pob-engine/tests/spec_native.rs` `item_mods_negative_limit_mods_after_scaling` |
| `TetsItemMods > Jarngreipr - strength satisfies melee weapons and skills` | ported | `crates/pob-app/src/tabs/items/spec_item_mods.rs` `jarngreipr_strength_satisfies_melee_weapons_and_skills` (sidebar warnings checked against Lua `build.controls.warnings.lines` at each step) |
| `TetsItemMods > sacrosanctum - add life recoup to es recoup` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_sacrosanctum_add_life_recoup_to_es_recoup` |
| `TetsItemMods > solus ipse, max lineage count` | ported | `crates/pob-app/src/tabs/items/spec_item_mods.rs` `solus_ipse_max_lineage_count` (warnings checked against Lua at each step, except the group names after " Locations: ", which Lua takes from a list refreshed only when the Skills tab redraws its gem slots) |
| `TetsItemMods > all damage can contribute` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_all_damage_can_contribute` |
| `TetsItemMods > ironbound` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_ironbound` |
| `TetsItemMods > liminal coil` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_liminal_coil` |
| `TetsItemMods > twisted empyrean` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_twisted_empyrean` |
| `TetsItemMods > Timeless jewels grant conquered attribute passive bonuses` | ported | `crates/pob-engine/tests/radius_jewel_parity.rs` `fn radius_jewels_match_lua` (`Other` radius functions over allocated small/attribute nodes, final node mod lists compared) |
| `TetsItemMods > Blistering Bond with Avatar of Fire` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_blistering_bond_with_avatar_of_fire` |
| `TetsItemMods > uses the level 8 / level 14 Spell Totem limit for its supported spell` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_uses_the_level_8_spell_totem_limit_for_its_supported_spell` + `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_uses_the_level_14_spell_totem_limit_for_its_supported_spell` |
| `TetsItemMods > doubles the allocated Ancestral Bond totem limit` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_doubles_the_allocated_ancestral_bond_totem_limit` |
| `TetsItemMods > ancestral bond` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_ancestral_bond` |
| `TetsItemMods > TestAbyssalWasting > grants nothing unless the enemy is wasted` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_testabyssalwasting_grants_nothing_unless_the_enemy_is_wasted` |
| `TetsItemMods > TestAbyssalWasting > grants its bonuses once the enemy is wasted` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_testabyssalwasting_grants_its_bonuses_once_the_enemy_is_wasted` |
| `TetsItemMods > TestAbyssalWasting > does not scale player mods` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_testabyssalwasting_does_not_scale_player_mods` |
| `TetsItemMods > TestAbyssalWasting > applies conditions to the wasted enemy` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_testabyssalwasting_applies_conditions_to_the_wasted_enemy` |
| `TetsItemMods > TestAbyssalWasting > enables wither config` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_testabyssalwasting_enables_wither_config` |
| `TetsItemMods > TestAbyssalWasting > prevents the wasted enemy from inflicting elemental ailments` | ported | `crates/pob-engine/tests/spec_item_mods.rs` `tetsitemmods_testabyssalwasting_prevents_the_wasted_enemy_from_inflicting_elemental_ailmen` |

### spec/System/TestItemParse_spec.lua

Rust equivalent: `crates/pob-items/tests/item_parity.rs`, an oracle parity test. It compares the item summary for every unique and its variant, version and base steps, for the unique and rare DBs, and for generated game-format normal, magic and rare items of every base. The summary covers name, title, rarity, base, quality, item level, requirements, flags, mod lines, modList, slotModList and BuildRaw. `crates/pob-modparser/tests/parity.rs` covers parsing over the real mod corpus. Synthetic inputs (advanced copy, runes, flags, notes, magnitude mods) are not exercised.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestItemParse > Rarity` | ported | `crates/pob-items/tests/spec_item_parse.rs` `rarity` |
| `TestItemParse > ignores display-only Spear Throw grants without affecting levelled item skills` | ported | `crates/pob-items/tests/spec_item_parse.rs` `ignores_display_only_spear_throw_grants_without_affecting_levelled_item_skills` |
| `TestItemParse > parses per-pierce projectile mods worded with 'they have Pierced'` | ported | `crates/pob-items/tests/spec_item_parse.rs` `parses_per_pierce_projectile_mods_worded_with_they_have_pierced` |
| `TestItemParse > Ward defence` | ported | `crates/pob-items/tests/spec_item_parse.rs` `ward_defence` |
| `TestItemParse > Title` | ported | `crates/pob-items/tests/spec_item_parse.rs` `title` |
| `TestItemParse > Unique ID` | ported | `crates/pob-items/tests/spec_item_parse.rs` `unique_id` |
| `TestItemParse > Unique ID line is not parsed as a modifier` | ported | `crates/pob-items/tests/spec_item_parse.rs` `unique_id_line_is_not_parsed_as_a_modifier` |
| `TestItemParse > Item Level` | ported | `crates/pob-items/tests/spec_item_parse.rs` `item_level` |
| `TestItemParse > Quality` | ported | `crates/pob-items/tests/spec_item_parse.rs` `quality` |
| `TestItemParse > parses '<element> spell' as a composable Spell + element tag (issue #2226)` | ported | `crates/pob-items/tests/spec_item_parse.rs` `parses_element_spell_as_a_composable_spell_and_element_tag` |
| `TestItemParse > allows duplicate selected variants when enabled` | ported | `crates/pob-items/tests/spec_item_parse.rs` `allows_duplicate_selected_variants_when_enabled` |
| `TestItemParse > does not duplicate selected variants by default` | ported | `crates/pob-items/tests/spec_item_parse.rs` `does_not_duplicate_selected_variants_by_default` |
| `TestItemParse > Requires Level` | ported | `crates/pob-items/tests/spec_item_parse.rs` `requires_level` |
| `TestItemParse > Prefix/Suffix` | ported | `crates/pob-items/tests/spec_item_parse.rs` `prefix_suffix` |
| `TestItemParse > Implicits` | ported | `crates/pob-items/tests/spec_item_parse.rs` `implicits` |
| `TestItemParse > keeps the first unsupported mod of a unique without an Implicits line (issue #2156)` | ported | `crates/pob-items/tests/spec_item_parse.rs` `keeps_the_first_unsupported_mod_of_a_unique_without_an_implicits_line` |
| `TestItemParse > Pasted separated base granted skills stay implicit` | ported | `crates/pob-items/tests/spec_item_parse.rs` `pasted_separated_base_granted_skills_stay_implicit` |
| `TestItemParse > Crafted base granted skill ranges stay implicit` | ported | `crates/pob-items/tests/spec_item_parse.rs` `crafted_base_granted_skill_ranges_stay_implicit` |
| `TestItemParse > Crafted affixes matching base implicit ranges stay explicit / Crafted affixes matching base implicits stay explicit` | ported | `crates/pob-items/tests/spec_item_parse.rs` `crafted_affixes_matching_base_implicit_ranges_stay_explicit` + `crates/pob-items/tests/spec_item_parse.rs` `crafted_affixes_matching_base_implicits_stay_explicit` |
| `TestItemParse > Pasted affixes matching base implicits stay explicit` | ported | `crates/pob-items/tests/spec_item_parse.rs` `pasted_affixes_matching_base_implicits_stay_explicit` |
| `TestItemParse > Source` | ported | `crates/pob-items/tests/spec_item_parse.rs` `source` |
| `TestItemParse > Note` | ported | `crates/pob-items/tests/spec_item_parse.rs` `note` |
| `TestItemParse > ignores disabled modifiers in item conditions` | ported | `crates/pob-items/tests/spec_item_parse.rs` `ignores_disabled_modifiers_in_item_conditions` |
| `TestItemParse > Rune level requirements` | ported | `crates/pob-items/tests/spec_item_parse.rs` `rune_level_requirements` |
| `TestItemParse > Unique mod level requirements` | ported | `crates/pob-items/tests/spec_item_parse.rs` `unique_mod_level_requirements` |
| `TestItemParse > keeps legacy base implicit variants as implicits` | ported | `crates/pob-items/tests/spec_item_parse.rs` `keeps_legacy_base_implicit_variants_as_implicits` |
| `TestItemParse > uses upgraded base requirements for uniques` | ported | `crates/pob-items/tests/spec_item_parse.rs` `uses_upgraded_base_requirements_for_uniques` |
| `TestItemParse > resolves same-named bases from implicits and requirements` | ported | `crates/pob-items/tests/spec_item_parse.rs` `resolves_same_named_bases_from_implicits_and_requirements` |
| `TestItemParse > inherits implicits from variant base types` | ported | `crates/pob-items/tests/spec_item_parse.rs` `inherits_implicits_from_variant_base_types` |
| `TestItemParse > Requires Class` | ported | `crates/pob-items/tests/spec_item_parse.rs` `requires_class` |
| `TestItemParse > short flags` | ported | `crates/pob-items/tests/spec_item_parse.rs` `short_flags` |
| `TestItemParse > long flags` | ported | `crates/pob-items/tests/spec_item_parse.rs` `long_flags` |
| `TestItemParse > tags` | ported | `crates/pob-items/tests/spec_item_parse.rs` `tags` |
| `TestItemParse > range` | ported | `crates/pob-items/tests/spec_item_parse.rs` `range` |
| `TestItemParse > custom` | ported | `crates/pob-items/tests/spec_item_parse.rs` `custom` |
| `TestItemParse > crafted` | ported | `crates/pob-items/tests/spec_item_parse.rs` `crafted` |
| `TestItemParse > preserves crafted mod lines when rebuilding raw text` | ported | `crates/pob-items/tests/spec_item_parse.rs` `preserves_crafted_mod_lines_when_rebuilding_raw_text` |
| `TestItemParse > enchant` | ported | `crates/pob-items/tests/spec_item_parse.rs` `enchant` |
| `TestItemParse > fractured` | ported | `crates/pob-items/tests/spec_item_parse.rs` `fractured` |
| `TestItemParse > implicit` | ported | `crates/pob-items/tests/spec_item_parse.rs` `implicit` |
| `TestItemParse > parses text without armour value then changes quality and has correct final armour` | ported | `crates/pob-items/tests/spec_item_parse.rs` `parses_text_without_armour_value_then_changes_quality_and_has_correct_final_armour` |
| `TestItemParse > magic item` | ported | `crates/pob-items/tests/spec_item_parse.rs` `magic_item` |
| `TestItemParse > attribute converted` | ported | `crates/pob-items/tests/spec_item_parse.rs` `attribute_converted` |
| `TestItemParse > infers pasted multi-value rune lines as whole runes` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `infers_pasted_multi_value_rune_lines_as_whole_runes` |
| `TestItemParse > keeps bonded rune stats separate from normal rune stats` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `keeps_bonded_rune_stats_separate_from_normal_rune_stats` |
| `TestItemParse > applies increased effect of socketed runes` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `applies_increased_effect_of_socketed_runes` |
| `TestItemParse > applies increased effect of socketed augment items` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `applies_increased_effect_of_socketed_augment_items` |
| `TestItemParse > does not double-scale imported socketed rune text` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `does_not_double_scale_imported_socketed_rune_text` |
| `TestItemParse > infers pasted game rune lines with socketed rune effect` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `infers_pasted_game_rune_lines_with_socketed_rune_effect` |
| `TestItemParse > multi-line rune mod` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `multi_line_rune_mod` |
| `TestItemParse > loads Darkness Enthroned with two augment sockets` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `loads_darkness_enthroned_with_two_augment_sockets` |
| `TestItemParse > infers helmet augments from an advanced copy of Darkness Enthroned` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `infers_helmet_augments_from_an_advanced_copy_of_darkness_enthroned` |
| `TestItemParse > infers body armour augments from an advanced copy of Darkness Enthroned` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `infers_body_armour_augments_from_an_advanced_copy_of_darkness_enthroned` |
| `TestItemParse > parses Atziri's Splendour soul core socket types` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `parses_atziris_splendour_soul_core_socket_types` |
| `TestItemParse > infers Soul Cores using Atziri's Splendour's variant type` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `infers_soul_cores_using_atziris_splendours_variant_type` |
| `TestItemParse > infers pasted Soul Core lines with socketed Soul Core effect` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `infers_pasted_soul_core_lines_with_socketed_soul_core_effect` |
| `TestItemParse > jewel sockets` | ported | `crates/pob-items/tests/spec_item_parse_runes.rs` `jewel_sockets` |
| `TestItemParse > grants the skill gem over supports and unique triggered skills of the same name` | ported | `crates/pob-items/tests/spec_item_parse.rs` `grants_the_skill_gem_over_supports_and_unique_triggered_skills_of_the_same_name` |
| `TestItemParse > applies named rune affix capacity on the first parse` | ported | `crates/pob-items/tests/spec_item_parse.rs` `applies_named_rune_affix_capacity_on_the_first_parse` |
| `TestItemParse > removes overflowing serialized craft selections and clears the last fracture` | ported | `crates/pob-items/tests/spec_item_parse.rs` `removes_overflowing_serialized_craft_selections_and_clears_the_last_fracture` |
| `TestItemParse > keeps overflowing modifiers from an advanced copy through serialization` | ported | `crates/pob-items/tests/spec_item_parse.rs` `keeps_overflowing_modifiers_from_an_advanced_copy_through_serialization` |
| `TestItemParse > keeps explicit modifiers on a non-crafted import` | ported | `crates/pob-items/tests/spec_item_parse.rs` `keeps_explicit_modifiers_on_a_non_crafted_import` |
| `TestItemParse > keeps a disabled crafted capacity modifier through recrafting` | ported | `crates/pob-items/tests/spec_item_parse.rs` `keeps_a_disabled_crafted_capacity_modifier_through_recrafting` |
| `TestItemParse > applies base and catalyst quality to Grasping Mail ring mods` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `applies_base_and_catalyst_quality_to_grasping_mail_ring_mods` |
| `TestAdvancedItemParse > parses to craft` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `parses_to_craft` |
| `TestAdvancedItemParse > parses correct range` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `parses_correct_range` |
| `TestAdvancedItemParse > parses multi-line mod` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `parses_multi_line_mod` |
| `TestAdvancedItemParse > resets linePrefix / resets linePostfix` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `resets_line_prefix` + `crates/pob-items/tests/spec_item_parse_advanced.rs` `resets_line_postfix` |
| `TestAdvancedItemParse > parses vaaled catalyst / parses vaaled catalyst within range` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `parses_vaaled_catalyst` + `crates/pob-items/tests/spec_item_parse_advanced.rs` `parses_vaaled_catalyst_within_range` |
| `TestAdvancedItemParse > doesn't scale unscalable` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `doesnt_scale_unscalable` |
| `TestAdvancedItemParse > correctly matches conqueror mod` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `correctly_matches_conqueror_mod` |
| `TestAdvancedItemParse > parses enchant correctly / parses enchant with tags correctly` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `parses_enchant_correctly` + `crates/pob-items/tests/spec_item_parse_advanced.rs` `parses_enchant_with_tags_correctly` |
| `TestAdvancedItemParse > parses junk` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `parses_junk` |
| `TestAdvancedItemParse > preserves independently rolled affix values when crafting` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `preserves_independently_rolled_affix_values_when_crafting` |
| `TestAdvancedItemParse > parses fixed advanced-copy values from a legacy Prism Guardian` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `parses_fixed_advanced_copy_values_from_a_legacy_prism_guardian` |
| `TestAdvancedItemParse > preserves a Heroic Tragedy seed and selected commander` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `preserves_a_heroic_tragedy_seed_and_selected_commander` |
| `TestAdvancedItemParse > orders advanced-copy unique modifiers by database stat order` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `orders_advanced_copy_unique_modifiers_by_database_stat_order` |
| `TestAdvancedItemParse > filters flask state and base-property lines` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `filters_flask_state_and_base_property_lines` |
| `TestAdvancedItemParse > mod magnitude scaling > scales matching implicit mods by modifier magnitude` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `scales_matching_implicit_mods_by_modifier_magnitude` |
| `TestAdvancedItemParse > mod magnitude scaling > does not apply disabled modifier magnitude` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `does_not_apply_disabled_modifier_magnitude` |
| `TestAdvancedItemParse > mod magnitude scaling > scales properly using old / new Eyes of the Greatwolf line` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `scales_properly_using_old_eyes_of_the_greatwolf_line`, `scales_properly_using_new_eyes_of_the_greatwolf_line` |
| `TestAdvancedItemParse > mod magnitude scaling > does not rescale old format (baked) copies` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `does_not_rescale_old_format_baked_copies` |
| `TestAdvancedItemParse > mod magnitude scaling > only scales mods that share the magnitude mod's tags` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `only_scales_mods_that_share_the_magnitude_mods_tags` |
| `TestAdvancedItemParse > mod magnitude scaling > only scales the modifier type named by the magnitude mod` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `only_scales_the_modifier_type_named_by_the_magnitude_mod` |
| `TestAdvancedItemParse > mod magnitude scaling > handles explicit physical and chaos modifier magnitudes` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `handles_explicit_physical_and_chaos_modifier_magnitudes` |
| `TestAdvancedItemParse > mod magnitude scaling > does not scale unscalable modifiers` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `does_not_scale_unscalable_modifiers` |
| `TestAdvancedItemParse > mod magnitude scaling > does not scale unscalable base implicits` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `does_not_scale_unscalable_base_implicits` |
| `TestAdvancedItemParse > mod magnitude scaling > reduces the modifier magnitude correctly` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `reduces_the_modifier_magnitude_correctly` |
| `TestAdvancedItemParse > mod magnitude scaling > scales only prefixes for increased effect of prefixes` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `scales_only_prefixes_for_increased_effect_of_prefixes` |
| `TestAdvancedItemParse > mod magnitude scaling > preserves affix types when crafting items` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `preserves_affix_types_when_crafting_items` |
| `TestAdvancedItemParse > mod magnitude scaling > preserves affix tags when crafting items` | ported | `crates/pob-items/tests/spec_item_parse_advanced.rs` `preserves_affix_tags_when_crafting_items` |
| `TestAdvancedItemParse > mod magnitude scaling > scales only prefixes for increased effect of prefixes for advanced copy format` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `scales_only_prefixes_for_increased_effect_of_prefixes_for_advanced_copy_format` |
| `TestAdvancedItemParse > mod magnitude scaling > does not apply scaling twice when saving and loading` | ported | `crates/pob-engine/tests/spec_item_parse.rs` `does_not_apply_scaling_twice_when_saving_and_loading` |
| `TestAdvancedItemParse > mod magnitude scaling > The Unborn Lich scales its desecrated mods #f` | ported | `crates/pob-items/tests/item_parity.rs` `fn uniques_and_variants_match_lua` (variant steps, valueScalar/modList) + `fn unique_db_matches_lua` (formatModLine of every DB line) |

### spec/System/TestItemTools_spec.lua

Rust equivalent: `crates/pob-items/tests/item_parity.rs` `apply_range_matches_lua`. This is a randomised oracle parity of `itemLib.applyRange` over every Item/Jewel/Runes/Exclusive mod line, including negative and inverted ranges and decimals, with value scalars.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestItemTools > tests applyRange(...)` (28 table cases: no range, one/two ranges, increased/reduced flip, trailing constants, decimals, negative plus sign) | ported | `crates/pob-items/tests/item_parity.rs` `fn apply_range_matches_lua` |
| `TestItemTools > keeps range sliders for lines that resolve to zero` | ported | `crates/pob-items/tests/spec_item_tools.rs` `keeps_range_sliders_for_lines_that_resolve_to_zero` |
| `TestItemTools > uses the displayed item slot for anoint comparison tooltips` | ported | `crates/pob-items/tests/spec_item_tools.rs` `uses_the_displayed_item_slot_for_anoint_comparison_tooltips` |

### spec/System/TestItemVariants_spec.lua

Rust equivalent: `crates/pob-items/tests/item_parity.rs`. Its variant, version, group, alt and base steps run only over the real unique data: 4 versioned uniques, one grouped unique, no base-variant uniques, and runeforging bases built in `UniqueDb` but never switched. Synthetic version, group and base combinations and the item editor controls are untested.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `Versioned item variants > defaults to the current version with distinct options from a shared pool` | ported | `crates/pob-items/tests/spec_item_variants.rs` `defaults_to_the_current_version_with_distinct_options_from_a_shared_pool` |
| `Versioned item variants > ignores disabled modifiers in the selected variant groups` | ported | `crates/pob-items/tests/spec_item_variants.rs` `ignores_disabled_modifiers_in_the_selected_variant_groups` |
| `Versioned item variants > keeps an independent variant selection when versions and variants exist` | ported | `crates/pob-items/tests/spec_item_variants.rs` `keeps_an_independent_variant_selection_when_versions_and_variants_exist` |
| `Versioned item variants > normalises an invalid independent variant selection` | ported | `crates/pob-items/tests/spec_item_variants.rs` `normalises_an_invalid_independent_variant_selection` |
| `Versioned item variants > keeps ungrouped variants available independently of version` | ported | `crates/pob-items/tests/spec_item_variants.rs` `keeps_ungrouped_variants_available_independently_of_version` |
| `Versioned item variants > preserves eligible selections and replaces unavailable selections when changing version` | ported | `crates/pob-items/tests/spec_item_variants.rs` `preserves_eligible_selections_and_replaces_unavailable_selections_when_changing_version` |
| `Versioned item variants > round trips selected versions, groups, catalyst tags and ranges` | ported | `crates/pob-items/tests/spec_item_variants.rs` `round_trips_selected_versions_groups_catalyst_tags_and_ranges` |
| `Versioned item variants > preserves selection tags on each line of a multiline modifier` | ported | `crates/pob-items/tests/spec_item_variants.rs` `preserves_selection_tags_on_each_line_of_a_multiline_modifier` |
| `Versioned item variants > supports groups without versions and sparse group IDs` | ported | `crates/pob-items/tests/spec_item_variants.rs` `supports_groups_without_versions_and_sparse_group_ids` |
| `Versioned item variants > supports version-only items and clamps invalid saved versions` | ported | `crates/pob-items/tests/spec_item_variants.rs` `supports_version_only_items_and_clamps_invalid_saved_versions` |
| `Versioned item variants > applies the selected version's modifier magnitude on the first parse` | ported | `crates/pob-items/tests/spec_item_variants.rs` `applies_the_selected_versions_modifier_magnitude_on_the_first_parse` |
| `Versioned item variants > selects versioned bases and preserves their tags without variants` | ported | `crates/pob-items/tests/spec_item_variants.rs` `selects_versioned_bases_and_preserves_their_tags_without_variants` |
| `Versioned item variants > selects grouped bases on the first parse` | ported | `crates/pob-items/tests/spec_item_variants.rs` `selects_grouped_bases_on_the_first_parse` |
| `Versioned item variants > selects a base from independent version and variant dimensions` | ported | `crates/pob-items/tests/spec_item_variants.rs` `selects_a_base_from_independent_version_and_variant_dimensions` |
| `Versioned item variants > applies grouped rune socket overrides on the first parse` | ported | `crates/pob-items/tests/spec_item_variants.rs` `applies_grouped_rune_socket_overrides_on_the_first_parse` |
| `Versioned item variants > keeps Controlled Metamorphosis radius independent of its version` | ported | `crates/pob-items/tests/spec_item_variants.rs` `keeps_controlled_metamorphosis_radius_independent_of_its_version` |
| `Versioned item variants > item editor > shows independent version and variant dropdowns` | ported | `crates/pob-app/src/tabs/items/spec_item_variants.rs` `item_editor_shows_independent_version_and_variant_dropdowns` |
| `Versioned item variants > item editor > updates reusable pools when changing version or selection` | ported | `crates/pob-app/src/tabs/items/spec_item_variants.rs` `item_editor_updates_reusable_pools_when_changing_version_or_selection` |
| `Versioned item variants > item editor > disables exhausted pools and restores legacy controls` | ported | `crates/pob-app/src/tabs/items/spec_item_variants.rs` `item_editor_disables_exhausted_pools_and_restores_legacy_controls` |
| `Versioned item variants > item editor > hides inactive groups and restores their selections when changing version` | ported | `crates/pob-app/src/tabs/items/spec_item_variants.rs` `item_editor_hides_inactive_groups_and_restores_their_selections_when_changing_version` |
| `Versioned item variants > item editor > saves and loads group selections in build XML` | ported | `crates/pob-app/src/tabs/items/spec_item_variants.rs` `item_editor_saves_and_loads_group_selections_in_build_xml` |
| `Versioned item variants > Base Variant selection (separate from mod variants) > requires both base and ordinary mod variant selections to match` | ported | `crates/pob-items/tests/spec_item_variants.rs` `requires_both_base_and_ordinary_mod_variant_selections_to_match` |
| `Versioned item variants > Base Variant selection (separate from mod variants) > selects a base independently from an independent variant` | ported | `crates/pob-items/tests/spec_item_variants.rs` `selects_a_base_independently_from_an_independent_variant` |
| `Versioned item variants > Base Variant selection (separate from mod variants) > selects a base independently from the selected version` | ported | `crates/pob-items/tests/spec_item_variants.rs` `selects_a_base_independently_from_the_selected_version` |
| `Versioned item variants > Base Variant selection (separate from mod variants) > selects a base independently from grouped variants` | ported | `crates/pob-items/tests/spec_item_variants.rs` `selects_a_base_independently_from_grouped_variants` |
| `Versioned item variants > unique database runeforging bases > adds a base variant for each runeforging craft of the item's base` | ported | `crates/pob-items/tests/spec_item_variants.rs` `adds_a_base_variant_for_each_runeforging_craft_of_the_items_base` |
| `Versioned item variants > unique database runeforging bases > takes the craft base names from the craft data instead of prefixing the original base` | ported | `crates/pob-items/tests/spec_item_variants.rs` `takes_the_craft_base_names_from_the_craft_data_instead_of_prefixing_the_original_base` |
| `Versioned item variants > unique database runeforging bases > offers each same-named craft base and resolves the selected one` | ported | `crates/pob-items/tests/spec_item_variants.rs` `offers_each_same_named_craft_base_and_resolves_the_selected_one` |
| `Versioned item variants > unique database runeforging bases > leaves bases without runeforging crafts alone` | ported | `crates/pob-items/tests/spec_item_variants.rs` `leaves_bases_without_runeforging_crafts_alone` |
| `Versioned item variants > unique database runeforging bases > preserves legacy bases when switching versions and crafting choices` | ported | `crates/pob-items/tests/spec_item_variants.rs` `preserves_legacy_bases_when_switching_versions_and_crafting_choices` |
| `Versioned item variants > unique database runeforging bases > adds and removes crafted implicits when changing base choices` | ported | `crates/pob-items/tests/spec_item_variants.rs` `adds_and_removes_crafted_implicits_when_changing_base_choices` |
| `Versioned item variants > unique database runeforging bases > replaces changed base implicits while preserving unique implicits` | ported | `crates/pob-items/tests/spec_item_variants.rs` `replaces_changed_base_implicits_while_preserving_unique_implicits` |
| `Versioned item variants > unique database runeforging bases > does not duplicate shared implicits or augment an item twice` | ported | `crates/pob-items/tests/spec_item_variants.rs` `does_not_duplicate_shared_implicits_or_augment_an_item_twice` |

### spec/System/TestItemsTab_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/items/tests.rs` (oracle tests for tooltips, set edits, custom mod remove/anoint copy, deleted display item, phylactery); item set ops, augments and character runes are mostly untested.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestItemsTab > colours complete multiline rune modifiers without joining normal and Bonded lines` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `colours_complete_multiline_rune_modifiers_without_joining_normal_and_bonded_lines` |
| `TestItemsTab > compares weapons in the skill's assigned set, with Both following the Items tab` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `compares_weapons_in_the_skills_assigned_set_with_both_following_the_items_tab` |
| `TestItemsTab > keeps item tooltips for socket slots without note buttons` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `keeps_item_tooltips_for_socket_slots_without_note_buttons` |
| `TestItemsTab > Crafted affix limits > trims the fourth suffix after <case>` (removing the rune, replacing the rune, disabling the rune modifier, reducing the socket count) | ported | `crates/pob-app/src/tabs/items/spec_crafted_affix_limits.rs` `trims_the_fourth_suffix_after_removing_the_rune` / `..._replacing_the_rune` / `..._disabling_the_rune_modifier` / `..._reducing_the_socket_count` (control callbacks driven through the item calls they make; Dexterity read from the item mod list instead of a misc calculator) |
| `TestItemsTab > Crafted affix limits > round-trips the fourth suffix in build XML only while it fits` | ported | `crates/pob-app/src/tabs/items/spec_crafted_affix_limits.rs` `round_trips_the_fourth_suffix_in_build_xml_only_while_it_fits` (round trip through `build_raw`, which is what the build XML stores) |
| `TestItemsTab > Crafted affix limits > trims the fourth prefix when its capacity modifier is disabled` | ported | `crates/pob-app/src/tabs/items/spec_crafted_affix_limits.rs` `trims_the_fourth_prefix_when_its_capacity_modifier_is_disabled` |
| `TestItemsTab > Crafted affix limits > preserves custom and surviving fractured mods while trimming a fractured fourth suffix` | ported | `crates/pob-app/src/tabs/items/spec_crafted_affix_limits.rs` `preserves_custom_and_surviving_fractured_mods_while_trimming_a_fractured_fourth_suffix` |
| `TestItemsTab > Crafted affix limits > exposes all 10 crafted affix rows` / `exposes all 12 crafted affix rows` | ported | `crates/pob-app/src/tabs/items/spec_crafted_affix_limits.rs` `exposes_all_crafted_affix_rows` (Rust lays out `affix_limit` rows with no fixed control count) |
| `TestItemsTab > clears the rune tooltip when there is no dropdown value` | not ported | no Rust equivalent: `display.rs` `rune_controls` only builds a rune tooltip for a hovered rune, so there is no nil-value call |
| `ItemsTab > NewItemSet > Creates a new item set with specified ID` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `new_item_set_creates_a_new_item_set_with_specified_id` |
| `ItemsTab > NewItemSet > Assigns auto-incremented ID when not specified` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` |
| `ItemsTab > NewItemSet > Adds set to order list` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` |
| `ItemsTab > NewItemSet > Sets mod flag when creating new item set` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `new_item_set_sets_mod_flag_when_creating_new_item_set` |
| `ItemsTab > NewItemSet > does not copy equipment notes into a new item set` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `new_item_set_does_not_copy_equipment_notes_into_a_new_item_set` |
| `ItemsTab > CopyItemSet > Copies an item set with a new name` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` |
| `ItemsTab > CopyItemSet > Returns copied item set with next ID` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` |
| `ItemsTab > CopyItemSet > Adds copied item set to order list` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` |
| `ItemsTab > CopyItemSet > Updates the mod flag` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `copy_item_set_updates_the_mod_flag` |
| `ItemsTab > RenameItemSet > Renames an item set` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` |
| `ItemsTab > RenameItemSet > Updates the mod flag` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `rename_item_set_updates_the_mod_flag` |
| `ItemsTab > RenameItemSet > Does not error on invalid item set ID` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `rename_item_set_does_not_error_on_invalid_item_set_id` |
| `ItemsTab > DeleteItemSet > Deletes an item set and removes from order list` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `delete_item_set_deletes_an_item_set_and_removes_from_order_list` |
| `ItemsTab > DeleteItemSet > Updates the mod flag` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `delete_item_set_updates_the_mod_flag` |
| `ItemsTab > DeleteItemSet > allows deletion of the last item set` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `delete_item_set_allows_deletion_of_the_last_item_set` |
| `SetActiveItemSet > Switches to a valid item set` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` |
| `SetActiveItemSet > Defaults to first item set if invalid ID provided` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `set_active_item_set_defaults_to_first_item_set_if_invalid_id_provided` |
| `SetActiveItemSet > Sets buildFlag` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `set_active_item_set_sets_build_flag` |
| `ItemSetListControl > adds an imported shared item set to the build once` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_set_list_control_adds_an_imported_shared_item_set_to_the_build_once` |
| `ItemSetService > NewItemSet > Creates a new item set via service` / `Sets newly created item set as active` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_set_service_new_item_set_creates_a_set_and_makes_it_active` |
| `ItemSetService > NewItemSet > Adds an undo state` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_set_service_new_item_set_adds_an_undo_state` |
| `ItemSetService > CopyItemSet > Copies a item set via service` / `Sets copied item set as active via service` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_set_service_copy_item_set_copies_a_set_and_makes_it_active` |
| `ItemSetService > CopyItemSet > Adds an undo state when copying a item set` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_set_service_copy_item_set_adds_an_undo_state_when_copying_a_item_set` |
| `ItemSetService > RenameItemSet > Renames a item set via service` / `Does not rename non-existent item set` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_set_service_rename_item_set_renames_a_set_and_ignores_unknown_ids` |
| `ItemSetService > RenameItemSet > Adds an undo state when renaming` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_set_service_rename_item_set_adds_an_undo_state_when_renaming` |
| `ItemSetService > DeleteItemSet > Deletes a item set via service` / `Switches active item set when deleting current` / `Does not delete last item set via service` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_set_service_delete_item_set_deletes_switches_active_and_keeps_the_last_set` |
| `ItemSetService > DeleteItemSet > Adds an undo state when deleting` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_set_service_delete_item_set_adds_an_undo_state_when_deleting` |
| `ItemSetService > Integration > Completes a item set lifecycle` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` (new set id 2 then copy id 3 with their titles) |
| `ItemStateManagement > Item set persistence across switches > Preserves item assignments when switching between item sets` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` (per-set selections compared in the save) |
| `ItemStateManagement > Item set persistence across switches > Preserves weapon set flags when switching between item sets` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` (`useSecondWeaponSet` on one set only) |
| `ItemStateManagement > Item set persistence across switches > Preserves active slot flags when switching between item sets` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `item_state_management_preserves_active_slot_flags_when_switching_between_item_sets` |
| `ItemStateManagement > Default values > Initializes new item sets with default placeholder states` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` (empty slots with itemId 0 in the saved new set) |
| `ItemStateManagement > Default values > Copies placeholder states when copying item sets` | ported | `crates/pob-app/src/tabs/items/tests.rs` `item_and_set_edits_save_like_lua` |
| `TestCopyAnointsAndAugments > Anoints > copies an anoint from the equipped item onto a new item` | ported | `crates/pob-app/src/tabs/items/tests.rs` `custom_mod_remove_copies_the_anoint_like_lua` |
| `TestCopyAnointsAndAugments > Anoints > does not overwrite an existing anoint when overwrite is false` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `anoints_does_not_overwrite_an_existing_anoint_when_overwrite_is_false` |
| `TestCopyAnointsAndAugments > Anoints > overwrites an existing anoint when overwrite is true` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `anoints_overwrites_an_existing_anoint_when_overwrite_is_true` |
| `TestCopyAnointsAndAugments > Anoints > does not modify a corrupted item` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `anoints_does_not_modify_a_corrupted_item` |
| `TestCopyAnointsAndAugments > Augments > copies runes from the equipped item when copyAugments is true` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_copies_runes_from_the_equipped_item_when_copy_augments_is_true` |
| `TestCopyAnointsAndAugments > Augments > adds sockets to the new item to fit the copied runes` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_adds_sockets_to_the_new_item_to_fit_the_copied_runes` |
| `TestCopyAnointsAndAugments > Augments > does not copy runes when copyAugments is false` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_does_not_copy_runes_when_copy_augments_is_false` |
| `TestCopyAnointsAndAugments > Augments > does not replace socket bound runes` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_does_not_replace_socket_bound_runes` |
| `TestCopyAnointsAndAugments > Augments > replaces runes when overwrite is true` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_replaces_runes_when_overwrite_is_true` |
| `TestCopyAnointsAndAugments > Augments > identifies socket bound runes` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_identifies_socket_bound_runes` |
| `TestCopyAnointsAndAugments > Augments > uses variant socket types for valid augments` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_uses_variant_socket_types_for_valid_augments` |
| `TestCopyAnointsAndAugments > Augments > restricts augments that cannot be socketed in unique items` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_restricts_augments_that_cannot_be_socketed_in_unique_items` |
| `TestCopyAnointsAndAugments > Augments > restricts augments that cannot be socketed in jewellery` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_restricts_augments_that_cannot_be_socketed_in_jewellery` |
| `TestCopyAnointsAndAugments > Augments > refreshes valid augments when the item variant changes` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_refreshes_valid_augments_when_the_item_variant_changes` |
| `TestCopyAnointsAndAugments > Augments > refreshes affix controls when an augment changes affix limits` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_refreshes_affix_controls_when_an_augment_changes_affix_limits` |
| `TestCopyAnointsAndAugments > Augments > keeps Darkness Enthroned's socket editor available at zero sockets` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_keeps_darkness_enthroneds_socket_editor_available_at_zero_sockets` |
| `TestCopyAnointsAndAugments > Augments > selects inferred augments from an advanced copy of Darkness Enthroned` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_selects_inferred_augments_from_an_advanced_copy_of_darkness_enthroned` |
| `TestCopyAnointsAndAugments > Augments > deduplicates valid augments by socketed item name` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_deduplicates_valid_augments_by_socketed_item_name` |
| `TestCopyAnointsAndAugments > Augments > keeps pure Bonded slot entries and uses the regular rune mod as the dropdown label` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `augments_keeps_pure_bonded_slot_entries_and_uses_the_regular_rune_mod_as_the_dropdown_label` |
| `TestCopyAnointsAndAugments > does nothing when no matching item is equipped` | ported | `crates/pob-app/src/tabs/items/spec_augments.rs` `does_nothing_when_no_matching_item_is_equipped` |
| `TestMartialArtistRunes > creates the expected character rune slots` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `creates_the_expected_character_rune_slots` |
| `TestMartialArtistRunes > only lists global runes that can be socketed in Chakra slots` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `only_lists_global_runes_that_can_be_socketed_in_chakra_slots` |
| `TestMartialArtistRunes > applies a global armour rune's mods to the character` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `applies_a_global_armour_runes_mods_to_the_character` |
| `TestMartialArtistRunes > shows character rune attributes in the sidebar breakdown` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `shows_character_rune_attributes_in_the_sidebar_breakdown` |
| `TestMartialArtistRunes > calculates a hovered character rune without treating it as an item` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `calculates_a_hovered_character_rune_without_treating_it_as_an_item` |
| `TestMartialArtistRunes > caches hovered rune calculations until the build changes` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `caches_hovered_rune_calculations_until_the_build_changes` |
| `TestMartialArtistRunes > selecting None applies no rune mods` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `selecting_none_applies_no_rune_mods` |
| `TestMartialArtistRunes > stacks runes from independent character slots` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `stacks_runes_from_independent_character_slots` |
| `TestMartialArtistRunes > restores rune selections with undo and redo` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `restores_rune_selections_with_undo_and_redo` |
| `TestMartialArtistRunes > keeps rune selections with their item set` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `keeps_rune_selections_with_their_item_set` |
| `TestMartialArtistRunes > saves and loads character rune selections` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `saves_and_loads_character_rune_selections` |
| `TestMartialArtistRunes > ignores plural character socket descriptions` | ported | `crates/pob-modparser/tests/parity.rs` `parse_mod_matches_lua` ("2 Body Armour sockets" is in the ModCache corpus) |
| `TestMartialArtistRunes > sets the SocketRunesOnCharacter flag when granted by a mod` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `sets_the_socket_runes_on_character_flag_when_granted_by_a_mod` |
| `TestMartialArtistRunes > warns when a limited rune exceeds its augment limit` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `warns_when_a_limited_rune_exceeds_its_augment_limit` |
| `TestMartialArtistRunes > groups runes that share a named augment limit` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `groups_runes_that_share_a_named_augment_limit` |
| `TestMartialArtistRunes > does not group unrelated individually limited runes` | ported | `crates/pob-app/src/tabs/items/spec_character_runes.rs` `does_not_group_unrelated_individually_limited_runes` |

### spec/System/TestLeech_spec.lua

Rust equivalent: `crates/pob-engine/tests/offence_parity.rs` (`fn offence_matches_lua`, "dual wield leech" case: every leech output of two One Hand Maces with local and global leech and leech speed); the spec cases cover the keystones, caps, instant leech and dual wield modes.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestLeech > basic functionality > calculates leech for Life, Mana, and Energy Shield on attacks` | ported | `crates/pob-engine/tests/spec_leech.rs` `basic_functionality_calculates_leech_for_life_mana_and_energy_shield_on_attacks` |
| `TestLeech > basic functionality > calculates global leech on spells` | ported | `crates/pob-engine/tests/spec_leech.rs` `basic_functionality_calculates_global_leech_on_spells` |
| `TestLeech > basic functionality > treats 'Leeches X% of Physical Damage' on a weapon as local to that weapon` | ported | `crates/pob-engine/tests/spec_leech.rs` `basic_functionality_treats_leeches_x_of_physical_damage_on_a_weapon_as_local_to_that_weapon` |
| `TestLeech > basic functionality > applies global 'Leech X% of Physical Damage' to both weapons and spells` | ported | `crates/pob-engine/tests/spec_leech.rs` `basic_functionality_applies_global_leech_x_of_physical_damage_to_both_weapons_and_spells` |
| `TestLeech > basic functionality > does not apply PoE1 max-pool leech rate caps` | ported | `crates/pob-engine/tests/spec_leech.rs` `basic_functionality_does_not_apply_poe1_max_pool_leech_rate_caps` |
| `TestLeech > basic functionality > scales leech down with enemy level leech resistance without affecting Gain on Hit` | ported | `crates/pob-engine/tests/spec_leech.rs` `basic_functionality_scales_leech_down_with_enemy_level_leech_resistance_without_affecting_gain_on_hit` |
| `TestLeech > modifiers and damage cap > scales leech amount and rate with increased/more amount of resource leeched` | ported | `crates/pob-engine/tests/spec_leech.rs` `modifiers_and_damage_cap_scales_leech_amount_and_rate_with_increased_more_amount_of_resource_leeched` |
| `TestLeech > modifiers and damage cap > modifies leech duration and rate with faster/slower/more quickly/less quickly mods and clamps at 99% slower` | ported | `crates/pob-engine/tests/spec_leech.rs` `modifiers_and_damage_cap_modifies_leech_duration_and_rate_with_faster_slower_more_quickly_less_quickly_mods_and_clamps_at_99_slower` |
| `TestLeech > modifiers and damage cap > scales over-time leech rate with Recovery Rate without changing leech amount or instant rate` | ported | `crates/pob-engine/tests/spec_leech.rs` `modifiers_and_damage_cap_scales_over_time_leech_rate_with_recovery_rate_without_changing_leech_amount_or_instant_rate` |
| `TestLeech > modifiers and damage cap > caps hit damage for leech at 40,000 while still scaling with leech % and leech amount` | ported | `crates/pob-engine/tests/spec_leech.rs` `modifiers_and_damage_cap_caps_hit_damage_for_leech_at_40_000_while_still_scaling_with_leech_and_leech_amount` |
| `TestLeech > modifiers and damage cap > reduces leech when adding non-leechable damage above the 40,000 damage cap` | ported | `crates/pob-engine/tests/spec_leech.rs` `modifiers_and_damage_cap_reduces_leech_when_adding_non_leechable_damage_above_the_40_000_damage_cap` |
| `TestLeech > modifiers and damage cap > calculates leech from post-mitigation hit damage` | ported | `crates/pob-engine/tests/spec_leech.rs` `modifiers_and_damage_cap_calculates_leech_from_post_mitigation_hit_damage` |
| `TestLeech > instant leech > splits partial instant leech using average hit for instant and active instance for over-time` | ported | `crates/pob-engine/tests/spec_leech.rs` `instant_leech_splits_partial_instant_leech_using_average_hit_for_instant_and_active_instance_for_over_time` |
| `TestLeech > instant leech > clamps 100% and >100% instant leech and zeroes over-time rate` | ported | `crates/pob-engine/tests/spec_leech.rs` `instant_leech_clamps_100_and_100_instant_leech_and_zeroes_over_time_rate` |
| `TestLeech > instant leech > disables non-instant life leech while preserving instant life leech under UnaffectedByNonInstantLifeLeech` | ported | `crates/pob-engine/tests/spec_leech.rs` `instant_leech_disables_non_instant_life_leech_while_preserving_instant_life_leech_under_unaffectedbynoninstantlifeleech` |
| `TestLeech > single-active-instance mechanics > scales over-time rate down by uptime when active instances < 1` | ported | `crates/pob-engine/tests/spec_leech.rs` `single_active_instance_mechanics_scales_over_time_rate_down_by_uptime_when_active_instances_1` |
| `TestLeech > single-active-instance mechanics > increases effective base leech toward max roll as active instances increase` | ported | `crates/pob-engine/tests/spec_leech.rs` `single_active_instance_mechanics_increases_effective_base_leech_toward_max_roll_as_active_instances_increase` |
| `TestLeech > single-active-instance mechanics > prioritizes crit instances across multiple active hits via 1 - (1 - crit)^N` | ported | `crates/pob-engine/tests/spec_leech.rs` `single_active_instance_mechanics_prioritizes_crit_instances_across_multiple_active_hits_via_1_1_crit_n` |
| `TestLeech > single-active-instance mechanics > does not gain extra leech from crits when non-crit damage already hits the 40,000 cap` | ported | `crates/pob-engine/tests/spec_leech.rs` `single_active_instance_mechanics_does_not_gain_extra_leech_from_crits_when_non_crit_damage_already_hits_the_40_000_cap` |
| `TestLeech > dual-wielding modes > picks strongest active hand for overlapping alternating weapons with different attack speeds` | ported | `crates/pob-engine/tests/spec_leech.rs` `dual_wielding_modes_picks_strongest_active_hand_for_overlapping_alternating_weapons_with_different_attack_speeds` |
| `TestLeech > dual-wielding modes > uses instance-weighted average for non-overlapping alternating weapons` | ported | `crates/pob-engine/tests/spec_leech.rs` `dual_wielding_modes_uses_instance_weighted_average_for_non_overlapping_alternating_weapons` |
| `TestLeech > dual-wielding modes > handles single-hand and cross-hand expected max roll for doubleHitsWhenDualWielding` | ported | `crates/pob-engine/tests/spec_leech.rs` `dual_wielding_modes_handles_single_hand_and_cross_hand_expected_max_roll_for_doublehitswhendualwielding` |
| `TestLeech > dual-wielding modes > sums MH and OH leech below 40k cap and enforces a single 40k cap above it for combinesHitsWhenDualWielding` | ported | `crates/pob-engine/tests/spec_leech.rs` `dual_wielding_modes_sums_mh_and_oh_leech_below_40k_cap_and_enforces_a_single_40k_cap_above_it_for_combineshitswhendualwielding` |
| `TestLeech > keystones, conversions, and edge cases > supports leech damage-type conversion (as well as / instead of physical)` | ported | `crates/pob-engine/tests/spec_leech.rs` `keystones_conversions_and_edge_cases_supports_leech_damage_type_conversion_as_well_as_instead_of_physical` |
| `TestLeech > keystones, conversions, and edge cases > redirects hit-based Life leech to Energy Shield with Ghost Reaver` | ported | `crates/pob-engine/tests/spec_leech.rs` `keystones_conversions_and_edge_cases_redirects_hit_based_life_leech_to_energy_shield_with_ghost_reaver` |
| `TestLeech > keystones, conversions, and edge cases > redirects Life leech to Energy Shield with Immortal Ambition and respects UnaffectedByNonInstantLifeLeech` | ported | `crates/pob-engine/tests/spec_leech.rs` `keystones_conversions_and_edge_cases_redirects_life_leech_to_energy_shield_with_immortal_ambition_and_respects_unaffectedbynoninstantlifeleech` |
| `TestLeech > keystones, conversions, and edge cases > adds Mana instant leech proportion to Energy Shield under ManaLeechRecoversEnergyShield` | ported | `crates/pob-engine/tests/spec_leech.rs` `keystones_conversions_and_edge_cases_adds_mana_instant_leech_proportion_to_energy_shield_under_manaleechrecoversenergyshield` |
| `TestLeech > keystones, conversions, and edge cases > blocks leech under CannotLeech, CannotGain, and enemy CannotLeechFromSelf flags` | ported | `crates/pob-engine/tests/spec_leech.rs` `keystones_conversions_and_edge_cases_blocks_leech_under_cannotleech_cannotgain_and_enemy_cannotleechfromself_flags` |
| `TestLeech > keystones, conversions, and edge cases > restricts totem leech to DamageLifeLeechToPlayer and disables totem Gain on Hit` | ported | `crates/pob-engine/tests/spec_leech.rs` `keystones_conversions_and_edge_cases_restricts_totem_leech_to_damagelifeleechtoplayer_and_disables_totem_gain_on_hit` |
| `TestLeech > keystones, conversions, and edge cases > populates combined sidebar LeechGain outputs for both rate and showAverage modes` | ported | `crates/pob-engine/tests/spec_leech.rs` `keystones_conversions_and_edge_cases_populates_combined_sidebar_leechgain_outputs_for_both_rate_and_showaverage_modes` |
| `TestLeech > keystones, conversions, and edge cases > generates CALCS leech breakdowns without errors for single, dual-wield, and instant setups` | ported | `crates/pob-engine/tests/spec_leech.rs` `keystones_conversions_and_edge_cases_generates_calcs_leech_breakdowns_without_errors_for_single_dual_wield_and_instant_setups` |

### spec/System/TestLoadouts_spec.lua

Rust equivalent: `crates/pob-app/src/build/loadouts/tests.rs` `sync_and_selection_match_lua` (oracle: `SyncLoadouts`, `GetLoadoutByName`, `SetActiveLoadout`) and `crates/pob-app/src/build/loadouts/spec_tests.rs` (the loadout operations of `manage.rs` and `reorder.rs`).

| Lua test | Status | Rust test / reason |
|---|---|---|
| `Build > NewLoadout > Creates a new loadout with the correct name and sets it as active` / `... when the name has a link identifier` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `build::new_loadout_is_named_and_active`, `build::new_loadout_with_a_link_identifier` |
| `Build > CopyLoadout > Copies a loadout with a new name` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `build::copy_loadout_copies_the_tree_and_every_set` |
| `Build > CopyLoadout > copies the only item set / skill set / config set when there's only one left` (3) | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `build::copy_loadout_copies_the_only_item_set`, `copy_loadout_copies_the_only_skill_set`, `copy_loadout_copies_the_only_config_set` (found new builds' tree had no version, so its loadout was named `[0.1] Default` and matched no set; `BuildState::new_build` now gives it the latest version, as `TreeTab:Load` does) |
| `Build > DeleteLoadout > Deletes a loadout and sets the next to the requested loadout by name` / `Deleting the first loadout with one other loadout decrements the index ...` / `Deleting the first loadout with multiple other loadouts does not change the index ...` / `preserves singleton sets shared by the remaining loadout` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `build::delete_loadout_activates_the_requested_loadout`, `deleting_the_first_of_two_loadouts_keeps_the_other_sets_ids`, `deleting_the_first_of_several_loadouts_keeps_the_other_sets_ids`, `deleting_a_loadout_keeps_singleton_sets_it_shares` |
| `Build > RenameLoadout > renames a loadout and calls the callback` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `build::rename_loadout_retitles_the_tree_and_every_set` |
| `Build > ReorderLoadout > *` (15 cases: same index, forward/backward moves with the active spec at/before/after, filtered list indices, multiple filtered specs, out of bounds, reorder default) | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `reorder::*` (the 15 cases: `the_same_index_changes_nothing`, `forward_with_the_active_loadout_moving` / `_after_the_move` / `_inside_the_move`, `backward_with_the_active_loadout_moving` / `_inside_the_move` / `_before_the_move`, `filtered_list_indices_differ_from_the_tree_list`, `filtered_list_moving_backward`, `filtered_tree_first_in_the_list`, `several_filtered_trees`, `several_filtered_trees_moving_backward`, `the_active_loadout_stays_active_with_a_filtered_list`, `out_of_bounds_indices_change_nothing`, `moving_a_loadout_backward`, `the_default_loadout_moves_and_back`) |
| `BuildSetListControl > passes the loadout title through the F2 rename shortcut` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `f2_renames_the_selected_loadout` (`ManagePopup::rename_selected`, the list's F2 handler) |
| `BuildSetService > NewLoadout > creates a new loadout` / `creates a new loadout with a linkIdentifier` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `service::creates_a_loadout`, `build::new_loadout_with_a_link_identifier` |
| `BuildSetService > CopyLoadout > copies an existing loadout and selects it` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `service::copy_loadout_selects_the_copy` |
| `BuildSetService > RenameLoadout > renames an existing loadout` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `service::renames_a_loadout` |
| `BuildSetService > DeleteLoadout > deletes the current loadout` / `deletes the loadout before the current` / `deletes the loadout after the current` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `service::deleting_the_current_loadout_activates_the_one_before`, `deleting_the_loadout_before_the_current`, `deleting_the_loadout_after_the_current` |
| `BuildSetService > CustomLoadout > *` (6 cases: all -1, copy all, mixed new/copy, selects new, partial copy, copy spec + new sets) | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `service::custom_loadout_of_new_sets`, `custom_loadout_copying_every_set`, `custom_loadout_mixing_new_and_copied_sets`, `custom_loadout_is_selected`, `custom_loadout_copying_some_sets`, `custom_loadout_copying_a_tree_with_new_sets` |
| `BuildSetService > SpecNameLookup > *` (4 cases) | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `service::spec_name_lookup_has_every_tree_title_once` (the four cases) |
| `BuildSetService > Integration > completes a loadout lifecycle` / `deletes all but the last loadout then copies it` / `New Loadout, delete config, rename default, create custom` | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `service::loadout_lifecycle`, `delete_all_but_the_last_loadout_then_copy_it`, `new_loadout_delete_config_rename_default_and_custom` |
| `BuildSetService > Integration > does not leave the config / item / skill set in a broken state when deleting the last ... set along with the loadout` (3) | ported | `crates/pob-app/src/build/loadouts/spec_tests.rs` `service::deleting_with_the_last_config_set`, `deleting_with_the_last_item_set`, `deleting_with_the_last_skill_set` |

### spec/System/TestMinionRage_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/config/tests.rs` `shown_and_enabled_options_match_lua` (its "spirit minions" case has an unsupported non-Reaver minion); nothing uses Rage III, Skeletal Reavers or Manifest Weapon.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `Minion Rage > hides Minion Rage for an unsupported non-Reaver minion` | ported | `crates/pob-app/src/tabs/config/tests.rs` `fn shown_and_enabled_options_match_lua` ("spirit minions" case: Skeletal Arsonist, shown state of every option compared) |
| `Minion Rage > shows Minion Rage for a minion supported by Rage III` | ported | `crates/pob-app/src/tabs/config/spec_visibility.rs` `shows_minion_rage_for_a_minion_supported_by_rage_iii` |
| `Minion Rage > shows player Rage for a player skill supported by Rage III` | ported | `crates/pob-app/src/tabs/config/spec_visibility.rs` `shows_player_rage_for_a_player_skill_supported_by_rage_iii` |
| `Minion Rage > shows Minion Rage for Skeletal Reavers without Rage support` | ported | `crates/pob-app/src/tabs/config/spec_visibility.rs` `shows_minion_rage_for_skeletal_reavers_without_rage_support` |
| `Minion Rage > clamps configured Minion Rage to Maximum Rage` | ported | `crates/pob-engine/tests/spec_minion_rage.rs` `minion_rage_clamps_configured_minion_rage_to_maximum_rage` |
| `Minion Rage > grants Skeletal Reavers 3% increased Attack Speed per Rage` | ported | `crates/pob-engine/tests/spec_minion_rage.rs` `minion_rage_grants_skeletal_reavers_3_increased_attack_speed_per_rage` |
| `Minion Rage > applies Skeletal Reaver quality to Rage effect` | ported | `crates/pob-engine/tests/spec_minion_rage.rs` `minion_rage_applies_skeletal_reaver_quality_to_rage_effect` |
| `Minion Rage > applies Rage III Attack Speed only below Maximum Rage` | ported | `crates/pob-engine/tests/spec_minion_rage.rs` `minion_rage_applies_rage_iii_attack_speed_only_below_maximum_rage` |
| `Minion Rage > applies Rage as more Attack Damage to minions` | ported | `crates/pob-engine/tests/spec_minion_rage.rs` `minion_rage_applies_rage_as_more_attack_damage_to_minions` |
| `Minion Rage > uses Maximum Rage from a weapon copied by Manifest Weapon` | ported | `crates/pob-engine/tests/spec_minion_rage.rs` `minion_rage_uses_maximum_rage_from_a_weapon_copied_by_manifest_weapon` |

### spec/System/TestMiscCalculator_spec.lua

Rust equivalent: `crates/pob-engine/tests/spec_misc_calculator.rs` runs the busted cases against the Rust calculations (`spec_harness`). The no-override case is also covered by perform parity.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `MiscCalculator > repItem behaviour > calculates off-hand without a weapon` | ported | `crates/pob-engine/tests/perform_parity.rs` `fn perform_matches_lua` ("low life no boss" case: a Focus with no weapon, EnergyShield compared) |
| `MiscCalculator > repItem behaviour > unequips the off-hand focus when replacing weapon 1 with two-handed weapons` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_unequips_the_off_hand_focus_when_replacing_weapon_1_with` |
| `MiscCalculator > repItem behaviour > keeps the off-hand quiver when using bow` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_keeps_the_off_hand_quiver_when_using_bow` |
| `MiscCalculator > repItem behaviour > keeps the off-hand focus when using a two-handed weapon with Giant's Blood` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_keeps_the_off_hand_focus_when_using_a_two_handed_weapon_w` |
| `MiscCalculator > repItem behaviour > removes the off-hand quiver when using a two-handed weapon with Giant's Blood` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_removes_the_off_hand_quiver_when_using_a_two_handed_weapo` |
| `MiscCalculator > repItem behaviour > keeps the off-hand focus when using a staff with Instruments of Power` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_keeps_the_off_hand_focus_when_using_a_staff_with_instrume` |
| `MiscCalculator > repItem behaviour > keeps rare off-hand sceptre when using a talisman with Lord of the Wilds` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_keeps_rare_off_hand_sceptre_when_using_a_talisman_with_lo` |
| `MiscCalculator > repItem behaviour > unequips unique off-hand sceptre when using a talisman with Lord of the Wilds` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_unequips_unique_off_hand_sceptre_when_using_a_talisman_wi` |
| `MiscCalculator > repItem behaviour > keeps off-hand when using one-handed weapon` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_keeps_off_hand_when_using_one_handed_weapon` |
| `MiscCalculator > repItem behaviour > applies Arcane Archery to wand bonuses and revalidates the off hand` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_applies_arcane_archery_to_wand_bonuses_and_revalidates_th`; the off-hand revalidation is also in `crates/pob-app/src/tabs/items/port_tests.rs` `losing_arcane_archery_unequips_a_wand_beside_a_bow_like_lua` |
| `MiscCalculator > repItem behaviour > retains a wand when comparing a bow with Arcane Archery` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_retains_a_wand_when_comparing_a_bow_with_arcane_archery` |
| `MiscCalculator > repItem behaviour > does not count an incompatible wand in a saved set or bow comparison` | ported | `crates/pob-engine/tests/spec_misc_calculator.rs` `misccalculator_repitem_behaviour_does_not_count_an_incompatible_wand_in_a_saved_set_or_bow` |

### spec/System/TestOffence_spec.lua

Rust equivalent: `crates/pob-engine/tests/offence_parity.rs`; it has partial skill conversions but no conversion mods totalling over 100%.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestOffence > rounds each scaled damage conversion to a whole percent` | ported | `crates/pob-engine/tests/spec_offence.rs` `rounds_each_scaled_damage_conversion_to_a_whole_percent` |
| `TestOffence > keeps converted damage fractional until destination calculation` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` ("bow attacks" case: Lightning Arrow's partial physical-to-lightning conversion, *SummedMinBase compared exactly) |

### spec/System/TestPartyTab_spec.lua

Rust equivalent: `crates/pob-engine/src/party/parse.rs` (unit tests on `parse_member_stats`).

| Lua test | Status | Rust test / reason |
|---|---|---|
| `PartyTab > parses decimal tagged party member stats without treating the value as a nested key` | ported | `crates/pob-engine/src/party/parse.rs` `fn decimal_tagged_member_stats` |
| `PartyTab > preserves existing nested party member stats when parsing another stat for the same output table` | ported | `crates/pob-engine/src/party/parse.rs` `fn nested_member_stats_are_kept` |

### spec/System/TestPassiveSpec_spec.lua

Rust equivalent: `crates/pob-tree/tests/spec_parity.rs`; randomised allocation/dealloc walks (including weapon-set alloc modes 1 and 2) are oracle-compared on every tree version, but none of the fixed-node weapon-set scenarios, item-granted sockets (Zarokh's Gift, Voices), anoint grants or stale jewel ids has a test.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestPassiveSpec > ignores stale jewel socket item ids when loading saved builds` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `ignores_stale_jewel_socket_item_ids_when_loading_saved_builds` |
| `TestPassiveSpec > does not crash when radius helpers see a stale jewel socket item id` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `does_not_crash_when_radius_helpers_see_a_stale_jewel_socket_item_id` |
| `TestPassiveSpec > grants Zarokh's Gift as an active free sinister jewel socket from item mods` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `grants_zarokhs_gift_as_an_active_free_sinister_jewel_socket_from_item_mods` |
| `TestPassiveSpec > jewel socketed in item-granted Zarokh's Gift contributes in the same recompute` | ported | `crates/pob-engine/tests/spec_passive_spec.rs` `jewel_socketed_in_item_granted_zarokh_s_gift_contributes_in_the_same_recompute` |
| `TestPassiveSpec > does not apply radius effects from jewels in item-granted Zarokh's Gift` | ported | `crates/pob-engine/tests/spec_passive_spec.rs` `does_not_apply_radius_effects_from_jewels_in_item_granted_zarokh_s_gift` |
| `TestPassiveSpec > builds opposite-set skill contexts with radius jewels` | ported | `crates/pob-engine/tests/spec_passive_spec.rs` `builds_opposite_set_skill_contexts_with_radius_jewels` |
| `TestPassiveSpec > does not apply jewel socket passive skill effect to jewels in item-granted Zarokh's Gift` | ported | `crates/pob-engine/tests/spec_passive_spec.rs` `does_not_apply_jewel_socket_passive_skill_effect_to_jewels_in_item_granted_zarokh_s_gift` |
| `TestPassiveSpec > calculator replacement without Zarokh's Gift ignores jewels in stale granted sockets` | ported | `crates/pob-engine/tests/spec_passive_spec.rs` `calculator_replacement_without_zarokh_s_gift_ignores_jewels_in_stale_granted_sockets` |
| `TestPassiveSpec > calculator replacement granting Zarokh's Gift uses socket jewels without mutating the build spec` | ported | `crates/pob-engine/tests/spec_passive_spec.rs` `calculator_replacement_granting_zarokh_s_gift_uses_socket_jewels_without_mutating_the_buil` |
| `TestPassiveSpec > does not allow unique jewels in item-granted Zarokh's Gift` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `does_not_allow_unique_jewels_in_item_granted_zarokhs_gift` |
| `TestPassiveSpec > resolves Voices sinister socket grants by alias order` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `resolves_voices_sinister_socket_grants_by_alias_order` |
| `TestPassiveSpec > Voices grants free Sinister Jewel sockets from an active tree jewel` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `voices_grants_free_sinister_jewel_sockets_from_an_active_tree_jewel` |
| `TestPassiveSpec > removes Voices-granted sockets when the Voices jewel is removed` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `removes_voices_granted_sockets_when_the_voices_jewel_is_removed` |
| `TestPassiveSpec > does not remove a user-allocated passive when an item grant goes away` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `does_not_remove_a_user_allocated_passive_when_an_item_grant_goes_away` |
| `TestPassiveSpec > does not persist ordinary anoint notables as granted tree allocations` | ported | `crates/pob-engine/tests/spec_passive_spec.rs` `does_not_persist_ordinary_anoint_notables_as_granted_tree_allocations` |
| `TestPassiveSpec > anoint tooltip comparison includes jewels in a prospective Zarokh's Gift socket` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `anoint_tooltip_comparison_includes_jewels_in_a_prospective_zarokhs_gift_socket` |
| `TestPassiveSpec > removes secondary socket grants from jewels in a removed granted socket` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `removes_secondary_socket_grants_from_jewels_in_a_removed_granted_socket` |
| `TestPassiveSpec > replaces Zarokh's Gift with an ordinary amulet anoint and removes the socket jewel effect` | ported | `crates/pob-engine/tests/spec_passive_spec.rs` `replaces_zarokh_s_gift_with_an_ordinary_amulet_anoint_and_removes_the_socket_jewel_effect` |
| `TestPassiveSpec > ignores grants from duplicate limited Voices jewels` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `ignores_grants_from_duplicate_limited_voices_jewels` |
| `TestPassiveSpec > jewel socketed in a Voices-granted Sinister socket contributes in the same recompute` | ported | `crates/pob-engine/tests/spec_passive_spec.rs` `jewel_socketed_in_a_voices_granted_sinister_socket_contributes_in_the_same_recompute` |
| `TestPassiveSpec > remaps legacy class ids only for trees before 0.4` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `remaps_legacy_class_ids_only_for_trees_before_0_4` |
| `TestPassiveSpec > rebuilds an allocated jewel socket's distance from the class start` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `rebuilds_an_allocated_jewel_sockets_distance_from_the_class_start` |
| `TestPassiveSpec > normal passive allocation promotes the shortest path instead of using a longer detour` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `normal_passive_allocation_promotes_the_shortest_path_instead_of_using_a_longer_detour` |
| `TestPassiveSpec > normal passive allocation preserves an unused weapon-set path` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `normal_passive_allocation_preserves_an_unused_weapon_set_path` |
| `TestPassiveSpec > normal passive allocation promotes a required weapon-set path` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `normal_passive_allocation_promotes_a_required_weapon_set_path` |
| `TestPassiveSpec > weapon-set allocation cannot originate from another weapon set path` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `weapon_set_allocation_cannot_originate_from_another_weapon_set_path` |
| `TestPassiveSpec > weapon-set allocation paths around jewel sockets` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `weapon_set_allocation_paths_around_jewel_sockets` |
| `TestPassiveSpec > normal passives cannot stay connected through weapon-set-only paths` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `normal_passives_cannot_stay_connected_through_weapon_set_only_paths` |
| `TestPassiveSpec > switching an attribute node's attribute leaves the tree every spec shares as it was` | ported | `crates/pob-tree/tests/spec_passive_spec.rs` `switching_an_attribute_nodes_attribute_leaves_the_tree_every_spec_shares_as_it_was` |

### spec/System/TestPoEAPIAuth_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/import/api.rs` (in-file tests); requests go through a `pob_trade::transport::Transport`, so the error paths of `login`, `refresh` and `get` run over a fake transport.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `PoEAPI auth > passes token exchange errors to the auth callback #auth` | ported | `crates/pob-app/src/tabs/import/api.rs` `tests::passes_token_exchange_errors_to_the_auth_callback` (fake `Transport`) |
| `PoEAPI auth > reports OAuth state mismatches without exchanging a token` | ported | `crates/pob-app/src/tabs/import/api.rs` `tests::reports_oauth_state_mismatches_without_exchanging_a_token` |
| `PoEAPI auth > reports a failed token refresh to rate-limited requests instead of crashing #auth` | ported | `crates/pob-app/src/tabs/import/api.rs` `tests::reports_a_failed_token_refresh_to_rate_limited_requests` (fake `Transport`; `NoAuth`, then the tab forgets the tokens; the limiter stays open) |
| `PoEAPI auth > configures the callback server clipboard fallback for 60 seconds` | ported | `crates/pob-app/src/tabs/import/api.rs` `tests::login_server_waits_for_the_timeout` (`LOGIN_TIMEOUT` is 60 s; the authorize URL reaches the `open` callback, which `character_ui.rs` copies to the clipboard; the server gives up after the injected timeout) |

### spec/System/TestPowerReport_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/tree/power/spec_tests.rs` (the report filter, and `PowerJob` with a stub calculator in place of the Lua mock `miscCalculator`); `crates/pob-app/src/tabs/tree/power/tests.rs` compares node power, queued paths and report rows with Lua on a generated build.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `PowerReportListControl > Show Unallocated excludes allocated nodes` | ported | `crates/pob-app/src/tabs/tree/power/spec_tests.rs` `show_unallocated_excludes_allocated_nodes` |
| `PowerReportListControl > Show Allocated includes allocated nodes` | ported | `crates/pob-app/src/tabs/tree/power/spec_tests.rs` `show_allocated_includes_allocated_nodes` |
| `PowerBuilder > calculates multi-node paths for report rows and keeps standalone heat map scores` | ported | `crates/pob-app/src/tabs/tree/power/spec_tests.rs` `calculates_multi_node_paths_for_report_rows_and_keeps_standalone_heat_map_scores` (real tree nodes of the mock's types; `PowerJob::step` then `step_paths` for `PowerBuilder` then `PathPowerBuilder`) |

### spec/System/TestSearchHost_spec.lua

Rust equivalent: `crates/pob-app/src/widgets/search.rs` (SearchHost, used by the dropdowns) and its tests in `widgets/search/tests.rs`.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `SearchHost > merges all overlapping ranges when word order is ignored` | ported | `crates/pob-app/src/widgets/search/tests.rs` `fn unordered_words_merge_overlapping_ranges` |

### spec/System/TestSkillsTab_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/skills/tests.rs`, `skills/spec_tests.rs`, `skills/weapon_sets.rs`, `crates/pob-build/src/skills/process.rs`, `crates/pob-build/tests/skills_parity.rs`.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestSkillsTab > SkillsTab > only shows the build-note shortcut when it is available` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `only_shows_the_build_note_shortcut_when_it_is_available` |
| `TestSkillsTab > SkillsTab > NewSkillSet > Creates a new skill set with specified ID` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `new_skill_set_creates_a_set_with_the_given_id` |
| `TestSkillsTab > SkillsTab > NewSkillSet > Assigns auto-incremented ID when not specified` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `fn skill_sets_and_undo_round_trip` |
| `TestSkillsTab > SkillsTab > NewSkillSet > Adds set to order list` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `fn skill_sets_and_undo_round_trip` |
| `TestSkillsTab > SkillsTab > NewSkillSet > Updates the mod flag` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `skill_set_edits_update_the_mod_flag` |
| `TestSkillsTab > SkillsTab > CopySkillSet > Copies a skill set with a new name` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `copy_skill_set_copies_under_a_new_name_and_id` |
| `TestSkillsTab > SkillsTab > CopySkillSet > Deep copies all socket groups and gems` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `copy_skill_set_copies_under_a_new_name_and_id` |
| `TestSkillsTab > SkillsTab > CopySkillSet > Returns copied skill set with next ID` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `copy_skill_set_copies_under_a_new_name_and_id` |
| `TestSkillsTab > SkillsTab > CopySkillSet > Adds copied skill set to order list` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `copy_skill_set_copies_under_a_new_name_and_id` |
| `TestSkillsTab > SkillsTab > CopySkillSet > Updates the mod flag` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `skill_set_edits_update_the_mod_flag` |
| `TestSkillsTab > SkillsTab > RenameSkillSet > Renames a skill set` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `rename_skill_set_renames_only_existing_sets` |
| `TestSkillsTab > SkillsTab > RenameSkillSet > Does not rename non-existent skill set` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `rename_skill_set_renames_only_existing_sets` |
| `TestSkillsTab > SkillsTab > RenameSkillSet > Updates the mod flag` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `skill_set_edits_update_the_mod_flag` |
| `TestSkillsTab > SkillsTab > DeleteSkillSet > Deletes a skill set and its order entry` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `delete_skill_set_removes_the_set_and_its_order_entry` |
| `TestSkillsTab > SkillsTab > DeleteSkillSet > allows deletion of the last skill set` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `delete_skill_set_removes_the_set_and_its_order_entry` |
| `TestSkillsTab > SkillsTab > SetActiveSkillSet > Switches to a valid skill set` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `fn skill_sets_and_undo_round_trip` |
| `TestSkillsTab > SkillsTab > SetActiveSkillSet > Defaults to first skill set if invalid ID provided` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `set_active_skill_set_falls_back_to_the_first_set` |
| `TestSkillsTab > SkillsSetService > NewSkillSet > Creates a new skill set via service` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `fn skill_sets_and_undo_round_trip` |
| `TestSkillsTab > SkillsSetService > NewSkillSet > Sets newly created skill as active` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `fn skill_sets_and_undo_round_trip` |
| `TestSkillsTab > SkillsSetService > NewSkillSet > Adds an undo state` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > CopySkillSet > Copies a skill set via service` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > CopySkillSet > Sets copied skill set as active via service` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > CopySkillSet > Adds an undo state when copying a skill set` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > RenameSkillSet > Renames a skill set via service` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > RenameSkillSet > Does not rename non-existent skill set` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > RenameSkillSet > Adds an undo state when renaming` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > DeleteSkillSet > Deletes a skill set via service` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > DeleteSkillSet > Switches active skill set when deleting current` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > DeleteSkillSet > Does not delete last skill set via service` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > DeleteSkillSet > Adds an undo state when deleting` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillsSetService > Integration > Completes a skill set lifecycle` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_skill_set_service_activates_sets_and_adds_undo_states` |
| `TestSkillsTab > SkillSetStateManagement > Socket group persistence > Preserves socket groups across skill set switches` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `fn skill_sets_and_undo_round_trip` |
| `TestSkillsTab > SkillSetStateManagement > Socket group persistence > Preserves nested gem data across skill set switches` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `nested_gem_data_survives_skill_set_switches` |
| `TestSkillsTab > SkillSetStateManagement > Default values > Initializes new skill sets with default structure` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `initializes_new_skill_sets_with_default_structure` |
| `TestSkillsTab > SkillSetStateManagement > Default values > Copies socket group structure when copying skill sets` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `copying_a_skill_set_keeps_its_groups_and_removed_groups` |
| `TestSkillsTab > SkillSetStateManagement > Default values > Clones removed granted-skill groups in undo states` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `undo_states_keep_their_own_removed_groups` |
| `TestSkillsTab > SkillSetStateManagement > Default values > persists removed granted-skill groups` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `removed_granted_skill_groups_survive_save_and_load` |
| `TestSkillsTab > SkillSetStateManagement > Default values > keeps special generated source gems immutable` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `generated_source_gems_cannot_be_renamed_or_deleted` |
| `TestSkillsTab > SkillSetStateManagement > Weapon set assignments > does not calculate weapon-set validity before the first output revision` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `weapon_set_validity_waits_for_the_first_calculation` |
| `TestSkillsTab > SkillSetStateManagement > Weapon set assignments > calculates the inactive context only when checkbox validity is requested` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `the_inactive_weapon_set_is_calculated_only_when_asked` |
| `TestSkillsTab > SkillSetStateManagement > Weapon set assignments > defaults legacy groups to both sets and preserves explicit false values` | ported | `crates/pob-build/tests/skills_parity.rs` `fn gem_resolution_matches_lua` (legacy groups and explicit `set1="false"` loaded and saved like Lua) |
| `TestSkillsTab > SkillSetStateManagement > Weapon set assignments > persists the fixed set of generated default attacks` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `default_attacks_keep_the_weapon_set_of_their_slot` |
| `TestSkillsTab > SkillSetStateManagement > Weapon set assignments > normalizes persisted groups with neither weapon set selected` | ported | `crates/pob-build/tests/skills_parity.rs` `fn gem_resolution_matches_lua` (Helmet group saved false/false); `crates/pob-app/src/tabs/skills/weapon_sets.rs` `fn validity_moves_groups_between_sets` |
| `TestSkillsTab > SkillSetStateManagement > Weapon set assignments > does not allow both weapon sets to be unchecked` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `both_weapon_sets_cannot_be_unticked` |
| `TestSkillsTab > SkillSetStateManagement > Weapon set assignments > forces skills with the all-weapon-sets reservation stat to both` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `skills_reserving_in_every_weapon_set_are_forced_into_both` |
| `TestSkillsTab > SkillSetStateManagement > Weapon set assignments > hides item and tree granted effects from the gem selector` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `fn gem_search_lists_match_lua` (full gem list compared with Lua's) |

### spec/System/TestSkills_spec.lua

Rust equivalent: none (scattered); the engine parity tests (`crates/pob-engine/tests/{perform,offence,init_env}_parity.rs`) only run a fixed set of generated builds (Fireball, Spark, Boneshatter, Lightning Arrow, Raise Zombie, Cast on Critical/Dodge, etc., no custom mods), so almost none of the specific skills, supports and mods tested here are exercised; a few UI behaviours are covered by `crates/pob-app` oracle tests.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestSkills > evaluates GemTag mod tags against active skill gem tags` | ported | `crates/pob-engine/tests/spec_native.rs` `skills_evaluates_gem_tag_mod_tags_against_active_skill_gem_tags` |
| `TestSkills > applies Fire Mastery level to Apocalypse through the source gem tag` | ported | `crates/pob-engine/tests/spec_skills.rs` `applies_fire_mastery_level_to_apocalypse_through_the_source_gem_tag` |
| `TestSkills > evaluates conditional gem levels using the source gem support count` | ported | `crates/pob-engine/tests/spec_skills.rs` `evaluates_conditional_gem_levels_using_the_source_gem_support_count` |
| `TestSkills > applies Leylines Runic Ward degeneration` | ported | `crates/pob-engine/tests/spec_skills.rs` `applies_leylines_runic_ward_degeneration` |
| `TestSkills > calculates Scouring Flame runic ward cost and efficiency` | ported | `crates/pob-engine/tests/spec_skills.rs` `calculates_scouring_flame_runic_ward_cost_and_efficiency` |
| `TestSkills > calculates runic infusion support costs from maximum runic ward` | ported | `crates/pob-engine/tests/spec_skills.rs` `calculates_runic_infusion_support_costs_from_maximum_runic_ward` |
| `TestSkills > calculates Runic Reprieve's ongoing runic ward cost` | ported | `crates/pob-engine/tests/spec_skills.rs` `calculates_runic_reprieve_s_ongoing_runic_ward_cost` |
| `TestSkills > applies Advanced Thaumaturgy quality stats only when enabled` | ported | `crates/pob-engine/tests/spec_skills_model.rs` `applies_advanced_thaumaturgy_quality_stats_only_when_enabled` |
| `TestSkills > describes quality stats from secondary skill stat sets` | ported | `crates/pob-engine/tests/spec_skills_model.rs` `describes_quality_stats_from_secondary_skill_stat_sets` |
| `TestSkills > uses companion resistances in the beast library controls` | ported | `crates/pob-app/src/build/spectre_library/tests.rs` `fn library_lists_and_stats_match_lua` (every sort mode and the resists panel for spectre and beast libraries against `OpenSpectreLibrary`) |
| `TestSkills > uses granted effect minion list when active skill minion list is missing` | ported | `crates/pob-app/src/tabs/skills/spec_minions.rs` `uses_granted_effect_minion_list_when_active_skill_minion_list_is_missing` |
| `TestSkills > does not crash when minion activeSkillList is missing` / `... is an empty table` | not ported | Lua nil-guard crash regressions on hand-built tables; not representable in the typed Rust model |
| `TestSkills > populates minion skill list and UI controls after full OnFrame cycle` | ported | `crates/pob-app/src/tabs/skills/spec_minions.rs` `populates_minion_skill_list_and_ui_controls_after_full_on_frame_cycle` (control state checked against the Lua oracle) |
| `TestSkills > shows minion skill controls for a skill assigned to the inactive weapon set` | ported | `crates/pob-engine/tests/spec_skills.rs` `shows_minion_skill_controls_for_a_skill_assigned_to_the_inactive_weapon_set` |
| `TestSkills > does not crash rendering socket tooltip when minion skill selection is missing` | ported | `crates/pob-app/src/tabs/skills/spec_minions.rs` `does_not_crash_rendering_socket_tooltip_when_minion_skill_selection_is_missing` |
| `TestSkills > does not crash when importing a character with a minion main skill and passive tree (issue #2243)` | ported | `crates/pob-app/src/tabs/skills/spec_minions.rs` `does_not_crash_when_importing_a_character_with_a_minion_main_skill_and_passive_tree` |
| `TestSkills > applies minion skill stat set selections to the selected minion skill only` | ported | `crates/pob-engine/tests/spec_skills.rs` `applies_minion_skill_stat_set_selections_to_the_selected_minion_skill_only` |
| `TestSkills > Test blasphemy reserving Spirit` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_blasphemy_reserving_spirit` |
| `TestSkills > applies life reservation efficiency to Atziri's Communion Blasphemy reservation` | ported | `crates/pob-engine/tests/spec_skills.rs` `applies_life_reservation_efficiency_to_atziri_s_communion_blasphemy_reservation` |
| `TestSkills > rounds Blasphemy curse magnitudes to the nearest integer` | ported | `crates/pob-engine/tests/spec_skills.rs` `rounds_blasphemy_curse_magnitudes_to_the_nearest_integer` |
| `TestSkills > applies active skill reservation multiplier to linked buff spirit reservation` | ported | `crates/pob-engine/tests/spec_skills.rs` `applies_active_skill_reservation_multiplier_to_linked_buff_spirit_reservation` |
| `TestSkills > Keeps Virtuous armour scaling during Full DPS loop` | ported | `crates/pob-engine/tests/spec_native.rs` `skills_keeps_virtuous_armour_scaling_during_full_dps_loop` |
| `TestSkills > Test cost efficiency modifiers` / `Test cost efficiency with cost modifiers` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_cost_efficiency_modifiers` + `crates/pob-engine/tests/spec_skills.rs` `test_cost_efficiency_with_cost_modifiers` |
| `TestSkills > converts positive flat Mana cost to partial/full Life cost` / `does not convert negative flat Mana cost to partial/full Life cost` / `moves only positive flat Mana cost when skills cost Life instead` (5 its) | ported | `crates/pob-engine/tests/spec_skills.rs` `converts_positive_flat_mana_cost_to_partial_life_cost` + `crates/pob-engine/tests/spec_skills.rs` `converts_positive_flat_mana_cost_to_full_life_cost` + `crates/pob-engine/tests/spec_skills.rs` `does_not_convert_negative_flat_mana_cost_to_partial_life_cost` + `crates/pob-engine/tests/spec_skills.rs` `does_not_convert_negative_flat_mana_cost_to_full_life_cost` + `crates/pob-engine/tests/spec_skills.rs` `moves_only_positive_flat_mana_cost_when_skills_cost_life_instead` |
| `TestSkills > Test socket group pasting with corruption levels and count` | ported | `crates/pob-app/src/tabs/skills/spec_tests.rs` `socket_group_pasting_keeps_corruption_levels_and_count` |
| `TestSkills > Fractional skill count scales Full DPS` | ported | `crates/pob-engine/tests/spec_skills.rs` `fractional_skill_count_scales_full_dps` |
| `TestSkills > Test mana cost efficiency with support gems` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_mana_cost_efficiency_with_support_gems` |
| `TestSkills > Consumed Charge Effect` | ported | `crates/pob-engine/tests/spec_skills.rs` `consumed_charge_effect` |
| `TestSkills > Test 'every rage also grants you' for minion mods and minion apply to you mods` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_every_rage_also_grants_you_for_minion_mods_and_minion_apply_to_you_mods` |
| `TestSkills > applies generated minion offensive multiplier to attack damage` | ported | `crates/pob-engine/tests/spec_skills.rs` `applies_generated_minion_offensive_multiplier_to_attack_damage` |
| `TestSkills > does not apply minion offensive multiplier to spectre or companion added damage` | ported | `crates/pob-engine/tests/spec_skills.rs` `does_not_apply_minion_offensive_multiplier_to_spectre_or_companion_added_damage` |
| `TestSkills > uses selected companion names in skill displays` | ported | `crates/pob-engine/tests/spec_skills.rs` `uses_selected_companion_names_in_skill_displays` |
| `TestSkills > Inspiring Ally only mirrors companion damage, not generic minion damage` | ported | `crates/pob-engine/tests/spec_skills.rs` `inspiring_ally_only_mirrors_companion_damage_not_generic_minion_damage` |
| `TestSkills > Test stacking persistent buff supports of same category` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_stacking_persistent_buff_supports_of_same_category` |
| `TestSkills > Test corrupted blood config` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_corrupted_blood_config` |
| `TestSkills > support-granted active skills inherit the linked active skill level` / `... regardless of meta gem order` / `... inherit tree gem levels from the linked skill` (3 its) | ported | `crates/pob-engine/tests/spec_skills.rs` `support_granted_active_skills_inherit_the_linked_active_skill_level` + `crates/pob-engine/tests/spec_skills.rs` `support_granted_active_skills_inherit_from_the_supported_skill_regardless_of_meta_gem_orde` (not Rust-backed: "support-granted active skills inherit tree gem levels from the linked skill"; not Rust-backed: the spec sets state directly on Lua objects (node.alloc on ascendancy nodes, socket group selection) that the saved build does not keep; a Lua reload of that save gives the same value as Rust) |
| `TestSkills > Flame Breath attack speed scales DPS and is not capped by its channel cooldown` | ported | `crates/pob-engine/tests/spec_skills.rs` `flame_breath_attack_speed_scales_dps_and_is_not_capped_by_its_channel_cooldown` |
| `TestSkills > Test Atziri's Allure - ignore curse limit` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_atziri_s_allure_ignore_curse_limit` |
| `TestSkills > Test Added Cooldown interaction with +1 Limit` | ported | `crates/pob-calc/src/offence/tests.rs` `fn skill_cooldown_matches_lua` (`calcSkillCooldown` with added cooldown and AdditionalCooldownUses against the Lua); not via the Hourglass/Overabundance gems |
| `TestSkills > does not count item or tree granted active skills as gem groups` | ported | `crates/pob-engine/tests/spec_skills_model.rs` `does_not_count_item_or_tree_granted_active_skills_as_gem_groups` |
| `TestSkills > Test hidden meta supports do not count as connected supports` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_hidden_meta_supports_do_not_count_as_connected_supports` |
| `TestSkills > Test Elemental Conflux element selection` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_elemental_conflux_element_selection` |
| `TestSkills > scales spell bleed magnitude from maximum Life` | ported | `crates/pob-engine/tests/spec_skills.rs` `scales_spell_bleed_magnitude_from_maximum_life` |
| `TestSkills > Test flicker strike scales with power charges` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_flicker_strike_scales_with_power_charges` |
| `TestSkills > Test Barrage only repeats Barrageable skills` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_barrage_only_repeats_barrageable_skills` |
| `TestSkills > Test Unwilling Offering` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_unwilling_offering` |
| `TestSkills > Test Umbral Well` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_umbral_well` |
| `TestSkills > Test Minion Pact damage requires a minion in your presence` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_minion_pact_damage_requires_a_minion_in_your_presence` |
| `TestSkills > Test conditional exposure supports make exposure configurable` / `Test exposure supports on other active skills make exposure configurable` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_conditional_exposure_supports_make_exposure_configurable` + `crates/pob-engine/tests/spec_skills.rs` `test_exposure_supports_on_other_active_skills_make_exposure_configurable` |
| `TestSkills > Test Potent Exposure only scales exposure from supported skills` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_potent_exposure_only_scales_exposure_from_supported_skills` |
| `TestSkills > averages inverted elemental resistance after penetration` / `ignores non-negative elemental resistance after inversion` / `inverts the selected lowest elemental resistance` / `shows the resistance used for each inversion outcome` (4 its) | ported | `crates/pob-engine/tests/spec_skills.rs` `averages_inverted_elemental_resistance_after_penetration` + `crates/pob-engine/tests/spec_skills.rs` `ignores_non_negative_elemental_resistance_after_inversion` + `crates/pob-engine/tests/spec_skills.rs` `inverts_the_selected_lowest_elemental_resistance` + `crates/pob-engine/tests/spec_skills.rs` `shows_the_resistance_used_for_each_inversion_outcome` |
| `TestSkills > Test granted skills with exposure stats make exposure configurable` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_granted_skills_with_exposure_stats_make_exposure_configurable` (the harness sets the spec's directly allocated nodes on the Rust spec); the config option: `crates/pob-app/src/tabs/config/spec_visibility.rs` `granted_skills_with_exposure_stats_make_exposure_configurable` |
| `TestSkills > uses an auxiliary curse's assigned weapon-set passives for a different-set main skill` | ported | `crates/pob-engine/tests/spec_skills.rs` `uses_an_auxiliary_curse_s_assigned_weapon_set_passives_for_a_different_set_main_skill` (the harness sets the spec's directly allocated nodes on the Rust spec) |
| `TestSkills > uses the Items-tab context for a Both auxiliary skill` | ported | `crates/pob-engine/tests/spec_skills.rs` `uses_the_items_tab_context_for_a_both_auxiliary_skill` (the harness sets the spec's directly allocated nodes on the Rust spec) |
| `TestSkills > only reserves resources for skills assigned to the main weapon set` | ported | `crates/pob-engine/tests/spec_skills.rs` `only_reserves_resources_for_skills_assigned_to_the_main_weapon_set` |
| `TestSkills > resolves Both reservations against the Items-tab weapon set` | ported | `crates/pob-engine/tests/spec_skills.rs` `resolves_both_reservations_against_the_items_tab_weapon_set` |
| `TestSkills > bounds environment setup work for cross-set Full DPS` | ported | `crates/pob-engine/tests/spec_native.rs` `skills_bounds_environment_setup_work_for_cross_set_full_dps` (Rust Full DPS checked against Lua; the Lua `initEnv` call bound is asserted on the Lua side, Rust builds one environment per evaluated weapon set) |
| `TestSkills > evaluates Both Full DPS groups in the Items-tab weapon set` | ported | `crates/pob-engine/tests/spec_native.rs` `skills_evaluates_both_full_dps_groups_in_the_items_tab_weapon_set` (the Both group's `usingSkillSet`, which picks its Full DPS environment, plus Full DPS checked against Lua) |
| `TestSkills > keeps auxiliary skills in their source context for cross-set Full DPS` | ported | `crates/pob-engine/tests/spec_skills.rs` `keeps_auxiliary_skills_in_their_source_context_for_cross_set_full_dps` (the harness sets the spec's directly allocated nodes on the Rust spec) |
| `TestSkills > uses the main skill's weapon set for non-skill sidebar values` | ported | `crates/pob-engine/tests/spec_skills.rs` `uses_the_main_skill_s_weapon_set_for_non_skill_sidebar_values` (the harness sets the spec's directly allocated nodes on the Rust spec); the side bar, Calcs tab and comparison labels: `crates/pob-app/src/tabs/skills/spec_granted.rs` `labels_the_main_skill_s_weapon_set_in_the_side_bar_calcs_tab_and_comparison` |
| `TestSkills > disables unusable weapon sets and selects the only valid set` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `fn weapon_set_reconciliation_matches_lua` and `crates/pob-app/src/tabs/skills/weapon_sets.rs` `fn validity_moves_groups_between_sets` (set2Enabled control state not asserted) |
| `TestSkills > reconciles weapon-set assignments after equipment changes` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `reconciles_weapon_set_assignments_after_equipment_changes` |
| `TestSkills > uses the fixed set immediately for a newly generated swapped-weapon skill` | ported | `crates/pob-engine/tests/spec_skills.rs` `uses_the_fixed_set_immediately_for_a_newly_generated_swapped_weapon_skill` |
| `TestSkills > keeps both sets' default attacks and treats a quiver as unarmed` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `keeps_both_sets_default_attacks_and_treats_a_quiver_as_unarmed` |
| `TestSkills > merges default attacks into the user group without losing settings or other active gems` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `merges_default_attacks_into_the_user_group_without_losing_settings_or_other_active_gems` |
| `TestSkills > defers alternate-set default attacks until inspected or included in Full DPS` | ported | `crates/pob-engine/tests/spec_skills.rs` `defers_alternate_set_default_attacks_until_inspected_or_included_in_full_dps` |
| `TestSkills > migrates legacy slot supports through an XML load/save/reload without changing their effect` | ported | `crates/pob-engine/tests/spec_skills.rs` `migrates_legacy_slot_supports_through_an_xml_load_save_reload_without_changing_their_effec` |
| `TestSkills > preserves supports on item-granted skill groups when the item is re-equipped` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `preserves_supports_on_item_granted_skill_groups_when_the_item_is_re_equipped` |
| `TestSkills > does not cache untouched generated skill groups` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `does_not_cache_untouched_generated_skill_groups` |
| `TestSkills > preserves generated supports when the granted skill level changes` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `preserves_generated_supports_when_the_granted_skill_level_changes` |
| `TestSkills > updates the displayed level of a tree-granted skill when the character levels up` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `updates_the_displayed_level_of_a_tree_granted_skill_when_the_character_levels_up` |
| `TestSkills > allows weapon-set selection for skills granted by non-weapon items` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `allows_weapon_set_selection_for_skills_granted_by_non_weapon_items` |
| `TestSkills > preserves supports on tree-granted skill groups when the node is reallocated` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `preserves_supports_on_tree_granted_skill_groups_when_the_node_is_reallocated` |
| `TestSkills > Test Refraction III exposure scales from player armour` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_refraction_iii_exposure_scales_from_player_armour` |
| `TestSkills > Combo stacking > does not apply damage per combo consumed to non-ComboStacking skills` / `caps damage per combo consumed at the stated limit` / `Culmination I caps combo damage at 10 stacks` / `Culmination II caps combo damage at 20 stacks` (4 its) | ported | `crates/pob-engine/tests/spec_skills.rs` `combo_stacking_does_not_apply_damage_per_combo_consumed_to_non_combostacking_skills` + `crates/pob-engine/tests/spec_skills.rs` `combo_stacking_caps_damage_per_combo_consumed_at_the_stated_limit` + `crates/pob-engine/tests/spec_skills.rs` `combo_stacking_culmination_i_caps_combo_damage_at_10_stacks` + `crates/pob-engine/tests/spec_skills.rs` `combo_stacking_culmination_ii_caps_combo_damage_at_20_stacks` |
| `TestSkills > Test Pinnacle of Power` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_pinnacle_of_power` |
| `TestSkills > Test Pinnacle of Power granted by Adonia's Ego` | ported | `crates/pob-app/src/tabs/skills/spec_granted.rs` `test_pinnacle_of_power_granted_by_adonia_s_ego` |
| `TestSkills > Flame Wall Projectile Buff` | ported | `crates/pob-engine/tests/spec_skills.rs` `flame_wall_projectile_buff` |
| `TestSkills > Test Ancestral Call - Ancestral Boost calcs` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_ancestral_call_ancestral_boost_calcs` |
| `TestSkills > Test chance to empower additional attacks contributes to average count` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_chance_to_empower_additional_attacks_contributes_to_average_count` |
| `TestSkills > Test Combined Ancestral Boosts - Ancestral Empowerment and Fist of War` | ported | `crates/pob-engine/tests/spec_skills.rs` `test_combined_ancestral_boosts_ancestral_empowerment_and_fist_of_war` |
| `TestSkills > calculates effects of parry debuff correctly` | ported | `crates/pob-engine/tests/spec_skills.rs` `calculates_effects_of_parry_debuff_correctly` |
| `TestSkills > deals no damage when the support is not attached to a curse` / `deals damage when the support is attached to a curse` | ported | `crates/pob-engine/tests/spec_skills.rs` `deals_no_damage_when_the_support_is_not_attached_to_a_curse` + `crates/pob-engine/tests/spec_skills.rs` `deals_damage_when_the_support_is_attached_to_a_curse` |
| `TestSkills > Bitter Dead damage stat sets are affected by increased Spell Damage (issue #2567)` | ported | `crates/pob-engine/tests/spec_skills.rs` `bitter_dead_damage_stat_sets_are_affected_by_increased_spell_damage_issue_2567` |

### spec/System/TestSocketables_spec.lua

Rust equivalent: none. The Rust rune dropdown (`crates/pob-app/src/tabs/items/runes.rs`, using `get_socketed_augment_types`) has no test.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestSocketables > 'Weapon' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `weapon_runes_appear_in_items_tab` |
| `TestSocketables > 'Armour' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `armour_runes_appear_in_items_tab` |
| `TestSocketables > 'Caster' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `caster_runes_appear_in_items_tab` |
| `TestSocketables > 'Body Armour' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `body_armour_runes_appear_in_items_tab` |
| `TestSocketables > 'Helmets' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `helmets_runes_appear_in_items_tab` |
| `TestSocketables > 'Gloves' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `gloves_runes_appear_in_items_tab` |
| `TestSocketables > 'Boots' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `boots_runes_appear_in_items_tab` |
| `TestSocketables > 'Shield' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `shield_runes_appear_in_items_tab` |
| `TestSocketables > 'Focus' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `focus_runes_appear_in_items_tab` |
| `TestSocketables > 'Bow' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `bow_runes_appear_in_items_tab` |
| `TestSocketables > 'Crossbow' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `crossbow_runes_appear_in_items_tab` |
| `TestSocketables > 'Wand' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `wand_runes_appear_in_items_tab` |
| `TestSocketables > 'Sceptre' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `sceptre_runes_appear_in_items_tab` |
| `TestSocketables > '(Caster) Staff' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `caster_staff_runes_appear_in_items_tab` |
| `TestSocketables > 'Quarterstaff' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `quarterstaff_runes_appear_in_items_tab` |
| `TestSocketables > 'Spear' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `spear_runes_appear_in_items_tab` |
| `TestSocketables > 'One Hand Mace' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `one_hand_mace_runes_appear_in_items_tab` |
| `TestSocketables > 'Two Hand Mace' runes appear in Items tab` | ported | `crates/pob-items/tests/spec_socketables.rs` `two_hand_mace_runes_appear_in_items_tab` |

### spec/System/TestStatDescriber_spec.lua

Rust equivalent: `crates/pob-data/tests/stat_describer_parity.rs` `describe_matches_lua` (random stats over six base scopes); nothing tests the specific-skill scope names, the prefix handling or unknown-scope errors.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `StatDescriber getScope scenarios > should_load_lowercase_prefixed_herald_scope` | ported | `crates/pob-data/tests/spec_stat_describer.rs` `should_load_lowercase_prefixed_herald_scope` |
| `StatDescriber getScope scenarios > should_load_herald_scope_without_prefix` | ported | `crates/pob-data/tests/spec_stat_describer.rs` `should_load_herald_scope_without_prefix` |
| `StatDescriber getScope scenarios > should_load_alchemist_boon_scope` | ported | `crates/pob-data/tests/spec_stat_describer.rs` `should_load_alchemist_boon_scope` |
| `StatDescriber getScope scenarios > should_load_skill_stat_descriptions` | ported | `crates/pob-data/tests/spec_stat_describer.rs` `should_load_skill_stat_descriptions` |
| `StatDescriber getScope scenarios > should_generate_output_for_life_stat` | ported | `crates/pob-data/tests/spec_stat_describer.rs` `should_generate_output_for_life_stat` |
| `StatDescriber getScope scenarios > should_generate_output_for_alchemist_boon_flask_recovery` | ported | `crates/pob-data/tests/spec_stat_describer.rs` `should_generate_output_for_alchemist_boon_flask_recovery` |
| `StatDescriber getScope scenarios > should_generate_output_for_fireball_area_radius` | ported | `crates/pob-data/tests/spec_stat_describer.rs` `should_generate_output_for_fireball_area_radius` |
| `StatDescriber getScope scenarios > should_fail_for_nonexistent_scope` | ported | `crates/pob-data/tests/spec_stat_describer.rs` `should_fail_for_nonexistent_scope` |
| `StatDescriber getScope scenarios > should_fail_for_nonexistent_prefixed_scope` | ported | `crates/pob-data/tests/spec_stat_describer.rs` `should_fail_for_nonexistent_prefixed_scope` |

### spec/System/TestTooltip_spec.lua

Rust equivalent: `crates/pob-app/src/format/planner_note/tests.rs` and `crates/pob-app/src/tabs/skills/tests.rs` `minion_reservation_and_gem_notes_match_lua` (compares `planner_note_lines` with `AddBuildPlannerNote`); the note popup in `crates/pob-app/src/widgets/note_edit.rs` and `tabs/items/spec_items_tab.rs`.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `Tooltip > converts inline RGB colours and restores the default colour` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `minion_reservation_and_gem_notes_match_lua` |
| `Tooltip > restores the parent colour after nested RGB colours` | ported | `crates/pob-app/src/format/planner_note/tests.rs` `fn restores_the_parent_colour_after_nested_rgb_colours` |
| `Tooltip > keeps inline styles inside inline colours on the default line style` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `minion_reservation_and_gem_notes_match_lua` (`<rgb(..)>{12 <b>{now}}`) |
| `Tooltip > reapplies RGB colours to each independently drawn line` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `minion_reservation_and_gem_notes_match_lua` (`<rgb(1,2,3)>{two\nlines}`) |
| `Tooltip > reapplies RGB colours to lines wrapped by AddLine` | ported | `crates/pob-app/src/widgets/tooltip/spec_tests.rs` `reapplies_rgb_colours_to_lines_wrapped_by_add_line` |
| `Tooltip > converts the documented red tag` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `minion_reservation_and_gem_notes_match_lua` |
| `Tooltip > applies whole-line font and size tags` | ported | `crates/pob-app/src/format/planner_note/tests.rs` `fn applies_whole_line_font_and_size_tags` (bold, italic and the three sizes); `crates/pob-app/src/tabs/skills/tests.rs` `minion_reservation_and_gem_notes_match_lua` (sizes against Lua) |
| `Tooltip > strips inline font tags without applying line style` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `minion_reservation_and_gem_notes_match_lua` |
| `Tooltip > strips underline tags without applying line style` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `minion_reservation_and_gem_notes_match_lua` (`<u>{under}`) |
| `Tooltip > keeps malformed markup safe and plain` | ported | `crates/pob-app/src/tabs/skills/tests.rs` `minion_reservation_and_gem_notes_match_lua` (unclosed `<red>{open`, bad `rgb(300,..)`, unknown `<x>`) |
| `Tooltip > draws unknown tooltip headers with the normal-header fallback` | ported | `crates/pob-app/src/widgets/tooltip/spec_tests.rs` `draws_unknown_tooltip_headers_with_the_normal_header_fallback` |
| `BuildPlanner note popup > does not add an item-text control to ordinary note popups` | ported | `crates/pob-app/src/widgets/note_edit.rs` `ordinary_note_popups_have_no_item_text_button` |
| `BuildPlanner note popup > adds the item-text control only for a selected item` | ported | `crates/pob-app/src/tabs/items/spec_items_tab.rs` `fn slot_note_popup_offers_item_text_only_for_a_selected_item` |
| `BuildPlanner note popup > inserts exact generated item text at the edit caret` | ported | `crates/pob-app/src/widgets/note_edit.rs` `inserts_generated_item_text_at_the_caret` |
| `BuildPlanner note popup > saves generated item text when the existing note is over 960 bytes` | ported | `crates/pob-app/src/widgets/note_edit.rs` `saves_generated_item_text_past_960_bytes` |
| `BuildPlanner note popup > builds the save tooltip from the current formatted buffer` | ported | `crates/pob-app/src/widgets/note_edit.rs` `save_tooltip_previews_the_current_buffer` |

### spec/System/TestTradeHelpers_spec.lua

Rust equivalent: `crates/pob-trade/src/helpers.rs` (tests), `crates/pob-trade/tests/trade_hash_parity.rs`; the parity test diffs `findTradeHash` on every 7th rolled line of the item/jewel/corrupted mod tables plus a few fixed lines, so only edge cases present in that sample count.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `modLineValue > returns the single number on a line` | ported | `crates/pob-trade/src/helpers.rs` `fn mod_line_values` |
| `modLineValue > returns the midpoint of a '# to #' range` | ported | `crates/pob-trade/src/helpers.rs` `fn mod_line_values` |
| `modLineValue > handles negative numbers` | ported | `crates/pob-trade/src/helpers.rs` `fn mod_line_values` |
| `modLineValue > returns nil when onlyFromTo is set and there is no range` | ported | `crates/pob-trade/src/helpers.rs` `fn mod_line_values` |
| `findTradeHash > matches a simple mod` | ported | `crates/pob-trade/tests/trade_hash_parity.rs` `fn trade_hashes_match_lua` (samples `+# to maximum Life` lines) |
| `findTradeHash > matches a percentage mod` | ported | `crates/pob-trade/tests/trade_hash_parity.rs` `fn trade_hashes_match_lua` (samples `% increased maximum Energy Shield`, `10% reduced Mana Cost of Skills`) |
| `findTradeHash > matches a # to #  mod` | ported | `crates/pob-trade/tests/trade_hash_parity.rs` `fn trade_hashes_match_lua` (samples `Adds # to # Fire Damage`) |
| `findTradeHash > is case-insensitive` | ported | `crates/pob-trade/tests/spec_trade_helpers.rs` `is_case_insensitive` (and `spec_lines_match_lua` against Lua `findTradeHash`) |
| `findTradeHash > returns no results for an unmatchable line` | ported | `crates/pob-trade/tests/trade_hash_parity.rs` `fn trade_hashes_match_lua` ("Has no stat description at all") |
| `findTradeHash > works thrice in a row` | ported | `crates/pob-trade/tests/spec_trade_helpers.rs` `works_thrice_in_a_row` |
| `findTradeHash > detects inverted mods correctly` | ported | `crates/pob-trade/tests/spec_trade_helpers.rs` `detects_inverted_mods_correctly` (and `spec_lines_match_lua` against Lua `findTradeHash`) |
| `findTradeHash > detects mods with lua pattern characters correctly` | ported | `crates/pob-trade/tests/spec_trade_helpers.rs` `detects_mods_with_lua_pattern_characters_correctly` (and `spec_lines_match_lua` against Lua `findTradeHash`) |
| `findTradeHash > matches time-lost jewel mods correctly` | ported | `crates/pob-trade/tests/trade_hash_parity.rs` `fn trade_hashes_match_lua` (fixed "Notable/Small Passive Skills in Radius also grant ..." lines) |
| `findTradeHash > picks the canonical stat when the descriptor orders values right to left` | ported | `crates/pob-trade/tests/spec_trade_helpers.rs` `picks_the_canonical_stat_when_the_descriptor_orders_values_right_to_left` (and `spec_lines_match_lua` against Lua `findTradeHash`) |
| `findTradeHash > picks the canonical stat on a single line right to left descriptor` | ported | `crates/pob-trade/tests/spec_trade_helpers.rs` `picks_the_canonical_stat_on_a_single_line_right_to_left_descriptor` (and `spec_lines_match_lua` against Lua `findTradeHash`) |
| `findTradeHash > uses the value implied by the limits when the canonical stat has no value group` | ported | `crates/pob-trade/tests/spec_trade_helpers.rs` `uses_the_value_implied_by_the_limits_when_the_canonical_stat_has_no_value_group` (and `spec_lines_match_lua` against Lua `findTradeHash`) |
| `findTradeHash > does not repeat a hash when several forms of one stat match` | ported | `crates/pob-trade/tests/spec_trade_helpers.rs` `does_not_repeat_a_hash_when_several_forms_of_one_stat_match` (and `spec_lines_match_lua` against Lua `findTradeHash`) |
| `findTradeHash > matches a descriptor with an indexed group and no canonical stat flag` | ported | `crates/pob-trade/tests/spec_trade_helpers.rs` `matches_a_descriptor_with_an_indexed_group_and_no_canonical_stat_flag` (and `spec_lines_match_lua` against Lua `findTradeHash`) |
| `findTradeIdOption > matches a '#'-valued option and returns its value` | ported | `crates/pob-trade/src/helpers.rs` `fn trade_id_options` |
| `findTradeIdOption > matches an exact-text option and returns no value` | ported | `crates/pob-trade/src/helpers.rs` `fn trade_id_options` |
| `findTradeIdOption > returns nil for an unmatchable line` | ported | `crates/pob-trade/src/helpers.rs` `fn trade_id_options` |

### spec/System/TestTradeQueryCurrency_spec.lua

Rust equivalent: `crates/pob-trade/src/currency.rs` (tests), `crates/pob-trade/src/results.rs` (tests); the pure conversion code is tested, the app-side fetch gating in `crates/pob-app/src/tabs/trade` is not.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `ConvertCurrencyToDivs > handles chaos currency` | ported | `crates/pob-trade/src/currency.rs` `fn urls_and_conversion` |
| `ConvertCurrencyToDivs > returns nil for unmapped` | ported | `crates/pob-trade/src/currency.rs` `fn urls_and_conversion` |
| `applies the Stat Value fallback when currency rates are missing` | ported | `crates/pob-app/src/tabs/trade/spec_tests.rs` `applies_the_stat_value_fallback_when_currency_rates_are_missing` |
| `PullCXData > fetches currency exchange data without authentication` | ported | `crates/pob-app/src/tabs/trade/spec_tests.rs` `pull_cx_data_fetches_currency_exchange_data_without_authentication` |
| `PullCXData > waits until a realm is selected` | ported | `crates/pob-app/src/tabs/trade/spec_tests.rs` `pull_cx_data_waits_until_a_realm_is_selected` |
| `PullCXData > converts a chained market to divine values` | ported | `crates/pob-trade/src/currency.rs` `fn converts_chained_markets` |
| `PullCXData > keeps the highest-stock listing for a currency` | ported | `crates/pob-trade/src/currency.rs` `fn keeps_the_highest_stock_quote` |
| `PullCXData > skips listings with a zero ratio` | ported | `crates/pob-trade/src/currency.rs` `fn skips_zero_ratios` |
| `PullCXData > shows a notice on an API error response` | ported | `crates/pob-trade/src/currency.rs` `fn api_errors` |
| `PullCXData > does not refetch within the rate-limit window` | ported | `crates/pob-app/src/tabs/trade/spec_tests.rs` `pull_cx_data_does_not_refetch_within_the_rate_limit_window` |
| `GetTotalPriceString > aggregates prices` | ported | `crates/pob-trade/src/currency.rs` `fn total_price` |

### spec/System/TestTradeQueryGenerator_spec.lua

Rust equivalent: `crates/pob-trade/src/stats.rs`, `crates/pob-trade/src/generator/{query,mod_line}.rs` (tests), `crates/pob-trade/tests/{generator,init_mods}_parity.rs`; every case has a direct Rust test.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `ProcessMod > handles special curse case` | ported | `crates/pob-trade/src/generator/mod_line.rs` `fn special_cases`; `crates/pob-trade/tests/init_mods_parity.rs` `fn init_mods_matches_lua` |
| `WeightedRatioOutputs > handles infinite base` | ported | `crates/pob-trade/src/stats.rs` `fn weighted_ratio_infinite_base` |
| `WeightedRatioOutputs > handles zero base` | ported | `crates/pob-trade/src/stats.rs` `fn weighted_ratio_zero_base_is_capped` |
| `WeightedRatioOutputs > uses minion output for non-FullDPS stats when minion output is desired` | ported | `crates/pob-trade/src/stats.rs` `fn weighted_ratio_minion_stat` |
| `WeightedRatioOutputs > uses lower is better stats correctly` | ported | `crates/pob-trade/src/stats.rs` `fn weighted_ratio_lower_is_better` |
| `WeightedRatioOutputs > uses player and minion output for FullDPS` | ported | `crates/pob-trade/src/stats.rs` `fn weighted_ratio_full_dps` |
| `WeightedRatioOutputs > uses player output for non-FullDPS even when minion output is available` | ported | `crates/pob-trade/src/stats.rs` `fn weighted_ratio_minion_stat` |
| `WeightedRatioOutputs > uses the fallback DPS ratio once when FullDPS is unavailable` | ported | `crates/pob-trade/src/stats.rs` `fn weighted_ratio_full_dps` |
| `WeightedRatioOutputs > falls back to player output when the selected stat is not on minion output` | ported | `crates/pob-trade/src/stats.rs` `fn weighted_ratio_player_stat_with_minion_output` |
| `WeightedRatioOutputs > supports light radius as a player stat weight` | ported | `crates/pob-trade/src/stats.rs` `fn light_radius_is_a_player_stat` |
| `Filter prioritization > counts socket constraints against MAX_FILTERS` | ported | `crates/pob-trade/src/generator/query.rs` `fn sockets_count_against_the_budget` |

### spec/System/TestTradeQueryRateLimiter_spec.lua

Rust equivalent: `crates/pob-trade/src/rate_limiter/tests.rs`; a direct port of every case plus extra session tests.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `ParseHeader > parses basic headers` | ported | `crates/pob-trade/src/rate_limiter/tests.rs` `fn parses_basic_headers` |
| `ParsePolicy > parses full policy` | ported | `crates/pob-trade/src/rate_limiter/tests.rs` `fn parses_full_policy` |
| `UpdateFromHeader > applies margin to limits` | ported | `crates/pob-trade/src/rate_limiter/tests.rs` `fn applies_margin_to_limits` |
| `NextRequestTime > blocks on retry-after` | ported | `crates/pob-trade/src/rate_limiter/tests.rs` `fn blocks_on_retry_after` |
| `NextRequestTime > blocks on window limit` | ported | `crates/pob-trade/src/rate_limiter/tests.rs` `fn blocks_on_window_limit` |
| `NextRequestTime > blocks while the first request is pending` | ported | `crates/pob-trade/src/rate_limiter/tests.rs` `fn blocks_while_the_first_request_is_pending` |
| `NextRequestTime > allows a new request after the first one finished without a response` | ported | `crates/pob-trade/src/rate_limiter/tests.rs` `fn allows_a_request_after_the_first_finished_without_a_response` |
| `AgeOutRequests > cleans up timestamps and decrements` | ported | `crates/pob-trade/src/rate_limiter/tests.rs` `fn ages_out_timestamps_and_decrements` |

### spec/System/TestTradeQueryRequests_spec.lua

Rust equivalent: `crates/pob-trade/src/requests/tests.rs` (scripted transport and clock), `crates/pob-trade/src/requests/url.rs`; Rust has no request queue (each job runs synchronously on the trade worker thread), otherwise every case has a direct test.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `ProcessQueue > skips empty queue` | ported | `crates/pob-app/src/tabs/trade/spec_queue.rs` `skips_empty_queue` |
| `ProcessQueue > processes search queue item` | ported | `crates/pob-app/src/tabs/trade/spec_queue.rs` `processes_search_queue_item` |
| `ProcessQueue > does not crash on 401` | ported | `crates/pob-trade/src/requests/tests.rs` `fn passes_401_errors_on` |
| `ProcessQueue > retries on 429 with exponential backoff` | ported | `crates/pob-trade/src/requests/tests.rs` `fn retries_429_with_exponential_backoff` |
| `SearchWithQueryWeightAdjusted > respects recursion limit` | ported | `crates/pob-trade/src/requests/tests.rs` `fn weight_adjusted_search_stops_after_five_searches` |
| `SearchWithURL > fetches ordinary searches by price and returns their query` | ported | `crates/pob-trade/src/requests/tests.rs` `fn url_search_by_price_returns_its_query` |
| `SearchWithURL > relays ordinary search errors to the caller` | ported | `crates/pob-trade/src/requests/tests.rs` `fn url_search_relays_errors` |
| `SearchWithURL > moves a later weighted group first while retaining the other filters` | ported | `crates/pob-trade/src/requests/tests.rs` `fn url_search_moves_the_weighted_group_first` |
| `SearchWithURL > fetches pasted searches once, preserving <case>` (4 generated cases: explicit minimum, negative max-only, negative unbounded, both bounds) | ported | `crates/pob-trade/src/requests/tests.rs` `fn url_search_keeps_pasted_bounds` (same 4 cases) |
| `SearchWithURL > reports no matches without relaxing a pasted minimum` | ported | `crates/pob-trade/src/requests/tests.rs` `fn url_search_reports_no_matches` |
| `SearchWithURL > rejects malformed query <q> through the callback` (5 generated cases) | ported | `crates/pob-trade/src/requests/tests.rs` `fn url_search_rejects_malformed_queries` (same 5 inputs) |
| `SearchWithURL > rejects failed decompression through the callback` | ported | `crates/pob-trade/src/requests/tests.rs` `fn url_search_rejects_malformed_queries` (undecodable `%%%` query); `crates/pob-trade/src/requests/url.rs` `fn gzip_round_trip` |
| `SearchWithURL > rejects an unrelated URL through the callback` | ported | `crates/pob-trade/src/requests/tests.rs` `fn url_search_rejects_malformed_queries`; `crates/pob-trade/src/requests/url.rs` `fn urls` |
| `FetchResults > fetches up to maxFetchPerSearch items` | ported | `crates/pob-trade/src/requests/tests.rs` `fn fetches_up_to_max_fetch_per_search` |

### spec/System/TestTradeQuery_spec.lua

Rust equivalent: `crates/pob-trade/src/{stats,results}.rs` (tests); the pure scoring/query helpers are tested, the trader UI in `crates/pob-app/src/tabs/trade` has no tests.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `result dropdown tooltipFunc > returns early when sortedResultTbl[row_idx] is missing` | ported | `crates/pob-app/src/tabs/trade/spec_tests.rs` `result_tooltips_skip_a_row_without_results` |
| `result dropdown tooltipFunc > returns early when the backing result entry has been cleared` | ported | `crates/pob-app/src/tabs/trade/spec_tests.rs` `result_tooltips_skip_a_cleared_result_entry` |
| `purchase search filters > preserves <and\|count\|weight> group semantics when opening a purchase search` (3 generated cases) | ported | `crates/pob-trade/src/results.rs` `fn purchase_query_keeps_group_semantics` |
| `fits the OAuth clipboard status inside the login button` | ported | `crates/pob-app/src/tabs/trade/spec_tests.rs` `fits_the_oauth_clipboard_status_inside_the_login_button` |
| `ReduceOutput > uses selected minion stats for weighted result comparison` | ported | `crates/pob-trade/src/stats.rs` `fn reduce_output_combines_minion_damage` |
| `ReduceOutput > keeps fallback DPS stats when FullDPS is selected but not present` | ported | `crates/pob-trade/src/stats.rs` `fn reduce_output_keeps_full_dps_fallback` |
| `ComputeStatDetails > uses Trader's FullDPS fallback inputs` | ported | `crates/pob-trade/src/stats.rs` `fn stat_details` |
| `ComputeStatDetails > reports lower-is-better stat improvements as positive` | ported | `crates/pob-trade/src/stats.rs` `fn stat_details` |
| `ComputeStatDetails > caps displayed increases to Trader's scoring maximum` | ported | `crates/pob-trade/src/stats.rs` `fn stat_details` |
| `ComputeStatDetails > reports unchanged zero-value stats as unchanged` | ported | `crates/pob-trade/src/stats.rs` `fn stat_details` |
| `ComputeStatDetails > reports improvements from zero as positive` | ported | `crates/pob-trade/src/stats.rs` `fn stat_details` |
| `GetResultScorePercent > returns the weighted average stat delta` | ported | `crates/pob-trade/src/stats.rs` `fn score_percent_is_weighted_mean` |
| `result dropdown sizing > reserves space between labels and score details` | ported | `crates/pob-app/src/widgets/dropdown.rs` `reserves_space_between_labels_and_score_details` |

### spec/System/TestTreeTab_spec.lua

Rust equivalent: `crates/pob-app/src/tabs/tree/spec_tests.rs` (headless draws, compare colours, `copy_tree`, per-tree allocations and undo, and the Lua oracle tests `copy_tree_matches_lua` and `power_stat_uses_minion_output_except_for_full_dps`).

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TreeTab > Draws after switching between tree versions with different connector assets` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `draws_after_switching_between_tree_versions` |
| `TreeTab > Compare overlay highlights a node allocated in a different weapon set (issue #2189)` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `compare_overlay_highlights_a_node_in_another_weapon_set` |
| `TreeTab > CopyTree > Copies a tree spec with a new name` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_copies_the_spec_under_a_new_name`, oracle `copy_tree_matches_lua` |
| `TreeTab > CopyTree > Copies tree version from source spec` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_copies_the_spec_under_a_new_name`, oracle `copy_tree_matches_lua` |
| `TreeTab > CopyTree > Copies jewels from source spec` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_copies_jewels_independently` |
| `TreeTab > CopyTree > Deep copies jewel allocations` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_copies_jewels_independently` |
| `TreeTab > CopyTree > Returns new spec with next ID` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copies_get_the_next_ids_and_copy_from_copies` |
| `TreeTab > CopyTree > Adds copied spec to specList` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_copies_the_spec_under_a_new_name` |
| `TreeTab > CopyTree > Copies the default spec with a suffix` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_copies_the_default_spec_with_a_suffix` |
| `TreeTab > CopyTree > Appends suffix to source title when no name provided` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_appends_suffix_to_source_title_when_no_name_provided` |
| `TreeTab > CopyTree > Copies allocNodes, weaponSets, and class info via undo state` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_keeps_allocations_weapon_sets_class_and_notes`, oracle `copy_tree_matches_lua` |
| `TreeTab > CopyTree > Copies node notes` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_keeps_allocations_weapon_sets_class_and_notes` |
| `TreeTab > CopyTree > Handles copying when source has no jewels` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_copies_the_spec_under_a_new_name` |
| `TreeTab > CopyTree > Handles copying when source has no allocNodes` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copy_tree_of_a_tree_without_allocations` |
| `TreeTab > CopyTree integration > Copies multiple times with unique IDs` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copies_get_the_next_ids_and_copy_from_copies` |
| `TreeTab > CopyTree integration > Copies from copied spec` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `copies_get_the_next_ids_and_copy_from_copies`, oracle `copy_tree_matches_lua` |
| `TreeTab > SpecStateManagement > Preserves tree allocations across spec switches` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` `switching_trees_keeps_each_trees_allocations_and_undo` |
| `TreeTab > Power stat calculation > uses minion output for non-FullDPS stats when minion output is available` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` oracle `power_stat_uses_minion_output_except_for_full_dps` |
| `TreeTab > Power stat calculation > uses player output for FullDPS even when minion output is available` | ported | `crates/pob-app/src/tabs/tree/spec_tests.rs` oracle `power_stat_uses_minion_output_except_for_full_dps` |

### spec/System/TestTriggers_spec.lua

Rust equivalent: `crates/pob-engine/tests/offence_parity.rs` (`fn offence_matches_lua`, "spell triggers" case only: Cast on Critical + Arc, Cast on Dodge + Frost Bomb, Ice Nova, default config); it compares every output `calcs.triggers` writes, but no other meta gem, trigger support, custom mod or config is exercised, and `infoMessage` / keys Lua leaves nil are not compared.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `TestTriggers > Meta gem Energy > Maximum Energy is 100 per second of base cast time of the socketed skill` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` (MaxEnergy of Frost Bomb under Cast on Dodge) |
| `TestTriggers > Meta gem Energy > Modifiers to total cast time count double towards maximum Energy` | ported | `crates/pob-engine/tests/spec_triggers.rs` `meta_gem_energy_modifiers_to_total_cast_time_count_double_towards_maximum_energy` |
| `TestTriggers > Meta gem Energy > Maximum Energy is the total of every socketed skill` | ported | `crates/pob-engine/tests/spec_triggers.rs` `meta_gem_energy_maximum_energy_is_the_total_of_every_socketed_skill` |
| `TestTriggers > Meta gem Energy > All socketed skills trigger at the same rate` | ported | `crates/pob-engine/tests/spec_triggers.rs` `meta_gem_energy_all_socketed_skills_trigger_at_the_same_rate` |
| `TestTriggers > Meta gem Energy > only reports a trigger rate cap for skills with a cooldown` | ported | `crates/pob-engine/tests/spec_triggers.rs` `meta_gem_energy_only_reports_a_trigger_rate_cap_for_skills_with_a_cooldown` |
| `TestTriggers > Meta gem Energy > falls back to self-cast for meta gems that are not supported` | ported | `crates/pob-engine/tests/spec_triggers.rs` `meta_gem_energy_falls_back_to_self_cast_for_meta_gems_that_are_not_supported` |
| `TestTriggers > Meta gem Energy > only parses Energy modifiers that apply to meta skills` | ported | `crates/pob-modparser/tests/parity.rs` `fn parse_mod_matches_lua` (all three lines are in the ModCache corpus) |
| `TestTriggers > Cast on Dodge > gains 2 Energy per whole metre travelled while dodge rolling` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` (EnergyPerSecond / SkillTriggerRate of Cast on Dodge + Frost Bomb) |
| `TestTriggers > Cast on Dodge > adds the buff's dodge roll distance from additional quality effects` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_dodge_adds_the_buff_s_dodge_roll_distance_from_additional_quality_effects` (the harness sets the spec's directly allocated nodes on the Rust spec) |
| `TestTriggers > Cast on Dodge > rolls continuously, faster with roll speed and action speed` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_dodge_rolls_continuously_faster_with_roll_speed_and_action_speed` |
| `TestTriggers > Cast on Dodge > gains no Energy if you cannot Dodge Roll` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_dodge_gains_no_energy_if_you_cannot_dodge_roll` |
| `TestTriggers > Cast on Dodge > does not lose a metre to floating point error` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_dodge_does_not_lose_a_metre_to_floating_point_error` |
| `TestTriggers > Cast on Dodge > scales distance and roll speed with the square root of movement speed` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_dodge_scales_distance_and_roll_speed_with_the_square_root_of_movement_speed` |
| `TestTriggers > Cast on Dodge > applies dodge roll distance as if you have Dodge Rolled Recently` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_dodge_applies_dodge_roll_distance_as_if_you_have_dodge_rolled_recently` |
| `TestTriggers > Cast on Dodge > drives the triggered skill's cast rate` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` (Speed and SkillTriggerRate of Frost Bomb) |
| `TestTriggers > Energy Retention > refunds half of the triggered skill's Energy cost on 35% of triggers` / `rolls the refund separately for each triggered skill` / `caps the refund chance at 100%` | ported | `crates/pob-engine/tests/spec_triggers.rs` `energy_retention_refunds_half_of_the_triggered_skill_s_energy_cost_on_35_of_triggers` + `crates/pob-engine/tests/spec_triggers.rs` `energy_retention_rolls_the_refund_separately_for_each_triggered_skill` + `crates/pob-engine/tests/spec_triggers.rs` `energy_retention_caps_the_refund_chance_at_100` |
| `TestTriggers > Energy Retention > supports the item modifiers` | ported | `crates/pob-engine/tests/spec_triggers.rs` `energy_retention_supports_the_item_modifiers` |
| `TestTriggers > Cast on Critical > finds the Critical Hit source and reports it` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_critical_finds_the_critical_hit_source_and_reports_it` |
| `TestTriggers > Cast on Critical > gains Energy per Monster Power scaled by the hit's share of the Ailment Threshold` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` (Cast on Critical + Arc with Ice Nova as source, default Monster Power) |
| `TestTriggers > Cast on Critical > scales with Monster Power` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_critical_scales_with_monster_power` |
| `TestTriggers > Cast on Critical > applies the meta gem's 20% less Damage to socketed skills` | ported | `crates/pob-engine/tests/offence_parity.rs` `fn offence_matches_lua` (Arc damage outputs under Cast on Critical) |
| `TestTriggers > Cast on Critical > falls back to self-cast when no skill can trigger it` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_critical_falls_back_to_self_cast_when_no_skill_can_trigger_it` |
| `TestTriggers > Cast on Critical > never triggers from a source that can't Critically Hit` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_critical_never_triggers_from_a_source_that_can_t_critically_hit` |
| `TestTriggers > Cast on Critical > ignores hits from skills used by totems` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_critical_ignores_hits_from_skills_used_by_totems` |
| `TestTriggers > Cast on Critical > counts every hit of the source's DPS multiplier` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_critical_counts_every_hit_of_the_source_s_dps_multiplier` |
| `TestTriggers > Spell on Melee Hit > *` (4 its: gains Energy from the melee attack that hits; gains 3 Energy per Monster Power ...; caps base Energy per hit at Monster Power; ignores sources that are not melee attacks) | ported | `crates/pob-engine/tests/spec_triggers.rs` `spell_on_melee_hit_caps_base_energy_per_hit_at_monster_power` + `crates/pob-engine/tests/spec_triggers.rs` `spell_on_melee_hit_gains_3_energy_per_monster_power_scaled_by_the_hit_s_share_of_the_ailme` + `crates/pob-engine/tests/spec_triggers.rs` `spell_on_melee_hit_gains_energy_from_the_melee_attack_that_hits` + `crates/pob-engine/tests/spec_triggers.rs` `spell_on_melee_hit_ignores_sources_that_are_not_melee_attacks` |
| `TestTriggers > Cast on Block > *` (7 its: flat 25 Energy per Block; averages Block chance over hit types; cannot Block evaded hits; unaffected by Monster Power; scales with enemy attack rate; triggered when defence estimations are skipped; falls back when enemy attack time is 0) | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_block_averages_block_chance_over_the_enemy_s_hit_types` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_block_cannot_block_hits_that_are_evaded` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_block_falls_back_to_self_cast_when_the_enemy_attack_time_is_0` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_block_gains_a_flat_25_energy_per_block_with_no_monster_power_term` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_block_is_triggered_when_defence_estimations_are_skipped` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_block_is_unaffected_by_monster_power` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_block_scales_with_how_often_the_enemy_attacks` |
| `TestTriggers > Cast on Charm Use > gains 2 Energy per Charm Charge used` | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_charm_use_gains_2_energy_per_charm_charge_used` |
| `TestTriggers > Cast on Elemental Ailment > *` (8 its: Shock Energy; Ignite share of threshold; Ignite cap; discards excess Energy; ignores enemy resistance; Freeze with threshold penalties; Freeze outlasting penalty; combines ailments) | ported | `crates/pob-engine/tests/spec_triggers.rs` `cast_on_elemental_ailment_caps_base_ignite_energy_at_monster_power` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_elemental_ailment_combines_every_elemental_ailment_the_source_inflicts` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_elemental_ailment_discards_excess_energy_after_triggering` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_elemental_ailment_gains_1_energy_per_monster_power_on_each_shock` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_elemental_ailment_gains_10_energy_per_monster_power_on_each_freeze_with_stacking_f` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_elemental_ailment_ignores_enemy_resistance_for_ignite_energy` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_elemental_ailment_needs_no_extra_freeze_buildup_once_freeze_outlasts_the_threshold` + `crates/pob-engine/tests/spec_triggers.rs` `cast_on_elemental_ailment_scales_ignite_energy_by_the_ignite_s_unmitigated_damage_share_of` |
| `TestTriggers > Elemental Invocation > *` (9 its: Energy from ailments; spends total cost keeping unspent; cannot trigger skills costing more than capacity; increased Maximum Energy; Energy Capacitor; per-ailment cap; triggers per use; consume-half chance; other meta gems don't consume half) | ported | `crates/pob-engine/tests/spec_triggers.rs` `elemental_invocation_can_store_more_energy_with_energy_capacitor` + `crates/pob-engine/tests/spec_triggers.rs` `elemental_invocation_can_store_more_energy_with_increased_maximum_energy` + `crates/pob-engine/tests/spec_triggers.rs` `elemental_invocation_cannot_gain_more_energy_from_one_ailment_than_it_can_store` + `crates/pob-engine/tests/spec_triggers.rs` `elemental_invocation_cannot_trigger_skills_costing_more_energy_than_it_can_store` + `crates/pob-engine/tests/spec_triggers.rs` `elemental_invocation_does_not_let_other_meta_gems_consume_half_as_much_energy` + `crates/pob-engine/tests/spec_triggers.rs` `elemental_invocation_gains_energy_from_elemental_ailments_like_cast_on_elemental_ailment` + `crates/pob-engine/tests/spec_triggers.rs` `elemental_invocation_spends_less_energy_on_average_with_a_chance_to_consume_half_as_much` + `crates/pob-engine/tests/spec_triggers.rs` `elemental_invocation_spends_the_socketed_skills_total_energy_cost_keeping_unspent_energy` + `crates/pob-engine/tests/spec_triggers.rs` `elemental_invocation_triggers_at_most_as_many_times_per_use_as_its_stored_energy_pays_for` |
| `TestTriggers > Modifiers for triggered skills > applies the meta gem's alternate quality damage to the triggered skill` / `uses normal quality without the alternate quality effect` | ported | `crates/pob-engine/tests/spec_triggers.rs` `modifiers_for_triggered_skills_applies_the_meta_gem_s_alternate_quality_damage_to_the_trigg`, `modifiers_for_triggered_skills_uses_normal_quality_without_the_alternate_quality_effect` (the harness sets the spec's directly allocated nodes on the Rust spec) |
| `TestTriggers > Elemental Expression > *` (5 its: triggered by melee crits; ignores non-melee; first crit after cooldown; capped by cooldown at 100% crit; splits triggers by attribute) | ported | `crates/pob-engine/tests/spec_triggers.rs` `elemental_expression_is_triggered_by_melee_critical_hits`, `elemental_expression_ignores_sources_that_are_not_melee_attacks`, `elemental_expression_triggers_on_the_first_critical_hit_after_its_cooldown`, `elemental_expression_is_capped_by_its_cooldown_at_100_critical_hit_chance`, `elemental_expression_splits_triggers_between_effects_by_attribute` (the harness sets the spec's directly allocated nodes on the Rust spec) |
| `TestTriggers > Elemental Storm > *` (6 its: triggered by spell crits; ignores non-elemental spells; first crit after cooldown; flat cooldown seconds; chance to not consume cooldown; overlapping storms) | ported | `crates/pob-engine/tests/spec_triggers.rs` `elemental_storm_is_triggered_by_critical_hits_with_spells`, `elemental_storm_ignores_spells_that_deal_no_elemental_damage`, `elemental_storm_triggers_on_the_first_critical_hit_after_its_cooldown`, `elemental_storm_applies_flat_seconds_to_cooldown`, `elemental_storm_averages_the_chance_to_not_consume_the_cooldown`, `elemental_storm_scales_damage_with_the_number_of_overlapping_storms` (the harness sets the spec's directly allocated nodes on the Rust spec) |
| `TestTriggers > Hollow Resonance > is triggered by Critical Hits from any other skill` / `uses its stored uses to trigger on every Critical Hit up to its cooldown` | ported | `crates/pob-engine/tests/spec_triggers.rs` `hollow_resonance_is_triggered_by_critical_hits_from_any_other_skill`, `hollow_resonance_uses_its_stored_uses_to_trigger_on_every_critical_hit_up_to_its_cooldown` (the harness sets the spec's directly allocated nodes on the Rust spec) |
| `TestTriggers > Rain of Blades > is triggered by Hits with Projectile Attacks up to its cooldown` / `ignores Spells and melee Attacks` | ported | `crates/pob-engine/tests/spec_triggers.rs` `rain_of_blades_is_triggered_by_hits_with_projectile_attacks_up_to_its_cooldown` + `crates/pob-engine/tests/spec_triggers.rs` `rain_of_blades_ignores_spells_and_melee_attacks` |
| `TestTriggers > Unique item triggers > Choir of the Storm triggers Lightning Bolt on Critical Hits up to its cooldown` | ported | `crates/pob-engine/tests/spec_triggers.rs` `unique_item_triggers_choir_of_the_storm_triggers_lightning_bolt_on_critical_hits` |
| `TestTriggers > Unique item triggers > Dusk Vigil triggers Ember Fusillade on every Spell cast` | ported | `crates/pob-engine/tests/spec_triggers.rs` `unique_item_triggers_dusk_vigil_triggers_ember_fusillade_on_every_spell_cast` |
| `TestTriggers > Unique item triggers > Earthbound triggers Spark on killing a Shocked enemy, assuming every Hit kills` | ported | `crates/pob-engine/tests/spec_triggers.rs` `unique_item_triggers_earthbound_triggers_spark_on_killing_a_shocked_enemy` |
| `TestTriggers > Support gem triggers > Mana Flare ...` (4 its: triggers on first crit after cooldown; not triggered by a triggered skill; Critical Hit triggers never trigger from spells that can't crit; ignores skills the support doesn't support) | ported | `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_mana_flare_triggers_on_the_first_critical_hit_after_its_cooldown_with` + `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_mana_flare_is_not_triggered_by_a_supported_skill_that_is_itself_trigg` + `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_critical_hit_triggers_never_trigger_from_spells_that_can_t_critically` + `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_ignores_skills_the_support_doesn_t_support` |
| `TestTriggers > Support gem triggers > <support> only triggers on Hits against Ignited enemies` (Volcanic Eruption, Fan The Flames, Fan The Flames II) | ported | `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_volcanic_eruption_only_triggers_on_hits_against_ignited_enemies` + `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_fan_the_flames_only_triggers_on_hits_against_ignited_enemies` + `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_fan_the_flames_ii_only_triggers_on_hits_against_ignited_enemies` |
| `TestTriggers > Support gem triggers > <support> triggers once per use of the supported skill` (Brambleslam, Crater) | ported | `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_brambleslam_triggers_once_per_use_of_the_supported_skill` + `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_crater_triggers_once_per_use_of_the_supported_skill` |
| `TestTriggers > Support gem triggers > <support> triggers once per use of the supported skill` (Decaying Hex, Corrupting Cry I, Corrupting Cry II, Paquate's Pact) | ported | `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_decaying_hex_triggers_once_per_use_of_the_supported_skill` / `..._corrupting_cry_i_...` / `..._corrupting_cry_ii_...` / `..._paquate_s_pact_...` |
| `TestTriggers > Support gem triggers > <support> triggers on kills, assuming every Hit kills an enemy with the right condition` (Fiery Death, Frozen Spite, Bone Shrapnel, Eonyr's Thunder) | ported | `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_fiery_death_triggers_on_kills` / `..._frozen_spite_...` / `..._bone_shrapnel_...` / `..._eonyr_s_thunder_...` |
| `TestTriggers > Support gem triggers > Impending Doom triggers Doom Blast on each supported Curse cast, assuming the Cursed enemy is killed` | ported | `crates/pob-engine/tests/spec_triggers.rs` `support_gem_triggers_impending_doom_triggers_doom_blast_on_each_supported_curse_cast` |
| `TestTriggers > Fake hits > do not Hit, but still Ignite` / `cannot trigger Cast on Critical` / `trigger Cast on Elemental Ailment with the source's less Energy generated` | ported | `crates/pob-engine/tests/spec_triggers.rs` `fake_hits_do_not_hit_but_still_ignite` + `crates/pob-engine/tests/spec_triggers.rs` `fake_hits_cannot_trigger_cast_on_critical` + `crates/pob-engine/tests/spec_triggers.rs` `fake_hits_trigger_cast_on_elemental_ailment_with_the_source_s_less_energy_generated` |
| `TestTriggers > Weapon sets > uses sources from the meta gem's weapon set` / `uses sources available in both weapon sets` / `ignores sources only used in the other weapon set` | ported | `crates/pob-engine/tests/spec_triggers.rs` `weapon_sets_uses_sources_from_the_meta_gem_s_weapon_set` + `crates/pob-engine/tests/spec_triggers.rs` `weapon_sets_uses_sources_available_in_both_weapon_sets` + `crates/pob-engine/tests/spec_triggers.rs` `weapon_sets_ignores_sources_only_used_in_the_other_weapon_set` |

### spec/System/TestUniqueVariantExport_spec.lua

Rust equivalent: none. `uModsToText` is ported (`crates/pob-export/src/scripts/u_mods_to_text/`), but it has no test. Parity is only checked manually with the `lua-ref` and `compare` commands.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `Unique variant export > preserves versions and reusable groups on translated and literal modifiers` | ported | `crates/pob-items/tests/spec_unique_variant_export.rs` `preserves_versions_and_reusable_groups_on_translated_and_literal_modifiers` |
| `Unique variant export > preserves independent versioned variants without adding group tags` | ported | `crates/pob-items/tests/spec_unique_variant_export.rs` `preserves_independent_versioned_variants_without_adding_group_tags` |
| `Unique variant export > replaces a base implicit with versioned implicit lines` | ported | `crates/pob-items/tests/spec_unique_variant_export.rs` `replaces_a_base_implicit_with_versioned_implicit_lines` |
| `Unique variant export > preserves selection tags on granted skills` | ported | `crates/pob-items/tests/spec_unique_variant_export.rs` `preserves_selection_tags_on_granted_skills` |

### spec/System/TestUtils_spec.lua

Rust equivalent: none. `utils.stringify` is ported as the private `stringify` in `crates/pob-export/src/scripts/utils.rs` (single-line form only, since no Lua caller passes `allowNewlines`), and no test covers it.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `Utils.stringify > scalars > stringifies strings with quotes` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_stringifies_strings_with_quotes` |
| `Utils.stringify > scalars > strips newlines from strings by default` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_strips_newlines_from_strings_by_default` |
| `Utils.stringify > scalars > preserves newlines when allowed` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_preserves_newlines_when_allowed` |
| `Utils.stringify > scalars > does not use long string form for newline-free strings` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_does_not_use_long_string_form_for_newline_free_strings` |
| `Utils.stringify > scalars > escapes quotes and backslashes` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_escapes_quotes_and_backslashes` |
| `Utils.stringify > scalars > preserves carriage returns and long-string delimiters when allowed` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_preserves_carriage_returns_and_long_string_delimiters_when_allowed` |
| `Utils.stringify > scalars > normalizes all newline forms when newlines are disabled` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_normalizes_all_newline_forms_when_newlines_are_disabled` |
| `Utils.stringify > scalars > stringifies numbers` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_stringifies_numbers` |
| `Utils.stringify > scalars > stringifies booleans` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_stringifies_booleans` |
| `Utils.stringify > scalars > stringifies nil` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_stringifies_nil` |
| `Utils.stringify > scalars > errors on disallowed types` | ported | `crates/pob-core/tests/spec_utils.rs` `scalars_errors_on_disallowed_types` |
| `Utils.stringify > tables > serializes and loads an empty table` | ported | `crates/pob-core/tests/spec_utils.rs` `tables_serializes_and_loads_an_empty_table` |
| `Utils.stringify > tables > serializes and loads an array using array syntax` | ported | `crates/pob-core/tests/spec_utils.rs` `tables_serializes_and_loads_an_array_using_array_syntax` |
| `Utils.stringify > tables > serializes and loads a string-keyed map` | ported | `crates/pob-core/tests/spec_utils.rs` `tables_serializes_and_loads_a_string_keyed_map` |
| `Utils.stringify > tables > serializes and loads nested tables (no mixed array/map levels)` | ported | `crates/pob-core/tests/spec_utils.rs` `tables_serializes_and_loads_nested_tables_no_mixed_array_map_levels` |
| `Utils.stringify > tables > sorts map keys deterministically` | ported | `crates/pob-core/tests/spec_utils.rs` `tables_sorts_map_keys_deterministically` |
| `Utils.stringify > tables > serializes and loads numeric (non-sequential) keys` | ported | `crates/pob-core/tests/spec_utils.rs` `tables_serializes_and_loads_numeric_non_sequential_keys` |
| `Utils.stringify > tables > serializes and loads multiline string values when allowed` | ported | `crates/pob-core/tests/spec_utils.rs` `tables_serializes_and_loads_multiline_string_values_when_allowed` |
| `Utils.stringify > tables > serializes and loads escaped multiline string keys` | ported | `crates/pob-core/tests/spec_utils.rs` `tables_serializes_and_loads_escaped_multiline_string_keys` |
| `Utils.stringify > tables > serializes and loads mixed tables` | ported | `crates/pob-core/tests/spec_utils.rs` `tables_serializes_and_loads_mixed_tables` |

### spec/System/TestWeaponSetPoints_spec.lua

Rust equivalent: `crates/pob-app/src/stats/tests.rs` `stat_rows_match_lua_stat_box` compares warnings, but only for builds with no weapon-set passives. The warning itself is in `crates/pob-app/src/build/progress.rs`.

| Lua test | Status | Rust test / reason |
|---|---|---|
| `WeaponSetPoints > names weapon set 1 when set 1 has fewer points allocated` | ported | `crates/pob-app/src/build/progress/spec_tests.rs` `names_weapon_set_1_when_set_1_has_fewer_points_allocated` |
| `WeaponSetPoints > names weapon set 2 when set 2 has fewer points allocated` | ported | `crates/pob-app/src/build/progress/spec_tests.rs` `names_weapon_set_2_when_set_2_has_fewer_points_allocated` |
| `WeaponSetPoints > says nothing when both sets have the same number allocated` | ported | `crates/pob-app/src/stats/tests.rs` `fn stat_rows_match_lua_stat_box` (equal weapon-set counts, warnings compared with Lua) |

