//! `pob-compare`: checks that the Rust calculator gives the Lua's numbers for real builds.
//!
//! For every build XML given (files or folders, searched recursively) it compares
//! `build.calcsTab.mainOutput` from the Lua with `pob-cli calc --json`, and reports how the
//! `<PlayerStat>` values saved in the file compare with both. The Lua runs in-process; the Rust
//! numbers come from the `pob-cli` executable beside this one, so after a Lua-only change
//! (pulling upstream `src/`) nothing needs rebuilding.

mod args;
mod compare;
mod report;

use std::process::ExitCode;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let options = match args::parse(&argv) {
        Ok(Some(options)) => options,
        Ok(None) => {
            print!("{}", args::USAGE);
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("pob-compare: {e:#}\n\n{}", args::USAGE);
            return ExitCode::from(2);
        }
    };
    match compare::run(&options) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("pob-compare: {e:#}");
            ExitCode::from(2)
        }
    }
}
