//! The app's settings: its own config.json in the user's app settings folder, which the
//! settings screen edits. On the first start, before there is one, the settings are taken from
//! newproject/config.json if it's there (the command-line tools keep using that file).

mod config_file;
mod external_app_settings;
mod projects_folder;
mod workflow_settings;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::external_app::{ExternalApp, ProjectType, REAPER};
use crate::file_utils;
pub use config_file::ConfigFile;
use external_app_settings::ExternalAppSettings;
pub use projects_folder::ProjectsFolder;
pub use workflow_settings::WorkflowSettings;

/// The settings file's name, in the app's settings folder.
pub const CONFIG_FILE: &str = "config.json";

/// A full path on this OS, for messages.
#[cfg(windows)]
const FULL_PATH_EXAMPLE: &str = r"D:\Projects";
#[cfg(not(windows))]
const FULL_PATH_EXAMPLE: &str = "/home/me/Projects";

/// The settings. serde reads and writes them as JSON with camelCase names; the aliases also
/// accept newproject's snake_case names, so newproject's config.json can be read on the first
/// start. Settings that aren't listed here (newproject's templates_dir, "//" notes, ...) are
/// skipped when reading.
#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    /// Empty when left out.
    #[serde(default, alias = "projects_root")]
    projects_folders: Vec<ProjectsFolder>,
    /// App id -> its settings, as the file has them. Empty when left out.
    #[serde(default, rename = "apps")]
    app_settings: BTreeMap<String, ExternalAppSettings>,
    /// The steps, workflows and default workflow, written at the top level of the file
    /// (flatten) beside the other settings.
    #[serde(flatten)]
    workflow_settings: WorkflowSettings,
    /// The built-in apps with their settings, then the apps the settings add. Made by
    /// build_apps; never written to the file.
    #[serde(skip)]
    apps: Vec<ExternalApp>,
}

impl Config {
    pub fn projects_folders(&self) -> &[ProjectsFolder] {
        &self.projects_folders
    }

    /// Every app, each with its program if one is set.
    pub fn apps(&self) -> &[ExternalApp] {
        &self.apps
    }

    pub fn workflow_settings(&self) -> &WorkflowSettings {
        &self.workflow_settings
    }

    /// An app by its id ("reaper").
    pub fn app(&self, id: &str) -> Result<&ExternalApp, String> {
        self.apps
            .iter()
            .find(|app| app.id == id)
            .ok_or(format!("Unknown app: {id}"))
    }

    /// Replaces the projects folders. Fails, changing nothing, if a path is empty or not a full
    /// path, or a folder is listed twice. A folder that isn't there is fine: its drive may not
    /// be connected.
    pub fn set_projects_folders(&mut self, folders: Vec<ProjectsFolder>) -> Result<(), String> {
        for (i, folder) in folders.iter().enumerate() {
            if folder.path().as_os_str().is_empty() {
                return Err("A projects folder has no path.".to_string());
            }
            // A relative path ("Demo", or "D:Demo" on Windows) would be looked up from wherever
            // the app was started
            if !folder.path().is_absolute() {
                return Err(format!(
                    "{} isn't a full path (for example {}).",
                    folder.path().display(),
                    FULL_PATH_EXAMPLE
                ));
            }
            if folders[..i]
                .iter()
                .any(|other| file_utils::same_path(other.path(), folder.path()))
            {
                return Err(format!(
                    "{} is listed twice in the projects folders.",
                    folder.path().display()
                ));
            }
        }
        self.projects_folders = folders;
        Ok(())
    }

    /// Replaces the steps and workflows. Fails, changing nothing, if they don't pass
    /// WorkflowSettings::check (with the apps as they are now).
    pub fn set_workflow_settings(&mut self, settings: WorkflowSettings) -> Result<(), String> {
        settings.check(&self.apps)?;
        self.workflow_settings = settings;
        Ok(())
    }

    /// Sets an app's program, or clears it with None. Its other settings are kept.
    pub fn set_app_program(&mut self, id: &str, program: Option<PathBuf>) -> Result<(), String> {
        self.app(id)?; // only apps the config knows
        let settings = self.app_settings.entry(id.to_string()).or_default();
        settings.set_path(program);
        if settings.is_empty() {
            self.app_settings.remove(id); // nothing left to write
        }
        self.build_apps()
    }

    /// Builds a Config from a settings file's JSON. The JSON is checked first, so a common mistake
    /// gets a clearer message than serde's own ("invalid type: string, expected a sequence").
    fn from_json(json: Value) -> Result<Self, String> {
        for key in ["projectsFolders", "projects_root"] {
            if json.get(key).is_some_and(|v| !v.is_array()) {
                return Err(format!(
                    "\"{key}\" should be a list of folders, e.g. \
                     \"{key}\": [{{\"path\": \"D:/Projects\"}}]"
                ));
            }
        }
        let mut config: Self =
            serde_json::from_value(json).map_err(|e| format!("has a problem: {e}"))?;
        config.build_apps()?;
        Ok(config)
    }

    /// Makes `apps` from the built-in apps and app_settings.
    fn build_apps(&mut self) -> Result<(), String> {
        let mut apps = built_in_apps();
        for (id, settings) in &self.app_settings {
            match apps.iter_mut().find(|app| &app.id == id) {
                Some(app) => settings.apply_to(app),
                None => apps.push(settings.new_app(id)?),
            }
        }
        self.apps = apps;
        Ok(())
    }
}

/// The apps the tool knows, before the settings add their programs.
pub fn built_in_apps() -> Vec<ExternalApp> {
    vec![ExternalApp::new(
        REAPER,
        "Reaper",
        ProjectType::Audio,
        &["rpp"],
    )]
}

/// newproject/config.json, found from where this source code is (two folders up from
/// app/src-tauri). It's there only on a computer with the source code, so only there is it
/// copied on the first start.
fn newproject_config_path() -> PathBuf {
    let src_tauri = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo = src_tauri
        .parent()
        .and_then(Path::parent)
        .unwrap_or(src_tauri);
    repo.join("newproject").join("config.json")
}

#[cfg(test)]
#[path = "tests/config.rs"]
mod tests;
