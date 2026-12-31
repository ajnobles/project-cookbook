import { type SubmitEvent, type SyntheticEvent, useEffect, useRef, useState } from "react";
import MultiSelectDropdown, { type Option } from "./MultiSelectDropdown";
import type { Project } from "../generated/Project";
import { ProjectType } from "../generated/ProjectType";
import type { WorkflowSettings } from "../generated/WorkflowSettings";
import "../css/NewProjectDialog.css";

/** The project types to choose from, in this order. */
const PROJECT_TYPES: Option<ProjectType>[] = [
  { value: ProjectType.audio, label: "Audio" },
  { value: ProjectType.video, label: "Video" },
  { value: ProjectType.other, label: "Other" },
];

interface Props {
  /** Where the project can go; the first is chosen to start with. */
  projectsFolders: string[];
  /** The workflows to choose from, their steps, and the default, chosen to start with. */
  workflowSettings: WorkflowSettings;
  /** Makes the project, with the steps of a workflow (its id, or null for no steps). Rejects
   * with a message for the user if it can't. */
  onCreate: (
    projectsFolder: string,
    name: string,
    projectTypes: ProjectType[],
    workflow: string | null,
  ) => Promise<Project>;
  /** Shows a folder in the system's file manager. Rejects with a message if it can't. */
  onOpenFolder: (folder: string) => Promise<void>;
  onClose: () => void;
}

/** A dialog over the window for a new project: its name, which projects folder it goes in,
 * its types and the workflow its steps come from. Creating it makes the project's folder with a project.json in it; then the dialog
 * offers to open the folder. */
export default function NewProjectDialog(props: Props) {
  const { steps, workflows, defaultWorkflow } = props.workflowSettings;
  const dialog = useRef<HTMLDialogElement>(null);
  const [name, setName] = useState("");
  const [projectsFolder, setProjectsFolder] = useState(props.projectsFolders[0] ?? "");
  const [projectTypes, setProjectTypes] = useState<ProjectType[]>([]);
  const [workflowId, setWorkflowId] = useState(defaultWorkflow);
  /** What went wrong with the last Create or Open folder. One at a time: each stops at its
   * first problem. */
  const [error, setError] = useState<string>();
  const [isCreating, setIsCreating] = useState(false);
  /** The project once it's made: the dialog then says so instead of showing the form. */
  const [created, setCreated] = useState<Project>();

  // Shown as a modal dialog while this component is on the page: the rest of the window can't
  // be used, and Escape closes it
  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  /** The chosen workflow; none if the settings don't have it (a default that's gone). */
  const workflow = workflows.find((w) => w.id === workflowId);
  const stepNames = new Map(steps.map((step) => [step.id, step.name]));

  const canCreate = name.trim() !== "" && projectTypes.length > 0 && !isCreating;

  const onSubmit = async (e: SubmitEvent) => {
    e.preventDefault(); // the form's own submit would reload the page
    if (!canCreate) return;
    setError(undefined);
    setIsCreating(true);
    try {
      setCreated(await props.onCreate(projectsFolder, name, projectTypes, workflow?.id ?? null));
    } catch (error) {
      setError(String(error));
    }
    setIsCreating(false);
  };

  const onOpenFolder = async (folder: string) => {
    setError(undefined);
    try {
      await props.onOpenFolder(folder);
      props.onClose();
    } catch (error) {
      setError(String(error));
    }
  };

  /** Escape: the parent closes the dialog by removing it, so the browser mustn't close it
   * itself. Ignored while creating, so the result isn't lost. */
  const onCancel = (e: SyntheticEvent) => {
    e.preventDefault();
    if (!isCreating) props.onClose();
  };

  const errorMessage = error && (
    <p className="dialog-error" role="alert">
      {error}
    </p>
  );

  return (
    <dialog
      ref={dialog}
      className="dialog new-project"
      aria-labelledby="new-project-title"
      onCancel={onCancel}
      // The browser may close it anyway (Escape pressed again): then remove it too, or the
      // New project button couldn't open it again
      onClose={props.onClose}
    >
      <h2 id="new-project-title">New project</h2>
      {created ? (
        <>
          <p>
            Created <strong>{created.name}</strong> in {projectsFolder}.
          </p>
          {errorMessage}
          <div className="dialog-buttons">
            <button onClick={() => onOpenFolder(created.folder)}>Open folder</button>
            <button autoFocus onClick={props.onClose}>
              Close
            </button>
          </div>
        </>
      ) : (
        <form onSubmit={onSubmit}>
          <label className="field">
            Project name
            <input
              autoFocus
              value={name}
              onChange={(e) => setName(e.target.value)}
              disabled={isCreating}
            />
          </label>
          <label className="field">
            Projects folder
            <select
              value={projectsFolder}
              onChange={(e) => setProjectsFolder(e.target.value)}
              disabled={isCreating}
            >
              {props.projectsFolders.map((folder) => (
                <option key={folder} value={folder}>
                  {folder}
                </option>
              ))}
            </select>
          </label>
          {/* A div, not a label: the dropdown holds labels of its own */}
          <div className="field">
            Project type
            <MultiSelectDropdown
              options={PROJECT_TYPES}
              selected={projectTypes}
              onChange={setProjectTypes}
              placeholder="Choose at least one"
              ariaLabel="Project type"
              isDisabled={isCreating}
            />
          </div>
          <label className="field">
            Workflow
            <select
              value={workflow?.id ?? ""}
              onChange={(e) => setWorkflowId(e.target.value || null)}
              disabled={isCreating}
            >
              <option value="">None</option>
              {workflows.map((w) => (
                <option key={w.id} value={w.id}>
                  {w.name}
                </option>
              ))}
            </select>
          </label>
          <p className="workflow-preview">
            {workflow && workflow.steps.length > 0
              ? `Steps: ${workflow.steps.map((id) => stepNames.get(id) ?? id).join(", ")}`
              : "The project starts with no steps."}
          </p>
          {errorMessage}
          <div className="dialog-buttons">
            <button type="button" onClick={props.onClose} disabled={isCreating}>
              Cancel
            </button>
            <button type="submit" disabled={!canCreate}>
              Create
            </button>
          </div>
        </form>
      )}
    </dialog>
  );
}
