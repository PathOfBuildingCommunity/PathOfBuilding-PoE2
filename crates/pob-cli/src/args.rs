//! Command-line parsing.

use anyhow::{Result, bail};

pub const USAGE: &str = "\
Usage:
  pob-cli calc [INPUT] [--json | --table] [--skill <GROUP>[:<SKILL>]] [--stat <NAME>[,<NAME>...]]...
  pob-cli to-code [INPUT]
  pob-cli to-xml [INPUT]
  pob-cli paths     print where game data and images are loaded from

INPUT is a build XML file, a build code, or `-` for standard input (the default).
Files and standard input may hold build XML, a build code, or a PoE API character JSON
(a character object, or the character endpoint's response), which is imported into a new
build as `loadBuildFromJSON` does.

calc options:
  --json            print the main output as a JSON object
  --table           print the main output as an aligned table (default)
  --skill <GROUP>   main socket group: a 1-based index, or a group label or gem name;
                    `:<SKILL>` also picks the group's active skill (1-based)
  --stat <NAMES>    only print these output stats (comma separated, repeatable)
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Json,
    Table,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Calc { input: String, format: Format, skill: Option<String>, stats: Vec<String> },
    ToCode { input: String },
    ToXml { input: String },
    Paths,
    Help,
}

pub fn parse(args: &[String]) -> Result<Command> {
    let Some((command, rest)) = args.split_first() else { return Ok(Command::Help) };
    match command.as_str() {
        "calc" => parse_calc(rest),
        "to-code" => Ok(Command::ToCode { input: single_input(rest)? }),
        "to-xml" => Ok(Command::ToXml { input: single_input(rest)? }),
        "paths" => Ok(Command::Paths),
        "help" | "-h" | "--help" => Ok(Command::Help),
        other => bail!("unknown command `{other}`"),
    }
}

fn parse_calc(args: &[String]) -> Result<Command> {
    let mut input = None;
    let mut format = Format::Table;
    let mut skill = None;
    let mut stats = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--json" => format = Format::Json,
            "--table" => format = Format::Table,
            "--skill" => skill = Some(value(&mut iter, arg)?),
            "--stat" => stats.extend(value(&mut iter, arg)?.split(',').map(str::trim).filter(|s| !s.is_empty()).map(String::from)),
            flag if flag.starts_with("--") => bail!("unknown option `{flag}`"),
            positional => set_input(&mut input, positional)?,
        }
    }
    Ok(Command::Calc { input: input.unwrap_or_else(|| "-".into()), format, skill, stats })
}

fn single_input(args: &[String]) -> Result<String> {
    let mut input = None;
    for arg in args {
        if arg.starts_with("--") {
            bail!("unknown option `{arg}`");
        }
        set_input(&mut input, arg)?;
    }
    Ok(input.unwrap_or_else(|| "-".into()))
}

fn set_input(input: &mut Option<String>, arg: &str) -> Result<()> {
    if input.is_some() {
        bail!("unexpected argument `{arg}`: only one input is accepted");
    }
    *input = Some(arg.to_string());
    Ok(())
}

fn value<'a>(iter: &mut impl Iterator<Item = &'a String>, flag: &str) -> Result<String> {
    match iter.next() {
        Some(v) => Ok(v.clone()),
        None => bail!("`{flag}` needs a value"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn calc_options() {
        let cmd = parse(&args(&["calc", "build.xml", "--json", "--skill", "2:1", "--stat", "Life,TotalDPS", "--stat", "Mana"])).unwrap();
        assert_eq!(
            cmd,
            Command::Calc {
                input: "build.xml".into(),
                format: Format::Json,
                skill: Some("2:1".into()),
                stats: vec!["Life".into(), "TotalDPS".into(), "Mana".into()],
            }
        );
    }

    #[test]
    fn defaults_to_stdin() {
        assert_eq!(parse(&args(&["to-code"])).unwrap(), Command::ToCode { input: "-".into() });
        assert!(matches!(parse(&args(&["calc"])).unwrap(), Command::Calc { ref input, format: Format::Table, .. } if input == "-"));
    }

    #[test]
    fn rejects_bad_arguments() {
        assert!(parse(&args(&["calc", "a", "b"])).is_err());
        assert!(parse(&args(&["calc", "--skill"])).is_err());
        assert!(parse(&args(&["frobnicate"])).is_err());
    }
}
