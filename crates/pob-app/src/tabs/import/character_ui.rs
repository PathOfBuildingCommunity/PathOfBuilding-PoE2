//! The "Character Import" section: logging in to the PoE API, picking a character and
//! importing its passive tree or items and skills.

use anyhow::{Result, anyhow};
use eframe::egui::{self, Ui};
use serde_json::Value as Json;

use super::api::{self, ApiError, Pkce, Tokens};
use super::character::list::{self, CharacterEntry};
use super::character::{ImportOptions, import_items_and_skills, import_passive_tree_and_jewels};
use super::task::Task;
use super::label;
use crate::links::open_url;
use crate::build::state::BuildState;
use crate::format::ColorCode;
use crate::settings::{Settings, SettingsChange};
use crate::tabs::outside_undo::OutsideUndo;
use crate::widgets::dropdown::{Dropdown, Entry};

/// `charImportMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Authentication,
    GetAccountName,
    SelectCharacter,
    Importing,
}

/// What a downloaded character is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    PassiveTree,
    ItemsAndSkills,
}

/// `ReimportPrimary` runs both imports; one download serves them.
const REIMPORT: [Target; 2] = [Target::PassiveTree, Target::ItemsAndSkills];

pub struct CharacterImport {
    mode: Mode,
    status: Status,
    tokens: Option<Tokens>,
    /// The saved tokens last seen in the settings; a change there (the trader's login or
    /// logout) is adopted.
    saved: Option<Tokens>,
    login: Option<Task<Tokens>>,
    /// `RefreshAuthStatus`: saved tokens that expired are refreshed once, when the tab is
    /// first updated.
    refresh_saved: bool,
    validation: Option<Task<Tokens>>,
    list_download: Option<Task<(Tokens, String)>>,
    character_download: Option<(&'static [Target], Task<(Tokens, String)>)>,
    characters: Vec<Json>,
    leagues: Vec<String>,
    /// Index into `leagues`; `leagues.len()` is "All".
    league: usize,
    entries: Vec<CharacterEntry>,
    selected: usize,
    options: ImportOptions,
    confirm_tree: bool,
    outside_undo: OutsideUndo,
}

impl CharacterImport {
    pub fn new(settings: &Settings) -> Self {
        let tokens = settings.api_tokens();
        let (mode, status) = match &tokens {
            Some(tokens) if !tokens.expired() => (Mode::GetAccountName, "Authenticated".to_string()),
            _ => (Mode::Authentication, not_authenticated()),
        };
        Self {
            mode,
            status: Status::from(status),
            refresh_saved: tokens.as_ref().is_some_and(Tokens::expired),
            saved: tokens.clone(),
            tokens,
            login: None,
            validation: None,
            list_download: None,
            character_download: None,
            characters: Vec::new(),
            leagues: Vec::new(),
            league: 0,
            entries: Vec::new(),
            selected: 0,
            options: ImportOptions::default(),
            confirm_tree: false,
            outside_undo: OutsideUndo::default(),
        }
    }

    /// Takes over token changes and finishes downloads; runs every frame, whichever tab is
    /// shown, as the Lua callbacks do.
    pub fn update(&mut self, ctx: &egui::Context, build: &mut BuildState, settings: &Settings) {
        self.adopt_saved_tokens(settings);
        self.refresh_auth_status(ctx);
        self.poll(ctx, build);
    }

    /// `RefreshAuthStatus` / `ValidateAuth`: expired saved tokens are refreshed with their
    /// refresh token; until that succeeds the user counts as logged out.
    fn refresh_auth_status(&mut self, ctx: &egui::Context) {
        if !std::mem::take(&mut self.refresh_saved) {
            return;
        }
        let Some(tokens) = self.tokens.clone() else { return };
        self.validation = Some(Task::spawn(ctx, move || api::refresh(&mut api::transport()?, &tokens)));
    }

    /// The Items and Skills tab undo states of the imports since the last call.
    pub fn take_outside_undo(&mut self) -> OutsideUndo {
        std::mem::take(&mut self.outside_undo)
    }

    /// Whether "Re-import Current" can run: a character is selected and nothing is importing.
    pub fn can_reimport(&self) -> bool {
        self.mode == Mode::SelectCharacter
    }

    /// The tooltip lines (size, text) of the Compare tab's "Re-import Current".
    pub fn reimport_tooltip(&self) -> Vec<(f32, String)> {
        if !self.can_reimport() {
            return vec![(16.0, "^7No character selected.".into()), (14.0, "^7Go to Import/Export Build tab and select a character first.".into())];
        }
        let character = self.entries.get(self.selected).map(|e| &e.character);
        let field = |name: &str| character.and_then(|c| c.get(name)).and_then(Json::as_str).unwrap_or("").to_string();
        let mut lines = match character {
            Some(_) => vec![
                (16.0, "Re-import character from the game server:".to_string()),
                (14.0, format!("^7{} ({}, {})", field("name"), field("class"), field("league"))),
            ],
            None => vec![(16.0, "Re-import the currently selected character.".to_string())],
        };
        lines.push((14.0, "^7Refreshes passive tree, jewels, items, and skills.".into()));
        lines
    }

    /// `CompareTab:ReimportPrimary`: replaces the jewels, skills and equipment with the
    /// selected character's passive tree, items and skills.
    pub fn reimport(&mut self, ui: &Ui) {
        self.options.clear_jewels = true;
        self.options.clear_skills = true;
        self.options.clear_items = true;
        self.download_character(ui, &REIMPORT);
    }

    pub fn ui(&mut self, ui: &mut Ui, build: &mut BuildState) {
        ui.horizontal(|ui| {
            label(ui, &format!("^7Character import status: {}", self.status.text(ui.ctx())));
            let logged_in = matches!(self.mode, Mode::SelectCharacter | Mode::GetAccountName) && self.tokens.is_some();
            if logged_in && ui.small_button("Logout from Path of Exile API").clicked() {
                self.store_tokens(ui.ctx(), None);
                self.mode = Mode::Authentication;
                self.status = Status::from(not_authenticated());
            }
        });
        ui.add_space(6.0);
        match self.mode {
            Mode::Authentication => self.authentication_ui(ui),
            Mode::GetAccountName => self.realm_ui(ui),
            Mode::SelectCharacter | Mode::Importing => self.select_ui(ui, build),
        }
    }

    fn authentication_ui(&mut self, ui: &mut Ui) {
        let button = ui.add_enabled(self.login.is_none(), egui::Button::new("Authorize with Path of Exile"));
        if !button.clicked() {
            return;
        }
        self.status = Status::LoggingIn(api::now());
        self.login = Some(start_login(ui.ctx()));
    }

    /// Takes over tokens another window saved or cleared.
    fn adopt_saved_tokens(&mut self, settings: &Settings) {
        let saved = settings.api_tokens();
        if saved == self.saved {
            return;
        }
        self.saved = saved.clone();
        self.tokens = saved;
        match (&self.tokens, self.mode) {
            (None, _) => {
                self.mode = Mode::Authentication;
                self.status = Status::from(not_authenticated());
            }
            (Some(_), Mode::Authentication) => {
                self.mode = Mode::GetAccountName;
                self.status = Status::from("Authenticated");
            }
            (Some(_), _) => {}
        }
    }

    /// `SaveApiSettings`: keeps the tokens and saves them in the settings.
    fn store_tokens(&mut self, ctx: &egui::Context, tokens: Option<Tokens>) {
        if tokens != self.saved {
            self.saved = tokens.clone();
            crate::settings::request(ctx, SettingsChange::ApiTokens(tokens.clone()));
        }
        self.tokens = tokens;
    }

    fn realm_ui(&mut self, ui: &mut Ui) {
        label(ui, "^7To start importing a character, select your character's realm:");
        ui.horizontal(|ui| {
            Dropdown::new("import_realm").width(60.0).show(ui, Some(0), &["PoE2"]);
            if ui.add_enabled(self.list_download.is_none(), egui::Button::new("Start")).clicked() {
                self.download_character_list(ui.ctx());
            }
        });
    }

    fn select_ui(&mut self, ui: &mut Ui, build: &mut BuildState) {
        label(ui, "^7Choose character to import data from:");
        ui.horizontal(|ui| {
            label(ui, "^7League:");
            let labels: Vec<&str> = self.leagues.iter().map(String::as_str).chain(["All"]).collect();
            let mut league = self.league;
            Dropdown::new("import_league").width(150.0).show_index(ui, &mut league, &labels);
            if league != self.league {
                self.league = league;
                self.rebuild_list(build);
            }
        });
        let enabled = self.mode == Mode::SelectCharacter;
        ui.add_enabled_ui(enabled, |ui| {
            let entries: Vec<Entry> = self.entries.iter().map(character_entry).collect();
            Dropdown::new("import_character").width(400.0).show_index(ui, &mut self.selected, &entries);
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            label(ui, "^7Import:");
            if ui.add_enabled(enabled, egui::Button::new("Passive Tree and Jewels")).clicked() {
                if build.spec().alloc_nodes.len() > 1 {
                    self.confirm_tree = true;
                } else {
                    self.download_character(ui, &[Target::PassiveTree]);
                }
            }
            ui.checkbox(&mut self.options.clear_jewels, "Delete jewels").on_hover_text("Delete all existing jewels when importing.");
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(enabled, egui::Button::new("Items and Skills")).clicked() {
                self.download_character(ui, &[Target::ItemsAndSkills]);
            }
            ui.checkbox(&mut self.options.clear_skills, "Delete skills").on_hover_text("Delete all existing skills when importing.");
            ui.checkbox(&mut self.options.clear_items, "Delete equipment").on_hover_text("Delete all equipped items when importing.");
            ui.checkbox(&mut self.options.ignore_weapon_swap, "Ignore weapon swap").on_hover_text("Ignore items and skills in weapon swap.");
        });
        if self.confirm_tree {
            self.confirm_tree_ui(ui);
        }
    }

    fn confirm_tree_ui(&mut self, ui: &mut Ui) {
        crate::widgets::popup::modal(ui.ctx(), "Character Import", |ui| {
            ui.label("Importing the passive tree will overwrite your current tree.");
            ui.horizontal(|ui| {
                if ui.button("Import").clicked() || crate::widgets::popup::enter(ui) {
                    self.confirm_tree = false;
                    self.download_character(ui, &[Target::PassiveTree]);
                }
                if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                    self.confirm_tree = false;
                }
            });
        });
    }

    fn download_character_list(&mut self, ctx: &egui::Context) {
        let Some(mut tokens) = self.tokens.clone() else { return self.require_login() };
        self.status = Status::from("Retrieving character list...");
        self.list_download = Some(Task::spawn(ctx, move || {
            let body = api::character_list(&mut api::transport()?, &mut tokens).map_err(anyhow::Error::new)?;
            Ok((tokens, body))
        }));
    }

    fn download_character(&mut self, ui: &Ui, targets: &'static [Target]) {
        let Some(mut tokens) = self.tokens.clone() else { return self.require_login() };
        let Some(name) = self.entries.get(self.selected).map(|e| e.label.clone()) else { return };
        self.mode = Mode::Importing;
        self.status = Status::from("Retrieving character data...");
        let task = Task::spawn(ui.ctx(), move || {
            let body = api::character(&mut api::transport()?, &mut tokens, &name).map_err(anyhow::Error::new)?;
            Ok((tokens, body))
        });
        self.character_download = Some((targets, task));
    }

    fn require_login(&mut self) {
        self.mode = Mode::Authentication;
        self.status = Status::from(not_authenticated());
    }

    fn poll(&mut self, ctx: &egui::Context, build: &mut BuildState) {
        if let Some(result) = self.login.as_ref().and_then(Task::poll) {
            self.login = None;
            match result {
                Ok(tokens) => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    self.store_tokens(ctx, Some(tokens));
                    self.mode = Mode::GetAccountName;
                    self.status = Status::from("Authenticated");
                    self.download_character_list(ctx);
                }
                Err(e) => self.status = Status::from(format!("{}Authentication failed: {e:#}", ColorCode::Negative.escape())),
            }
        }
        if let Some(result) = self.validation.as_ref().and_then(Task::poll) {
            self.validation = None;
            if let Ok(tokens) = result {
                self.store_tokens(ctx, Some(tokens));
                if self.mode == Mode::Authentication {
                    self.mode = Mode::GetAccountName;
                    self.status = Status::from("Authenticated");
                }
            }
        }
        if let Some(result) = self.list_download.as_ref().and_then(Task::poll) {
            self.list_download = None;
            self.finish_character_list(ctx, result, build);
        }
        let finished = self.character_download.as_ref().and_then(|(targets, task)| Some((*targets, task.poll()?)));
        if let Some((targets, result)) = finished {
            self.character_download = None;
            self.finish_character(ctx, targets, result, build);
        }
    }

    /// `DownloadCharacterList`'s callback.
    fn finish_character_list(&mut self, ctx: &egui::Context, result: Result<(Tokens, String)>, build: &mut BuildState) {
        let body = match result {
            Ok((tokens, body)) => {
                self.store_tokens(ctx, Some(tokens));
                body
            }
            Err(e) => return self.api_error(ctx, &e, "Error retrieving character list, try again"),
        };
        let tree = build.spec().tree.clone();
        match list::characters(&body, &tree) {
            Ok(characters) => self.characters = characters,
            Err(message) => {
                self.status = Status::from(format!("{}{message}", ColorCode::Negative.escape()));
                self.mode = Mode::GetAccountName;
                return;
            }
        }
        self.status = Status::from("Character list successfully retrieved.");
        self.mode = Mode::SelectCharacter;
        build.doc.import.last_realm = Some("PoE2".into());
        self.leagues = list::leagues(&self.characters);
        let (league, last_league) = list::select_league(&self.leagues, build.doc.import.last_league.as_deref());
        self.league = league;
        build.doc.import.last_league = last_league;
        self.rebuild_list(build);
    }

    fn rebuild_list(&mut self, build: &BuildState) {
        let tree = build.spec().tree.clone();
        let league = self.leagues.get(self.league).map(String::as_str);
        let (entries, selected) = list::character_list(&self.characters, league, &tree, build.doc.import.last_character_hash.as_deref());
        self.entries = entries;
        self.selected = selected;
    }

    /// `DownloadCharacter`'s callback, then the import itself.
    fn finish_character(&mut self, ctx: &egui::Context, targets: &[Target], result: Result<(Tokens, String)>, build: &mut BuildState) {
        self.mode = Mode::SelectCharacter;
        let body = match result {
            Ok((tokens, body)) => {
                self.store_tokens(ctx, Some(tokens));
                body
            }
            Err(e) => return self.api_error(ctx, &e, "Error importing character data, try again"),
        };
        let character = serde_json::from_str::<Json>(&body).ok().and_then(|j| j.get("character").cloned());
        let Some(character) = character else {
            self.status = Status::from(format!("{}Error processing character data, try again later.", ColorCode::Negative.escape()));
            return;
        };
        if let Some(name) = character.get("name").and_then(Json::as_str) {
            build.doc.import.last_character_hash = Some(list::sha1_hex(name));
        }
        if build.doc.import.last_league.is_none() {
            build.doc.import.last_league = self.leagues.get(self.league).cloned();
        }
        if let Some(entry) = self.entries.get_mut(self.selected) {
            entry.character = character.clone();
        }
        for target in targets {
            self.status = Status::from(import_character(build, &character, *target, &self.options, &mut self.outside_undo));
            if *target == Target::PassiveTree {
                super::title::set(ctx, build, &character);
            }
        }
    }

    fn api_error(&mut self, ctx: &egui::Context, error: &anyhow::Error, generic: &str) {
        let negative = ColorCode::Negative.escape();
        match error.downcast_ref::<ApiError>() {
            Some(ApiError::NoAuth) => {
                self.store_tokens(ctx, None);
                self.mode = Mode::Authentication;
                self.status = Status::from(not_authenticated());
            }
            Some(ApiError::RateLimited(retry_at)) => {
                self.mode = Mode::GetAccountName;
                self.status = Status::RetryAt(*retry_at);
            }
            Some(ApiError::Status(401)) => self.status = Status::from(format!("{negative}Sign-in is required.")),
            Some(ApiError::Status(403)) => self.status = Status::from(format!("{negative}Account profile is private.")),
            Some(ApiError::Status(404)) => self.status = Status::from(format!("{negative}Account name is incorrect.")),
            _ => self.status = Status::from(format!("{negative}{generic} ({})", format!("{error:#}").replace('\n', " "))),
        }
        if self.mode == Mode::Importing {
            self.mode = Mode::SelectCharacter;
        }
    }
}

/// Imports a downloaded character into the build; returns the status line. The tree, Items
/// and Skills tabs get undo states, as the Lua import adds them.
fn import_character(build: &mut BuildState, character: &Json, target: Target, options: &ImportOptions, undo: &mut OutsideUndo) -> String {
    let positive = ColorCode::Positive.escape();
    match target {
        Target::PassiveTree => {
            build.push_undo();
            undo.items_before(build);
            import_passive_tree_and_jewels(build, character, options);
            format!("{positive}Passive tree and jewels successfully imported.")
        }
        Target::ItemsAndSkills => {
            undo.items_before(build);
            undo.skills_before(build);
            undo.skills_replaced |= options.clear_skills;
            import_items_and_skills(build, character, options);
            format!("{positive}Items and skills successfully imported.")
        }
    }
}

/// `FetchAuthToken`: opens the authorization page, copies its URL and waits for the
/// browser to come back with tokens.
pub(crate) fn start_login(ctx: &egui::Context) -> Task<Tokens> {
    let clipboard = ctx.clone();
    Task::spawn(ctx, move || {
        let pkce = Pkce::new()?;
        let tokens = api::login(&mut api::transport()?, &pkce, api::LOGIN_TIMEOUT, |url| {
            clipboard.copy_text(url.to_string());
            open_url(url);
        })?;
        // `SetForeground`: the login finished in the browser.
        clipboard.send_viewport_cmd(egui::ViewportCommand::Focus);
        Ok(tokens)
    })
}

/// The character JSON pasted into the build code box (development builds): passives, then
/// items and skills.
pub fn import_pasted_character(build: &mut BuildState, character: &Json, undo: &mut OutsideUndo) -> Result<()> {
    if character.get("passives").is_none() {
        return Err(anyhow!("Invalid JSON format (equipment or passives missing)"));
    }
    let options = ImportOptions::default();
    import_character(build, character, Target::PassiveTree, &options, undo);
    import_character(build, character, Target::ItemsAndSkills, &options, undo);
    Ok(())
}

/// `charImportStatus`: a line, or the rate limit countdown the Lua shows through a function.
enum Status {
    Text(String),
    /// Seconds since the epoch when the API takes requests again.
    RetryAt(i64),
    /// Seconds since the epoch when the login started; the browser has a minute.
    LoggingIn(i64),
}

impl<T: Into<String>> From<T> for Status {
    fn from(text: T) -> Self {
        Status::Text(text.into())
    }
}

impl Status {
    fn text(&self, ctx: &egui::Context) -> String {
        match self {
            Status::Text(text) => text.clone(),
            Status::RetryAt(at) => {
                ctx.request_repaint_after(std::time::Duration::from_secs(1));
                let wait = (at - api::now()).max(0);
                format!("{}Requests are being sent too fast, try again in {wait} seconds.", ColorCode::Negative.escape())
            }
            Status::LoggingIn(start) => {
                ctx.request_repaint_after(std::time::Duration::from_secs(1));
                let left = (start + api::LOGIN_TIMEOUT.as_secs() as i64 - api::now()).max(0);
                format!("Logging in... ({left}) - URL copied to clipboard")
            }
        }
    }
}

fn not_authenticated() -> String {
    format!("{}Not authenticated", ColorCode::Warning.escape())
}

/// A `charSelect` row: the name, the coloured class and level as detail, searched by
/// `searchFilter` (name and class).
fn character_entry(entry: &CharacterEntry) -> Entry {
    let class = entry.character.get("class").and_then(Json::as_str).unwrap_or_default();
    Entry { detail: Some(entry.detail.clone()), search: Some(format!("{} {class}", entry.label)), ..Entry::new(&entry.label) }
}
