//! The workflow: its steps, each using one app, and the statuses a step can have, sent to
//! the window to draw each project's steps.

mod status;
mod status_id;
mod step;

use serde::Serialize;

use crate::external_app::REAPER;
pub use status::Status;
pub use status_id::StatusId;
pub use step::Step;

/// The workflow that ships with the app. It fits most needs; users will be able to design
/// their own workflows and pick a default.
pub const STEPS: &[Step] = &[
    Step {
        id: "setup",
        name: "Set up",
        app: REAPER,
    },
    Step {
        id: "record",
        name: "Record",
        app: REAPER,
    },
    Step {
        id: "mix",
        name: "Mix",
        app: REAPER,
    },
    Step {
        id: "export",
        name: "Export",
        app: REAPER,
    },
];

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

/// The status of a step that project.json doesn't mention.
pub const DEFAULT_STATUS: StatusId = StatusId::NotStarted;

/// Everything the window needs to draw the steps, sent once at start.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Workflow {
    steps: &'static [Step],
    statuses: &'static [Status],
    default_status: StatusId,
}

pub fn workflow() -> Workflow {
    Workflow {
        steps: STEPS,
        statuses: STATUSES,
        default_status: DEFAULT_STATUS,
    }
}

#[cfg(test)]
#[path = "tests/workflow.rs"]
mod tests;
