//! The contents of project.json. serde turns it into JSON and back; rename_all = "camelCase"
//! makes project_file appear as "projectFile", the usual style in JSON and TypeScript.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::ProjectFile;
use crate::workflow::{StatusId, StepId};

/// The layout version of project.json, so a later app can tell older files apart.
const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Metadata {
    pub format: u32,
    /// Read from the project file; None until one has been read.
    pub project_file: Option<ProjectFile>,
    /// Each step's status. Steps not listed have the default status (see workflow.rs).
    #[serde(default)]
    pub steps: BTreeMap<StepId, StatusId>,
}

impl Metadata {
    /// An empty project.json: no project file read yet, every step at the default status.
    pub fn new() -> Metadata {
        Metadata {
            format: FORMAT,
            project_file: None,
            steps: BTreeMap::new(),
        }
    }
}
