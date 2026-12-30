//! Workflows: a name and a list of steps, each step using one app or none. The shipped steps
//! ("released" steps, to the user) and workflow are the starting point for the settings; the
//! statuses a step can have are fixed.

mod status;
mod status_id;
mod step;

use serde::{Deserialize, Serialize};

use crate::external_app::REAPER;
pub use status::Status;
pub use status_id::StatusId;
pub use step::Step;

/// A workflow in the settings: its steps in order, by step id.
#[derive(Serialize, Deserialize, Clone)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Workflow {
    /// Given when the workflow is added, and never changed after: "standard" for the shipped
    /// one, a random one from the window for a workflow the user adds.
    pub id: String,
    pub name: String,
    pub steps: Vec<String>,
}

pub const STATUSES: &[Status] = &[
    Status {
        id: StatusId::NotStarted,
        name: "Not started",
    },
    Status {
        id: StatusId::InProgress,
        name: "In progress",
    },
    Status {
        id: StatusId::NeedsReview,
        name: "Needs review",
    },
    Status {
        id: StatusId::Done,
        name: "Done",
    },
];

/// The shipped workflow's id.
pub const SHIPPED_WORKFLOW: &str = "standard";

/// The steps that ship with the app, before the user changes them in the settings.
pub fn shipped_steps() -> Vec<Step> {
    [
        ("setup", "Set up"),
        ("record", "Record"),
        ("mix", "Mix"),
        ("export", "Export"),
    ]
    .into_iter()
    .map(|(id, name)| Step {
        id: id.to_string(),
        name: name.to_string(),
        app: Some(REAPER.to_string()),
    })
    .collect()
}

/// The workflow that ships with the app: every shipped step, in order. It fits most needs.
pub fn shipped_workflows() -> Vec<Workflow> {
    vec![Workflow {
        id: SHIPPED_WORKFLOW.to_string(),
        name: "Standard".to_string(),
        steps: shipped_steps().into_iter().map(|step| step.id).collect(),
    }]
}

#[cfg(test)]
#[path = "tests/workflow.rs"]
mod tests;
