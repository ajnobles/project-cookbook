//! One step of the workflow.

use serde::Serialize;

use super::StepId;
use crate::external_app::AppId;

#[derive(Serialize)]
pub struct Step {
    pub id: StepId,
    pub name: &'static str,
    /// The app this step uses.
    pub app: AppId,
}
