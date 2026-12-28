//! Tests for project.rs. Included from there as its `tests` module, so they can use its
//! private items too.

use super::*;
use crate::external_app::{AppId, ProjectType};
use crate::support::{PROJECT, TempDir, apps, write};

#[test]
fn project_json_is_read_until_refresh() {
    let tmp = TempDir::new("refresh");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    load(&folder, &apps(), false);
    set_step_status(&folder, &apps(), &StepId::new("mix"), StatusId::NeedsReview).unwrap();

    write(
        &folder.join("Song.RPP"),
        &PROJECT.replace("TEMPO 148", "TEMPO 90"),
    );
    let cached = load(&folder, &apps(), false);
    assert_eq!(
        cached.metadata.project_file.unwrap().details.start_tempo,
        Some(148.0)
    );

    let fresh = load(&folder, &apps(), true);
    assert_eq!(
        fresh.metadata.project_file.unwrap().details.start_tempo,
        Some(90.0)
    );
    assert_eq!(
        fresh.metadata.steps.get(&StepId::new("mix")),
        Some(&StatusId::NeedsReview)
    );
}

#[test]
fn statuses() {
    let tmp = TempDir::new("statuses");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);

    let p = set_step_status(&folder, &apps(), &StepId::new("setup"), StatusId::Done).unwrap();
    assert_eq!(
        p.metadata.steps.get(&StepId::new("setup")),
        Some(&StatusId::Done)
    );
    let p = set_step_status(&folder, &apps(), &StepId::new("setup"), DEFAULT_STATUS).unwrap();
    assert!(p.metadata.steps.is_empty()); // not started is the same as not listed
    assert!(set_step_status(&folder, &apps(), &StepId::new("nope"), StatusId::Done).is_err());
}

#[test]
fn broken_project_json_is_left_alone() {
    let tmp = TempDir::new("broken");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    write(&folder.join("project.json"), "{ not json");

    assert_eq!(load(&folder, &apps(), true).problems.len(), 1);
    assert!(set_step_status(&folder, &apps(), &StepId::new("mix"), StatusId::Done).is_err());
    assert_eq!(
        fs::read_to_string(folder.join("project.json")).unwrap(),
        "{ not json"
    );
}

#[test]
fn unknown_status_is_a_problem() {
    let tmp = TempDir::new("unknown-status");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    let text = r#"{"format": 1, "projectFile": null, "steps": {"mix": "nope"}}"#;
    write(&folder.join("project.json"), text);

    let project = load(&folder, &apps(), true);
    assert!(project.problems[0].contains("unknown variant `nope`"));
    assert_eq!(
        fs::read_to_string(folder.join("project.json")).unwrap(),
        text
    );
}

#[test]
fn unknown_step_is_a_problem() {
    let tmp = TempDir::new("unknown-step");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    let text = r#"{"format": 1, "projectFile": null, "steps": {"mxi": "done", "setup": "done"}}"#;
    write(&folder.join("project.json"), text);

    let project = load(&folder, &apps(), true);
    assert!(project.problems[0].contains("unknown step `mxi`"));
    // The rest is still shown, but nothing is saved until the user fixes the file
    assert_eq!(
        project.metadata.steps.get(&StepId::new("setup")),
        Some(&StatusId::Done)
    );
    assert!(set_step_status(&folder, &apps(), &StepId::new("mix"), StatusId::Done).is_err());
    assert_eq!(
        fs::read_to_string(folder.join("project.json")).unwrap(),
        text
    );
}

#[test]
fn opening_writes_nothing() {
    let tmp = TempDir::new("open");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);

    let reaper = &apps()[0];
    assert_eq!(
        file_path(&folder, &apps(), reaper).unwrap(),
        folder.join("Song.RPP")
    );
    assert!(!folder.join("project.json").exists());
}

#[test]
fn opens_only_in_an_app_that_opens_the_file() {
    let tmp = TempDir::new("open-app");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.als"), "");
    let ableton = ExternalApp::new(
        AppId::new("ableton"),
        "Ableton",
        ProjectType::Audio,
        &["als"],
    );
    let mut apps = apps();
    apps.push(ableton.clone());
    let reaper = &apps[0];

    assert_eq!(
        file_path(&folder, &apps, &ableton).unwrap(),
        folder.join("Song.als")
    );
    assert_eq!(
        file_path(&folder, &apps, reaper).unwrap_err(),
        "Song.als is not a Reaper project file."
    );
}

#[test]
fn failed_read_leaves_project_json_alone() {
    let tmp = TempDir::new("failed-read");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    load(&folder, &apps(), false);
    fs::remove_file(folder.join("Song.RPP")).unwrap();
    let before = fs::read_to_string(folder.join("project.json")).unwrap();

    let project = load(&folder, &apps(), true);
    assert_eq!(project.problems.len(), 1);
    // The details read before are kept, and project.json is untouched
    assert!(project.metadata.project_file.is_some());
    assert_eq!(
        fs::read_to_string(folder.join("project.json")).unwrap(),
        before
    );
}

#[test]
fn locked_project_is_not_saved() {
    let tmp = TempDir::new("locked");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    set_step_status(&folder, &apps(), &StepId::new("mix"), StatusId::Done).unwrap();
    let before = std::fs::read_to_string(folder.join(METADATA_FILE)).unwrap();

    let lock = ProjectLock::try_acquire(&folder).unwrap(); // another save is under way
    assert!(set_step_status(&folder, &apps(), &StepId::new("mix"), StatusId::InProgress).is_err());
    let refreshed = load(&folder, &apps(), true);
    assert_eq!(refreshed.problems.len(), 1);
    assert_eq!(
        std::fs::read_to_string(folder.join(METADATA_FILE)).unwrap(),
        before
    );

    drop(lock);
    assert!(set_step_status(&folder, &apps(), &StepId::new("mix"), StatusId::InProgress).is_ok());
    assert!(!folder.join(project_lock::LOCK_FILE).exists()); // the save cleaned up
}

#[test]
fn hidden_files_are_not_project_files() {
    let tmp = TempDir::new("hidden-files");
    let folder = tmp.0.join("Song v2"); // neither file is named like the folder
    write(&folder.join("Song.RPP"), PROJECT);
    write(&folder.join("._Song.RPP"), "junk"); // sorts first
    assert_eq!(
        find_project_file(&folder, &apps()).as_deref(),
        Some("Song.RPP")
    );

    let only_hidden = tmp.0.join("X");
    write(&only_hidden.join("._X.rpp"), "junk");
    assert!(!is_project_folder(&only_hidden, &apps()));
}
