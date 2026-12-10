//! `pob`: the Path of Building (PoE2) desktop app.
//!
//! Options: `--user-path <dir>` (instead of `<Documents>/Path of Building (PoE2)`),
//! `--build <file.xml>` (open a build directly), `--smoke-test` (render for a few seconds and
//! exit), `--screenshot <file.png>` (with `--smoke-test`, save the last frame),
//! `--settle <seconds>` (how long the smoke test waits before finishing), `--hover <x>,<y>`,
//! `--click <x>,<y>`, `--right-click <x>,<y>`, `--type <text>`, `--key <[ctrl+][shift+]Name>`
//! (an egui key name such as `ArrowDown`, `Delete` or `V`), `--drag <x1>,<y1>:<x2>,<y2>`
//! (press, move and keep holding) and `--drop <x1>,<y1>:<x2>,<y2>` (the same, released) (with
//! `--smoke-test`, input steps played in order, spread over the settle time), `--compare <file.xml>`
//! (load a build into the Compare tab of the opened build), `--node-power` (start with the
//! tree's node power heat map on), `--update-fixture <releases.json>` (with `--smoke-test`, the
//! update check reads this file instead of GitHub). A first argument that isn't an option is
//! a build site's `pob2://` link, downloaded and opened as "Imported Build".
//! `--window-size <w>x<h>` sets the starting window size (default 1600x900).
//! `--apply-update <staging folder> <pid>` is the update helper (`pob_update::spawn_helper`):
//! no window; it applies the staged update once process `pid` exits and starts the app again.

mod about;
mod app;
mod build;
mod build_list;
mod cloud;
mod crash;
mod format;
mod links;
mod main_bar;
mod options;
mod paths;
mod settings;
mod smoke;
mod stats;
mod tabs;
mod update;
mod widgets;

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Result, bail};
use eframe::egui;

use app::{LaunchOptions, PobApp};
use smoke::{SmokeTest, Step};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == pob_update::APPLY_ARG) {
        return apply_update(&args[1..]);
    }
    let options = parse_args(args.into_iter())?;
    crash::install_hook();
    if options.smoke.is_some() {
        eprintln!("{}", pob_data::paths::describe());
    }
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(options.window_size).with_min_inner_size([1024.0, 600.0]).with_title("Path of Building (PoE2)"),
        ..Default::default()
    };
    eframe::run_native("Path of Building (PoE2)", native, Box::new(move |cc| Ok(Box::new(PobApp::new(cc, options)))))
        .map_err(|e| anyhow::anyhow!("{e}"))
}

/// `--apply-update <staging folder> [<pid>]`.
fn apply_update(args: &[String]) -> Result<()> {
    let Some(staging) = args.first() else { bail!("{} needs the staging folder", pob_update::APPLY_ARG) };
    let app_pid = args.get(1).and_then(|pid| pid.parse().ok());
    pob_update::run_helper(Path::new(staging), app_pid)
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<LaunchOptions> {
    let mut options = LaunchOptions { user_path: None, build_file: None, compare_file: None, build_link: None, node_power: false, smoke: None, update_fixture: None, window_size: [1600.0, 900.0] };
    let mut smoke = false;
    let mut screenshot = None;
    let mut settle = Duration::from_secs(8);
    let mut steps = Vec::new();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| anyhow::anyhow!("{name} needs a value"));
        match arg.as_str() {
            "--user-path" => options.user_path = Some(PathBuf::from(value("--user-path")?)),
            "--build" => options.build_file = Some(PathBuf::from(value("--build")?)),
            "--compare" => options.compare_file = Some(PathBuf::from(value("--compare")?)),
            "--node-power" => options.node_power = true,
            "--window-size" => {
                let text = value("--window-size")?;
                let Some((w, h)) = text.split_once('x') else { bail!("expected <w>x<h>, got '{text}'") };
                options.window_size = [w.parse()?, h.parse()?];
            }
            "--update-fixture" => options.update_fixture = Some(PathBuf::from(value("--update-fixture")?)),
            "--smoke-test" => smoke = true,
            "--screenshot" => screenshot = Some(PathBuf::from(value("--screenshot")?)),
            "--settle" => settle = Duration::from_secs_f64(value("--settle")?.parse()?),
            "--hover" => steps.push(pointer_step(&value("--hover")?, None)?),
            "--click" => steps.push(pointer_step(&value("--click")?, Some(egui::PointerButton::Primary))?),
            "--right-click" => steps.push(pointer_step(&value("--right-click")?, Some(egui::PointerButton::Secondary))?),
            "--type" => steps.push(Step::Type(value("--type")?)),
            "--key" => steps.push(key_step(&value("--key")?)?),
            "--drag" | "--drop" => {
                let text = value(arg.as_str())?;
                let Some((from, to)) = text.split_once(':') else { bail!("expected <x1>,<y1>:<x2>,<y2>, got '{text}'") };
                steps.push(Step::Drag { from: point(from)?, to: point(to)?, drop: arg == "--drop" });
            }
            link if options.build_link.is_none() && !link.starts_with("--") => options.build_link = Some(link.to_string()),
            other => bail!("unknown argument '{other}'"),
        }
    }
    if smoke {
        options.smoke = Some(SmokeTest::new(screenshot, settle, steps));
    }
    Ok(options)
}

fn key_step(text: &str) -> Result<Step> {
    let (modifiers, name) = with_modifiers(text)?;
    let Some(key) = egui::Key::from_name(name) else { bail!("unknown key '{name}'") };
    Ok(Step::Key { key, modifiers })
}

/// `[shift+|ctrl+|alt+]<x>,<y>`: a pointer move, clicked with the modifiers held.
fn pointer_step(text: &str, click: Option<egui::PointerButton>) -> Result<Step> {
    let (modifiers, pos) = with_modifiers(text)?;
    Ok(Step::Pointer { pos: point(pos)?, click, modifiers })
}

/// Splits `ctrl+shift+rest` into the modifiers and `rest`.
fn with_modifiers(text: &str) -> Result<(egui::Modifiers, &str)> {
    let mut modifiers = egui::Modifiers::NONE;
    let mut parts: Vec<&str> = text.split('+').collect();
    let rest = parts.pop().unwrap_or_default();
    for part in parts {
        match part.to_lowercase().as_str() {
            "ctrl" => modifiers = modifiers | egui::Modifiers::COMMAND,
            "shift" => modifiers = modifiers | egui::Modifiers::SHIFT,
            "alt" => modifiers = modifiers | egui::Modifiers::ALT,
            other => bail!("unknown modifier '{other}' in '{text}'"),
        }
    }
    Ok((modifiers, rest))
}

fn point(text: &str) -> Result<egui::Pos2> {
    let Some((x, y)) = text.split_once(',') else { bail!("expected <x>,<y>, got '{text}'") };
    Ok(egui::pos2(x.trim().parse()?, y.trim().parse()?))
}
