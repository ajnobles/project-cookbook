import RefreshIcon from "../icons/RefreshIcon";
import WarningIcon from "../icons/WarningIcon";
import StepRow from "./StepRow";
import type { AppId } from "../generated/AppId";
import type { ExternalApp } from "../generated/ExternalApp";
import type { Project } from "../generated/Project";
import type { StatusId } from "../generated/StatusId";
import type { StepId } from "../generated/StepId";
import type { Workflow } from "../generated/Workflow";
import "../css/ProjectPane.css";

interface Props {
  project?: Project;
  workflow: Workflow;
  apps: ExternalApp[];
  /** Called with the project's folder. */
  onRefresh: (folder: string) => void;
  /** Turns the refresh button and the status pickers off while a refresh runs. */
  isRefreshing: boolean;
  /** Called with the project's folder, the step and its new status. */
  onStatusChange: (folder: string, step: StepId, status: StatusId) => void;
  /** Called with the app's id and the project's folder. */
  onOpen: (app: AppId, folder: string) => void;
  /** Turns the Open buttons off while an app starts. */
  isOpening: boolean;
}

/** One project: its steps, each with a status picker and an "Open in <App>" button. */
export default function ProjectPane(props: Props) {
  const project = props.project;
  if (!project) {
    return (
      <section className="project-pane">
        <p className="empty">Choose a project.</p>
      </section>
    );
  }

  // Looked up by id once, not once per step
  const appNames = new Map(props.apps.map((app) => [app.id, app.name]));

  return (
    <section className="project-pane">
      <div className="pane-title">
        <h2 className="project-title">
          {project.problems.length > 0 && (
            <span className="problem-mark" title={project.problems.join("\n")}>
              <WarningIcon />
            </span>
          )}
          {project.name}
        </h2>
        <button
          disabled={props.isRefreshing}
          onClick={() => props.onRefresh(project.folder)}
          title="Refresh this project"
          aria-label="Refresh this project"
        >
          <RefreshIcon />
        </button>
      </div>
      <ul className="steps">
        {props.workflow.steps.map((step) => {
          // A step left out of project.json is in the workflow's default status
          const statusId = project.metadata.steps[step.id] ?? props.workflow.defaultStatus;
          return (
            <StepRow
              key={step.id}
              stepName={step.name}
              statusId={statusId}
              statuses={props.workflow.statuses}
              onStatusChange={(status) => props.onStatusChange(project.folder, step.id, status)}
              isStatusLocked={props.isRefreshing}
              appName={appNames.get(step.app) ?? step.app}
              onOpen={() => props.onOpen(step.app, project.folder)}
              isOpening={props.isOpening}
            />
          );
        })}
      </ul>
    </section>
  );
}
