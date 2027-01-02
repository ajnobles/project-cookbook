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
    /// What was last read from each file linked to a step, in the order of the steps; each file
    /// once, even if several steps share it. A linked file that hasn't been read yet isn't here.
    #[serde(default)]
    pub files: Vec<ProjectFile>,
    /// The project's steps, in order. Empty for a project the app found rather than made, and
    /// for one made without steps.
    #[serde(default)]
    pub steps: Vec<ProjectStep>,
}

impl Metadata {
    /// An empty project.json: no steps, so no files.
    pub fn new() -> Metadata {
        Metadata {
            format: FORMAT,
            project_types: Vec::new(),
            settings: ProjectSettings::default(),
            files: Vec::new(),
            steps: Vec::new(),
        }
    }

    /// The links to files that the steps have, each once, with the first step that has it.
    pub fn links(&self) -> Vec<(&str, &ProjectStep)> {
        let mut links: Vec<(&str, &ProjectStep)> = Vec::new();
        for step in &self.steps {
            if let Some(link) = step.file.as_deref() {
                if !links.iter().any(|(other, _)| *other == link) {
                    links.push((link, step));
                }
            }
        }
        links
    }

    /// Makes `files` fit the steps' links, putting in what was `read` just now. A linked file that
    /// isn't in `read` keeps what was read before; one that's no longer linked goes.
    pub fn update_files(&mut self, read: &[ProjectFile]) {
        let files = self
            .links()
            .into_iter()
            .filter_map(|(link, _)| read.iter().chain(&self.files).find(|f| f.file == link))
            .cloned()
            .collect();
        self.files = files;
        self.match_settings_to_types();
    }

    /// Makes the settings fit the project's types: a type that's gone takes its settings with
    /// it. An audio project with no audio settings yet gets those of its first file that has
    /// any; after that they're the user's, and no file changes them.
    fn match_settings_to_types(&mut self) {
        if !self.project_types.contains(&ProjectType::Audio) {
            self.settings.audio = None;
        } else if self.settings.audio.is_none() {
            let mut files = self.files.iter();
            self.settings.audio = files.find_map(|f| AudioSettings::from_details(&f.details));
        }
    }
}
