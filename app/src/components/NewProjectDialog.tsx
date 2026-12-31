import { type SubmitEvent, type SyntheticEvent, useEffect, useRef, useState } from "react";
import ConfirmDialog from "./ConfirmDialog";
import FilterDropdown from "./FilterDropdown";
import MultiSelectDropdown, { type Option } from "./MultiSelectDropdown";
import StepListEditor from "./StepListEditor";
import type { Project } from "../generated/Project";
import { ProjectType } from "../generated/ProjectType";
import type { Workflow } from "../generated/Workflow";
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
  /** The workflows to choose from, their steps, and the default, whose steps the list starts with. */
  workflowSettings: WorkflowSettings;
  /** Makes the project, with these steps (by id, in order; may be empty). Rejects with a
   * message for the user if it can't. */
  onCreate: (
    projectsFolder: string,
    name: string,
    projectTypes: ProjectType[],
    stepIds: string[],
  ) => Promise<Project>;
  /** Shows a folder in the system's file manager. Rejects with a message if it can't. */
  onOpenFolder: (folder: string) => Promise<void>;
  onClose: () => void;
}

/** A dialog over the window for a new project: its name, which projects folder it goes in,
 * its types and its steps. The steps start as the default workflow's and can be changed for this project.
 * Creating it makes the project's folder with a project.json in it; then the dialog offers to
 * open the folder. */
export default function NewProjectDialog(props: Props) {
  const { steps, workflows, defaultWorkflow } = props.workflowSettings;
  const dialog = useRef<HTMLDialogElement>(null);
  const nameInput = useRef<HTMLInputElement>(null);
  const [name, setName] = useState("");
  const [projectsFolder, setProjectsFolder] = useState(props.projectsFolders[0] ?? "");
  const [projectTypes, setProjectTypes] = useState<ProjectType[]>([]);
  /** The steps last filled in from a workflow, by id: at first the default workflow's, if there
   * is one. The list has changes of the user's when it differs from these. */
  const [workflowSteps, setWorkflowSteps] = useState<string[]>(
    () => workflows.find((w) => w.id === defaultWorkflow)?.steps ?? [],
  );
  /** The new project's steps, by id. */
  const [stepIds, setStepIds] = useState(workflowSteps);
  /** A workflow picked while the steps had changes, until the user says whether to replace
   * them. */
  const [pendingWorkflow, setPendingWorkflow] = useState<Workflow>();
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
    nameInput.current?.focus(); // showModal may focus the scrolling fields instead
  }, []);

  /** Fills the list with a workflow's steps, in place of the ones there. */
  const applyWorkflow = (workflow: Workflow) => {
    setWorkflowSteps(workflow.steps);
    setStepIds(workflow.steps);
    setPendingWorkflow(undefined);
  };

  /** Asks first if the user's changes to the steps would be lost. */
  const onPickWorkflow = (workflow: Workflow) => {
    const isChanged = stepIds.join() !== workflowSteps.join();
    if (isChanged && stepIds.length > 0) setPendingWorkflow(workflow);
    else applyWorkflow(workflow);
  };

  const canCreate = name.trim() !== "" && projectTypes.length > 0 && !isCreating;

  const onSubmit = async (e: SubmitEvent) => {
    e.preventDefault(); // the form's own submit would reload the page
    if (!canCreate) return;
    setError(undefined);
    setIsCreating(true);
    try {
      setCreated(await props.onCreate(projectsFolder, name, projectTypes, stepIds));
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
    <>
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
            <div className="new-project-fields">
              <label className="field">
                Project name
                <input
                  ref={nameInput}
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
              {/* A div, not a label: the list holds buttons of its own */}
              <div className="field">
                Steps
                <span className="hint">
                  Add, remove or drag steps, or fill the list from a workflow.
                </span>
                <StepListEditor
                  steps={steps}
                  stepIds={stepIds}
                  onChange={setStepIds}
                  owner="this project"
                  isLocked={isCreating}
                >
                  {workflows.length > 0 && (
                    <FilterDropdown
                      options={workflows.map((w) => ({ value: w, label: w.name }))}
                      onPick={onPickWorkflow}
                      placeholder="Select a workflow…"
                      ariaLabel="Fill the steps from a workflow"
                      isDisabled={isCreating}
                    />
                  )}
                </StepListEditor>
              </div>
            </div>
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
      {pendingWorkflow && (
        <ConfirmDialog
          title="Replace the steps?"
          confirmLabel="Replace steps"
          onConfirm={() => applyWorkflow(pendingWorkflow)}
          onCancel={() => setPendingWorkflow(undefined)}
        >
          The steps of <strong>{pendingWorkflow.name}</strong> will replace the ones in the list,
          including the changes you made.
        </ConfirmDialog>
      )}
    </>
  );
}
