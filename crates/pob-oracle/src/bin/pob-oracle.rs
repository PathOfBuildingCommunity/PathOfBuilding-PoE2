//! `pob-oracle [build.xml]` prints the Lua implementation's main output as JSON.

use anyhow::Result;
use pob_oracle::Oracle;

fn main() -> Result<()> {
    let xml = std::env::args().nth(1).map(std::fs::read_to_string).transpose()?;
    let started = std::time::Instant::now();
    let oracle = Oracle::boot(&Oracle::repo_root())?;
    eprintln!("booted in {:?}", started.elapsed());
    match xml {
        Some(xml) => oracle.load_build_xml(&xml)?,
        None => oracle.new_build()?,
    }
    println!("{}", serde_json::to_string_pretty(&oracle.main_output()?)?);
    Ok(())
}
