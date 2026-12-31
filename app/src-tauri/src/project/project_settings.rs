//! The settings of a project: what the user decides about it, whatever its files say.

use serde::{Deserialize, Serialize};

use super::AudioSettings;

/// A project's settings, by kind. What's only true of one file (its sample rate, its tracks) is
/// in ProjectDetails instead.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ProjectSettings {
    /// None until they're set, or copied from the project's first file.
    #[serde(default)]
    pub audio: Option<AudioSettings>,
}
