//! One project: a folder holding a project file and a project.json with what the app knows
//! about it: details read from the project file, and the project's own steps with their
//! statuses.
//!
//! A project.json is made from the project file the first time the app sees the folder.
//! After that the app reads project.json, not the project file, until the user refreshes
//! the project or the list. Making a project in the app creates its folder with a
//! project.json in it; a project file can be added to the folder later.

mod audio_settings;
mod file_link;
mod metadata;
mod project_details;
mod project_file;
mod project_lock;
mod project_settings;
mod project_step;
mod track;

use serde::Serialize;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::external_app::{ExternalApp, ProjectType};
use crate::file_utils;
use crate::json_utils;
use crate::workflow::{StatusId, Step};
pub use audio_settings::AudioSettings;
pub use metadata::Metadata;
pub use project_details::ProjectDetails;
pub use project_file::ProjectFile;
use project_lock::ProjectLock;
pub use project_settings::ProjectSettings;
pub use project_step::ProjectStep;
pub use track::Track;

/// The file the app keeps in each project folder.
pub const METADATA_FILE: &str = "project.json";

/// One project, as the window gets it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Project {
    /// The folder's name.
    pub name: String,
    pub folder: PathBuf,
    pub metadata: Metadata,
    /// Things the user should know, e.g. project.json couldn't be read. Empty when all is well.
    pub problems: Vec<String>,
    /// Whether the project file in project.json was looked for and is gone, with no other in the
    /// folder. The window then offers to rebuild project.json.
    pub is_project_file_missing: bool,
}

/// Whether a folder is a project folder: one with a project.json or a project file.
pub fn is_project_folder(folder: &Path, apps: &[ExternalApp]) -> bool {
    folder.join(METADATA_FILE).is_file() || find_project_file(folder, apps).is_some()
}

/// One project. Reads project.json if there is one; otherwise, or with refresh, reads the
/// project file and writes project.json if the details changed. The step statuses are never
/// changed here.
pub fn load(folder: &Path, apps: &[ExternalApp], refresh: bool) -> Project {
    let mut project = saved(folder);
    if !project.problems.is_empty()
        || (!refresh && project.metadata.project_file.is_some())
        || has_no_project_file_yet(&project, apps)
    {
        return project; // nothing to write
    }
    match read_details(&project, apps) {
        Ok(read) => {
            // Refreshed often, so nothing is written (and synced to other computers) for nothing
            let mut updated = project.metadata.clone();
            updated.set_project_file(read.clone());
            if updated == project.metadata {
                return project;
            }
            match save(folder, |metadata| {
                metadata.set_project_file(read);
                Ok(())
            }) {
                Ok(saved) => saved,
                Err(e) => {
                    project.problems.push(e);
                    project
                }
            }
        }
        // Nothing new to save: keep project.json (and any details read before) as it is
        Err(e) => {
            add_read_problem(&mut project, apps, e);
            // A project just found gets its project.json anyway: every project in the list has
            // one, so a missing one is noticed later (check_not_missing). If this fails too,
            // the problem above already says to look at the project
            if !folder.join(METADATA_FILE).exists() {
                let _ = save(folder, |_| Ok(()));
            }
            project
        }
    }
}

/// One project from the list, re-reading its project file. Fails if its folder or project.json
/// is gone, so the window can keep showing the project as it was rather than an empty one.
pub fn refresh(folder: &Path, apps: &[ExternalApp]) -> Result<Project, String> {
    check_not_missing(folder)?;
    Ok(load(folder, apps, true))
}

/// Sets the status of one of the project's steps and saves project.json.
pub fn set_step_status(
    folder: &Path,
    apps: &[ExternalApp],
    step: &str,
    status: StatusId,
) -> Result<Project, String> {
    change_steps(folder, apps, |steps| {
        let place = step_place(steps, step)?;
        steps[place].status = status;
        Ok(())
    })
}

/// Adds a copy of a step from the settings to the end of the project's steps, not started
/// yet. Fails if the project already has the step.
pub fn add_step(folder: &Path, apps: &[ExternalApp], step: Step) -> Result<Project, String> {
    change_steps(folder, apps, |steps| {
        if steps.iter().any(|s| s.id == step.id) {
            return Err(format!("This project already has the step {}.", step.name));
        }
        steps.push(ProjectStep::new(step));
        Ok(())
    })
}

/// Takes a step out of the project, with its status.
pub fn remove_step(folder: &Path, apps: &[ExternalApp], step: &str) -> Result<Project, String> {
    change_steps(folder, apps, |steps| {
        let place = step_place(steps, step)?;
        steps.remove(place);
        Ok(())
    })
}

/// Moves a step to the place `to` in the project's steps, counted from 0; the steps between
/// shift over. A place past the end means the end.
pub fn move_step(
    folder: &Path,
    apps: &[ExternalApp],
    step: &str,
    to: usize,
) -> Result<Project, String> {
    change_steps(folder, apps, |steps| {
        let from = step_place(steps, step)?;
        let moved = steps.remove(from);
        steps.insert(to.min(steps.len()), moved);
        Ok(())
    })
}

/// The project files in a folder that any of these apps opens, by name. Looks only in the folder
/// itself, not in its subfolders, and skips hidden files.
pub fn project_files(folder: &Path, apps: &[ExternalApp]) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(folder)
        .map_err(|e| format!("Couldn't look in {}: {e}", folder.display()))?;
    let mut files: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .filter(|entry| !file_utils::is_hidden(entry))
        .filter_map(|entry| entry.file_name().into_string().ok()) // skip names that aren't valid text
        .filter(|name| apps.iter().any(|app| app.opens(Path::new(name))))
        .collect();
    files.sort();
    Ok(files)
}

/// Links a file to one of the project's steps, in place of any it had. `file` is a full path, or
/// relative to the project's folder. Fails if it isn't there, or the step's app doesn't open it.
pub fn link_file(
    folder: &Path,
    apps: &[ExternalApp],
    projects_folders: &[&Path],
    step: &str,
    file: &Path,
) -> Result<Project, String> {
    let path = file_link::follow(folder, file);
    if !path.is_file() {
        return Err(format!("File not found: {}", path.display()));
    }
    let link = file_link::link_to(folder, &path, projects_folders)?;
    change_steps(folder, apps, |steps| {
        let place = step_place(steps, step)?;
        let step = &mut steps[place];
        app_for(step, &path, apps)?;
        step.file = Some(link);
        Ok(())
    })
}

/// The app that opens `file` for a step: the step's own. Fails if it has none, or if that app
/// doesn't open such a file: no other app is picked instead.
fn app_for<'a>(
    step: &ProjectStep,
    file: &Path,
    apps: &'a [ExternalApp],
) -> Result<&'a ExternalApp, String> {
    let Some(app_id) = &step.app else {
        return Err(format!("{} has no app to open a file in.", step.name));
    };
    let app = apps
        .iter()
        .find(|app| app.id == *app_id)
        .ok_or(format!("The app `{app_id}` isn't set up in Settings."))?;
    if !app.opens(file) {
        let name = file.file_name().unwrap_or_default().display();
        return Err(format!("{name} is not a {} project file.", app.name));
    }
    Ok(app)
}

/// Takes the link to a file off one of the project's steps. The file itself isn't touched.
pub fn unlink_file(folder: &Path, apps: &[ExternalApp], step: &str) -> Result<Project, String> {
    change_steps(folder, apps, |steps| {
        let place = step_place(steps, step)?;
        steps[place].file = None;
        Ok(())
    })
}

/// Adds a type to the project, or takes it away along with its settings. The project may be left
/// with none.
pub fn set_project_type(
    folder: &Path,
    apps: &[ExternalApp],
    project_type: ProjectType,
    is_on: bool,
) -> Result<Project, String> {
    change_metadata(folder, apps, |metadata| {
        let types = &mut metadata.project_types;
        types.retain(|t| *t != project_type); // so it's never there twice
        if is_on {
            types.push(project_type);
            types.sort();
        }
        Ok(())
    })
}

/// An audio project's settings, to change them. Fails if it isn't an audio project.
fn audio_settings_of(metadata: &mut Metadata) -> Result<&mut AudioSettings, String> {
    if !metadata.project_types.contains(&ProjectType::Audio) {
        return Err("This isn't an audio project.".to_string());
    }
    Ok(metadata.settings.audio.get_or_insert_default())
}

/// Sets the project's tempo from what the user typed; empty clears it.
pub fn set_tempo(folder: &Path, apps: &[ExternalApp], tempo: &str) -> Result<Project, String> {
    let tempo = audio_settings::parse_tempo(tempo)?;
    change_metadata(folder, apps, |metadata| {
        audio_settings_of(metadata)?.tempo = tempo;
        Ok(())
    })
}

/// Sets the project's time signature from what the user typed; empty clears it.
pub fn set_time_signature(
    folder: &Path,
    apps: &[ExternalApp],
    time_signature: &str,
) -> Result<Project, String> {
    let time_signature = audio_settings::parse_time_signature(time_signature)?;
    change_metadata(folder, apps, |metadata| {
        audio_settings_of(metadata)?.time_signature = time_signature;
        Ok(())
    })
}

/// Rebuilds project.json: writes a new one from what's in the folder now, so a project file
/// that's gone is no longer listed. What only project.json knows is carried over: the project's
/// types, its audio settings, and its steps with their statuses, except what the user leaves out
/// (steps by id). Left-out audio settings are copied again from the project file, if there is one,
/// and leaving out a type leaves out its settings.
/// Fails, changing nothing, if there's a project file that can't be read. The project may be left
/// with no types: the window warns about that, but it's allowed.
pub fn rebuild_metadata(
    folder: &Path,
    apps: &[ExternalApp],
    leave_out_types: &[ProjectType],
    leave_out_audio: bool,
    leave_out_steps: &[String],
) -> Result<Project, String> {
    check_not_missing(folder)?;
    let project_file = match find_project_file(folder, apps) {
        Some(file) => Some(read_project_file(folder, apps, Some(&file))?),
        None => None,
    };
    save(folder, |metadata| {
        let mut project_types = std::mem::take(&mut metadata.project_types);
        project_types.retain(|t| !leave_out_types.contains(t));
        let mut settings = std::mem::take(&mut metadata.settings);
        if leave_out_audio {
            settings.audio = None;
        }
        let mut steps = std::mem::take(&mut metadata.steps);
        steps.retain(|step| !leave_out_steps.contains(&step.id));
        *metadata = Metadata {
            project_types,
            settings,
            steps,
            ..Metadata::new()
        };
        if let Some(file) = project_file {
            metadata.set_project_file(file);
        }
        metadata.match_settings_to_types();
        Ok(())
    })
}

/// Makes a new project: a folder named `name` in `projects_folder`, with a project.json
/// holding the project's types (there may be none) and its own copy of `steps`, none started.
/// Fails if the name won't work on every OS or the folder is already there: a folder that exists
/// is never changed.
pub fn create(
    projects_folder: &Path,
    name: &str,
    project_types: &[ProjectType],
    steps: Vec<Step>,
) -> Result<Project, String> {
    let mut types = project_types.to_vec();
    types.sort(); // in ProjectType's order...
    types.dedup(); // ...so a repeat is next to its first and removed

    let folder = create_folder(projects_folder, name)?;
    save(&folder, |metadata| {
        metadata.project_types = types;
        metadata.steps = steps.into_iter().map(ProjectStep::new).collect();
        Ok(())
    })
    .inspect_err(|_| {
        let _ = fs::remove_dir(&folder); // don't leave an empty folder behind
    })
}

/// The file linked to a step, by its full path, and the app to open it in. Exactly that file: if
/// it's missing this fails, and no other is picked. Only reads.
pub fn step_file<'a>(
    folder: &Path,
    apps: &'a [ExternalApp],
    step: &str,
) -> Result<(PathBuf, &'a ExternalApp), String> {
    check_not_missing(folder)?;
    let steps = json_utils::read::<Metadata>(&folder.join(METADATA_FILE))?.steps;
    let step = &steps[step_place(&steps, step)?];
    let link = step
        .file
        .as_ref()
        .ok_or(format!("{} has no file linked to it.", step.name))?;
    let file = file_link::follow(folder, Path::new(link));
    if !file.is_file() {
        return Err(format!("File not found: {}", file.display()));
    }
    let app = app_for(step, &file, apps)?;
    Ok((file, app))
}

/// A project as project.json has it, without touching any file: empty metadata if there's no
/// project.json, a problem if it can't be read or lists a step twice.
fn saved(folder: &Path) -> Project {
    let mut project = Project {
        name: folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        folder: folder.to_path_buf(),
        metadata: Metadata::new(),
        problems: Vec::new(),
        is_project_file_missing: false,
    };
    let file = folder.join(METADATA_FILE);
    if file.exists() {
        match json_utils::read(&file) {
            Ok(metadata) => {
                project.metadata = metadata;
                if let Err(e) = check_steps(&project.metadata) {
                    project
                        .problems
                        .push(format!("{} has a problem: {e}", file.display()));
                }
            }
            Err(e) => project.problems.push(e), // leave the file alone for the user to fix
        }
    }
    project
}

/// Checks that a project from the list still has its folder and its project.json. Without this, a
/// project.json that's missing for a moment (e.g. while it's synced) would be replaced by an
/// empty one, and the project's types, steps and statuses, which are nowhere else, lost.
fn check_not_missing(folder: &Path) -> Result<(), String> {
    if !folder.is_dir() {
        return Err(format!(
            "Project folder not found: {} (is the drive connected?)",
            folder.display()
        ));
    }
    if !folder.join(METADATA_FILE).exists() {
        return Err(format!(
            "{METADATA_FILE} is missing from {}, so nothing was changed. It may still be syncing. \
             If it's gone for good, refresh the list.",
            folder.display()
        ));
    }
    Ok(())
}

/// Lets `change` edit the project's steps and saves project.json, as change_metadata does.
fn change_steps(
    folder: &Path,
    apps: &[ExternalApp],
    change: impl FnOnce(&mut Vec<ProjectStep>) -> Result<(), String>,
) -> Result<Project, String> {
    change_metadata(folder, apps, |metadata| change(&mut metadata.steps))
}

/// Lets `change` edit what's in project.json and saves it. `change` gets it as it is now, which
/// may be newer than what the window shows. If it fails, nothing is saved.
///
/// The project file is read again too, as a refresh does, so the project returned says what's
/// wrong with it, if anything. The change is saved even if it can't be read; the details read
/// before are then kept.
fn change_metadata(
    folder: &Path,
    apps: &[ExternalApp],
    change: impl FnOnce(&mut Metadata) -> Result<(), String>,
) -> Result<Project, String> {
    check_not_missing(folder)?;
    let project = saved(folder);
    // Something's wrong with project.json: stop rather than change it
    if let Some(problem) = project.problems.first() {
        return Err(problem.clone());
    }
    let mut problem = None;
    let mut read = None;
    if !has_no_project_file_yet(&project, apps) {
        match read_details(&project, apps) {
            Ok(r) => read = Some(r),
            Err(e) => problem = Some(e),
        }
    }
    let mut project = save(folder, |metadata| {
        // First, so audio settings copied from the file don't replace the user's change
        if let Some(read) = read {
            metadata.set_project_file(read);
        }
        change(metadata)?;
        metadata.match_settings_to_types(); // `change` may have changed the types
        Ok(())
    })?;
    if let Some(e) = problem {
        add_read_problem(&mut project, apps, e);
    }
    Ok(project)
}

/// Where a step is in a project's steps, counted from 0. Fails if it isn't there.
fn step_place(steps: &[ProjectStep], step: &str) -> Result<usize, String> {
    steps
        .iter()
        .position(|s| s.id == step)
        .ok_or(format!("This project has no step `{step}`."))
}

/// Checks that no step id is listed twice, so a status change can't hit the wrong step. (A
/// status needs no check here: StatusId can only be one of the known ones.)
fn check_steps(metadata: &Metadata) -> Result<(), String> {
    for (i, step) in metadata.steps.iter().enumerate() {
        if metadata.steps[..i].iter().any(|other| other.id == step.id) {
            return Err(format!("step `{}` is listed twice", step.id));
        }
    }
    Ok(())
}

/// Changes project.json and saves it, holding the folder's lock only for that: it reads
/// project.json again under the lock (another save may have come first), lets `change` edit
/// it, writes it, and drops the lock. Fails at once if another save holds the lock. If
/// `change` fails, nothing is written.
fn save(
    folder: &Path,
    change: impl FnOnce(&mut Metadata) -> Result<(), String>,
) -> Result<Project, String> {
    let _lock = ProjectLock::try_acquire(folder)?; // `_lock`, not `_`: kept until the end
    let mut project = saved(folder);
    if let Some(problem) = project.problems.first() {
        return Err(problem.clone()); // leave it for the user to fix
    }
    change(&mut project.metadata)?;
    json_utils::write(&folder.join(METADATA_FILE), &project.metadata)?;
    Ok(project)
}

/// Creates an empty folder for a new project, after checking its name. Fails if the folder
/// is already there.
fn create_folder(projects_folder: &Path, name: &str) -> Result<PathBuf, String> {
    file_utils::check_name(name)?;
    // Allowed by every OS, but the scan skips hidden folders, so the project would vanish
    if name.starts_with('.') {
        return Err(
            "A project name can't start with a dot: the app hides folders whose names do."
                .to_string(),
        );
    }
    if !projects_folder.is_dir() {
        return Err(format!(
            "Projects folder not found: {} (is the drive connected?)",
            projects_folder.display()
        ));
    }
    let folder = projects_folder.join(name);
    // The longest path the app writes there (project.json's temporary file is as long)
    file_utils::check_path_length(&folder.join(project_lock::LOCK_FILE))?;
    // create_dir, not create_dir_all: it fails if the folder exists
    fs::create_dir(&folder).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => format!("{} already exists.", folder.display()),
        _ => format!("Couldn't create {}: {e}", folder.display()),
    })?;
    Ok(folder)
}

/// Whether a project has never had a project file: none was read before and the folder has
/// none, e.g. a project just made in the app. That's no problem: there's only nothing to read.
fn has_no_project_file_yet(project: &Project, apps: &[ExternalApp]) -> bool {
    project.metadata.project_file.is_none() && find_project_file(&project.folder, apps).is_none()
}

/// Adds what went wrong with reading the project file, and whether that's because it's gone.
fn add_read_problem(project: &mut Project, apps: &[ExternalApp], problem: String) {
    project.problems.push(problem);
    project.is_project_file_missing = project
        .metadata
        .project_file
        .as_ref()
        .is_some_and(|listed| is_gone(&project.folder, apps, &listed.file));
}

/// Whether a project file isn't there any more, nor any other in the folder to read instead (it
/// may have been renamed).
fn is_gone(folder: &Path, apps: &[ExternalApp], file: &str) -> bool {
    !folder.join(file).is_file() && find_project_file(folder, apps).is_none()
}

/// Reads the project's file: the one project.json names, if it's still there, else the one
/// find_project_file picks. Only reads, so it needs no lock.
fn read_details(project: &Project, apps: &[ExternalApp]) -> Result<ProjectFile, String> {
    let previous = project
        .metadata
        .project_file
        .as_ref()
        .map(|p| p.file.as_str());
    read_project_file(&project.folder, apps, previous)
}

/// The project file in a folder: the one named like the folder, else the first by name.
fn find_project_file(dir: &Path, apps: &[ExternalApp]) -> Option<String> {
    let folder_name = dir.file_name()?.to_string_lossy().into_owned();
    let mut files = project_files(dir, apps).ok()?;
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
    apps: &[ExternalApp],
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
