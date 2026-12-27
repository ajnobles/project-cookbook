// Made-up data for working on the layout before the window talks to the Rust side.
// Step 5 replaces it with the real commands (workflow, apps, list_projects).

import type { ExternalApp, ProjectList, Workflow } from "./types";

export const workflow: Workflow = {
  steps: [
    { id: "setup", name: "Set up", app: "reaper" },
    { id: "record", name: "Record", app: "reaper" },
    { id: "mix", name: "Mix", app: "reaper" },
    { id: "export", name: "Export", app: "reaper" },
  ],
  statuses: [
    { id: "not-started", name: "Not started" },
    { id: "in-progress", name: "In progress" },
    { id: "needs-review", name: "Needs review" },
    { id: "done", name: "Done" },
  ],
  defaultStatus: "not-started",
};

export const apps: ExternalApp[] = [{ id: "reaper", name: "Reaper" }];

export const projectList: ProjectList = {
  projects: [
    {
      name: "Autumn Song",
      folder: "D:/Audio Projects/Demo/Autumn Song",
      metadata: { steps: { setup: "done", record: "in-progress" } },
      problems: [],
    },
    {
      name: "Blue Room",
      folder: "D:/Audio Projects/Demo/Blue Room",
      metadata: { steps: { setup: "done", record: "done", mix: "needs-review" } },
      problems: [],
    },
    {
      name: "Covers 2026",
      folder: "D:/Audio Projects/Demo/Covers 2026",
      metadata: { steps: {} },
      problems: ["Couldn't read Covers 2026.RPP: access is denied.",
                 "Couldn't read Covers 2026.RPP: access is denied.",
      ],
    },
    {
      name: "Last Light",
      folder: "D:/Audio Projects/Demo/Last Light",
      metadata: { steps: { setup: "done", record: "done", mix: "done", export: "done" } },
      problems: [],
    },
  ],
  problems: ["Projects folder not found: E:/Archive (is the drive connected?)"],
};
