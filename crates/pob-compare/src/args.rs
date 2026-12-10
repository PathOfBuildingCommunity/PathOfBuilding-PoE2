//! Command-line parsing.

use std::path::PathBuf;

use anyhow::{Result, bail};

pub const USAGE: &str = "\
Usage: pob-compare [OPTIONS] <BUILD.xml | FOLDER>...

Compares each build's Lua mainOutput with `pob-cli calc --json` and with the PlayerStat
values saved in the file. Exits 0 when Rust matches Lua on every build, 1 otherwise.

Options:
  --lua-root <DIR>   folder holding `src/` (Lua) and `runtime/`; default: this repository
  --stat <NAMES>     only compare these stats (comma separated, repeatable)
  --limit <N>        print at most N differing stats per build (default 25, 0 = all)
  --quiet            print only the per-build summary lines
";

#[derive(Debug)]
pub struct Options {
    pub inputs: Vec<PathBuf>,
    pub lua_root: Option<PathBuf>,
    pub stats: Vec<String>,
    pub limit: usize,
    pub quiet: bool,
}

/// `None` for `--help`.
pub fn parse(args: &[String]) -> Result<Option<Options>> {
    let mut options = Options { inputs: Vec::new(), lua_root: None, stats: Vec::new(), limit: 25, quiet: false };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = |name: &str| iter.next().cloned().ok_or_else(|| anyhow::anyhow!("{name} needs a value"));
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--lua-root" => options.lua_root = Some(PathBuf::from(value("--lua-root")?)),
            "--stat" => options.stats.extend(value("--stat")?.split(',').map(str::trim).filter(|s| !s.is_empty()).map(String::from)),
            "--limit" => options.limit = value("--limit")?.parse()?,
            "--quiet" => options.quiet = true,
            flag if flag.starts_with("--") => bail!("unknown option `{flag}`"),
            path => options.inputs.push(PathBuf::from(path)),
        }
    }
    if options.inputs.is_empty() {
        bail!("no build files or folders given");
    }
    Ok(Some(options))
}
