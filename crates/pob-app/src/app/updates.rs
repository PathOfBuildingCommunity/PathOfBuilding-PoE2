//! The app's side of updating (`launch:CheckForUpdate`, `launch:ApplyUpdate`): checks at
//! start-up, every 12 hours and on demand, applying a downloaded update after the build's
//! "Save Changes", and the report of an update that failed to apply.

use eframe::egui;

use super::{PobApp, Screen};
use crate::build::ExitMode;
use crate::update::Install;

impl PobApp {
    /// A finished check's toast, and the check at start-up and every 12 hours, which dev
    /// checkouts and smoke tests skip as Lua's dev mode does; so does Ctrl+U.
    pub(super) fn poll_updates(&mut self, ctx: &egui::Context) {
        if let Some(toast) = self.updates.poll() {
            self.main_bar.push_toast(toast);
        }
        if self.smoke.is_some() || pob_data::paths::is_dev_checkout() {
            return;
        }
        if self.updates.due() {
            self.check_for_update(ctx, true);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::U)) {
            self.check_for_update(ctx, false);
        }
    }

    pub(super) fn check_for_update(&mut self, ctx: &egui::Context, background: bool) {
        let connection = pob_trade::transport::Connection {
            protocol: self.settings.connection_protocol.unwrap_or(0.0) as u8,
            proxy_url: self.settings.proxy_url.clone(),
        };
        let install = Install::current(&self.paths.user_path);
        self.updates.start_http(ctx, connection, self.settings.beta_test.unwrap_or(false), background, install);
    }

    /// The popup's "Update": `CanExit("UPDATE")` first, whose "Save Changes" answer comes back
    /// as `BuildAction::Update`.
    pub(super) fn apply_update(&mut self, ctx: &egui::Context) {
        let ready = match &mut self.screen {
            Screen::Build(build) => build.can_exit(ExitMode::Update),
            Screen::List(_) => true,
        };
        if ready {
            self.launch_update(ctx);
        }
    }

    /// `launch:ApplyUpdate`: starts the helper that replaces the files once the app has
    /// exited and starts it again, then closes the window.
    pub(super) fn launch_update(&mut self, ctx: &egui::Context) {
        let Some(staged) = self.updates.staged() else { return };
        if let Err(e) = pob_update::spawn_helper(&staged.dir) {
            self.error = Some(format!("Couldn't apply the update:\n{e:#}"));
            return;
        }
        self.allow_close = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// At start-up: the error of an update that failed to apply, and the staging folder
    /// cleared.
    pub(super) fn finish_previous_update(&mut self) {
        if self.smoke.is_some() || pob_data::paths::is_dev_checkout() {
            return;
        }
        if let Some(error) = pob_update::finish_previous(&self.paths.user_path.join(pob_update::STAGING_DIR)) {
            self.main_bar.push_toast(format!("Update failed!\n{error}"));
        }
    }
}
