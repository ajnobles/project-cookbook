// The calls to the Rust side: one function per command in src-tauri/src/main.rs. A command that
// fails rejects with its message, a string made for the user.

import { invoke } from "@tauri-apps/api/core";
import type { ExternalApp, ProjectList, Workflow } from "./types";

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
