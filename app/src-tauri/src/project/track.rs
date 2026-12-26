//! One track of a project file.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub name: String,
    /// Has audio items.
    pub has_audio: bool,
    /// Has MIDI items.
    pub has_midi: bool,
}
