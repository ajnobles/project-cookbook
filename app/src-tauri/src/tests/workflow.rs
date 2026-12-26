//! Tests for workflow.rs. The ids are what project.json stores, so they must stay unique.

use super::*;
use std::collections::HashSet;

#[test]
fn step_ids_are_unique() {
    let ids: HashSet<&str> = STEPS.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), STEPS.len());
}

#[test]
fn status_ids_are_unique() {
    let ids: HashSet<&str> = STATUSES.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), STATUSES.len());
}

#[test]
fn the_default_status_is_not_started() {
    assert_eq!(DEFAULT_STATUS, "not-started");
}
