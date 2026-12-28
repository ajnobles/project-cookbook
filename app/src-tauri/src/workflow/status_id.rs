//! Which status a step is in.

use serde::{Deserialize, Serialize};

/// rename_all = "kebab-case": InProgress is "in-progress" in project.json and for the window.
/// Any other text is refused when the JSON is read.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, repr(enum = name)))]
pub enum StatusId {
    NotStarted,
    InProgress,
    NeedsReview,
    Done,
}
