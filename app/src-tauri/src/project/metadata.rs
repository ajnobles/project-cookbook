//! The contents of project.json. serde turns it into JSON and back; rename_all = "camelCase"
//! makes project_file appear as "projectFile", the usual style in JSON and TypeScript.

use serde::{Deserialize, Serialize};

use super::{ProjectFile, ProjectStep};
use crate::external_app::ProjectType;

/// The layout version of project.json, so a later app can tell older files apart. 2: steps
/// became the project's own list (it was a map of step id -> status).
const FORMAT: u32 = 2;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Metadata {
    pub format: u32,
    /// What the project is (audio, video, ...), chosen by the user. Empty for a project the
    /// app found rather than made.
    #[serde(default)]
    pub project_types: Vec<ProjectType>,
    /// Read from the project file; None until one has been read.
    pub project_file: Option<ProjectFile>,
    /// The project's steps, in order. Empty for a project the app found rather than made, and
    /// for a new one until the user gives it steps.
    #[serde(default)]
    pub steps: Vec<ProjectStep>,
}

impl Metadata {
    /// An empty project.json: no project file read yet, no steps.
    pub fn new() -> Metadata {
        Metadata {
            format: FORMAT,
            project_types: Vec::new(),
            project_file: None,
            steps: Vec::new(),
        }
    }
}
