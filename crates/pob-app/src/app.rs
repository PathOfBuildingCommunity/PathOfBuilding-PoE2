//! The application shell (`Modules/Main.lua`, `Launch.lua`): switches between the build list
//! and an open build, draws the main box (Options, About, update check), keeps the window
//! title, asks before closing over unsaved changes, opens dropped build files, catches errors
//! while drawing, and persists `Settings.xml`.

mod conversion;
mod link;
mod path_popup;
mod popups;
mod screenshot;
mod updates;

use std::path::{Path, PathBuf};

use eframe::egui::{self, Ui};

use crate::about::text::SectionKey;
use crate::build::{BuildAction, BuildScreen, ExitMode, state::BuildState};
use crate::build_list::{BuildListScreen, ListAction, ListSession};
use crate::cloud::{CloudErrorPopup, CloudReadError};
use crate::crash::ErrorPrompt;
use crate::main_bar::{MainBar, MainRequest};
use crate::paths::UserPaths;
use crate::settings::{ModeArg, SavedMode, Settings};
use crate::smoke::SmokeTest;
use crate::update::{FixtureFile, UpdateChecker};
use link::LinkDownload;
use path_popup::PathPopup;
use popups::Popup;
use screenshot::Screenshots;

pub(crate) const APP_NAME: &str = "Path of Building (PoE2)";

enum Screen {
    List(Box<BuildListScreen>),
    Build(Box<BuildScreen>),
}

pub struct PobApp {
    paths: UserPaths,
    settings: Settings,
    screen: Screen,
    error: Option<String>,
    smoke: Option<SmokeTest>,
    main_bar: MainBar,
    updates: UpdateChecker,
    popup: Option<Popup>,
    crash: Option<ErrorPrompt>,
    /// Set once closing is confirmed, so the next close request goes through.
    allow_close: bool,
    /// A dropped build file waiting for the open build's "Save Changes" answer.
    pending_open: Option<PathBuf>,
    applied_dpi: Option<f64>,
    title: String,
    /// The build list's state while a build is open.
    list_session: Option<ListSession>,
    /// `errorReadingSettings`: `Settings.xml` couldn't be read, so it is never saved over.
    settings_unreadable: bool,
    /// A loaded build waiting for the "Game Version" answer.
    conversion: Option<Box<BuildState>>,
    path_popup: Option<PathPopup>,
    link: Option<LinkDownload>,
    /// `main:OpenCloudErrorPopup`s, the last on top.
    cloud_errors: Vec<CloudErrorPopup>,
    screenshots: Screenshots,
}

pub struct LaunchOptions {
    pub user_path: Option<PathBuf>,
    pub build_file: Option<PathBuf>,
    pub compare_file: Option<PathBuf>,
    /// A build site's `pob2://` link to download and open.
    pub build_link: Option<String>,
    pub node_power: bool,
    pub smoke: Option<SmokeTest>,
    /// With the smoke test: a releases JSON the update check reads instead of the network.
    pub update_fixture: Option<PathBuf>,
    /// The starting window size (logical points).
    pub window_size: [f32; 2],
}

enum ScreenEvent {
    List(ListAction),
    Build(BuildAction),
}

impl PobApp {
    pub fn new(cc: &eframe::CreationContext<'_>, options: LaunchOptions) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let (paths, path_popup) = match UserPaths::resolve(options.user_path) {
            Some(paths) => (paths, None),
            None => {
                let fallback = UserPaths::fallback();
                let shown = fallback.user_path.to_string_lossy().into_owned();
                (fallback, Some(PathPopup::new(shown, "the Documents folder could not be found")))
            }
        };
        let mut app = Self {
            screen: Screen::List(Box::new(BuildListScreen::new(&paths.build_path(&Settings::default()), "", None, None))),
            paths,
            settings: Settings::default(),
            error: None,
            smoke: options.smoke,
            main_bar: MainBar::default(),
            updates: UpdateChecker::default(),
            popup: None,
            crash: None,
            allow_close: false,
            pending_open: None,
            applied_dpi: None,
            title: String::new(),
            list_session: None,
            settings_unreadable: false,
            conversion: None,
            path_popup,
            link: None,
            cloud_errors: Vec::new(),
            screenshots: Screenshots::default(),
        };
        if app.path_popup.is_none() {
            app.load_settings();
            app.finish_previous_update();
        }
        if let (Some(_), Some(fixture)) = (&app.smoke, options.update_fixture) {
            app.updates.start(&cc.egui_ctx, move || Box::new(FixtureFile(fixture)), false, true, None);
        }
        match (options.build_file, options.build_link) {
            (Some(file), _) => {
                let name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                app.open_build(file, name, String::new());
                app.launch_extras(options.compare_file, options.node_power);
            }
            (None, Some(link)) => app.link = Some(LinkDownload::start(&cc.egui_ctx, link)),
            (None, None) if app.path_popup.is_none() => app.restore_mode(),
            (None, None) => {}
        }
        // The placeholder list was never shown, so its folder history mustn't carry over.
        app.list_session = None;
        app
    }

    /// `main:LoadSettings` from the user folder, then the folders and the options that apply
    /// at once.
    fn load_settings(&mut self) {
        pob_trade::data::set_user_data_dir(self.paths.data_dir());
        let settings_file = self.paths.settings_file();
        self.settings = Settings::load(&settings_file).unwrap_or_else(|e| {
            self.settings_unreadable = e.unreadable;
            match e.cloud {
                true => self.cloud_errors.push(CloudErrorPopup::open(Some(&settings_file))),
                false => self.error = Some(e.message),
            }
            Settings::default()
        });
        if let Err(e) = self.paths.ensure_dirs(&self.settings) {
            self.error = Some(format!("Couldn't create the user folders: {e}"));
        }
        crate::options::apply_color_codes(&self.settings);
        crate::tabs::import::sites::use_connection_settings(&self.settings);
    }

    /// Reopens the screen recorded in `<Mode>`; with none (the first run) a new build opens,
    /// as `main:Init` starts "Unnamed build" before reading the settings.
    fn restore_mode(&mut self) {
        let Some(mode) = self.settings.mode.clone() else {
            self.new_build();
            return;
        };
        let build_path = self.paths.build_path(&self.settings);
        let text = |i: usize| match mode.args.get(i) {
            Some(ModeArg::Str(s)) => Some(s.clone()),
            _ => None,
        };
        match mode.mode.as_str() {
            "BUILD" => {
                let (Some(file), Some(name)) = (text(0), text(1)) else { return };
                let path = PathBuf::from(&file);
                let sub_path = sub_path_of(&path, &build_path);
                if path.exists() {
                    self.open_build(path, name, sub_path);
                }
            }
            _ => {
                let sub_path = text(1).unwrap_or_default();
                self.screen = Screen::List(Box::new(BuildListScreen::new(&build_path, &sub_path, text(0).as_deref(), None)));
            }
        }
    }

    fn open_build(&mut self, path: PathBuf, name: String, sub_path: String) {
        match BuildState::load(&path, name, sub_path) {
            Ok(state) => self.show_build(state),
            Err(e) if e.downcast_ref::<CloudReadError>().is_some() => self.cloud_errors.push(CloudErrorPopup::open(Some(&path))),
            Err(e) => self.error = Some(format!("Couldn't load '{}':\n{e:#}", path.display())),
        }
    }

    /// Opens a build, keeping the build list's session; a build of another game version
    /// waits for the "Game Version" popup.
    fn show_build(&mut self, state: BuildState) {
        if conversion::needs_conversion(&state) {
            self.conversion = Some(Box::new(state));
            return;
        }
        if let Screen::List(list) = &mut self.screen {
            self.list_session = Some(list.take_session());
        }
        self.screen = Screen::Build(Box::new(BuildScreen::new(state)));
    }

    /// The build list on `sub_path`, continuing the session of the list shown or left.
    fn show_list(&mut self, sub_path: &str, selected: Option<&str>) {
        let build_path = self.paths.build_path(&self.settings);
        let session = match &mut self.screen {
            Screen::List(list) => Some(list.take_session()),
            Screen::Build(_) => self.list_session.take(),
        };
        self.screen = Screen::List(Box::new(BuildListScreen::new(&build_path, sub_path, selected, session)));
    }

    /// A build file dropped on the window, named after the file.
    fn open_file(&mut self, path: PathBuf) {
        let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let sub_path = sub_path_of(&path, &self.paths.build_path(&self.settings));
        self.open_build(path, name, sub_path);
    }

    /// `--compare` and `--node-power` on the build opened at launch.
    fn launch_extras(&mut self, compare_file: Option<PathBuf>, node_power: bool) {
        let Screen::Build(build) = &mut self.screen else { return };
        build.set_node_power(node_power);
        let Some(file) = compare_file else { return };
        let label = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let result = std::fs::read_to_string(&file).map_err(anyhow::Error::from).and_then(|xml| build.import_compare(&xml, &label));
        if let Err(e) = result {
            self.error = Some(format!("Couldn't load '{}' for comparison:\n{e:#}", file.display()));
        }
    }

    fn new_build(&mut self) {
        match BuildState::new_build(self.settings.default_char_level, self.settings.default_gem_quality) {
            Ok(state) => self.show_build(state),
            Err(e) => self.error = Some(format!("Couldn't create a build:\n{e:#}")),
        }
    }

    /// The build list, on the open build's folder with it selected.
    fn back_to_list(&mut self) {
        let (sub_path, name) = match &self.screen {
            Screen::Build(build) => (build.state.sub_path.clone(), Some(build.state.name.clone())),
            Screen::List(list) => (list.sub_path.clone(), None),
        };
        self.show_list(&sub_path, name.as_deref());
    }

    /// The "Game Version" answer: convert and open, or back to the list on the build's
    /// folder (`CloseBuild`).
    fn conversion_popup(&mut self, ctx: &egui::Context) {
        if self.conversion.is_none() {
            return;
        }
        let Some(answer) = conversion::show(ctx) else { return };
        let Some(mut state) = self.conversion.take() else { return };
        match answer {
            conversion::Answer::Convert => {
                conversion::convert(&mut state);
                self.show_build(*state);
            }
            conversion::Answer::Cancel => {
                let selected = state.file_path.is_some().then_some(state.name.as_str());
                self.show_list(&state.sub_path, selected);
            }
        }
    }

    /// `main:ChangeUserPath` once "Change Settings Path" has a folder.
    fn path_popup(&mut self, ctx: &egui::Context) {
        let Some(popup) = &mut self.path_popup else { return };
        let Some(path) = popup.show(ctx) else { return };
        self.path_popup = None;
        self.paths.user_path = path;
        self.load_settings();
        if self.link.is_none() {
            self.restore_mode();
        }
    }

    /// The launch link's build once downloaded; a failed download opens a new build.
    fn poll_link(&mut self) {
        let Some(result) = self.link.as_ref().and_then(LinkDownload::poll) else { return };
        self.link = None;
        match result {
            Ok(state) => self.show_build(state),
            Err(e) => {
                self.error = Some(format!("Couldn't download the build:\n{e:#}"));
                self.new_build();
            }
        }
    }

    fn current_mode(&self) -> SavedMode {
        match &self.screen {
            Screen::List(list) => SavedMode {
                mode: "LIST".into(),
                args: vec![
                    list.selected_build_name().map_or(ModeArg::Bool(false), |n| ModeArg::Str(n.to_string())),
                    ModeArg::Str(list.sub_path.clone()),
                ],
            },
            Screen::Build(build) => match build.file_path() {
                Some(path) => SavedMode {
                    mode: "BUILD".into(),
                    args: vec![ModeArg::Str(path.to_string_lossy().into_owned()), ModeArg::Str(build.state.name.clone())],
                },
                None => SavedMode { mode: "LIST".into(), args: vec![ModeArg::Bool(false), ModeArg::Str(build.state.sub_path.clone())] },
            },
        }
    }

    fn save_settings(&mut self) {
        if self.settings_unreadable {
            return;
        }
        self.settings.mode = Some(self.current_mode());
        crate::tabs::import::sites::use_connection_settings(&self.settings);
        if let Err(e) = self.settings.save(&self.paths.settings_file()) {
            self.error = Some(format!("{e:#}"));
        }
    }

    /// Applies what the build screen asked for and saves at once, as `main:SaveSettings`.
    fn apply_settings_changes(&mut self, ctx: &egui::Context) {
        let changes = crate::settings::take_requests(ctx);
        if changes.is_empty() {
            return;
        }
        for change in changes {
            self.settings.apply(change);
        }
        self.save_settings();
    }

    /// `SetWindowTitleSubtext`: the build and its class before the app name, when the
    /// option is on.
    fn update_title(&mut self, ctx: &egui::Context) {
        let title = match &self.screen {
            Screen::Build(build) if self.settings.show_titlebar_name => {
                let subtext = crate::tabs::import::title::subtext(ctx, &build.state).unwrap_or_else(|| build.title_subtext());
                format!("{subtext} - {APP_NAME}")
            }
            _ => APP_NAME.into(),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    /// `SetDPIScaleOverridePercent`: an override replaces the system scale; 0 keeps it.
    fn apply_dpi(&mut self, ctx: &egui::Context) {
        let percent = self.settings.dpi_scale_override_percent;
        if self.applied_dpi == Some(percent) {
            return;
        }
        let Some(native) = ctx.input(|i| i.viewport().native_pixels_per_point) else { return };
        self.applied_dpi = Some(percent);
        let zoom = if percent >= 100.0 { percent as f32 / 100.0 / native } else { 1.0 };
        ctx.set_zoom_factor(zoom);
    }

    /// Opens a dropped `.xml` build, after the open build's "Save Changes" when needed.
    fn dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).find(|p| is_build_file(p)));
        let Some(path) = dropped else { return };
        let ready = match &mut self.screen {
            Screen::Build(build) => build.can_exit(ExitMode::List),
            Screen::List(_) => true,
        };
        match ready {
            true => self.open_file(path),
            false => self.pending_open = Some(path),
        }
    }

    /// The current screen with the main box in its bottom left corner.
    fn screen_ui(&mut self, ui: &mut Ui, request: &mut Option<MainRequest>) {
        let build_path = self.paths.build_path(&self.settings);
        let main_bar = &mut self.main_bar;
        let update_button = self.updates.button(pob_data::paths::is_dev_checkout());
        let mut footer = |ui: &mut Ui| {
            if let Some(r) = main_bar.ui(ui, &update_button) {
                *request = Some(r);
            }
        };
        let event = match &mut self.screen {
            Screen::List(list) => {
                egui::Panel::bottom("list_main_bar").resizable(false).show(ui, |ui| footer(ui));
                let sort_mode = &mut self.settings.build_sort_mode;
                crate::build_list::publish_sort_mode(ui.ctx(), sort_mode);
                egui::CentralPanel::default().show(ui, |ui| list.ui(ui, &build_path, sort_mode)).inner.map(ScreenEvent::List)
            }
            Screen::Build(build) => {
                crate::build_list::publish_sort_mode(ui.ctx(), &self.settings.build_sort_mode);
                build.ui(ui, &self.settings, &build_path, &mut footer).map(ScreenEvent::Build)
            }
        };
        match event {
            Some(ScreenEvent::List(ListAction::NewBuild)) => self.new_build(),
            Some(ScreenEvent::List(ListAction::OpenBuild { path, name, sub_path })) => self.open_build(path, name, sub_path),
            Some(ScreenEvent::Build(BuildAction::Back)) => match self.pending_open.take() {
                Some(path) => self.open_file(path),
                None => self.back_to_list(),
            },
            Some(ScreenEvent::Build(BuildAction::Exit)) => {
                self.allow_close = true;
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(ScreenEvent::Build(BuildAction::Update)) => self.launch_update(ui.ctx()),
            None => {}
        }
    }

    /// `launch:CanExit`: closing over unsaved changes asks first, unless an error prompt is
    /// up.
    fn close_request(&mut self, ctx: &egui::Context) {
        if self.allow_close || self.smoke.is_some() || self.crash.is_some() || !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if let Screen::Build(build) = &mut self.screen
            && !build.can_exit(ExitMode::Exit)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
    }

    /// F1 released outside a popup and not taken by a wiki lookup: the help section of the
    /// open tab (`main:OnFrame`).
    fn help_key(&mut self, ctx: &egui::Context) {
        if self.popup.is_some() || self.crash.is_some() || !ctx.input(|i| i.key_released(egui::Key::F1)) || crate::links::wiki_triggered(ctx) {
            return;
        }
        let section = match &self.screen {
            Screen::Build(build) => build.help_section(),
            Screen::List(_) => SectionKey::Title("Build List tab".into()),
        };
        self.popup = Some(Popup::about(Some(section)));
    }

    fn cloud_error_popup(&mut self, ctx: &egui::Context) {
        self.cloud_errors.extend(crate::cloud::take_reports().iter().map(|path| CloudErrorPopup::open(Some(path))));
        let Some(popup) = self.cloud_errors.last() else { return };
        if !popup.show(ctx) {
            self.cloud_errors.pop();
        }
    }

    fn error_popup(&mut self, ctx: &egui::Context) {
        let Some(error) = &self.error else { return };
        let mut close = false;
        crate::build_list::modal(ctx, "Error", |ui| {
            ui.label(error);
            close = ui.button("Ok").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
        });
        if close {
            self.error = None;
        }
    }

    /// The options the shared controls read (`widgets::Prefs`).
    fn publish_widget_prefs(&self, ctx: &egui::Context) {
        let s = &self.settings;
        crate::widgets::Prefs {
            disable_scroll_control: s.disable_scroll_control_interaction,
            invert_slider_scroll: s.invert_slider_scroll_direction.unwrap_or(false),
            show_flavour_text: s.show_flavour_text,
            show_animations: s.show_animations,
        }
        .publish(ctx);
    }

    fn crash_prompt(&mut self, ctx: &egui::Context) {
        let Some(prompt) = &self.crash else { return };
        let Some(action) = prompt.show(ctx) else { return };
        self.crash = None;
        match action {
            crate::crash::PromptAction::Dismiss => {}
            crate::crash::PromptAction::BuildList => {
                self.popup = None;
                self.back_to_list();
            }
            crate::crash::PromptAction::Restart => {
                crate::crash::restart();
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

impl eframe::App for PobApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.update_title(&ctx);
        self.apply_dpi(&ctx);
        self.poll_updates(&ctx);
        self.dropped_files(&ctx);
        self.poll_link();
        for notice in self.screenshots.poll(&ctx, self.paths.user_path.join("Screenshots")) {
            self.main_bar.push_toast(notice);
        }
        self.publish_widget_prefs(&ctx);
        let mut request = None;
        if let Err(message) = crate::crash::run(|| self.screen_ui(ui, &mut request))
            && self.crash.is_none()
        {
            self.crash = Some(ErrorPrompt::new("OnFrame", &message));
        }
        self.close_request(&ctx);
        self.help_key(&ctx);
        if let Some(section) = crate::about::take_request(&ctx) {
            self.popup = Some(Popup::about(Some(section)));
        }
        if let Some(request) = request {
            self.main_request(&ctx, request);
        }
        self.popups(&ctx);
        self.conversion_popup(&ctx);
        self.path_popup(&ctx);
        self.apply_settings_changes(&ctx);
        self.cloud_error_popup(&ctx);
        self.error_popup(&ctx);
        self.crash_prompt(&ctx);
        crate::widgets::list::paint_drag_text(&ctx);
        crate::widgets::scroll::page_keys_to_wheel(&ctx);
        if let Some(smoke) = &mut self.smoke {
            smoke.frame(&ctx);
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        crate::widgets::scroll::inject_wheel(ctx, raw_input);
        if let Some(smoke) = &mut self.smoke {
            smoke.input(raw_input);
        }
    }

    fn on_exit(&mut self) {
        if self.smoke.is_none() {
            self.save_settings();
        }
    }
}

/// The `subPath` of a build file inside the builds folder (`folder/`), empty elsewhere.
fn sub_path_of(path: &Path, build_path: &Path) -> String {
    path.parent()
        .and_then(|p| p.strip_prefix(build_path).ok())
        .map(|p| p.components().map(|c| format!("{}/", c.as_os_str().to_string_lossy())).collect())
        .unwrap_or_default()
}

fn is_build_file(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("xml"))
}
