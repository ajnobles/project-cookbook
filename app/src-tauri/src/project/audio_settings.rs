//! A project's audio settings.

use serde::{Deserialize, Serialize};

use super::ProjectDetails;

/// The tempo and time signature a project is meant to have. A project file has its own, which
/// may differ: the app changes neither to match the other.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct AudioSettings {
    /// At the start of the project, in beats per minute.
    pub tempo: Option<f64>,
    /// At the start of the project, e.g. "6/8".
    pub time_signature: Option<String>,
}

impl AudioSettings {
    /// The settings a project file has; None if it has neither a tempo nor a time signature.
    pub fn from_details(details: &ProjectDetails) -> Option<AudioSettings> {
        if details.start_tempo.is_none() && details.start_time_signature.is_none() {
            return None;
        }
        Some(AudioSettings {
            tempo: details.start_tempo,
            time_signature: details.start_time_signature.clone(),
        })
    }
}
