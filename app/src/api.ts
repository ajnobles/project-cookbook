// The calls to the Rust side: one function per command in src-tauri/src/main.rs. A command that
// fails rejects with its message, a string made for the user.

import { invoke } from "@tauri-apps/api/core";
import type { AppId } from "./generated/AppId";
import type { ExternalApp } from "./generated/ExternalApp";
import type { Project } from "./generated/Project";
import type { ProjectList } from "./generated/ProjectList";
import type { Workflow } from "./generated/Workflow";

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
    invoke<ProjectList>("list_projects"),
  ]);
  return { workflow, apps, projectList };
}

/** All projects, re-reading every project file. */
export function refreshAll(): Promise<ProjectList> {
  return invoke("refresh_all");
}

/** One project, re-reading its project file. */
export function refreshProject(folder: string): Promise<Project> {
  return invoke("refresh_project", { folder });
}

/** Opens a project's file in an app, by the app's id. */
export function openInApp(app: AppId, folder: string): Promise<void> {
  return invoke("open_in_app", { app, folder });
}
