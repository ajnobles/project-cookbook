//! What kind of projects an app makes.

use serde::{Deserialize, Serialize};

/// rename_all = "lowercase": Audio is "audio" in config.json and for the window.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, repr(enum = name)))]
pub enum ProjectType {
    /// A DAW, e.g. Reaper.
    Audio,
    /// A video editor.
    Video,
    /// Any other kind of app.
    Other,
}
