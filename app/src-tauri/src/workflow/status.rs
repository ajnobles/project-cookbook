//! A status a step can have.

use serde::Serialize;

use super::StatusId;

#[derive(Serialize, Clone)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Status {
    pub id: StatusId,
    pub name: &'static str,
}
