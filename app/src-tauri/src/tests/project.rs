//! Tests for project.rs. Included from there as its `tests` module, so they can use its
//! private items too.

use super::*;
use crate::support::{PROJECT, TempDir, apps, write};

#[test]
fn project_json_is_read_until_refresh() {
    let tmp = TempDir::new("refresh");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    load(&folder, &apps(), false);
    set_step_status(&folder, &apps(), "mix", "needs-review").unwrap();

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
        fresh.metadata.steps.get("mix").map(String::as_str),
        Some("needs-review")
    );
}

#[test]
fn statuses() {
    let tmp = TempDir::new("statuses");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);

    let p = set_step_status(&folder, &apps(), "setup", "done").unwrap();
    assert_eq!(
        p.metadata.steps.get("setup").map(String::as_str),
        Some("done")
    );
    let p = set_step_status(&folder, &apps(), "setup", DEFAULT_STATUS).unwrap();
    assert!(p.metadata.steps.is_empty()); // not started is the same as not listed
    assert!(set_step_status(&folder, &apps(), "nope", "done").is_err());
    assert!(set_step_status(&folder, &apps(), "mix", "nope").is_err());
}

#[test]
fn broken_project_json_is_left_alone() {
    let tmp = TempDir::new("broken");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    write(&folder.join("project.json"), "{ not json");

    assert_eq!(load(&folder, &apps(), true).problems.len(), 1);
    assert!(set_step_status(&folder, &apps(), "mix", "done").is_err());
    assert_eq!(
        fs::read_to_string(folder.join("project.json")).unwrap(),
        "{ not json"
    );
}

#[test]
fn opening_writes_nothing() {
    let tmp = TempDir::new("open");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);

    assert_eq!(
        file_path(&folder, &apps()).unwrap(),
        folder.join("Song.RPP")
    );
    assert!(!folder.join("project.json").exists());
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
    set_step_status(&folder, &apps(), "mix", "done").unwrap();
    let before = std::fs::read_to_string(folder.join(METADATA_FILE)).unwrap();

    let lock = ProjectLock::try_acquire(&folder).unwrap(); // another save is under way
    assert!(set_step_status(&folder, &apps(), "mix", "in-progress").is_err());
    let refreshed = load(&folder, &apps(), true);
    assert_eq!(refreshed.problems.len(), 1);
    assert_eq!(
        std::fs::read_to_string(folder.join(METADATA_FILE)).unwrap(),
        before
    );

    drop(lock);
    assert!(set_step_status(&folder, &apps(), "mix", "in-progress").is_ok());
    assert!(!folder.join(project_lock::LOCK_FILE).exists()); // the save cleaned up
}
