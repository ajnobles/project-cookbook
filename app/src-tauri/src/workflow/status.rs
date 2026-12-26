//! A status a step can have.

use serde::Serialize;

#[derive(Serialize)]
pub struct Status {
    pub id: &'static str,
    pub name: &'static str,
}
