// The calls to the Rust side: one function per command in src-tauri/src/main.rs. A command that
// fails rejects with its message, a string made for the user.

import { invoke } from "@tauri-apps/api/core";
import type { ExternalApp } from "./generated/ExternalApp";
import type { Project } from "./generated/Project";
import type { ProjectList } from "./generated/ProjectList";
import type { ProjectType } from "./generated/ProjectType";
import type { ProjectsFolder } from "./generated/ProjectsFolder";
import type { Status } from "./generated/Status";
import type { StatusId } from "./generated/StatusId";
import type { WorkflowSettings } from "./generated/WorkflowSettings";

/** The last call that may write project.json files, settled whether it worked or not. */
let lastWrite: Promise<unknown> = Promise.resolve();

/** Calls a command that may write project.json files once the one before it has finished. Two at
 * once would compete for a project's lock, and the older answer could arrive last. */
function invokeInTurn<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const result = lastWrite.then(() => invoke<T>(command, args));
  lastWrite = result.catch(() => {}); // the caller handles the error; the next call still runs
  return result;
}

/** What the window needs before it can show anything. */
export interface StartData {
  /** The statuses a step can have. */
  statuses: Status[];
  /** The steps and workflows from the settings. */
  workflowSettings: WorkflowSettings;
  /** The ids of the steps that ship with the app, whose names can't be changed. */
  releasedSteps: string[];
  apps: ExternalApp[];
  /** Where projects are found and new ones can go: the projects folders from the settings. */
  projectsFolders: ProjectsFolder[];
  projectList: ProjectList;
}

/** The statuses, the settings and all projects. Fails if any of them can't be read. */
export async function loadStartData(): Promise<StartData> {
  const [statuses, workflowSettings, releasedSteps, apps, projectsFolders, projectList] =
    await Promise.all([
      invoke<Status[]>("statuses"),
      invoke<WorkflowSettings>("workflow_settings"),
      invoke<string[]>("released_steps"),
      invoke<ExternalApp[]>("apps"),
      invoke<ProjectsFolder[]>("projects_folders"),
      invokeInTurn<ProjectList>("list_projects"),
    ]);
  return { statuses, workflowSettings, releasedSteps, apps, projectsFolders, projectList };
}

/** Saves the settings screen's settings: the projects folders, each app's program by app id
 * (null or "" clears it), and the steps and workflows. Saves nothing if any of them is
 * refused. */
export function saveSettings(
  projectsFolders: ProjectsFolder[],
  programs: Record<string, string | null>,
  workflowSettings: WorkflowSettings,
): Promise<void> {
  return invoke("save_settings", { projectsFolders, programs, workflowSettings });
}

/** All projects, re-reading every project file. */
export function refreshAll(): Promise<ProjectList> {
  return invokeInTurn("refresh_all");
}

/** One project, re-reading its project file. */
export function refreshProject(folder: string): Promise<Project> {
  return invokeInTurn("refresh_project", { folder });
}

/** Sets a step's status and saves it. Returns the project as saved. */
export function setStepStatus(folder: string, step: string, status: StatusId): Promise<Project> {
  return invokeInTurn("set_step_status", { folder, step, status });
}

/** Adds a step from the settings, by its id, to the end of a project's steps. Like the two
 * below, it saves the change and returns the project as saved. */
export function addStep(folder: string, step: string): Promise<Project> {
  return invokeInTurn("add_step", { folder, step });
}

/** Takes a step out of a project, with its status. */
export function removeStep(folder: string, step: string): Promise<Project> {
  return invokeInTurn("remove_step", { folder, step });
}

/** Moves a step to another place in a project's steps, counted from 0. */
export function moveStep(folder: string, step: string, to: number): Promise<Project> {
  return invokeInTurn("move_step", { folder, step, to });
}

/** Makes a new project folder, with a project.json, in one of the projects folders. The project
 * gets its own copy of these steps from the settings (by id, in order; may be empty). Returns
 * the new project. */
export function createProject(
  projectsFolder: string,
  name: string,
  projectTypes: ProjectType[],
  stepIds: string[],
): Promise<Project> {
  return invokeInTurn("create_project", { projectsFolder, name, projectTypes, stepIds });
}

/** Shows a folder in the system's file manager. */
export function openFolder(folder: string): Promise<void> {
  return invoke("open_folder", { folder });
}

/** Opens a project's file in an app, by the app's id. */
export function openInApp(app: string, folder: string): Promise<void> {
  return invoke("open_in_app", { app, folder });
}
