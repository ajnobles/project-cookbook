//! What a project reader (reaper.rs) finds in a project file.

use serde::{Deserialize, Serialize};

use super::Track;

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ProjectDetails {
    pub sample_rate: Option<u32>,
    /// The tempo and time signature at the start; a project can change them later on.
    pub start_tempo: Option<f64>,
    pub start_time_signature: Option<String>,
    #[serde(default)]
    pub tracks: Vec<Track>,
}
