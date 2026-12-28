// The calls to the Rust side: one function per command in src-tauri/src/main.rs. A command that
// fails rejects with its message, a string made for the user.

import { invoke } from "@tauri-apps/api/core";
import type { AppId } from "./generated/AppId";
import type { ExternalApp } from "./generated/ExternalApp";
import type { Project } from "./generated/Project";
import type { ProjectList } from "./generated/ProjectList";
import type { StatusId } from "./generated/StatusId";
import type { StepId } from "./generated/StepId";
import type { Workflow } from "./generated/Workflow";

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
  workflow: Workflow;
  apps: ExternalApp[];
  projectList: ProjectList;
}

/** The workflow, the apps and all projects. Fails if any of them can't be read. */
export async function loadStartData(): Promise<StartData> {
  const [workflow, apps, projectList] = await Promise.all([
    invoke<Workflow>("workflow"),
    invoke<ExternalApp[]>("apps"),
    invokeInTurn<ProjectList>("list_projects"),
  ]);
  return { workflow, apps, projectList };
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
export function setStepStatus(folder: string, step: StepId, status: StatusId): Promise<Project> {
  return invokeInTurn("set_step_status", { folder, step, status });
}

/** Opens a project's file in an app, by the app's id. */
export function openInApp(app: AppId, folder: string): Promise<void> {
  return invoke("open_in_app", { app, folder });
}
