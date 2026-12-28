//! One app's entry in config.json's "apps".

use serde::Deserialize;
use std::path::PathBuf;

use crate::external_app::{AppId, ExternalApp, ProjectType};

/// An app's settings, e.g. "reaper": {"path": "C:/Program Files/REAPER (x64)/reaper.exe"}.
/// A built-in app needs only its path; the other fields change its built-in values. An app
/// the tool doesn't know needs them all.
/// Read only: its fields are private, read through the methods.
#[derive(Deserialize)]
pub struct ExternalAppSettings {
    /// The app's program.
    path: PathBuf,
    name: Option<String>,
    project_type: Option<ProjectType>,
    /// Its project files' extensions, with or without the dot ("als" or ".als").
    project_extensions: Option<Vec<String>>,
}

impl ExternalAppSettings {
    /// Adds these settings to a built-in app.
    pub fn apply_to(&self, app: &mut ExternalApp) {
        app.program = Some(self.path.clone());
        if let Some(name) = &self.name {
            app.name = name.clone();
        }
        if let Some(project_type) = self.project_type {
            app.project_type = project_type;
        }
        if let Some(extensions) = &self.project_extensions {
            app.project_extensions = without_dots(extensions);
        }
    }

    /// The app these settings describe, for an id the tool doesn't know.
    pub fn new_app(&self, id: &AppId) -> Result<ExternalApp, String> {
        let (Some(name), Some(project_type), Some(extensions)) =
            (&self.name, self.project_type, &self.project_extensions)
        else {
            return Err(format!(
                "apps: {id} isn't built in, so it needs \"name\", \"project_type\" \
                 (audio, video or other) and \"project_extensions\""
            ));
        };
        Ok(ExternalApp {
            id: id.clone(),
            name: name.clone(),
            project_type,
            project_extensions: without_dots(extensions),
            program: Some(self.path.clone()),
        })
    }
}

fn without_dots(extensions: &[String]) -> Vec<String> {
    extensions
        .iter()
        .map(|e| e.trim_start_matches('.').to_string())
        .collect()
}
