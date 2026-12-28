//! The settings the app shares with newproject: newproject/config.json.

mod external_app_settings;
mod projects_folder;

use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::external_app::{AppId, ExternalApp, ProjectType, REAPER};
use crate::json_utils;
use external_app_settings::ExternalAppSettings;
pub use projects_folder::ProjectsFolder;

/// The parts of config.json the app uses. serde fills it from the JSON and skips the
/// settings that aren't listed here (templates_dir, the "//" notes, ...).
#[derive(Deserialize)]
pub struct Config {
    projects_root: Vec<ProjectsFolder>,
    /// App id -> its settings, as config.json has them. Empty when left out.
    #[serde(default, rename = "apps")]
    app_settings: BTreeMap<AppId, ExternalAppSettings>,
    /// The built-in apps with their settings from config.json, then the apps config.json adds.
    /// Made by from_json.
    #[serde(skip)]
    apps: Vec<ExternalApp>,
}

impl Config {
    pub fn projects_folders(&self) -> &[ProjectsFolder] {
        &self.projects_root
    }

    /// Every app, each with its program from config.json if one is set.
    pub fn apps(&self) -> &[ExternalApp] {
        &self.apps
    }

    /// An app by its id.
    pub fn app(&self, id: &AppId) -> Result<&ExternalApp, String> {
        self.apps
            .iter()
            .find(|app| &app.id == id)
            .ok_or(format!("Unknown app: {id}"))
    }
}

pub fn load() -> Result<Config, String> {
    let path = config_path();
    let json = json_utils::read(&path)?;
    from_json(json).map_err(|e| format!("{}: {e}", path.display()))
}

/// The apps the tool knows, before config.json adds their programs.
pub fn built_in_apps() -> Vec<ExternalApp> {
    vec![ExternalApp::new(
        AppId::new(REAPER),
        "Reaper",
        ProjectType::Audio,
        &["rpp"],
    )]
}

/// newproject/config.json, found from where this source code is (two folders up from
/// app/src-tauri). That only works on the computer that built the app; a per-user
/// settings file will replace it.
fn config_path() -> PathBuf {
    let src_tauri = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo = src_tauri
        .parent()
        .and_then(Path::parent)
        .unwrap_or(src_tauri);
    repo.join("newproject").join("config.json")
}

/// Builds a Config from config.json's JSON. The JSON is checked first, so a common mistake
/// gets a clearer message than serde's own ("invalid type: string, expected a sequence").
fn from_json(json: Value) -> Result<Config, String> {
    if !json.get("projects_root").is_some_and(|v| v.is_array()) {
        return Err("\"projects_root\" should be a list of folders, e.g. \
                    \"projects_root\": [{\"path\": \"D:/Projects\"}]"
            .to_string());
    }
    let mut config: Config =
        serde_json::from_value(json).map_err(|e| format!("has a problem: {e}"))?;
    let mut apps = built_in_apps();
    for (id, settings) in &config.app_settings {
        match apps.iter_mut().find(|app| &app.id == id) {
            Some(app) => settings.apply_to(app),
            None => apps.push(settings.new_app(id)?),
        }
    }
    config.apps = apps;
    Ok(config)
}

#[cfg(test)]
#[path = "tests/config.rs"]
mod tests;
