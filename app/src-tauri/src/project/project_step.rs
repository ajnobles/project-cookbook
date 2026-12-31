//! One step of a project, as its project.json has it.

use serde::{Deserialize, Serialize};

use crate::workflow::{StatusId, Step};

/// A step of one project, with its status. The project keeps its own copy of the step's name
/// and app, so it reads the same on a computer whose settings don't have that step.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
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
    /// The file the user linked to this step, as file_link writes it: relative to the project's
    /// folder ("Song.RPP", "../Shared/Drums.RPP") or a full path. Only the user changes it: it
    /// stays when the file is missing.
    #[serde(default)]
    pub file: Option<String>,
}

impl ProjectStep {
    /// A project's own copy of a step from the settings, not started yet.
    pub fn new(step: Step) -> ProjectStep {
        ProjectStep {
            id: step.id,
            name: step.name,
            app: step.app,
            status: StatusId::NotStarted,
            file: None,
        }
    }
}
