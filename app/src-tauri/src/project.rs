//! One project: a folder holding a project file and a project.json with what the app knows
//! about it: details read from the project file, and the status of each step.
//!
//! A project.json is made from the project file the first time the app sees the folder.
//! After that the app reads project.json, not the project file, until the user refreshes
//! the project or the list.

mod metadata;
mod project_details;
mod project_file;
mod track;

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::app::App;
use crate::json_utils;
use crate::workflow::{DEFAULT_STATUS, STATUSES, STEPS};
pub use metadata::Metadata;
pub use project_details::ProjectDetails;
pub use project_file::ProjectFile;
pub use track::Track;

/// The file the app keeps in each project folder.
pub const METADATA_FILE: &str = "project.json";

/// One project, as the window gets it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    /// The folder's name.
    pub name: String,
    pub folder: PathBuf,
    pub metadata: Metadata,
    /// Things the user should know, e.g. project.json couldn't be read. Empty when all is well.
    pub problems: Vec<String>,
}

/// Whether a folder is a project folder: one with a project.json or a project file.
pub fn is_project_folder(folder: &Path, apps: &[App]) -> bool {
    folder.join(METADATA_FILE).is_file() || find_project_file(folder, apps).is_some()
}

/// One project. Reads project.json if there is one; otherwise, or with refresh, reads the
/// project file and writes project.json. The step statuses are never changed here.
pub fn load(folder: &Path, apps: &[App], refresh: bool) -> Project {
    let mut project = Project {
        name: folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        folder: folder.to_path_buf(),
        metadata: Metadata::new(),
        problems: Vec::new(),
    };
    let file = folder.join(METADATA_FILE);
    if file.exists() {
        match json_utils::read(&file) {
            Ok(metadata) => project.metadata = metadata,
            Err(e) => {
                project.problems.push(e);
                return project; // leave the file alone for the user to fix
            }
        }
        if !refresh && project.metadata.project_file.is_some() {
            return project;
        }
    }

    let previous = project
        .metadata
        .project_file
        .as_ref()
        .map(|p| p.file.clone());
    match read_project_file(folder, apps, previous.as_deref()) {
        Ok(read) => {
            project.metadata.project_file = Some(read);
            if let Err(e) = json_utils::write(&file, &project.metadata) {
                project.problems.push(e);
            }
        }
        // Nothing new to save: keep project.json (and any details read before) as it is
        Err(e) => project.problems.push(e),
    }
    project
}

/// Sets one step's status and saves project.json.
pub fn set_step_status(
    folder: &Path,
    apps: &[App],
    step: &str,
    status: &str,
) -> Result<Project, String> {
    if !STEPS.iter().any(|s| s.id == step) {
        return Err(format!("Unknown step: {step}"));
    }
    if !STATUSES.iter().any(|s| s.id == status) {
        return Err(format!("Unknown status: {status}"));
    }
    let mut project = load(folder, apps, false); // makes project.json if it isn't there yet
    let file = folder.join(METADATA_FILE);
    // Read the file itself: if it can't be read, stop rather than replace it. It can still be
    // missing if the project file couldn't be read; then start from what load found.
    let mut metadata = if file.exists() {
        json_utils::read(&file)?
    } else {
        project.metadata.clone()
    };
    if status == DEFAULT_STATUS {
        metadata.steps.remove(step);
    } else {
        metadata.steps.insert(step.to_string(), status.to_string());
    }
    json_utils::write(&file, &metadata)?;
    project.metadata = metadata;
    Ok(project)
}

/// The full path of a folder's project file, to open it. Only reads: the file project.json
/// names if it's still there, else the one find_project_file picks.
pub fn file_path(folder: &Path, apps: &[App]) -> Result<PathBuf, String> {
    let file = json_utils::read::<Metadata>(&folder.join(METADATA_FILE))
        .ok()
        .and_then(|metadata| metadata.project_file)
        .map(|p| p.file)
        .filter(|f| folder.join(f).is_file());
    match file.or_else(|| find_project_file(folder, apps)) {
        Some(file) => Ok(folder.join(file)),
        None => Err(format!("No project file in {}", folder.display())),
    }
}

/// The project file in a folder: the one named like the folder, else the first by name.
fn find_project_file(dir: &Path, apps: &[App]) -> Option<String> {
    let folder_name = dir.file_name()?.to_string_lossy().into_owned();
    let mut files: Vec<String> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| apps.iter().any(|app| app.opens(Path::new(name))))
        .collect();
    files.sort();
    let same_name = files.iter().position(|name| {
        Path::new(name)
            .file_stem()
            .is_some_and(|stem| stem.to_string_lossy().eq_ignore_ascii_case(&folder_name))
    });
    match same_name {
        Some(i) => Some(files.swap_remove(i)),
        None => files.into_iter().next(),
    }
}

/// Reads a project file: preferably `file`, if it's still there, else the one
/// find_project_file picks (the file may have been renamed).
fn read_project_file(
    folder: &Path,
    apps: &[App],
    file: Option<&str>,
) -> Result<ProjectFile, String> {
    let file = match file {
        Some(f) if folder.join(f).is_file() => f.to_string(),
        _ => find_project_file(folder, apps).ok_or("No project file in this folder.")?,
    };
    let path = folder.join(&file);
    let app = apps
        .iter()
        .find(|app| app.opens(&path))
        .ok_or(format!("Not a project file: {file}"))?;
    let saved = fs::metadata(&path)
        .and_then(|m| m.modified())
        .map_err(|e| format!("Couldn't read {file}: {e}"))?;
    let modified = saved
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let bytes = fs::read(&path).map_err(|e| format!("Couldn't read {file}: {e}"))?;
    let text = String::from_utf8_lossy(&bytes); // a stray invalid byte becomes "�"
    let details = app.read_details(&text);
    Ok(ProjectFile {
        app: app.id.clone(),
        file,
        modified,
        details,
    })
}

#[cfg(test)]
#[path = "tests/project.rs"]
mod tests;
