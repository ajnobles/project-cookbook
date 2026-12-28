//! Tests for workflow.rs. The ids are what project.json stores, so they must stay unique.

use super::*;
use std::collections::HashSet;

#[test]
fn step_ids_are_unique() {
    let steps = steps();
    let ids: HashSet<&StepId> = steps.iter().map(|s| &s.id).collect();
    assert_eq!(ids.len(), steps.len());
}

#[test]
fn each_status_is_listed_once() {
    let ids: HashSet<StatusId> = STATUSES.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), STATUSES.len());
}

/// The text of each id in the JSON the window gets, which is also what project.json stores.
#[test]
fn ids_in_json() {
    let json = serde_json::to_value(workflow()).unwrap();
    let ids = |list: &str| -> Vec<String> {
        let items = json[list].as_array().unwrap();
        items
            .iter()
            .map(|item| item["id"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(ids("steps"), ["setup", "record", "mix", "export"]);
    assert_eq!(
        ids("statuses"),
        ["not-started", "in-progress", "needs-review", "done"]
    );
    assert_eq!(json["defaultStatus"], "not-started");
    assert_eq!(json["steps"][0]["app"], "reaper");
}
