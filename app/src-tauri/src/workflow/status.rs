//! A status a step can have.

use serde::Serialize;

use super::StatusId;

#[derive(Serialize)]
pub struct Status {
    pub id: StatusId,
    pub name: &'static str,
}
