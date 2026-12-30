//! One step of a project, as its project.json has it.

use serde::{Deserialize, Serialize};

use crate::workflow::StatusId;

/// A step of one project, with its status. The project keeps its own copy of the step's name
/// and app, so it reads the same on a computer whose settings don't have that step.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ProjectStep {
    /// Unique within the project.
    pub id: String,
    pub name: String,
    /// The app this step uses, by id ("reaper"); None for a step done outside any app.
    #[serde(default)]
    pub app: Option<String>,
    pub status: StatusId,
}
