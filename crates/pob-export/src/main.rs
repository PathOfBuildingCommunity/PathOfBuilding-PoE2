use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};
use pob_export::compare::{Status, compare};
use pob_export::context::Ctx;
use pob_export::dat::{DatStore, spec};
use pob_export::extract::Extractor;
#[cfg(feature = "lua-ref")]
use pob_export::lua_ref::LuaExporter;
use pob_export::paths::{Workspace, repo_root};
use pob_export::{browse, luadata, scripts};

const DEFAULT_GAME_DIR: &str = r"C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2";

/// Regenerates src/Data from the game files (port of the src/Export tool).
/// Relative paths are resolved against the repository root.
#[derive(Parser)]
#[command(name = "pob-export")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Extract the tables, item templates, object templates and stat descriptions the scripts read.
    Extract {
        #[command(flatten)]
        dirs: Dirs,
        /// bun_extract_file.exe to shell out to [default: src/Export/ggpk/bun_extract_file.exe when present,
        /// else the bundles are read natively].
        #[arg(long)]
        bun: Option<PathBuf>,
        /// Delete the previously extracted `data` and `metadata` folders first.
        #[arg(long)]
        clean: bool,
    },
    /// Run generators (`all` = the GUI's "Run All" order). Output mirrors src/ under --out.
    Run {
        #[arg(required = true)]
        scripts: Vec<String>,
        #[command(flatten)]
        dirs: Dirs,
        #[arg(long, default_value = "target/export-out/rust")]
        out: PathBuf,
    },
    /// Run the original Lua scripts headlessly through PoB's LuaJIT (reference output).
    #[cfg(feature = "lua-ref")]
    LuaRef {
        #[arg(required = true)]
        scripts: Vec<String>,
        #[command(flatten)]
        dirs: Dirs,
        #[arg(long, default_value = "target/export-out/lua")]
        out: PathBuf,
    },
    /// Print a table as tab-separated text, or list tables when no name is given.
    Dat {
        table: Option<String>,
        #[arg(long, default_value = "target/export-data")]
        data: PathBuf,
        /// Row range, e.g. `1-20` (1-based, inclusive).
        #[arg(long)]
        rows: Option<String>,
        /// Only these columns (repeatable).
        #[arg(long = "col")]
        cols: Vec<String>,
    },
    /// Open the table browser and spec editor window (the Lua tool's dat view).
    #[cfg(feature = "gui")]
    Browse(BrowseArgs),
    /// Compare two output trees file by file.
    Compare {
        left: PathBuf,
        right: PathBuf,
        /// Only paths starting with this prefix (e.g. `Data/Skills`).
        #[arg(long)]
        prefix: Option<String>,
        /// Print identical files too.
        #[arg(long)]
        all: bool,
    },
    /// List the generators and whether each is ported.
    Scripts,
    /// Texture tools: header info and pixel comparisons of exported images.
    Images {
        #[command(subcommand)]
        action: ImagesCmd,
    },
    /// Convert the generated Lua data modules into the JSON under data/ the Rust crates load.
    Json {
        /// Folders to read modules from, earlier ones shadowing later ones
        /// [default: target/export-out/rust, then src].
        #[arg(long = "from")]
        from: Vec<PathBuf>,
        #[arg(long, default_value = "data")]
        out: PathBuf,
    },
}

#[cfg(feature = "gui")]
#[derive(Args)]
struct BrowseArgs {
    /// Where the data sources are kept.
    #[arg(long, default_value = "target/export-browse/settings.json")]
    settings: PathBuf,
    /// Render for `--settle` seconds, then close (saving nothing).
    #[arg(long)]
    smoke_test: bool,
    /// With `--smoke-test`, save the last frame as a PNG.
    #[arg(long)]
    screenshot: Option<PathBuf>,
    #[arg(long, default_value_t = 3.0)]
    settle: f64,
    /// Start with this text in the table search box.
    #[arg(long)]
    search: Option<String>,
    /// Start with this table open.
    #[arg(long)]
    table: Option<String>,
    /// Apply this row filter (a Lua expression).
    #[arg(long)]
    filter: Option<String>,
    /// Sort by the column with this header (`#` for the row number).
    #[arg(long)]
    sort: Option<String>,
    /// With `--sort`, sort descending.
    #[arg(long)]
    sort_desc: bool,
    /// Start with the spec editor open.
    #[arg(long)]
    edit_spec: bool,
    /// Select this spec column in the editor.
    #[arg(long)]
    col: Option<String>,
    /// Show cells as raw hex, as holding ALT does.
    #[arg(long)]
    raw: bool,
    /// Start with the sources popup open.
    #[arg(long)]
    sources: bool,
}

#[derive(Subcommand)]
enum ImagesCmd {
    /// Print the size, format, mips and layers of `.dds` / `.dds.zst` files.
    Info { files: Vec<PathBuf> },
    /// Decode the images both folders hold and compare their pixels.
    Compare { left: PathBuf, right: PathBuf },
    /// Compare the orbit images cut from the line textures with the converted textures.
    Orbits {
        /// Folder with the `<art>_orbit_<type><n>.png` images [default: src/TreeData/<latest>].
        #[arg(long, default_value = "src/TreeData/0_5")]
        orbits: PathBuf,
        #[arg(long, default_value = "target/export-data")]
        data: PathBuf,
    },
}

#[derive(Args)]
struct Dirs {
    /// Path of Exile 2 install (Steam folder or its Bundles2); only needed by scripts that extract art.
    #[arg(long, env = "POE2_DIR", default_value = DEFAULT_GAME_DIR)]
    game: PathBuf,
    /// Where extracted game files live.
    #[arg(long, default_value = "target/export-data")]
    data: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let root = repo_root();
    match cli.command {
        Command::Extract { dirs, bun, clean } => {
            let bun = bun.map(|b| root.join(b)).or_else(|| Some(root.join("src/Export/ggpk/bun_extract_file.exe")));
            let data = root.join(&dirs.data);
            if clean {
                Extractor::clean_dir(&data)?;
            }
            let ex = Extractor::new(&dirs.game, &data, bun)?;
            eprintln!("extracting with {}", ex.backend_name());
            let n = ex.extract_needed()?;
            eprintln!("extracted {n} files into {}", data.display());
        }
        Command::Run { scripts: names, dirs, out } => {
            let ctx = boot(&root, &dirs, &root.join(out))?;
            let order = scripts::expand(&names, &root.join("src/Export/Scripts"));
            let mut failed = Vec::new();
            for name in order {
                eprintln!("== rust {name}");
                if !scripts::run(&ctx, &name) {
                    failed.push(name);
                }
            }
            if !failed.is_empty() {
                eprintln!("failed or not ported: {}", failed.join(", "));
            }
        }
        #[cfg(feature = "lua-ref")]
        Command::LuaRef { scripts: names, dirs, out } => {
            let data = root.join(&dirs.data);
            let extractor = Extractor::new(&dirs.game, &data, None).ok();
            let lua = LuaExporter::boot(&root, &data, &root.join(out), extractor)?;
            let order = scripts::expand(&names, &root.join("src/Export/Scripts"));
            for name in order {
                eprintln!("== lua {name}");
                lua.run(&name)?;
            }
        }
        Command::Dat { table, data, rows, cols } => {
            let store = load_store(&root, &root.join(data))?;
            let Some(table) = table else {
                print!("{}", browse::list_tables(&store));
                return Ok(());
            };
            let rows = rows.map(|r| parse_range(&r)).transpose()?;
            let Some(text) = browse::dump_table(&store, &table, rows, &cols) else { bail!("{table}.dat not loaded") };
            print!("{text}");
        }
        Command::Compare { left, right, prefix, all } => {
            let entries = compare(&root.join(left), &root.join(right), prefix.as_deref());
            let mut counts = [0usize; 5];
            for e in &entries {
                let (slot, label) = match e.status {
                    Status::Identical => (0, "identical".to_string()),
                    Status::OrderOnly => (1, "order-only".to_string()),
                    Status::Differs { changed_lines } => (2, format!("differs ({changed_lines} lines)")),
                    Status::OnlyLeft => (3, "only-left".to_string()),
                    Status::OnlyRight => (4, "only-right".to_string()),
                };
                counts[slot] += 1;
                if all || slot != 0 {
                    println!("{label:<24} {}", e.rel);
                }
            }
            println!(
                "{} files: {} identical, {} order-only, {} differ, {} only left, {} only right",
                entries.len(),
                counts[0],
                counts[1],
                counts[2],
                counts[3],
                counts[4]
            );
        }
        Command::Json { from, out } => {
            let from = if from.is_empty() { vec![PathBuf::from("target/export-out/rust"), PathBuf::from("src")] } else { from };
            let sources = luadata::Sources { roots: from.iter().map(|dir| root.join(dir)).collect() };
            let out = root.join(out);
            let report = luadata::convert_all(&sources, &out)?;
            for module in &report.skipped {
                eprintln!("skipped {module}: not found");
            }
            eprintln!("{} written, {} unchanged in {}", report.written, report.unchanged, out.display());
        }
        Command::Images { action } => images(&root, action)?,
        #[cfg(feature = "gui")]
        Command::Browse(args) => browse_window(&root, args)?,
        Command::Scripts => {
            let dir = root.join("src/Export/Scripts");
            for name in pob_export::paths::list_dir(&dir, "*.lua", false) {
                let name = name.trim_end_matches(".lua");
                println!("{name:<20} {}", if scripts::find(name).is_some() { "ported" } else { "not ported" });
            }
        }
    }
    Ok(())
}

#[cfg(feature = "gui")]
fn browse_window(root: &Path, args: BrowseArgs) -> Result<()> {
    use browse::gui::{Options, Smoke, run};
    let smoke = (args.smoke_test || args.screenshot.is_some())
        .then(|| Smoke::new(args.screenshot.map(|p| root.join(p)), std::time::Duration::from_secs_f64(args.settle)));
    run(Options {
        root: root.to_path_buf(),
        settings: root.join(args.settings),
        smoke,
        search: args.search,
        table: args.table,
        filter: args.filter,
        sort: args.sort,
        sort_desc: args.sort_desc,
        edit_spec: args.edit_spec,
        col: args.col,
        raw: args.raw,
        sources: args.sources,
    })
}

fn images(root: &Path, action: ImagesCmd) -> Result<()> {
    match action {
        ImagesCmd::Info { files } => {
            for file in files {
                println!("{}", pob_export::images::describe(&root.join(file))?);
            }
        }
        ImagesCmd::Compare { left, right } => print!("{}", pob_export::images::compare_dirs(&root.join(left), &root.join(right))?),
        ImagesCmd::Orbits { orbits, data } => {
            let data = root.join(data);
            let store = load_store(root, &data)?;
            let sources = scripts::passivetree::orbit_sources(&store, &data);
            print!("{}", pob_export::images::compare_orbits(&root.join(orbits), &sources)?);
        }
    }
    Ok(())
}

/// Writes the enum tables, loads the schema and tables, and sets up the workspace.
fn boot(root: &Path, dirs: &Dirs, out: &Path) -> Result<Ctx> {
    let data = root.join(&dirs.data);
    let store = load_store(root, &data)?;
    let extractor = Extractor::new(&dirs.game, &data, None).ok();
    let ws = Workspace { src: root.join("src"), out: out.to_path_buf(), data };
    Ok(Ctx::new(ws, store, extractor))
}

fn load_store(root: &Path, data: &Path) -> Result<DatStore> {
    if !data.join("data/balance").exists() {
        bail!("no extracted tables under {} (run `pob-export extract` first)", data.display());
    }
    scripts::enums::write_all(data)?;
    let specs = spec::load(&root.join("src/Export/spec.lua")).context("loading spec.lua")?;
    let (store, missing) = DatStore::load(data, &specs)?;
    if missing > 0 {
        eprintln!("Skipped {missing} missing cached GGPK data files.");
    }
    Ok(store)
}

fn parse_range(s: &str) -> Result<std::ops::RangeInclusive<usize>> {
    let (a, b) = s.split_once('-').unwrap_or((s, s));
    Ok(a.trim().parse()?..=b.trim().parse()?)
}
