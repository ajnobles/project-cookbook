//! The workflow: its steps, each using one app, and the statuses a step can have, sent to
//! the window to draw each project's steps.

mod status;
mod step;

use serde::Serialize;

pub use status::Status;
pub use step::Step;

/// The workflow that ships with the app. It fits most needs; users will be able to design
/// their own workflows and pick a default.
pub const STEPS: &[Step] = &[
    Step {
        id: "setup",
        name: "Set up",
        app: "reaper",
    },
    Step {
        id: "record",
        name: "Record",
        app: "reaper",
    },
    Step {
        id: "mix",
        name: "Mix",
        app: "reaper",
    },
    Step {
        id: "export",
        name: "Export",
        app: "reaper",
    },
];

pub const STATUSES: &[Status] = &[
    Status {
        id: "not-started",
        name: "Not started",
    },
    Status {
        id: "in-progress",
        name: "In progress",
    },
    Status {
        id: "needs-review",
        name: "Needs review",
    },
    Status {
        id: "done",
        name: "Done",
    },
];

/// The status of a step that project.json doesn't mention: the first status.
pub const DEFAULT_STATUS: &str = STATUSES[0].id;

/// Everything the window needs to draw the steps, sent once at start.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Workflow {
    steps: &'static [Step],
    statuses: &'static [Status],
    default_status: &'static str,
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
