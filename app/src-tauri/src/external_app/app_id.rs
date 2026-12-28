//! Which app: a built-in one, or one config.json adds.

use serde::{Deserialize, Serialize};
use std::fmt;

/// An app's id ("reaper"). Its own type, so another kind of id can't be passed by mistake.
/// In JSON it's plain text.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AppId(String);

impl AppId {
    pub fn new(id: &str) -> AppId {
        AppId(id.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Lets messages include the id with {}.
impl fmt::Display for AppId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
