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

/** The last call that may write each project's project.json, by the project's folder, settled
 * whether it worked or not. */
const lastWrites = new Map<string, Promise<unknown>>();

/** The last call that may write any project's project.json, e.g. refreshing the list. */
let lastListWrite: Promise<unknown> = Promise.resolve();

/** Calls a command that may write one project's project.json once the calls before it that may
 * write it have finished. Two at once would compete for the project's lock, and the older answer
 * could arrive last. Other projects' calls don't wait for it. */
function invokeForProject<T>(
  command: string,
  args: { folder: string } & Record<string, unknown>,
): Promise<T> {
  const before = Promise.all([lastWrites.get(args.folder), lastListWrite]);
  const result = before.then(() => invoke<T>(command, args));
  lastWrites.set(args.folder, result.catch(() => {})); // the caller handles the error
  return result;
}

/** Like invokeForProject, for a command that may write any project's project.json or changes the
 * list: it waits for every project's calls, and later calls for any project wait for it. */
function invokeForList<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const before = Promise.all([...lastWrites.values(), lastListWrite]);
  const result = before.then(() => invoke<T>(command, args));
  lastListWrite = result.catch(() => {});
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

/** The statuses, the settings and all projects. Fails if any of them can't be read. A reload
 * re-reads every project file too, so what's wrong with them still shows; the start doesn't, so
 * the window opens sooner. */
export async function loadStartData(isReload = false): Promise<StartData> {
  const [statuses, workflowSettings, releasedSteps, apps, projectsFolders, projectList] =
    await Promise.all([
      invoke<Status[]>("statuses"),
      invoke<WorkflowSettings>("workflow_settings"),
      invoke<string[]>("released_steps"),
      invoke<ExternalApp[]>("apps"),
      invoke<ProjectsFolder[]>("projects_folders"),
      isReload ? refreshAll() : invokeForList<ProjectList>("list_projects"),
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
  return invokeForList("refresh_all");
}

/** One project, re-reading its project file. */
export function refreshProject(folder: string): Promise<Project> {
  return invokeForProject("refresh_project", { folder });
}

/** Sets a step's status and saves it. Returns the project as saved. */
export function setStepStatus(folder: string, step: string, status: StatusId): Promise<Project> {
  return invokeForProject("set_step_status", { folder, step, status });
}

/** Adds a step from the settings, by its id, to the end of a project's steps. Like the two
 * below, it saves the change and returns the project as saved. */
export function addStep(folder: string, step: string): Promise<Project> {
  return invokeForProject("add_step", { folder, step });
}

/** Takes a step out of a project, with its status. */
export function removeStep(folder: string, step: string): Promise<Project> {
  return invokeForProject("remove_step", { folder, step });
}

/** Moves a step to another place in a project's steps, counted from 0. */
export function moveStep(folder: string, step: string, to: number): Promise<Project> {
  return invokeForProject("move_step", { folder, step, to });
}

/** The names of the files in a project's folder that an app (by its id) opens. Only reads. */
export function projectFiles(folder: string, app: string): Promise<string[]> {
  return invoke("project_files", { folder, app });
}

/** Links a file to a project's step, in place of any it had: a full path, or relative to the
 * project's folder. Like unlinkFile, it saves the change and returns the project as saved. */
export function linkFile(folder: string, step: string, file: string): Promise<Project> {
  return invokeForProject("link_file", { folder, step, file });
}

/** Takes the link to a file off a project's step. The file isn't touched. */
export function unlinkFile(folder: string, step: string): Promise<Project> {
  return invokeForProject("unlink_file", { folder, step });
}

/** Adds a type to a project, or takes it away along with its settings. Like the two below, it saves the change and
 * returns the project as saved. */
export function setProjectType(
  folder: string,
  projectType: ProjectType,
  isOn: boolean,
): Promise<Project> {
  return invokeForProject("set_project_type", { folder, projectType, isOn });
}

/** Sets a project's tempo from what the user typed; empty clears it. Rejects with a message if
 * it isn't a tempo. */
export function setTempo(folder: string, tempo: string): Promise<Project> {
  return invokeForProject("set_tempo", { folder, tempo });
}

/** Sets a project's time signature, the same way. */
export function setTimeSignature(folder: string, timeSignature: string): Promise<Project> {
  return invokeForProject("set_time_signature", { folder, timeSignature });
}

/** Rebuilds a project's project.json from what's in its folder, keeping its types, audio
 * settings and steps except what's to be left out (steps by id). */
export function rebuildMetadata(
  folder: string,
  leaveOutTypes: ProjectType[],
  leaveOutAudio: boolean,
  leaveOutSteps: string[],
): Promise<Project> {
  return invokeForProject("rebuild_metadata", {
    folder,
    leaveOutTypes,
    leaveOutAudio,
    leaveOutSteps,
  });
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
  return invokeForList("create_project", { projectsFolder, name, projectTypes, stepIds });
}

/** Shows a folder in the system's file manager. */
export function openFolder(folder: string): Promise<void> {
  return invoke("open_folder", { folder });
}

/** Opens the file linked to a project's step, in the step's app. */
export function openStepFile(folder: string, step: string): Promise<void> {
  return invoke("open_step_file", { folder, step });
}
