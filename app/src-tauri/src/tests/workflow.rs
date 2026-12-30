//! Tests for workflow.rs.

use super::*;
use std::collections::HashSet;

#[test]
fn shipped_step_ids_are_unique() {
    let steps = shipped_steps();
    let ids: HashSet<&str> = steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids.len(), steps.len());
}

#[test]
fn shipped_workflow_has_every_shipped_step() {
    let workflows = shipped_workflows();
    assert_eq!(workflows[0].id, SHIPPED_WORKFLOW);
    assert_eq!(workflows[0].steps, ["setup", "record", "mix", "export"]);
}

#[test]
fn each_status_is_listed_once() {
    let ids: HashSet<StatusId> = STATUSES.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), STATUSES.len());
}

/// The text of each status id in the JSON the window gets, which is also what project.json
/// stores.
#[test]
fn status_ids_in_json() {
    let json = serde_json::to_value(STATUSES).unwrap();
    let ids: Vec<&str> = json
        .as_array()
        .unwrap()
        .iter()
        .map(|status| status["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["not-started", "in-progress", "needs-review", "done"]);
}
