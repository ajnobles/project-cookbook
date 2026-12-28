//! What project.json holds about the project file itself.

use serde::{Deserialize, Serialize};

use super::ProjectDetails;
use crate::external_app::AppId;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ProjectFile {
    /// The app the file belongs to.
    pub app: AppId,
    /// The file's name, in the project folder.
    pub file: String,
    /// When the file was last saved, in seconds since 1970 (Unix time), as it was when it
    /// was read.
    pub modified: u64,
    /// flatten puts these fields beside the ones above instead of in a nested object.
    #[serde(flatten)]
    pub details: ProjectDetails,
}
