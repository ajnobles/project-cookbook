// Stops a console window opening beside the app on Windows in release builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod external_app;
mod file_utils;
mod json_utils;
mod project;
mod project_list;
#[cfg(test)]
#[path = "tests/support.rs"]
mod support;
mod workflow;

use std::collections::BTreeMap;
use std::path::PathBuf;
use tauri::{Manager, State};

use config::{CONFIG_FILE, ConfigFile, ProjectsFolder, WorkflowSettings};

// The commands the client (the web page) can call with invoke("name", { args }).
// Tauri turns the arguments and results into JSON on the way. They're async so a slow disk
// doesn't freeze the window: Tauri runs them off the window's own thread.
// A `State<'_, ConfigFile>` parameter isn't sent by the window: Tauri fills it in with the
// ConfigFile that main() gave it (manage). '_ lets Rust work out how long the borrow lasts.

/// The statuses a step can have, for the steps' status pickers.
#[tauri::command]
async fn statuses() -> Vec<workflow::Status> {
    workflow::STATUSES.to_vec()
}

/// The ids of the steps that ship with the app ("released" steps): their names can't change.
#[tauri::command]
async fn released_steps() -> Vec<String> {
    workflow::shipped_steps()
        .into_iter()
        .map(|step| step.id)
        .collect()
}

/// The steps and workflows from the settings.
#[tauri::command]
async fn workflow_settings(config_file: State<'_, ConfigFile>) -> Result<WorkflowSettings, String> {
    let config = config_file.load()?;
    Ok(config.workflow_settings().clone())
}

/// The apps from the config, for the steps' "Open in <App>" buttons.
#[tauri::command]
async fn apps(
    config_file: State<'_, ConfigFile>,
) -> Result<Vec<external_app::ExternalApp>, String> {
    let config = config_file.load()?;
    Ok(config.apps().to_vec())
}

/// The projects folders from the settings, where projects are found and new ones can go.
#[tauri::command]
async fn projects_folders(
    config_file: State<'_, ConfigFile>,
) -> Result<Vec<ProjectsFolder>, String> {
    let config = config_file.load()?;
    Ok(config.projects_folders().to_vec())
}

/// Saves the settings screen's settings: the projects folders, each app's program by app id
/// (None clears it), and the steps and workflows. Saves nothing if any of them is refused.
#[tauri::command]
async fn save_settings(
    config_file: State<'_, ConfigFile>,
    projects_folders: Vec<ProjectsFolder>,
    programs: BTreeMap<String, Option<PathBuf>>,
    workflow_settings: WorkflowSettings,
) -> Result<(), String> {
    let mut config = config_file.load()?;
    config.set_projects_folders(projects_folders)?;
    for (id, program) in programs {
        // An empty path from the window means no program
        let program = program.filter(|path| !path.as_os_str().is_empty());
        config.set_app_program(&id, program)?;
    }
    config.set_workflow_settings(workflow_settings)?;
    config_file.save(&config)
}

/// All projects, from their project.json; a folder with a project file but no project.json gets one.
#[tauri::command]
async fn list_projects(
    config_file: State<'_, ConfigFile>,
) -> Result<project_list::ProjectList, String> {
    all_projects(&config_file, false)
}

/// All projects, re-reading every linked file (the list's refresh button).
#[tauri::command]
async fn refresh_all(
    config_file: State<'_, ConfigFile>,
) -> Result<project_list::ProjectList, String> {
    all_projects(&config_file, true)
}

/// One project, re-reading its linked files (when it's selected, or its refresh button).
#[tauri::command]
async fn refresh_project(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    project::refresh(&folder, config.apps())
}

#[tauri::command]
async fn set_step_status(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    step: String,
    status: workflow::StatusId,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    project::set_step_status(&folder, config.apps(), &step, status)
}

/// Adds a step from the settings, by its id, to the end of a project's steps.
#[tauri::command]
async fn add_step(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    step: String,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    let step = config.workflow_settings().step(&step)?;
    project::add_step(&folder, config.apps(), step.clone())
}

/// Takes a step out of a project.
#[tauri::command]
async fn remove_step(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    step: String,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    project::remove_step(&folder, config.apps(), &step)
}

/// Moves a step to another place in a project's steps, counted from 0.
#[tauri::command]
async fn move_step(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    step: String,
    to: usize,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    project::move_step(&folder, config.apps(), &step, to)
}

/// The names of the files in a project's folder that an app (by its id) opens, to link to a step.
#[tauri::command]
async fn project_files(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    app: String,
) -> Result<Vec<String>, String> {
    let config = config_file.load()?;
    project::project_files(&folder, std::slice::from_ref(config.app(&app)?))
}

/// Links a file (a full path, or relative to the project's folder) to one of a project's steps.
#[tauri::command]
async fn link_file(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    step: String,
    file: PathBuf,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    let projects_folders: Vec<_> = config.projects_folders().iter().map(|f| f.path()).collect();
    project::link_file(&folder, config.apps(), &projects_folders, &step, &file)
}

/// Takes the link to a file off one of a project's steps.
#[tauri::command]
async fn unlink_file(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    step: String,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    project::unlink_file(&folder, config.apps(), &step)
}

/// Adds a type to a project, or takes it away along with its settings.
#[tauri::command]
async fn set_project_type(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    project_type: external_app::ProjectType,
    is_on: bool,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    project::set_project_type(&folder, config.apps(), project_type, is_on)
}

/// Sets a project's tempo from what the user typed; empty clears it.
#[tauri::command]
async fn set_tempo(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    tempo: String,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    project::set_tempo(&folder, config.apps(), &tempo)
}

/// Sets a project's time signature from what the user typed; empty clears it.
#[tauri::command]
async fn set_time_signature(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    time_signature: String,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    project::set_time_signature(&folder, config.apps(), &time_signature)
}

/// Rebuilds a project's project.json from what's in its folder, keeping its types,
/// audio settings and steps except what's to be left out (steps by id).
#[tauri::command]
async fn rebuild_metadata(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    leave_out_types: Vec<external_app::ProjectType>,
    leave_out_audio: bool,
    leave_out_steps: Vec<String>,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    project::rebuild_metadata(
        &folder,
        config.apps(),
        &leave_out_types,
        leave_out_audio,
        &leave_out_steps,
    )
}

/// Makes a new project folder with a project.json in one of the projects folders. The project
/// gets its own copy of the settings' steps with these ids, in this order; there may be none.
#[tauri::command]
async fn create_project(
    config_file: State<'_, ConfigFile>,
    projects_folder: PathBuf,
    name: String,
    project_types: Vec<external_app::ProjectType>,
    step_ids: Vec<String>,
) -> Result<project::Project, String> {
    let config = config_file.load()?;
    let folders = config.projects_folders();
    if !folders
        .iter()
        .any(|folder| folder.path() == projects_folder)
    {
        return Err(format!(
            "{} isn't one of the projects folders in the settings.",
            projects_folder.display()
        ));
    }
    let steps = config.workflow_settings().steps_by_id(&step_ids)?;
    project::create(&projects_folder, &name, &project_types, steps)
}

/// Shows a folder in the OS's file manager.
#[tauri::command]
async fn open_folder(folder: PathBuf) -> Result<(), String> {
    file_utils::open_folder(&folder)
}

/// Opens the file linked to one of a project's steps, in the step's app.
#[tauri::command]
async fn open_step_file(
    config_file: State<'_, ConfigFile>,
    folder: PathBuf,
    step: String,
) -> Result<(), String> {
    let config = config_file.load()?;
    let (file, app) = project::step_file(&folder, config.apps(), &step)?;
    app.open(&file)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init()) // the window's Browse buttons
        .setup(|app| {
            // Only now can Tauri say where the user's app settings folder is
            let folder = app.path().app_config_dir()?;
            let config_file = ConfigFile::new(folder.join(CONFIG_FILE));
            // Before any command runs. If it fails, the app still starts: load() reads
            // newproject's settings instead, and reports what's wrong with them
            if let Err(e) = config_file.copy_on_first_start() {
                eprintln!("{e}");
            }
            app.manage(config_file);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            statuses,
            workflow_settings,
            released_steps,
            apps,
            projects_folders,
            save_settings,
            list_projects,
            refresh_all,
            refresh_project,
            set_step_status,
            add_step,
            remove_step,
            move_step,
            project_files,
            link_file,
            unlink_file,
            set_project_type,
            set_tempo,
            set_time_signature,
            rebuild_metadata,
            create_project,
            open_folder,
            open_step_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// The projects in the projects folders from the settings. refresh: re-read every linked file.
fn all_projects(
    config_file: &ConfigFile,
    refresh: bool,
) -> Result<project_list::ProjectList, String> {
    let config = config_file.load()?;
    Ok(project_list::list(
        config.projects_folders(),
        config.apps(),
        refresh,
    ))
}
