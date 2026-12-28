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

use std::path::PathBuf;

// The commands the client (the web page) can call with invoke("name", { args }).
// Tauri turns the arguments and results into JSON on the way. They're async so a slow disk
// doesn't freeze the window: Tauri runs them off the window's own thread.

/// The steps and statuses, for drawing a project.
#[tauri::command]
async fn workflow() -> workflow::Workflow {
    workflow::workflow()
}

/// The apps from the config, for the steps' "Open in <App>" buttons.
#[tauri::command]
async fn apps() -> Result<Vec<external_app::ExternalApp>, String> {
    let config = config::load()?;
    Ok(config.apps().to_vec())
}

/// The projects folders from config.json, where new projects can go.
#[tauri::command]
async fn projects_folders() -> Result<Vec<PathBuf>, String> {
    let config = config::load()?;
    let folders = config.projects_folders().iter();
    Ok(folders.map(|folder| folder.path().to_path_buf()).collect())
}

/// All projects: project.json where there is one, otherwise read from the project file.
#[tauri::command]
async fn list_projects() -> Result<project_list::ProjectList, String> {
    all_projects(false)
}

/// All projects, re-reading every project file (the list's refresh button).
#[tauri::command]
async fn refresh_all() -> Result<project_list::ProjectList, String> {
    all_projects(true)
}

/// One project, re-reading its project file (the project's refresh button).
#[tauri::command]
async fn refresh_project(folder: PathBuf) -> Result<project::Project, String> {
    let config = config::load()?;
    Ok(project::load(&folder, config.apps(), true))
}

#[tauri::command]
async fn set_step_status(
    folder: PathBuf,
    step: String,
    status: workflow::StatusId,
) -> Result<project::Project, String> {
    let config = config::load()?;
    project::set_step_status(&folder, config.apps(), &step, status)
}

/// Makes a new project folder with a project.json in one of the projects folders.
#[tauri::command]
async fn create_project(
    projects_folder: PathBuf,
    name: String,
    project_types: Vec<external_app::ProjectType>,
) -> Result<project::Project, String> {
    let config = config::load()?;
    let folders = config.projects_folders();
    if !folders.iter().any(|folder| folder.path() == projects_folder) {
        return Err(format!(
            "{} isn't one of the projects folders in config.json.",
            projects_folder.display()
        ));
    }
    project::create(&projects_folder, &name, &project_types)
}

/// Shows a folder in the OS's file manager.
#[tauri::command]
async fn open_folder(folder: PathBuf) -> Result<(), String> {
    file_utils::open_folder(&folder)
}

/// Opens a project's file in an app ("reaper").
#[tauri::command]
async fn open_in_app(app: String, folder: PathBuf) -> Result<(), String> {
    let config = config::load()?;
    let app = config.app(&app)?;
    let file = project::file_path(&folder, config.apps(), app)?;
    app.open(&file)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            workflow,
            apps,
            projects_folders,
            list_projects,
            refresh_all,
            refresh_project,
            set_step_status,
            create_project,
            open_folder,
            open_in_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// The projects in the projects folders from config.json. refresh: re-read every project file.
fn all_projects(refresh: bool) -> Result<project_list::ProjectList, String> {
    let config = config::load()?;
    Ok(project_list::list(
        config.projects_folders(),
        config.apps(),
        refresh,
    ))
}
