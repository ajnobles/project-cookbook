//! Tests for project_list.rs. Included from there as its `tests` module, so they can use
//! its private items too.

use super::*;
use crate::support::{PROJECT, TempDir, apps, write};

fn folder(path: &Path, include_subfolders: bool) -> Vec<ProjectsFolder> {
    vec![ProjectsFolder::new(path, include_subfolders)]
}

fn names(list: &ProjectList) -> Vec<&str> {
    list.projects.iter().map(|p| p.name.as_str()).collect()
}

#[test]
fn finds_projects_and_makes_project_json() {
    let tmp = TempDir::new("finds");
    let root = &tmp.0;
    write(&root.join("Song A/Song A.RPP"), PROJECT);
    write(&root.join("Song A/Song A.rpp-bak"), "");
    write(&root.join("Sorting/Nested/Nested.rpp"), PROJECT);
    write(&root.join("Two/other.rpp"), PROJECT);
    write(&root.join("Two/two.RPP"), PROJECT);
    // Inside a project: never listed, even with subfolders included
    write(&root.join("Two/Backups/two-old.rpp"), PROJECT);
    fs::create_dir_all(root.join("Empty")).unwrap();
    fs::create_dir_all(root.join(".hidden/x.rpp")).unwrap();

    let list = list(&folder(root, false), &apps(), false);
    assert_eq!(names(&list), ["Song A", "Two"]);
    assert!(list.problems.is_empty());
    let project = &list.projects[0];
    assert!(project.problems.is_empty());
    let file = project.metadata.project_file.as_ref().unwrap();
    assert_eq!(file.file, "Song A.RPP");
    assert_eq!(file.details.start_tempo, Some(148.0));
    assert!(root.join("Song A/project.json").is_file());
    assert!(!root.join("Empty/project.json").exists());
    // The project file named like its folder wins
    assert_eq!(
        list.projects[1]
            .metadata
            .project_file
            .as_ref()
            .unwrap()
            .file,
        "two.RPP"
    );

    let all = super::list(&folder(root, true), &apps(), false);
    assert_eq!(names(&all), ["Nested", "Song A", "Two"]);
}

#[test]
fn a_project_folder_as_projects_folder_is_a_problem() {
    let tmp = TempDir::new("project-as-folder");
    let song = tmp.0.join("Song");
    write(&song.join("Song.RPP"), PROJECT);
    write(&song.join("Inside/Inside.RPP"), PROJECT); // never looked at
    let list = list(&folder(&song, true), &apps(), false);
    assert!(list.projects.is_empty());
    assert_eq!(list.problems.len(), 1);
    assert!(list.problems[0].contains("is a project folder, not a folder of projects"));
}

#[cfg(windows)]
#[test]
fn the_same_projects_folder_in_another_case_lists_each_project_once() {
    let tmp = TempDir::new("case");
    write(&tmp.0.join("Song/Song.RPP"), PROJECT);
    let upper = PathBuf::from(tmp.0.to_string_lossy().to_uppercase());
    let folders = vec![
        ProjectsFolder::new(&tmp.0, false),
        ProjectsFolder::new(&upper, false),
    ];
    assert_eq!(names(&list(&folders, &apps(), false)), ["Song"]);
}

#[test]
fn missing_projects_folder_is_a_problem() {
    let tmp = TempDir::new("missing");
    let list = list(&folder(&tmp.0.join("gone"), false), &apps(), false);
    assert!(list.projects.is_empty());
    assert_eq!(list.problems.len(), 1);
}

// TODO: the same test on Linux, with a Latin-1 byte in the names (b"Caf\xe9"). macOS's own
// disks don't allow such names.
#[cfg(windows)]
#[test]
fn names_that_arent_valid_text_are_skipped() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    // "Bad" plus half of a UTF-16 pair, which Windows allows in a name but isn't valid text
    let bad = OsString::from_wide(&[0x42, 0x61, 0x64, 0xD800]);
    let tmp = TempDir::new("bad-names");
    let root = &tmp.0;
    write(&root.join("Song/Song.RPP"), PROJECT);
    write(&root.join(&bad).join("Bad.RPP"), PROJECT); // a folder with a bad name
    let mut file_name = bad.clone();
    file_name.push(".rpp");
    write(&root.join("Only bad file").join(file_name), PROJECT); // a file with a bad name

    let list = list(&folder(root, true), &apps(), false);
    assert_eq!(names(&list), ["Song"]);
    assert_eq!(list.problems.len(), 1, "{:?}", list.problems);
    assert!(list.problems[0].starts_with("Skipped a folder whose name isn't valid text: "));
    assert!(serde_json::to_string(&list).is_ok()); // the window can get the list
}
