//! Which step of the workflow.

use serde::{Deserialize, Serialize};
use std::fmt;

/// A step's id ("mix"). Its own type, so another kind of id can't be passed by mistake.
/// In JSON it's plain text.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// In TypeScript, text with a label only the compiler sees, so other text can't be passed for it
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, type = "string & { readonly __id: \"StepId\" }")
)]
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
