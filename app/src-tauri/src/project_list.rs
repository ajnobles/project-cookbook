//! The project list: every project folder found in the projects folders from the settings.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::ProjectsFolder;
use crate::external_app::ExternalApp;
use crate::file_utils;
use crate::project::{self, Project};

/// All projects in the projects folders, as the window gets them.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ProjectList {
    pub projects: Vec<Project>,
    /// Problems with the projects folders themselves, e.g. a drive that isn't connected.
    pub problems: Vec<String>,
}

/// All projects in the projects folders. refresh: re-read every project file, not just new ones.
pub fn list(folders: &[ProjectsFolder], apps: &[ExternalApp], refresh: bool) -> ProjectList {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    if folders.is_empty() {
        problems.push("No projects folders are set. Add one in Settings.".to_string());
    }
    for folder in folders {
        if project::is_project_folder(folder.path(), apps) {
            // Never looked inside: a project folder's subfolders belong to it
            problems.push(format!(
                "{} is a project folder, not a folder of projects: in Settings, add the folder \
                 that holds it instead.",
                folder.path().display()
            ));
        } else if folder.path().is_dir() {
            let subfolders = folder.include_subfolders();
            find_project_folders(folder.path(), subfolders, apps, &mut found, &mut problems);
        } else {
            problems.push(format!(
                "Projects folder not found: {} (is the drive connected?)",
                folder.path().display()
            ));
        }
    }
    // The same folder may be reached from two projects folders (on Windows, maybe written in
    // a different case)
    found.sort_by_cached_key(|path| file_utils::comparable(path));
    found.dedup_by(|a, b| file_utils::same_path(a, b));
    let mut projects: Vec<Project> = found
        .iter()
        .map(|folder| project::load(folder, apps, refresh))
        .collect();
    projects.sort_by_key(|project| project.name.to_lowercase());
    ProjectList { projects, problems }
}

/// Adds the project folders inside dir to found. The search doesn't look inside a project
/// folder: its subfolders belong to it (e.g. a DAW's backups, which may be project files too).
/// A folder whose name isn't valid text (the window gets names as text) is skipped and
/// added to problems, so the user can rename it.
fn find_project_folders(
    dir: &Path,
    include_subfolders: bool,
    apps: &[ExternalApp],
    found: &mut Vec<PathBuf>,
    problems: &mut Vec<String>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        // file_type doesn't follow links, so a link that loops back can't recurse forever
        let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
        if !is_dir || file_utils::is_hidden(&entry) {
            continue;
        }
        let path = entry.path();
        if entry.file_name().to_str().is_none() {
            problems.push(format!(
                "Skipped a folder whose name isn't valid text: {}",
                path.display()
            ));
            continue;
        }
        if project::is_project_folder(&path, apps) {
            found.push(path);
        } else if include_subfolders {
            find_project_folders(&path, true, apps, found, problems);
        }
    }
}

#[cfg(test)]
#[path = "tests/project_list.rs"]
mod tests;
