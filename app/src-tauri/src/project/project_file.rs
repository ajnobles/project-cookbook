//! What project.json holds about a file linked to one of the project's steps.

use serde::{Deserialize, Serialize};

use super::ProjectDetails;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ProjectFile {
    /// The app that read it, the step's ("reaper").
    pub app: String,
    /// The file, as the steps' links have it (see ProjectStep::file).
    pub file: String,
    /// When the file was last saved, in seconds since 1970 (Unix time), as it was when it
    /// was read.
    pub modified: u64,
    /// flatten puts these fields beside the ones above instead of in a nested object.
    #[serde(flatten)]
    pub details: ProjectDetails,
}
