//! `main:Init` with a build link as the first argument (a `pob2://` protocol link from a
//! build site): the build is downloaded and opened on the Tree tab as "Imported Build".

use anyhow::{Result, anyhow};
use eframe::egui::Context;
use pob_build::BuildDocument;

use crate::build::state::BuildState;
use crate::tabs::import::code::{CodeInput, classify};
use crate::tabs::import::sites::{connection, download_build, parse_import_link_from_uri};
use crate::tabs::import::task::Task;

pub struct LinkDownload {
    link: String,
    task: Task<String>,
}

impl LinkDownload {
    pub fn start(ctx: &Context, link: String) -> Self {
        let connection = connection();
        let uri = link.clone();
        let task = Task::spawn(ctx, move || download_build(&uri, None, &connection));
        Self { link, task }
    }

    /// The imported build once the download finished.
    pub fn poll(&self) -> Option<Result<BuildState>> {
        let code = self.task.poll()?;
        Some(code.and_then(|code| imported_build(&code, &self.link)))
    }
}

/// `SetMode("BUILD", false, "Imported Build", xmlText, false, importLink)`: an unsaved build
/// that remembers the site link and opens on the Tree tab.
fn imported_build(code: &str, link: &str) -> Result<BuildState> {
    let CodeInput::Xml(xml) = classify(code.trim(), false).input else { return Err(anyhow!("the downloaded build code is invalid")) };
    let mut doc = BuildDocument::load(&xml)?;
    doc.build.view_mode = "TREE".into();
    doc.import.import_link = parse_import_link_from_uri(link);
    let mut state = BuildState::from_doc(doc, None, "Imported Build".into(), String::new())?;
    state.unsaved = true;
    Ok(state)
}
