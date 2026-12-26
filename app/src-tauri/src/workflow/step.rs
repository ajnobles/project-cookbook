//! One step of the workflow.

use serde::Serialize;

#[derive(Serialize)]
pub struct Step {
    pub id: &'static str,
    pub name: &'static str,
    /// The app this step uses, by id ("reaper").
    pub app: &'static str,
}
