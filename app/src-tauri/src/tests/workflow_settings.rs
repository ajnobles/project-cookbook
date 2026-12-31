//! Tests for config/workflow_settings.rs. Included from there as its `tests` module, so they
//! can use its private items too.

use super::*;
use crate::support::apps;

/// Settings from JSON text, the way the settings file has them.
fn parse(text: &str) -> WorkflowSettings {
    serde_json::from_str(text).unwrap()
}

/// The check's message for these settings.
fn problem(text: &str) -> String {
    parse(text).check(&apps()).unwrap_err()
}

#[test]
fn left_out_means_shipped() {
    let settings = parse("{}");
    assert_eq!(settings.steps.len(), 4);
    assert_eq!(settings.workflows[0].id, SHIPPED_WORKFLOW);
    assert_eq!(settings.default_workflow.as_deref(), Some(SHIPPED_WORKFLOW));
    assert!(settings.check(&apps()).is_ok());
}

#[test]
fn saved_empty_stays_empty() {
    let mut settings = parse("{}");
    settings.steps.clear();
    settings.workflows.clear();
    settings.default_workflow = None;
    let json = serde_json::to_value(&settings).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"steps": [], "workflows": [], "defaultWorkflow": null})
    );
    let back: WorkflowSettings = serde_json::from_value(json).unwrap();
    assert!(back.steps.is_empty() && back.workflows.is_empty());
    assert_eq!(back.default_workflow, None);
}

#[test]
fn steps_of_a_workflow() {
    let settings = parse(
        r#"{"steps": [{"id": "a", "name": "A"}, {"id": "b", "name": "B"}, {"id": "c", "name": "C"}],
        "workflows": [{"id": "w", "name": "W", "steps": ["c", "a"]},
            {"id": "broken", "name": "Broken", "steps": ["a", "gone"]}]}"#,
    );
    let steps = settings.steps_of("w").unwrap();
    let names: Vec<&str> = steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["C", "A"]); // the workflow's order, not the settings'
    assert_eq!(
        settings.steps_of("nope").err().unwrap(),
        "The settings have no workflow `nope`."
    );
    assert_eq!(
        settings.steps_of("broken").err().unwrap(),
        "The workflow Broken lists an unknown step: `gone`."
    );
}

const MIX: &str = r#"{"id": "mix", "name": "Mix", "app": "reaper"}"#;

#[test]
fn steps_are_checked() {
    let one =
        |step: &str| format!(r#"{{"steps": [{step}], "workflows": [], "defaultWorkflow": null}}"#);
    assert_eq!(
        problem(&one(r#"{"id": "", "name": "X", "app": "reaper"}"#)),
        "A step has no id."
    );
    assert_eq!(
        problem(&one(r#"{"id": "x", "name": " ", "app": "reaper"}"#)),
        "A step has no name."
    );
    // A step needn't use an app
    let no_app = one(r#"{"id": "x", "name": "X", "app": null}"#);
    assert!(parse(&no_app).check(&apps()).is_ok());
    assert!(parse(&one(r#"{"id": "x", "name": "X"}"#)).steps[0].app.is_none());
    assert_eq!(
        problem(&one(r#"{"id": "x", "name": "X", "app": "nope"}"#)),
        "The step X uses an unknown app: nope"
    );
    let two = |a: &str, b: &str| format!(r#"{{"steps": [{a}, {b}], "workflows": []}}"#);
    // Not released steps, whose names are checked first
    let tune = r#"{"id": "tune", "name": "Tune", "app": "reaper"}"#;
    let tune_again = r#"{"id": "tune", "name": "Tune 2", "app": "reaper"}"#;
    assert_eq!(
        problem(&two(tune, tune_again)),
        "Two steps have the id `tune`."
    );
    let other_mix = r#"{"id": "mix-2", "name": " mix ", "app": "reaper"}"#;
    assert_eq!(
        problem(&two(MIX, other_mix)),
        "There are two steps named mix."
    );
}

#[test]
fn released_steps_keep_their_names() {
    let renamed = r#"{"steps": [{"id": "mix", "name": "Mixing", "app": "reaper"}], "workflows": [],
        "defaultWorkflow": null}"#;
    assert_eq!(problem(renamed), "Mix is a released step: its name can't be changed.");
    // Its app can change
    let other_app = r#"{"steps": [{"id": "mix", "name": "Mix", "app": null}], "workflows": [],
        "defaultWorkflow": null}"#;
    assert!(parse(other_app).check(&apps()).is_ok());
}

#[test]
fn workflows_are_checked() {
    let with = |workflows: &str, default: &str| {
        format!(r#"{{"steps": [{MIX}], "workflows": [{workflows}], "defaultWorkflow": {default}}}"#)
    };
    assert_eq!(
        problem(&with(r#"{"id": "w", "name": "", "steps": []}"#, "null")),
        "A workflow has no name."
    );
    assert_eq!(
        problem(&with(
            r#"{"id": "w", "name": "W", "steps": ["nope"]}"#,
            "null"
        )),
        "The workflow W lists an unknown step: `nope`."
    );
    assert_eq!(
        problem(&with(
            r#"{"id": "w", "name": "W", "steps": ["mix", "mix"]}"#,
            "null"
        )),
        "The workflow W lists Mix twice."
    );
    assert_eq!(
        problem(&with(
            r#"{"id": "w", "name": "W", "steps": []}, {"id": "v", "name": "w", "steps": []}"#,
            "null"
        )),
        "There are two workflows named w."
    );
    assert_eq!(
        problem(&with(
            r#"{"id": "w", "name": "W", "steps": []}"#,
            r#""gone""#
        )),
        "The default workflow `gone` doesn't exist."
    );
    // No default is fine
    assert!(
        parse(&with(
            r#"{"id": "w", "name": "W", "steps": ["mix"]}"#,
            "null"
        ))
        .check(&apps())
        .is_ok()
    );
}
