//! One step a workflow can use.

use serde::{Deserialize, Serialize};

/// A step in the settings' list of steps, which workflows are made from.
#[derive(Serialize, Deserialize, Clone)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Step {
    /// Given when the step is added, and never changed after: projects and workflows find the
    /// step by it. The shipped steps have readable ids ("mix"); a step the user adds gets a
    /// random one from the window.
    pub id: String,
    pub name: String,
    /// The app this step uses, by id ("reaper"); None for a step done outside any app.
    #[serde(default)]
    pub app: Option<String>,
}
