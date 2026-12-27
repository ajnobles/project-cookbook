// The data the window works with, shaped like the JSON the Rust side sends (see
// src-tauri/src: workflow.rs, app.rs, project.rs, project_list.rs). Only the fields the
// window uses so far. Keep them in step with the Rust structs.

export interface Step {
  id: string;
  name: string;
  /** The app this step uses, by id ("reaper"). */
  app: string;
}

export interface Status {
  id: string;
  name: string;
}

export interface Workflow {
  steps: Step[];
  statuses: Status[];
  /** The status of a step a project doesn't mention. */
  defaultStatus: string;
}

/** An app the user works in, e.g. Reaper (not this app). */
// TODO: rename the Rust struct (app.rs: App) to ExternalApp too, in main, after the first GUI
// commit, so both sides use the same name.
export interface ExternalApp {
  id: string;
  name: string;
}

export interface Project {
  /** The folder's name. */
  name: string;
  folder: string;
  metadata: {
    /** Step id -> status id; a step left out has the default status. */
    steps: Record<string, string>;
  };
  /** Things the user should know about this project; empty when all is well. */
  problems: string[];
}

export interface ProjectList {
  projects: Project[];
  /** Problems with the projects folders themselves. */
  problems: string[];
}
