//! The contents of project.json. serde turns it into JSON and back; rename_all = "camelCase"
//! makes project_file appear as "projectFile", the usual style in JSON and TypeScript.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::ProjectFile;
use crate::external_app::ProjectType;
use crate::workflow::StatusId;

/// The layout version of project.json, so a later app can tell older files apart.
const FORMAT: u32 = 1;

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
    /// Step id -> its status. Steps not listed have the default status (see workflow.rs).
    #[serde(default)]
    pub steps: BTreeMap<String, StatusId>,
}

impl Metadata {
    /// An empty project.json: no project file read yet, every step at the default status.
    pub fn new() -> Metadata {
        Metadata {
            format: FORMAT,
            project_types: Vec::new(),
            project_file: None,
            steps: BTreeMap::new(),
        }
    }
}
