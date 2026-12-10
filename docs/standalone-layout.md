# Standalone layout

The Rust executables (`pob`, `pob-cli`) read two folders at runtime and nothing else from
the repository. `pob_data::paths` resolves both once per process.

| Root | Holds | Environment override | Packaged | Repository fallback |
| --- | --- | --- | --- | --- |
| data root | `*.json` game data, `tree/<version>.json` | `POB_DATA_DIR` | `<exe dir>/data` | `<repo>/data` |
| asset root | images, in `src/`'s layout | `POB_ASSETS_DIR` | `<exe dir>/assets` | `<repo>/src` |

Each root is the first candidate that applies: the environment variable when set, else the
packaged folder when it exists, else the repository the executable or the working directory
sits in (found by walking up to the folder holding `crates/pob-data/Cargo.toml` and `data/`).
Setting `POB_NO_DEV_FALLBACK=1` skips the repository fallback. `pob-cli paths` prints the
resolved roots, and `pob --smoke-test` logs them to stderr at startup.

In the repository the asset root is `src/` itself, so the ~350 MB of tree art is not
duplicated; only image files are read from it (`TreeData/<version>/*.png|*.dds.zst`,
`Assets/*.png`).

## Release folder

`cargo xtask dist` builds release `pob` and `pob-cli` and assembles
`<target dir>/dist/PathOfBuilding-PoE2/` (`--out DIR` to choose, `--no-build` to reuse the
current release binaries), then writes the update assets beside it (see
[Updates](#updates)):

```text
PathOfBuilding-PoE2/
  manifest.xml               the release version, platform and every file's sha1
  pob.exe
  pob-cli.exe
  data/                      copy of the repository's data/
    *.json, mods/, skills/, bases/, uniques/, stat_descriptions/, timeless_jewels/
    tree/0_1.json ... tree/0_5.json, tree/legion.json
  assets/                    the image files of src/TreeData and src/Assets, same relative paths
    TreeData/<version>/*.png, *.dds.zst
    TreeData/legion/*.jpg
    Assets/*.png, *.dds.zst
    Fonts/Liberation Sans Bold.tgf, Liberation Sans Bold.<height>.tga
                             from runtime/SimpleGraphic/Fonts
    help.txt, changelog.txt  the About popup's text, from the repository root
```

The bold face of build planner notes (`<b>{...}`, SimpleGraphic's `"VAR BOLD"`) is drawn from
SimpleGraphic's own bitmap atlases (`crates/pob-app/src/widgets/bitmap_font.rs`): the
SimpleGraphic fonts ship only as `.tgf` glyph tables with `.tga` atlases, no TrueType files
egui could register, and egui's bundled fonts have no bold face. The other faces keep egui's
proportional font, with synthetic italics for the italic ones (`<i>{...}`, `"FONTIN SC
ITALIC"`), as every other tooltip does. In a checkout the atlases are read from
`runtime/SimpleGraphic/Fonts` (`pob_data::paths::font_dir`).

In a checkout the About popup reads `help.txt` and `changelog.txt` from the repository root,
beside `src/` (`pob_data::paths::app_text_file`), as Lua's dev mode reads `../help.txt`.

The folder can be moved anywhere; no Lua runtime (`lua51.dll`) or Lua source is needed.

## Updates

A release folder updates itself in place from the project's GitHub releases
(`crates/pob-update`, driven by `crates/pob-app/src/update/`). Next to the folder,
`cargo xtask dist` writes the three assets each release must carry, where `<platform>` is
`<os>-<arch>` of the build (`windows-x86_64`):

| Asset | Holds |
| --- | --- |
| `PathOfBuilding-PoE2-<platform>.zip` | the release folder, under its own name |
| `PathOfBuilding-PoE2-<platform>.zip.sha256` | `<sha256>  <zip name>`, for a manual download |
| `manifest-<platform>.xml` | the folder's `manifest.xml` plus a `<Source>` naming the zip, its root folder, sha256 and size |

The manifests keep Lua's `<PoBVersion>` layout: `<Version number platform>`, `<Source>` and
one `<File name sha1>` per file, paths relative to the folder. The version is the workspace
version, and a release is tagged `rust-v<workspace version>`: the repository also carries the
Lua PoB's `v<version>` tags, and the app takes only `rust-v` releases as updates.

The app finds the newest release newer than its own version (pre-releases with the
beta-test option), downloads its `manifest-<platform>.xml` and compares it with the
folder's `manifest.xml`; a file whose sha1 differs, that the old manifest lacks, or that is
missing or changed on disk is updated, and a file only the old manifest lists is deleted.
When something differs it downloads the zip, checks its size and sha256, extracts the
changed files into `<user path>/Update/files/` and checks each against its sha1; any
mismatch aborts and removes `Update/`. The release ships one zip rather than one file per
asset, as Lua fetches files one by one from the repository: release assets are a flat list
of names that can't hold the folder layout, so the zip is downloaded whole and only the
changed files are written.

"Update" copies the running executable to `Update/pob-updater.exe` and starts it as
`pob --apply-update <Update folder> <pid>`; the app closes. The helper waits for that
process to exit, moves the old files it replaces or deletes into `Update/backup/`, moves
the new ones in and writes the new `manifest.xml`. If any step fails it moves the old files
back. Either way it starts `pob` again, which shows a failure as a toast and removes
`Update/`. Only files a manifest lists are touched, so `Settings.xml`, `Builds/` and the
trade data of a standalone folder stay. A folder without `manifest.xml` (an older copy, or the
executables of a cargo build folder) and a release without the manifest asset get the
release page instead. A repository checkout (the repository fallback above) never checks
for updates.

## Publishing a release

Not wired up yet: a release needs `cargo xtask dist` run on Windows and its three assets
attached to a GitHub release tagged `rust-v<workspace version>`. Installed copies check this
repository's releases at start-up and every 12 hours (Ctrl+U checks at once) and take only
`rust-v` releases, so the Lua releases are never offered as updates.

## Continuous integration

**Rust Tests** (`.github/workflows/rust-tests.yml`) runs on every push and pull request to `dev`:
the workspace tests in four parallel jobs on Windows (the parity tests load the Lua through
`runtime/lua51.dll`), with compiler warnings as errors. A check fails when a workspace package
is missing from the job list.

Newer cargo versions (the default build-dir layout of Rust 1.100) run each test harness from
its own folder, away from the `lua51.dll` copies `crates/pob-oracle/build.rs` makes, so the
job puts `runtime/` on `PATH`. Running the tests locally with such a toolchain needs the same:
`$env:PATH = "$PWD\runtime;$env:PATH"`.
