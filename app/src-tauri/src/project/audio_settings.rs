//! A project's audio settings.

use serde::{Deserialize, Serialize};

use super::ProjectDetails;

/// The tempo and time signature a project is meant to have. A project file has its own, which
/// may differ: the app changes neither to match the other.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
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

/// A tempo the user typed; None if it's empty. The limits are newproject's (and Reaper's).
pub fn parse_tempo(text: &str) -> Result<Option<f64>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    match text.trim().parse::<f64>() {
        Ok(tempo) if (20.0..=900.0).contains(&tempo) => Ok(Some(tempo)),
        _ => Err("The tempo must be a number from 20 to 900, e.g. 72 or 72.5.".to_string()),
    }
}

/// A time signature the user typed, without any spaces; None if it's empty.
pub fn parse_time_signature(text: &str) -> Result<Option<String>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let number = |part: &str| part.trim().parse::<u32>().ok().filter(|n| *n > 0);
    text.split_once('/')
        .and_then(|(beats, note)| Some(format!("{}/{}", number(beats)?, number(note)?)))
        .map(Some)
        .ok_or("The time signature must look like 4/4 or 6/8.".to_string())
}
