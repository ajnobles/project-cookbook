//! The project list: every project folder found in the projects folders from config.json.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::app::App;
use crate::config::ProjectsFolder;
use crate::project::{self, Project};

/// All projects in the projects folders, as the window gets them.
#[derive(Serialize)]
pub struct ProjectList {
    pub projects: Vec<Project>,
    /// Problems with the projects folders themselves, e.g. a drive that isn't connected.
    pub problems: Vec<String>,
}

/// All projects in the projects folders. refresh: re-read every project file, not just new ones.
pub fn list(folders: &[ProjectsFolder], apps: &[App], refresh: bool) -> ProjectList {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    if folders.is_empty() {
        problems.push("No projects folders are set (projects_root in config.json).".to_string());
    }
    for folder in folders {
        if folder.path().is_dir() {
            find_project_folders(folder.path(), folder.include_subfolders(), apps, &mut found);
        } else {
            problems.push(format!(
                "Projects folder not found: {} (is the drive connected?)",
                folder.path().display()
            ));
        }
    }
    found.sort();
    found.dedup(); // the same folder may be reached from two projects_root entries
    let mut projects: Vec<Project> = found
        .iter()
        .map(|folder| project::load(folder, apps, refresh))
        .collect();
    projects.sort_by_key(|project| project.name.to_lowercase());
    ProjectList { projects, problems }
}

/// Adds the project folders inside dir to found. The search doesn't look inside a project
/// folder: its subfolders belong to it (e.g. a DAW's backups, which may be project files too).
fn find_project_folders(
    dir: &Path,
    include_subfolders: bool,
    apps: &[App],
    found: &mut Vec<PathBuf>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        // file_type doesn't follow links, so a link that loops back can't recurse forever
        let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        if !is_dir || hidden {
            continue;
        }
        let path = entry.path();
        if project::is_project_folder(&path, apps) {
            found.push(path);
        } else if include_subfolders {
            find_project_folders(&path, true, apps, found);
        }
    }
}

#[cfg(test)]
#[path = "tests/project_list.rs"]
mod tests;
