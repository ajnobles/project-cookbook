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
fn missing_projects_folder_is_a_problem() {
    let tmp = TempDir::new("missing");
    let list = list(&folder(&tmp.0.join("gone"), false), &apps(), false);
    assert!(list.projects.is_empty());
    assert_eq!(list.problems.len(), 1);
}
