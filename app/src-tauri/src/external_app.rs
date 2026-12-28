//! An app the tool works with (only Reaper for now): its name, the project files it uses,
//! and opening a file in it. The list of apps is kept by the config (config.rs).

mod app_id;
mod project_type;
mod reaper;

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::project::ProjectDetails;

pub use app_id::AppId;
pub use project_type::ProjectType;

/// The id of Reaper, the one app built in.
pub const REAPER: &str = "reaper";

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ExternalApp {
    /// What project.json and config.json call it.
    pub id: AppId,
    /// For the window and messages ("Reaper").
    pub name: String,
    /// Audio for a DAW, Video for a video editor.
    pub project_type: ProjectType,
    /// Extensions of its project files, without the dot ("rpp").
    pub project_extensions: Vec<String>,
    /// The program to run, from config.json; None until it's set there.
    pub program: Option<PathBuf>,
}

impl ExternalApp {
    /// An app with no program set yet.
    pub fn new(
        id: AppId,
        name: &str,
        project_type: ProjectType,
        project_extensions: &[&str],
    ) -> ExternalApp {
        ExternalApp {
            id,
            name: name.to_string(),
            project_type,
            project_extensions: project_extensions.iter().map(|e| e.to_string()).collect(),
            program: None,
        }
    }

    /// Whether a file is one of this app's project files, by its extension.
    pub fn opens(&self, file: &Path) -> bool {
        let Some(extension) = file.extension().and_then(|e| e.to_str()) else {
            return false;
        };
        self.project_extensions
            .iter()
            .any(|e| e.eq_ignore_ascii_case(extension))
    }

    /// The details of one of this app's project files, from its text. Each app reads only
    /// its own format; an app with no reader gives empty details.
    pub fn read_details(&self, text: &str) -> ProjectDetails {
        match self.id.as_str() {
            REAPER => reaper::read(text),
            _ => ProjectDetails::default(),
        }
    }

    /// Opens a file in this app. The app keeps running after this returns.
    pub fn open(&self, file: &Path) -> Result<(), String> {
        let name = &self.name;
        let program = self
            .program
            .as_ref()
            .ok_or(format!("No program is set for {name} in config.json"))?;
        Command::new(program)
            .args(self.open_options())
            .arg(file)
            .spawn()
            .map_err(|e| format!("Couldn't open {name} ({}): {e}", program.display()))?;
        Ok(())
    }

    /// The options to give the app's program before the file; none for an app we don't know.
    fn open_options(&self) -> &'static [&'static str] {
        match self.id.as_str() {
            REAPER => reaper::OPEN_OPTIONS,
            _ => &[],
        }
    }
}
