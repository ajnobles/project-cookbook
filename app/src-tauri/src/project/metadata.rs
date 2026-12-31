//! The contents of project.json. serde turns it into JSON and back; rename_all = "camelCase"
//! makes project_file appear as "projectFile", the usual style in JSON and TypeScript.

use serde::{Deserialize, Serialize};

use super::{AudioSettings, ProjectFile, ProjectSettings, ProjectStep};
use crate::external_app::ProjectType;

/// The layout version of project.json, so a later app can tell older files apart. 2: steps
/// became the project's own list (it was a map of step id -> status).
const FORMAT: u32 = 2;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Metadata {
    pub format: u32,
    /// What the project is (audio, video, ...), chosen by the user. Empty for a project the
    /// app found rather than made.
    #[serde(default)]
    pub project_types: Vec<ProjectType>,
    /// What the user decided about the project, e.g. its tempo.
    #[serde(default)]
    pub settings: ProjectSettings,
    /// Read from the project file; None until one has been read.
    pub project_file: Option<ProjectFile>,
    /// The project's steps, in order. Empty for a project the app found rather than made, and
    /// for one made without steps.
    #[serde(default)]
    pub steps: Vec<ProjectStep>,
}

impl Metadata {
    /// An empty project.json: no project file read yet, no steps.
    pub fn new() -> Metadata {
        Metadata {
            format: FORMAT,
            project_types: Vec::new(),
            settings: ProjectSettings::default(),
            project_file: None,
            steps: Vec::new(),
        }
    }

    /// Puts in what was read from the project file.
    pub fn set_project_file(&mut self, file: ProjectFile) {
        self.project_file = Some(file);
        self.match_settings_to_types();
    }

    /// Makes the settings fit the project's types: a type that's gone takes its settings with
    /// it. An audio project with no audio settings yet gets the project file's; after that
    /// they're the user's, and no file changes them.
    pub fn match_settings_to_types(&mut self) {
        if !self.project_types.contains(&ProjectType::Audio) {
            self.settings.audio = None;
        } else if self.settings.audio.is_none() {
            let file = self.project_file.as_ref();
            self.settings.audio = file.and_then(|f| AudioSettings::from_details(&f.details));
        }
    }
}
