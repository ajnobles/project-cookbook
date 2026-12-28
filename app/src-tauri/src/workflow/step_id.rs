//! Which step of the workflow.

use serde::{Deserialize, Serialize};
use std::fmt;

/// A step's id ("mix"). Its own type, so another kind of id can't be passed by mistake.
/// In JSON it's plain text.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepId(String);

impl StepId {
    pub fn new(id: &str) -> StepId {
        StepId(id.to_string())
    }
}

/// Lets messages include the id with {}.
impl fmt::Display for StepId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
