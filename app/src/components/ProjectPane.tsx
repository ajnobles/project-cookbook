import RefreshIcon from "../icons/RefreshIcon";
import WarningIcon from "../icons/WarningIcon";
import StepRow from "./StepRow";
import type { ExternalApp } from "../generated/ExternalApp";
import type { Project } from "../generated/Project";
import type { Status } from "../generated/Status";
import type { StatusId } from "../generated/StatusId";
import "../css/ProjectPane.css";

interface Props {
  project?: Project;
  /** The statuses a step can have. */
  statuses: Status[];
  apps: ExternalApp[];
  /** Called with the project's folder. */
  onRefresh: (folder: string) => void;
  /** Turns the refresh button and the status pickers off while a refresh runs. */
  isRefreshing: boolean;
  /** Called with the project's folder, the step and its new status. */
  onStatusChange: (folder: string, step: string, status: StatusId) => void;
  /** Called with the app's id and the project's folder. */
  onOpen: (app: string, folder: string) => void;
  /** Turns the Open buttons off while an app starts. */
  isOpening: boolean;
}

/** One project: its own steps, each with a status picker and an "Open in <App>" button. */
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
      {project.metadata.steps.length === 0 ? (
        <p className="empty">This project has no steps yet.</p>
      ) : (
        <ul className="steps">
          {project.metadata.steps.map((step) => (
            <StepRow
              key={step.id}
              stepName={step.name}
              statusId={step.status}
              statuses={props.statuses}
              onStatusChange={(status) => props.onStatusChange(project.folder, step.id, status)}
              isStatusLocked={props.isRefreshing}
              // A step done outside any app gets no Open button
              appName={step.app === null ? undefined : (appNames.get(step.app) ?? step.app)}
              onOpen={() => step.app !== null && props.onOpen(step.app, project.folder)}
              isOpening={props.isOpening}
            />
          ))}
        </ul>
      )}
    </section>
  );
}
