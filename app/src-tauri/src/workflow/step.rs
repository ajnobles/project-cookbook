//! One step of the workflow.

use serde::Serialize;

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Step {
    pub id: &'static str,
    pub name: &'static str,
    /// The app this step uses, by id ("reaper").
    pub app: &'static str,
}
