//! `pob-cli`: loads a build, runs the calculator in "MAIN" mode and prints the main output
//! (the headless `build.calcsTab.mainOutput`), or converts between build XML and build codes.

mod args;
mod calc;
mod input;
mod output;

use std::process::ExitCode;

use anyhow::Result;
use args::{Command, Format};

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match run(&argv) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pob-cli: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(argv: &[String]) -> Result<()> {
    match args::parse(argv)? {
        Command::Help => print!("{}", args::USAGE),
        Command::Paths => println!("{}", pob_data::paths::describe()),
        Command::ToCode { input } => println!("{}", input::load(&input)?.to_code()?),
        Command::ToXml { input } => print!("{}", input::load(&input)?.save()),
        Command::Calc { input, format, skill, stats } => {
            let mut doc = input::load(&input)?;
            if let Some(selector) = &skill {
                calc::select_main_skill(&mut doc, selector)?;
            }
            let (out, missing) = output::filter(calc::main_output(&doc)?, &stats);
            for stat in &missing {
                eprintln!("pob-cli: no output stat `{stat}`");
            }
            match format {
                Format::Json => println!("{}", output::json(&out)),
                Format::Table => print!("{}", output::table(&out)),
            }
        }
    }
    Ok(())
}
