import { type ReactNode, useEffect, useRef, useState } from "react";
import { PROJECT_TYPES } from "../projectTypes";
import type { Metadata } from "../generated/Metadata";
import type { ProjectType } from "../generated/ProjectType";
import type { StatusId } from "../generated/StatusId";
import "../css/RebuildDialog.css";

interface Props {
  /** What's in project.json now. */
  metadata: Metadata;
  statusName: (id: StatusId) => string;
  /** Called with what to leave out of the new project.json: project types, and steps by id. */
  onRebuild: (leaveOutTypes: ProjectType[], leaveOutSteps: string[]) => void;
  /** Cancel or Escape. May be called again as the dialog closes. */
  onCancel: () => void;
}

/** Asks what to keep from a project's project.json before it's rebuilt: its types and its steps,
 * each with a checkbox. The project file, and what was read from it, isn't kept. */
export default function RebuildDialog(props: Props) {
  const { projectTypes, projectFile, steps } = props.metadata;
  const dialog = useRef<HTMLDialogElement>(null);
  // What's left out rather than what's kept: everything is kept until the user says otherwise
  const [leaveOutTypes, setLeaveOutTypes] = useState<ProjectType[]>([]);
  const [leaveOutSteps, setLeaveOutSteps] = useState<string[]>([]);

  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  /** Closes the dialog, which gives the focus back to where it was, then reports the answer. */
  const answer = (report: () => void) => {
    dialog.current?.close();
    report();
  };

  const keepAll = () => {
    setLeaveOutTypes([]);
    setLeaveOutSteps([]);
  };

  const keepNone = () => {
    setLeaveOutTypes(projectTypes);
    setLeaveOutSteps(steps.map((step) => step.id));
  };

  const checkbox = (key: string, isKept: boolean, onToggle: () => void, label: ReactNode) => (
    <li key={key}>
      <label className="checkbox">
        <input type="checkbox" checked={isKept} onChange={onToggle} />
        {label}
      </label>
    </li>
  );

  /** A project needs a type. One the app found, rather than made, has none to keep. */
  const needsType = projectTypes.length > 0 && leaveOutTypes.length === projectTypes.length;

  const hasItems = projectTypes.length > 0 || steps.length > 0;

  return (
    <dialog
      ref={dialog}
      className="dialog rebuild"
      aria-labelledby="rebuild-title"
      aria-describedby="rebuild-text"
      onClose={props.onCancel}
    >
      <h2 id="rebuild-title">Rebuild project metadata</h2>
      <p id="rebuild-text">
        A new project.json will be made from what's in the project's folder.
        {projectFile && (
          <>
            {" "}
            <strong>{projectFile.file}</strong> is gone, so it won't be listed, nor what was read
            from it (tempo, sample rate and tracks).
          </>
        )}
        {hasItems && " Choose what else to keep:"}
      </p>
      {hasItems && (
        <>
          <div className="rebuild-select">
            <button type="button" onClick={keepAll}>
              Select all
            </button>
            <button type="button" onClick={keepNone}>
              Select none
            </button>
          </div>
          <div className="rebuild-items">
            {projectTypes.length > 0 && (
              <section>
                <h3>Project types</h3>
                <ul>
                  {projectTypes.map((type) =>
                    checkbox(
                      type,
                      !leaveOutTypes.includes(type),
                      () => setLeaveOutTypes(toggled(leaveOutTypes, type)),
                      PROJECT_TYPES.find((option) => option.value === type)?.label ?? type,
                    ),
                  )}
                </ul>
                {needsType && (
                  <p className="rebuild-needs-type" role="status">
                    Keep at least one project type.
                  </p>
                )}
              </section>
            )}
            {steps.length > 0 && (
              <section>
                <h3>Steps</h3>
                <ul>
                  {steps.map((step) =>
                    checkbox(
                      step.id,
                      !leaveOutSteps.includes(step.id),
                      () => setLeaveOutSteps(toggled(leaveOutSteps, step.id)),
                      <>
                        {step.name}
                        <span className="rebuild-status">{props.statusName(step.status)}</span>
                      </>,
                    ),
                  )}
                </ul>
              </section>
            )}
          </div>
        </>
      )}
      <div className="dialog-buttons">
        <button type="button" onClick={() => answer(props.onCancel)}>
          Cancel
        </button>
        <button
          type="button"
          disabled={needsType}
          onClick={() => answer(() => props.onRebuild(leaveOutTypes, leaveOutSteps))}
        >
          Rebuild
        </button>
      </div>
    </dialog>
  );
}

/** A copy of `list` without `item`, or with it added if it wasn't there. */
function toggled<T>(list: T[], item: T): T[] {
  return list.includes(item) ? list.filter((other) => other !== item) : [...list, item];
}
