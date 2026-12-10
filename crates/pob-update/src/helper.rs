//! `launch:ApplyUpdate`'s `SpawnProcess` and `Restart`: a running executable can't replace
//! itself on Windows, so a copy of it in the staging folder waits for the app to exit,
//! applies the update and starts the app again.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result};

use crate::apply::{apply, read_plan};
use crate::stage::Plan;

/// `pob --apply-update <staging folder> <app pid>`.
pub const APPLY_ARG: &str = "--apply-update";

/// A failed apply's message, for the restarted app to show.
const ERROR_FILE: &str = "error.txt";

/// How long the helper waits for the app to finish saving and exit.
const EXIT_WAIT: Duration = Duration::from_secs(60);

/// Copies this executable into the staging folder and starts it on the staged plan; the app
/// exits next.
pub fn spawn_helper(staging: &Path) -> Result<()> {
    read_plan(staging)?;
    let exe = std::env::current_exe().context("finding the running executable")?;
    let helper = staging.join(format!("pob-updater{}", std::env::consts::EXE_SUFFIX));
    fs::copy(&exe, &helper).with_context(|| format!("copying the updater to {}", helper.display()))?;
    let mut command = Command::new(&helper);
    command.arg(APPLY_ARG).arg(staging).arg(std::process::id().to_string());
    hide_console(&mut command);
    command.spawn().with_context(|| format!("starting {}", helper.display()))?;
    Ok(())
}

/// The helper: waits for the app to exit, applies the plan and starts the app again, whether
/// the update succeeded or not.
pub fn run_helper(staging: &Path, app_pid: Option<u32>) -> Result<()> {
    if let Some(pid) = app_pid {
        wait_for_exit(pid, EXIT_WAIT);
    }
    let plan = read_plan(staging)?;
    if let Err(e) = apply(staging) {
        fs::write(staging.join(ERROR_FILE), format!("{e:#}"))?;
    }
    relaunch(&plan)
}

/// At start-up: the message of an update that failed to apply, then the staging folder
/// removed. What the exiting helper still holds goes at the next start.
pub fn finish_previous(staging: &Path) -> Option<String> {
    let error = fs::read_to_string(staging.join(ERROR_FILE)).ok();
    let _ = fs::remove_dir_all(staging);
    error
}

fn relaunch(plan: &Plan) -> Result<()> {
    let exe = plan.install_dir.join(&plan.relaunch);
    Command::new(&exe).current_dir(&plan.install_dir).spawn().with_context(|| format!("starting {}", exe.display()))?;
    Ok(())
}

#[cfg(windows)]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_command: &mut Command) {}

#[cfg(windows)]
fn wait_for_exit(pid: u32, timeout: Duration) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    // SAFETY: the handle is checked before use and closed once.
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if handle.is_null() {
            return;
        }
        WaitForSingleObject(handle, timeout.as_millis() as u32);
        CloseHandle(handle);
    }
}

/// Unix replaces the files of a running program without trouble; `apply` retries any file
/// still held.
#[cfg(not(windows))]
fn wait_for_exit(_pid: u32, _timeout: Duration) {}
