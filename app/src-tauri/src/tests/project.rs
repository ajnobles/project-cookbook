//! Tests for project.rs. Included from there as its `tests` module, so they can use its
//! private items too.

use super::*;
use crate::external_app::ProjectType;
use crate::support::{PROJECT, TempDir, apps, write};
use crate::workflow::shipped_steps;

const NOT_STARTED: StatusId = StatusId::NotStarted;

/// Gives a project the shipped workflow's steps, all at the default status.
fn give_steps(folder: &Path) {
    save(folder, |metadata| {
        metadata.steps = shipped_steps().into_iter().map(ProjectStep::new).collect();
        Ok(())
    })
    .unwrap();
}

/// A new project "Song" with the shipped steps, its Mix step linked to Song.RPP in its folder.
/// Returns the project's folder.
fn linked_project(tmp: &TempDir, types: &[ProjectType]) -> PathBuf {
    let folder = create(&tmp.0, "Song", types, shipped_steps()).unwrap().folder;
    write(&folder.join("Song.RPP"), PROJECT);
    link_file(&folder, &apps(), &[&tmp.0], "mix", Path::new("Song.RPP")).unwrap();
    folder
}

/// A step's status in a project, if the project has the step.
fn status(project: &Project, step: &str) -> Option<StatusId> {
    project.metadata.steps.iter().find(|s| s.id == step).map(|s| s.status)
}

#[test]
fn project_json_is_read_until_refresh() {
    let tmp = TempDir::new("refresh");
    let folder = linked_project(&tmp, &[]);
    set_step_status(&folder, &apps(), "mix", StatusId::NeedsReview).unwrap();

    write(
        &folder.join("Song.RPP"),
        &PROJECT.replace("TEMPO 148", "TEMPO 90"),
    );
    let cached = load(&folder, &apps(), false);
    assert_eq!(
        cached.metadata.files[0].details.start_tempo,
        Some(148.0)
    );

    let fresh = load(&folder, &apps(), true);
    assert_eq!(
        fresh.metadata.files[0].details.start_tempo,
        Some(90.0)
    );
    assert_eq!(status(&fresh, "mix"), Some(StatusId::NeedsReview));
}

#[test]
fn statuses() {
    let tmp = TempDir::new("statuses");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    give_steps(&folder);

    let p = set_step_status(&folder, &apps(), "setup", StatusId::Done).unwrap();
    assert_eq!(status(&p, "setup"), Some(StatusId::Done));
    let p = set_step_status(&folder, &apps(), "setup", NOT_STARTED).unwrap();
    assert_eq!(status(&p, "setup"), Some(NOT_STARTED)); // still listed
    let ids: Vec<&str> = p.metadata.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["setup", "record", "mix", "export"]); // the order is kept
    assert_eq!(
        set_step_status(&folder, &apps(), "nope", StatusId::Done).err().unwrap(),
        "This project has no step `nope`."
    );
}

#[test]
fn a_found_project_has_no_steps() {
    let tmp = TempDir::new("found-no-steps");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    let project = load(&folder, &apps(), false);
    assert!(project.metadata.steps.is_empty());
    assert!(set_step_status(&folder, &apps(), "mix", StatusId::Done).is_err());
}

#[test]
fn broken_project_json_is_left_alone() {
    let tmp = TempDir::new("broken");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    write(&folder.join("project.json"), "{ not json");

    assert_eq!(load(&folder, &apps(), true).problems.len(), 1);
    assert!(set_step_status(&folder, &apps(), "mix", StatusId::Done).is_err());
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
    let text = r#"{"format": 2, "projectFile": null,
        "steps": [{"id": "mix", "name": "Mix", "app": "reaper", "status": "nope"}]}"#;
    write(&folder.join("project.json"), text);

    let project = load(&folder, &apps(), true);
    assert!(project.problems[0].contains("unknown variant `nope`"));
    assert_eq!(
        fs::read_to_string(folder.join("project.json")).unwrap(),
        text
    );
}

#[test]
fn a_step_listed_twice_is_a_problem() {
    let tmp = TempDir::new("step-twice");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    let text = r#"{"format": 2, "projectFile": null, "steps": [
        {"id": "setup", "name": "Set up", "app": "reaper", "status": "done"},
        {"id": "mix", "name": "Mix", "app": "reaper", "status": "done"},
        {"id": "mix", "name": "Mix again", "app": "reaper", "status": "not-started"}]}"#;
    write(&folder.join("project.json"), text);

    let project = load(&folder, &apps(), true);
    assert!(project.problems[0].contains("step `mix` is listed twice"));
    // The rest is still shown, but nothing is saved until the user fixes the file
    assert_eq!(status(&project, "setup"), Some(StatusId::Done));
    assert!(set_step_status(&folder, &apps(), "mix", StatusId::Done).is_err());
    assert_eq!(
        fs::read_to_string(folder.join("project.json")).unwrap(),
        text
    );
}

#[test]
fn a_step_opens_only_its_own_file() {
    let tmp = TempDir::new("open");
    let folder = create(&tmp.0, "Song", &[], shipped_steps()).unwrap().folder;
    write(&folder.join("Song.RPP"), PROJECT);
    write(&tmp.0.join("Shared/Drums.RPP"), PROJECT);
    let shared = Path::new("../Shared/Drums.RPP");
    link_file(&folder, &apps(), &[&tmp.0], "mix", shared).unwrap();
    let before = fs::read_to_string(folder.join(METADATA_FILE)).unwrap();

    let apps = apps();
    let (file, app) = step_file(&folder, &apps, "mix").unwrap();
    assert_eq!(file, tmp.0.join("Shared/Drums.RPP"));
    assert_eq!(app.id, "reaper");

    // Never the other file in the folder instead
    let error = |step: &str| step_file(&folder, &apps, step).err().unwrap();
    assert_eq!(error("record"), "Record has no file linked to it.");
    fs::remove_file(tmp.0.join("Shared/Drums.RPP")).unwrap();
    assert!(error("mix").starts_with("File not found"));
    // Opening writes nothing
    assert_eq!(fs::read_to_string(folder.join(METADATA_FILE)).unwrap(), before);
}

#[test]
fn opens_only_in_an_app_that_opens_the_file() {
    let tmp = TempDir::new("open-app");
    let folder = create(&tmp.0, "Song", &[], shipped_steps()).unwrap().folder;
    write(&folder.join("Song.als"), "");
    save(&folder, |metadata| {
        metadata.steps[0].file = Some("Song.als".to_string()); // e.g. edited by hand
        Ok(())
    })
    .unwrap();
    assert_eq!(
        step_file(&folder, &apps(), "setup").err().unwrap(),
        "Song.als is not a Reaper project file."
    );
}

#[test]
fn failed_read_leaves_project_json_alone() {
    let tmp = TempDir::new("failed-read");
    let folder = linked_project(&tmp, &[]);
    fs::remove_file(folder.join("Song.RPP")).unwrap();
    let before = fs::read_to_string(folder.join("project.json")).unwrap();

    let project = load(&folder, &apps(), true);
    assert_eq!(project.problems.len(), 1);
    // The details read before are kept, and project.json is untouched
    assert_eq!(project.metadata.files.len(), 1);
    assert_eq!(
        fs::read_to_string(folder.join("project.json")).unwrap(),
        before
    );
}

#[test]
fn locked_project_is_not_saved() {
    let tmp = TempDir::new("locked");
    let folder = linked_project(&tmp, &[]);
    set_step_status(&folder, &apps(), "mix", StatusId::Done).unwrap();
    let before = std::fs::read_to_string(folder.join(METADATA_FILE)).unwrap();

    let lock = ProjectLock::try_acquire(&folder).unwrap(); // another save is under way
    assert!(set_step_status(&folder, &apps(), "mix", StatusId::InProgress).is_err());
    assert!(load(&folder, &apps(), true).problems.is_empty()); // nothing new to save
    write(
        &folder.join("Song.RPP"),
        &PROJECT.replace("TEMPO 148", "TEMPO 90"),
    );
    let refreshed = load(&folder, &apps(), true);
    assert_eq!(refreshed.problems.len(), 1);
    assert_eq!(
        std::fs::read_to_string(folder.join(METADATA_FILE)).unwrap(),
        before
    );

    drop(lock);
    assert!(set_step_status(&folder, &apps(), "mix", StatusId::InProgress).is_ok());
    assert!(!folder.join(project_lock::LOCK_FILE).exists()); // the save cleaned up
}

#[test]
fn hidden_files_are_not_project_files() {
    let tmp = TempDir::new("hidden-files");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    write(&folder.join("._Song.RPP"), "junk");
    assert_eq!(project_files(&folder, &apps()).unwrap(), ["Song.RPP"]);

    let only_hidden = tmp.0.join("X");
    write(&only_hidden.join("._X.rpp"), "junk");
    assert!(!is_project_folder(&only_hidden, &apps()));
}

#[test]
fn create_makes_a_folder_with_only_project_json() {
    let tmp = TempDir::new("create");
    let types = [ProjectType::Video, ProjectType::Audio, ProjectType::Video];
    let project = create(&tmp.0, "New Song", &types, vec![]).unwrap();

    let folder = tmp.0.join("New Song");
    assert_eq!(project.folder, folder);
    assert_eq!(project.name, "New Song");
    assert!(project.problems.is_empty());
    assert_eq!(
        project.metadata.project_types,
        [ProjectType::Audio, ProjectType::Video] // in order, each once
    );
    assert!(project.metadata.steps.is_empty()); // made without steps
    let files: Vec<_> = fs::read_dir(&folder).unwrap().flatten().collect();
    assert_eq!(files.len(), 1); // project.json, and no lock left behind
    assert!(folder.join(METADATA_FILE).is_file());
}

#[test]
fn create_copies_the_steps() {
    let tmp = TempDir::new("create-steps");
    let mut steps = shipped_steps();
    steps.reverse(); // the order given is kept
    steps[0].app = None;
    create(&tmp.0, "Song", &[ProjectType::Audio], steps).unwrap();

    let project = load(&tmp.0.join("Song"), &apps(), false); // as saved
    let steps = &project.metadata.steps;
    let ids: Vec<&str> = steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["export", "mix", "record", "setup"]);
    assert_eq!(steps[1].name, "Mix");
    assert_eq!(steps[1].app.as_deref(), Some("reaper"));
    assert_eq!(steps[0].app, None);
    assert!(steps.iter().all(|s| s.status == NOT_STARTED));
}

#[test]
fn create_never_changes_a_folder_that_exists() {
    let tmp = TempDir::new("create-exists");
    write(&tmp.0.join("Song").join("notes.txt"), "mine");
    let error = create(&tmp.0, "Song", &[ProjectType::Audio], vec![]).err().unwrap();
    assert!(error.ends_with("already exists."), "{error}");
    assert!(!tmp.0.join("Song").join(METADATA_FILE).exists());
}

#[test]
fn create_refuses_bad_input() {
    let tmp = TempDir::new("create-bad");
    assert!(create(&tmp.0, "a:b", &[ProjectType::Audio], vec![]).is_err());
    assert!(create(&tmp.0, ".Song", &[ProjectType::Audio], vec![]).is_err()); // the scan would hide it
    assert!(create(&tmp.0.join("missing"), "Song", &[ProjectType::Audio], vec![]).is_err());
    assert_eq!(fs::read_dir(&tmp.0).unwrap().count(), 0); // nothing was made
}

#[test]
fn only_linked_files_are_read() {
    let tmp = TempDir::new("only-linked");
    let folder = create(&tmp.0, "Song", &[ProjectType::Audio], shipped_steps()).unwrap().folder;
    write(&folder.join("Song.RPP"), PROJECT); // the only one, but nobody linked it
    let project = refresh(&folder, &apps()).unwrap();
    assert!(project.problems.is_empty() && project.metadata.files.is_empty());
    assert!(project.metadata.settings.audio.is_none());
    let project = set_step_status(&folder, &apps(), "mix", StatusId::Done).unwrap();
    assert!(project.problems.is_empty() && project.metadata.files.is_empty());
}

/// The files in a project's project.json, as the links have them.
fn file_names(project: &Project) -> Vec<&str> {
    project.metadata.files.iter().map(|f| f.file.as_str()).collect()
}

#[test]
fn files_follow_the_links() {
    let tmp = TempDir::new("files-follow");
    let folder = linked_project(&tmp, &[]);
    let drums = tmp.0.join("Shared/Drums.RPP");
    write(&drums, &PROJECT.replace("TEMPO 148", "TEMPO 90"));
    let link = |step: &str, file: &Path| link_file(&folder, &apps(), &[&tmp.0], step, file).unwrap();

    // In the order of the steps (setup, record, mix, export), a shared file once
    link("record", &drums);
    let project = link("export", Path::new("Song.RPP"));
    assert_eq!(file_names(&project), ["../Shared/Drums.RPP", "Song.RPP"]);
    assert_eq!(project.metadata.files[0].details.start_tempo, Some(90.0));
    assert_eq!(project.metadata.files[1].details.start_tempo, Some(148.0));
    assert_eq!(project.metadata.files[0].app, "reaper");

    // A file goes when its last link does
    let project = unlink_file(&folder, &apps(), "mix").unwrap();
    assert_eq!(file_names(&project), ["../Shared/Drums.RPP", "Song.RPP"]);
    unlink_file(&folder, &apps(), "export").unwrap();
    assert_eq!(file_names(&load(&folder, &apps(), false)), ["../Shared/Drums.RPP"]);
    remove_step(&folder, &apps(), "record").unwrap();
    assert!(load(&folder, &apps(), false).metadata.files.is_empty());
}

#[test]
fn one_missing_file_doesnt_stop_the_others() {
    let tmp = TempDir::new("one-missing");
    let folder = linked_project(&tmp, &[]);
    let other = folder.join("Other.RPP");
    write(&other, PROJECT);
    link_file(&folder, &apps(), &[&tmp.0], "record", &other).unwrap();
    fs::remove_file(&other).unwrap();
    write(&folder.join("Song.RPP"), &PROJECT.replace("TEMPO 148", "TEMPO 90"));

    let project = refresh(&folder, &apps()).unwrap();
    assert_eq!(project.missing_files, ["Other.RPP"]);
    assert_eq!(project.problems, [format!("File not found: {}", other.display())]);
    assert_eq!(project.metadata.files[0].details.start_tempo, Some(148.0)); // as read before
    assert_eq!(project.metadata.files[1].details.start_tempo, Some(90.0));
}

#[test]
fn an_older_project_json_still_loads() {
    let tmp = TempDir::new("older-json");
    let folder = tmp.0.join("Song");
    let text = r#"{"format": 2, "projectTypes": ["audio"],
        "settings": {"audio": {"tempo": 72, "timeSignature": "6/8"}},
        "projectFile": {"app": "reaper", "file": "Song.RPP", "modified": 1, "tracks": []},
        "steps": [{"id": "mix", "name": "Mix", "app": "reaper", "status": "done"}]}"#;
    write(&folder.join(METADATA_FILE), text); // from before steps had files
    let project = refresh(&folder, &apps()).unwrap();
    assert!(project.problems.is_empty() && project.metadata.files.is_empty());
    assert_eq!(project.metadata.settings.audio, audio(72.0, "6/8"));
    assert_eq!(status(&project, "mix"), Some(StatusId::Done));
}

/// A project's step ids, in order.
fn step_ids(project: &Project) -> Vec<&str> {
    project.metadata.steps.iter().map(|s| s.id.as_str()).collect()
}

/// A step from the settings, for add_step.
fn step(id: &str, name: &str) -> Step {
    Step {
        id: id.to_string(),
        name: name.to_string(),
        app: None,
    }
}

#[test]
fn add_step_puts_it_at_the_end() {
    let tmp = TempDir::new("add-step");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    load(&folder, &apps(), false); // a found project, with no steps

    add_step(&folder, &apps(), step("mix", "Mix")).unwrap();
    set_step_status(&folder, &apps(), "mix", StatusId::Done).unwrap();
    add_step(&folder, &apps(), step("film", "Film")).unwrap();
    let project = load(&folder, &apps(), false); // as saved
    assert_eq!(step_ids(&project), ["mix", "film"]);
    assert_eq!(project.metadata.steps[1].name, "Film");
    assert_eq!(status(&project, "film"), Some(NOT_STARTED));
    assert_eq!(status(&project, "mix"), Some(StatusId::Done)); // untouched

    assert_eq!(
        add_step(&folder, &apps(), step("mix", "Mix")).err().unwrap(),
        "This project already has the step Mix."
    );
    assert_eq!(status(&load(&folder, &apps(), false), "mix"), Some(StatusId::Done));
}

#[test]
fn remove_step_leaves_the_others() {
    let tmp = TempDir::new("remove-step");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    give_steps(&folder);
    set_step_status(&folder, &apps(), "mix", StatusId::Done).unwrap();

    remove_step(&folder, &apps(), "record").unwrap();
    let project = load(&folder, &apps(), false);
    assert_eq!(step_ids(&project), ["setup", "mix", "export"]);
    assert_eq!(status(&project, "mix"), Some(StatusId::Done));
    assert_eq!(
        remove_step(&folder, &apps(), "record").err().unwrap(),
        "This project has no step `record`."
    );
}

#[test]
fn move_step_shifts_the_others() {
    let tmp = TempDir::new("move-step");
    let folder = tmp.0.join("Song");
    write(&folder.join("Song.RPP"), PROJECT);
    give_steps(&folder); // setup, record, mix, export
    set_step_status(&folder, &apps(), "setup", StatusId::Done).unwrap();

    let project = move_step(&folder, &apps(), "setup", 2).unwrap(); // down
    assert_eq!(step_ids(&project), ["record", "mix", "setup", "export"]);
    let project = move_step(&folder, &apps(), "export", 0).unwrap(); // up
    assert_eq!(step_ids(&project), ["export", "record", "mix", "setup"]);
    move_step(&folder, &apps(), "record", 99).unwrap(); // past the end
    let project = load(&folder, &apps(), false);
    assert_eq!(step_ids(&project), ["export", "mix", "setup", "record"]);
    assert_eq!(status(&project, "setup"), Some(StatusId::Done)); // moves with its step
    assert!(move_step(&folder, &apps(), "nope", 0).is_err());
}

#[test]
fn steps_of_a_locked_or_broken_project_are_not_changed() {
    let tmp = TempDir::new("steps-locked");
    let folder = tmp.0.join("Song");
    let file = folder.join(METADATA_FILE);
    write(&folder.join("Song.RPP"), PROJECT);
    give_steps(&folder);
    let refuses = || {
        let before = fs::read_to_string(&file).unwrap();
        assert!(add_step(&folder, &apps(), step("film", "Film")).is_err());
        assert!(remove_step(&folder, &apps(), "mix").is_err());
        assert!(move_step(&folder, &apps(), "mix", 0).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
    };

    let lock = ProjectLock::try_acquire(&folder).unwrap(); // another save is under way
    refuses();
    drop(lock);
    write(&file, "{ not json");
    refuses();
}

/// Only Windows can stop others reading a file that's open.
#[cfg(windows)]
#[test]
fn changing_steps_keeps_the_warning_about_an_unreadable_file() {
    use std::os::windows::fs::OpenOptionsExt;

    let tmp = TempDir::new("steps-unreadable");
    let folder = linked_project(&tmp, &[]);
    let file = folder.join("Song.RPP");
    // Held open, sharing nothing, as another program might
    let held = fs::OpenOptions::new().read(true).share_mode(0).open(&file).unwrap();
    let warns = |project: Project| {
        assert_eq!(project.problems.len(), 1);
        assert!(project.problems[0].starts_with("Couldn't read "));
    };

    warns(load(&folder, &apps(), true));
    warns(add_step(&folder, &apps(), step("film", "Film")).unwrap());
    warns(move_step(&folder, &apps(), "film", 0).unwrap());
    warns(set_step_status(&folder, &apps(), "mix", StatusId::Done).unwrap());
    warns(remove_step(&folder, &apps(), "film").unwrap());

    drop(held); // readable again: the next change reads it, and the warning goes
    let project = move_step(&folder, &apps(), "mix", 0).unwrap();
    assert!(project.problems.is_empty());
    assert_eq!(project.metadata.files.len(), 1);
    assert_eq!(status(&project, "mix"), Some(StatusId::Done)); // the steps were saved
}

#[test]
fn changing_steps_keeps_the_warning_about_a_file_read_before() {
    let tmp = TempDir::new("steps-file-gone");
    let folder = linked_project(&tmp, &[]);
    let file = folder.join("Song.RPP");
    fs::remove_file(&file).unwrap();

    let warning = load(&folder, &apps(), true).problems; // a refresh that fails
    assert_eq!(warning.len(), 1);
    let project = add_step(&folder, &apps(), step("film", "Film")).unwrap();
    assert_eq!(project.problems, warning);
    assert_eq!(project.metadata.files.len(), 1); // the details read before are kept
    let project = set_step_status(&folder, &apps(), "mix", StatusId::Done).unwrap();
    assert_eq!(project.problems, warning);

    write(&file, PROJECT); // back again
    let project = remove_step(&folder, &apps(), "film").unwrap();
    assert!(project.problems.is_empty());
}

#[test]
fn a_refresh_writes_only_when_something_changed() {
    let tmp = TempDir::new("refresh-unchanged");
    let folder = linked_project(&tmp, &[]);
    let file = folder.join(METADATA_FILE);
    let metadata = load(&folder, &apps(), false).metadata;
    // The same contents, laid out as the app never does: a write would change the text
    let text = serde_json::to_string(&metadata).unwrap();
    write(&file, &text);

    let project = refresh(&folder, &apps()).unwrap();
    assert!(project.problems.is_empty());
    assert_eq!(fs::read_to_string(&file).unwrap(), text);

    write(
        &folder.join("Song.RPP"),
        &PROJECT.replace("TEMPO 148", "TEMPO 90"),
    );
    refresh(&folder, &apps()).unwrap();
    assert_ne!(fs::read_to_string(&file).unwrap(), text);
}

#[test]
fn refreshing_a_missing_folder_fails() {
    let tmp = TempDir::new("refresh-gone");
    let error = refresh(&tmp.0.join("Song"), &apps()).err().unwrap();
    assert!(error.starts_with("Project folder not found"), "{error}");
}

#[test]
fn rebuilding_keeps_the_links_but_not_the_details_of_a_missing_file() {
    let tmp = TempDir::new("rebuild");
    let folder = linked_project(&tmp, &[ProjectType::Video]);
    let file = folder.join("Song.RPP");
    write(&folder.join("Other.RPP"), PROJECT);
    link_file(&folder, &apps(), &[&tmp.0], "record", Path::new("Other.RPP")).unwrap();
    set_step_status(&folder, &apps(), "mix", StatusId::Done).unwrap();

    fs::remove_file(&file).unwrap();
    let project = move_step(&folder, &apps(), "mix", 0).unwrap();
    assert_eq!(project.missing_files, ["Song.RPP"]);
    assert_eq!(file_names(&project), ["Song.RPP", "Other.RPP"]);

    let project = rebuild_metadata(&folder, &apps(), &[], false, &[]).unwrap();
    assert_eq!(project.missing_files, ["Song.RPP"]); // still linked, so still missing
    let project = load(&folder, &apps(), false); // as saved
    assert_eq!(file_names(&project), ["Other.RPP"]);
    assert_eq!(linked(&project, "mix"), Some("Song.RPP"));
    assert_eq!(project.metadata.project_types, [ProjectType::Video]);
    assert_eq!(step_ids(&project), ["mix", "setup", "record", "export"]);
    assert_eq!(status(&project, "mix"), Some(StatusId::Done));

    write(&file, PROJECT); // back again
    let project = refresh(&folder, &apps()).unwrap();
    assert!(project.problems.is_empty() && project.missing_files.is_empty());
    assert_eq!(file_names(&project), ["Song.RPP", "Other.RPP"]);

    // Left out with its step
    fs::remove_file(&file).unwrap();
    let project = rebuild_metadata(&folder, &apps(), &[], false, &["mix".to_string()]).unwrap();
    assert!(project.problems.is_empty() && project.missing_files.is_empty());
}

#[test]
fn rebuilding_works_when_a_files_app_isnt_set_up() {
    let tmp = TempDir::new("rebuild-app");
    let folder = linked_project(&tmp, &[]);
    // As synced from a computer with an app this one doesn't have
    save(&folder, |metadata| {
        metadata.steps[2].app = Some("gone".to_string()); // mix
        Ok(())
    })
    .unwrap();

    let project = rebuild_metadata(&folder, &apps(), &[], false, &[]).unwrap();
    assert_eq!(linked(&project, "mix"), Some("Song.RPP"));
    assert_eq!(project.problems, ["The app `gone` isn't set up in Settings."]);
    assert!(project.missing_files.is_empty());
    assert_eq!(file_names(&project), ["Song.RPP"]); // what the other computer read is kept

    // Another step's app can read the same file
    let file = Path::new("Song.RPP");
    let project = link_file(&folder, &apps(), &[&tmp.0], "export", file).unwrap();
    assert!(project.problems.is_empty());
    let project = rebuild_metadata(&folder, &apps(), &[], false, &[]).unwrap();
    assert!(project.problems.is_empty());
}

#[test]
fn a_project_file_in_a_drives_root_doesnt_make_it_a_project() {
    let tmp = TempDir::new("root");
    write(&tmp.0.join("Stray.RPP"), PROJECT);
    fs::create_dir(tmp.0.join("Songs")).unwrap();
    // Like a drive's root, a path that ends in ".." has no folder name
    let root = tmp.0.join("Songs").join("..");
    assert!(root.file_name().is_none());
    assert!(!is_project_folder(&root, &apps()));
    assert!(is_project_folder(&tmp.0, &apps()));
}

#[test]
fn a_broken_project_json_is_not_rebuilt() {
    let tmp = TempDir::new("rebuild-broken");
    let folder = tmp.0.join("Song");
    write(&folder.join(METADATA_FILE), "{ not json"); // its steps couldn't be kept
    assert!(rebuild_metadata(&folder, &apps(), &[], false, &[]).is_err());
    assert_eq!(
        fs::read_to_string(folder.join(METADATA_FILE)).unwrap(),
        "{ not json"
    );
}

#[test]
fn rebuilding_leaves_out_what_the_user_says() {
    let tmp = TempDir::new("rebuild-leave-out");
    let types = [ProjectType::Audio, ProjectType::Video];
    create(&tmp.0, "Song", &types, shipped_steps()).unwrap();
    let folder = tmp.0.join("Song");
    set_step_status(&folder, &apps(), "mix", StatusId::Done).unwrap();

    // "gone" was removed since the user chose: nothing to leave out
    let leave_out = ["record".to_string(), "gone".to_string()];
    rebuild_metadata(&folder, &apps(), &[ProjectType::Video], false, &leave_out).unwrap();
    let project = load(&folder, &apps(), false); // as saved
    assert_eq!(project.metadata.project_types, [ProjectType::Audio]);
    assert_eq!(step_ids(&project), ["setup", "mix", "export"]);
    assert_eq!(status(&project, "mix"), Some(StatusId::Done));

    let all = ["setup", "mix", "export"].map(String::from);
    let project = rebuild_metadata(&folder, &apps(), &[], false, &all).unwrap();
    assert!(project.metadata.steps.is_empty());

    // Leaving out every type is allowed
    let project = rebuild_metadata(&folder, &apps(), &types, false, &[]).unwrap();
    assert!(project.metadata.project_types.is_empty());
}

#[test]
fn a_long_tempo_is_not_written_again() {
    let tmp = TempDir::new("long-tempo");
    let folder = linked_project(&tmp, &[]);
    let file = folder.join(METADATA_FILE);
    write(
        &folder.join("Song.RPP"),
        &PROJECT.replace("TEMPO 148", "TEMPO 199.97101869294306"),
    );
    let metadata = refresh(&folder, &apps()).unwrap().metadata;
    // The same contents, laid out as the app never does: a write would change the text
    let text = serde_json::to_string(&metadata).unwrap();
    write(&file, &text);

    // Read back from JSON, the tempo must be exactly the one in the project file
    refresh(&folder, &apps()).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
}

#[test]
fn a_missing_project_json_is_not_replaced_by_an_empty_one() {
    let tmp = TempDir::new("json-missing");
    let folder = tmp.0.join("Song");
    let file = folder.join(METADATA_FILE);
    write(&folder.join("Song.RPP"), PROJECT);
    load(&folder, &apps(), false);
    give_steps(&folder);
    let before = fs::read_to_string(&file).unwrap();
    fs::remove_file(&file).unwrap(); // e.g. while it's synced

    let results = [
        refresh(&folder, &apps()),
        set_step_status(&folder, &apps(), "mix", StatusId::Done),
        add_step(&folder, &apps(), step("film", "Film")),
        remove_step(&folder, &apps(), "mix"),
        move_step(&folder, &apps(), "mix", 0),
        rebuild_metadata(&folder, &apps(), &[], false, &[]),
    ];
    for result in results {
        let error = result.err().unwrap();
        assert!(error.starts_with("project.json is missing"), "{error}");
    }
    assert!(!file.exists());

    write(&file, &before); // back again, with its steps
    let project = refresh(&folder, &apps()).unwrap();
    assert_eq!(step_ids(&project), ["setup", "record", "mix", "export"]);

    // Gone for good: reading the list makes a new one
    fs::remove_file(&file).unwrap();
    assert!(load(&folder, &apps(), true).metadata.steps.is_empty());
    assert!(file.exists());
}

#[test]
fn a_project_can_be_made_without_a_type() {
    let tmp = TempDir::new("no-type");
    create(&tmp.0, "Song", &[], shipped_steps()).unwrap();
    let project = load(&tmp.0.join("Song"), &apps(), false); // as saved
    assert!(project.problems.is_empty() && project.metadata.project_types.is_empty());
    assert_eq!(step_ids(&project), ["setup", "record", "mix", "export"]);
}

fn audio(tempo: f64, time_signature: &str) -> Option<AudioSettings> {
    Some(AudioSettings {
        tempo: Some(tempo),
        time_signature: Some(time_signature.to_string()),
    })
}

#[test]
fn audio_settings_are_copied_once_from_a_linked_file() {
    let tmp = TempDir::new("audio-once");
    let folder = linked_project(&tmp, &[ProjectType::Audio]);
    let project_file = folder.join("Song.RPP");
    // An older project.json: details already read, but no settings
    let mut metadata = load(&folder, &apps(), false).metadata;
    metadata.settings = ProjectSettings::default();
    let mut json = serde_json::to_value(&metadata).unwrap();
    json.as_object_mut().unwrap().remove("settings");
    write(&folder.join(METADATA_FILE), &json.to_string());

    // The file hasn't changed, but the settings are filled in and saved
    refresh(&folder, &apps()).unwrap();
    let project = load(&folder, &apps(), false);
    assert_eq!(project.metadata.settings.audio, audio(148.0, "6/4"));

    // The file's tempo changes: the project's doesn't
    write(&project_file, &PROJECT.replace("TEMPO 148 6 4", "TEMPO 90 3 4"));
    let project = refresh(&folder, &apps()).unwrap();
    assert_eq!(project.metadata.settings.audio, audio(148.0, "6/4"));
    let details = &project.metadata.files[0].details;
    assert_eq!(details.start_tempo, Some(90.0));

    // Emptied by the user: not filled in again
    save(&folder, |metadata| {
        metadata.settings.audio = Some(AudioSettings { tempo: None, time_signature: None });
        Ok(())
    })
    .unwrap();
    let project = refresh(&folder, &apps()).unwrap();
    assert_eq!(project.metadata.settings.audio.unwrap().tempo, None);
}

#[test]
fn audio_settings_come_from_the_first_file_linked() {
    let tmp = TempDir::new("audio-later");
    let project = create(&tmp.0, "Song", &[ProjectType::Audio], shipped_steps()).unwrap();
    assert!(project.metadata.settings.audio.is_none());
    let folder = project.folder;
    write(&folder.join("Song.RPP"), PROJECT);
    write(&folder.join("B.RPP"), &PROJECT.replace("TEMPO 148 6 4", "TEMPO 90 3 4"));
    let link = |step: &str, file: &str| {
        link_file(&folder, &apps(), &[&tmp.0], step, Path::new(file)).unwrap()
    };
    assert_eq!(link("mix", "Song.RPP").metadata.settings.audio, audio(148.0, "6/4"));
    // Another one, even for an earlier step, changes nothing; nor does unlinking them
    assert_eq!(link("setup", "B.RPP").metadata.settings.audio, audio(148.0, "6/4"));
    unlink_file(&folder, &apps(), "mix").unwrap();
    let project = unlink_file(&folder, &apps(), "setup").unwrap();
    assert_eq!(project.metadata.settings.audio, audio(148.0, "6/4"));
}

#[test]
fn rebuilding_keeps_the_audio_settings_unless_left_out() {
    let tmp = TempDir::new("audio-rebuild");
    let folder = linked_project(&tmp, &[ProjectType::Audio]);
    let project_file = folder.join("Song.RPP");

    // Kept over the file's own, which are other ones now
    write(&project_file, &PROJECT.replace("TEMPO 148 6 4", "TEMPO 90 3 4"));
    let project = rebuild_metadata(&folder, &apps(), &[], false, &[]).unwrap();
    assert_eq!(project.metadata.settings.audio, audio(148.0, "6/4"));
    // Left out: copied from the file again
    let project = rebuild_metadata(&folder, &apps(), &[], true, &[]).unwrap();
    assert_eq!(project.metadata.settings.audio, audio(90.0, "3/4"));

    // Kept when the file is gone, unless left out
    fs::remove_file(&project_file).unwrap();
    let project = rebuild_metadata(&folder, &apps(), &[], false, &[]).unwrap();
    assert_eq!(project.metadata.settings.audio, audio(90.0, "3/4"));
    let project = rebuild_metadata(&folder, &apps(), &[], true, &[]).unwrap();
    assert!(project.metadata.settings.audio.is_none());
}

#[test]
fn project_types_are_set_one_at_a_time() {
    let tmp = TempDir::new("set-type");
    let folder = create(&tmp.0, "Song", &[], vec![]).unwrap().folder;
    for project_type in [ProjectType::Other, ProjectType::Audio, ProjectType::Audio] {
        set_project_type(&folder, &apps(), project_type, true).unwrap();
    }
    let types = load(&folder, &apps(), false).metadata.project_types;
    assert_eq!(types, [ProjectType::Audio, ProjectType::Other]); // in order, each once

    set_project_type(&folder, &apps(), ProjectType::Audio, false).unwrap();
    let project = set_project_type(&folder, &apps(), ProjectType::Other, false).unwrap();
    assert!(project.metadata.project_types.is_empty());
}

#[test]
fn tempo_and_time_signature_are_set_from_text() {
    let tmp = TempDir::new("set-audio");
    let folder = create(&tmp.0, "Song", &[ProjectType::Audio], shipped_steps()).unwrap().folder;
    set_tempo(&folder, &apps(), " 72.5 ").unwrap();
    set_time_signature(&folder, &apps(), "6 / 8").unwrap();
    let project = load(&folder, &apps(), false);
    assert_eq!(project.metadata.settings.audio, audio(72.5, "6/8"));

    // Refused, and nothing changes
    for tempo in ["19.9", "901", "fast", "NaN", "72,5"] {
        assert!(set_tempo(&folder, &apps(), tempo).is_err(), "{tempo}");
    }
    for time_signature in ["6", "6/", "0/4", "4/0", "-3/4", "3/4/5", "a/b"] {
        let result = set_time_signature(&folder, &apps(), time_signature);
        assert!(result.is_err(), "{time_signature}");
    }
    let project = load(&folder, &apps(), false);
    assert_eq!(project.metadata.settings.audio, audio(72.5, "6/8"));

    // Empty clears one, and a file linked later doesn't fill it in
    set_tempo(&folder, &apps(), "").unwrap();
    write(&folder.join("Song.RPP"), PROJECT);
    let project = link_file(&folder, &apps(), &[&tmp.0], "mix", Path::new("Song.RPP")).unwrap();
    let settings = project.metadata.settings.audio.unwrap();
    assert_eq!(settings.tempo, None);
    assert_eq!(settings.time_signature.as_deref(), Some("6/8"));
}

#[test]
fn audio_settings_come_and_go_with_the_audio_type() {
    let tmp = TempDir::new("audio-type");
    let folder = linked_project(&tmp, &[]);
    // No audio type, so no settings
    let project = load(&folder, &apps(), false);
    assert!(project.metadata.settings.audio.is_none());
    assert!(set_tempo(&folder, &apps(), "72").is_err());

    // Made an audio project: the file's settings are copied
    let project = set_project_type(&folder, &apps(), ProjectType::Audio, true).unwrap();
    assert_eq!(project.metadata.settings.audio, audio(148.0, "6/4"));
    set_tempo(&folder, &apps(), "72").unwrap();

    // Another type changes nothing; losing the audio type deletes them, for good
    let project = set_project_type(&folder, &apps(), ProjectType::Video, true).unwrap();
    assert_eq!(project.metadata.settings.audio, audio(72.0, "6/4"));
    set_project_type(&folder, &apps(), ProjectType::Audio, false).unwrap();
    refresh(&folder, &apps()).unwrap();
    let project = load(&folder, &apps(), false);
    assert!(project.metadata.settings.audio.is_none());
    let project = set_project_type(&folder, &apps(), ProjectType::Audio, true).unwrap();
    assert_eq!(project.metadata.settings.audio, audio(148.0, "6/4")); // the file's again

    // A rebuild that leaves out the type leaves out its settings
    let types = [ProjectType::Audio];
    let project = rebuild_metadata(&folder, &apps(), &types, false, &[]).unwrap();
    assert!(project.metadata.settings.audio.is_none());
}

fn linked<'a>(project: &'a Project, step: &str) -> Option<&'a str> {
    let step = project.metadata.steps.iter().find(|s| s.id == step).unwrap();
    step.file.as_deref()
}

#[test]
fn a_file_is_linked_to_one_step() {
    let tmp = TempDir::new("link");
    let folder = create(&tmp.0, "Song", &[], shipped_steps()).unwrap().folder;
    write(&folder.join("Song.RPP"), PROJECT);
    write(&tmp.0.join("Shared/Drums.RPP"), PROJECT);
    let link = |step: &str, file: &Path| link_file(&folder, &apps(), &[&tmp.0], step, file);

    link("mix", Path::new("Song.RPP")).unwrap(); // relative, or a full path
    link("record", &tmp.0.join("Shared/Drums.RPP")).unwrap();
    let project = load(&folder, &apps(), false); // as saved
    assert_eq!(linked(&project, "mix"), Some("Song.RPP"));
    assert_eq!(linked(&project, "record"), Some("../Shared/Drums.RPP"));
    assert_eq!(linked(&project, "export"), None);
    assert!(folder.join("../Shared/Drums.RPP").is_file()); // the link leads to the file

    // Another file replaces the link; unlinking leaves the file and the other steps alone
    link("record", Path::new("Song.RPP")).unwrap();
    let project = unlink_file(&folder, &apps(), "mix").unwrap();
    assert_eq!(linked(&project, "mix"), None);
    assert_eq!(linked(&project, "record"), Some("Song.RPP"));
    assert!(folder.join("Song.RPP").is_file());
}

#[test]
fn a_file_that_cant_be_linked_is_refused() {
    let tmp = TempDir::new("link-refused");
    let mut steps = shipped_steps();
    steps.push(Step { app: None, ..step("film", "Film") });
    steps.push(Step { app: Some("gone".to_string()), ..step("cut", "Cut") });
    let folder = create(&tmp.0, "Song", &[], steps).unwrap().folder;
    write(&folder.join("Song.RPP"), PROJECT);
    write(&folder.join("Song.wav"), "");
    let before = fs::read_to_string(folder.join(METADATA_FILE)).unwrap();

    let error = |step: &str, file: &str| {
        let result = link_file(&folder, &apps(), &[&tmp.0], step, Path::new(file));
        result.err().unwrap()
    };
    assert!(error("mix", "Gone.RPP").starts_with("File not found"));
    assert_eq!(error("mix", "Song.wav"), "Song.wav is not a Reaper project file.");
    assert_eq!(error("film", "Song.RPP"), "Film has no app to open a file in.");
    assert_eq!(error("cut", "Song.RPP"), "The app `gone` isn't set up in Settings.");
    assert_eq!(error("nope", "Song.RPP"), "This project has no step `nope`.");
    assert_eq!(fs::read_to_string(folder.join(METADATA_FILE)).unwrap(), before);
}

#[test]
fn a_link_stays_when_its_file_is_missing() {
    let tmp = TempDir::new("link-missing");
    let folder = linked_project(&tmp, &[]);
    fs::remove_file(folder.join("Song.RPP")).unwrap();

    for project in [
        refresh(&folder, &apps()),
        set_step_status(&folder, &apps(), "mix", StatusId::Done),
        move_step(&folder, &apps(), "mix", 0),
        rebuild_metadata(&folder, &apps(), &[], false, &[]),
    ] {
        assert_eq!(linked(&project.unwrap(), "mix"), Some("Song.RPP"));
    }
}

#[test]
fn project_files_are_those_the_app_opens() {
    let tmp = TempDir::new("project-files");
    for file in ["b.rpp", "a.RPP", "Song.als", "Song.wav", ".c.RPP", "Backups/d.RPP"] {
        write(&tmp.0.join(file), "");
    }
    assert_eq!(project_files(&tmp.0, &apps()).unwrap(), ["a.RPP", "b.rpp"]);
    let ableton = ExternalApp::new("ableton", "Ableton", ProjectType::Audio, &["als"]);
    assert_eq!(project_files(&tmp.0, &[ableton]).unwrap(), ["Song.als"]);
    assert!(project_files(&tmp.0.join("gone"), &apps()).is_err());
}
