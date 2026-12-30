//! One app's entry in the settings' "apps".

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::external_app::{ExternalApp, ProjectType};

/// An app's settings, e.g. "reaper": {"path": "C:/Program Files/REAPER (x64)/reaper.exe"}.
/// A built-in app needs only its path; the other fields change its built-in values. An app
/// the tool doesn't know needs them all, except the path. A field that's None is left out of
/// the file (skip_serializing_if). The aliases accept newproject's snake_case names.
/// Its fields are private, read and changed through the methods.
#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExternalAppSettings {
    /// The app's program; None until it's set.
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", alias = "project_type")]
    project_type: Option<ProjectType>,
    /// Its project files' extensions, with or without the dot ("als" or ".als").
    #[serde(skip_serializing_if = "Option::is_none", alias = "project_extensions")]
    project_extensions: Option<Vec<String>>,
}

impl ExternalAppSettings {
    /// Adds these settings to a built-in app.
    pub fn apply_to(&self, app: &mut ExternalApp) {
        app.program = self.path.clone();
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
    pub fn new_app(&self, id: &str) -> Result<ExternalApp, String> {
        let (Some(name), Some(project_type), Some(extensions)) =
            (&self.name, self.project_type, &self.project_extensions)
        else {
            return Err(format!(
                "apps: {id} isn't built in, so it needs \"name\", \"projectType\" \
                 (audio, video or other) and \"projectExtensions\""
            ));
        };
        Ok(ExternalApp {
            id: id.to_string(),
            name: name.clone(),
            project_type,
            project_extensions: without_dots(extensions),
            program: self.path.clone(),
        })
    }

    pub fn set_path(&mut self, path: Option<PathBuf>) {
        self.path = path;
    }

    /// Whether there's nothing set at all, so the entry needn't be written.
    pub fn is_empty(&self) -> bool {
        self.path.is_none()
            && self.name.is_none()
            && self.project_type.is_none()
            && self.project_extensions.is_none()
    }
}

fn without_dots(extensions: &[String]) -> Vec<String> {
    extensions
        .iter()
        .map(|e| e.trim_start_matches('.').to_string())
        .collect()
}
