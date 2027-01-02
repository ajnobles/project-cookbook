import { type ReactNode, useEffect, useRef, useState } from "react";
import { audioText } from "../audioText";
import { fileText } from "../filePath";
import { PROJECT_TYPES } from "../projectTypes";
import type { Metadata } from "../generated/Metadata";
import { ProjectType } from "../generated/ProjectType";
import type { StatusId } from "../generated/StatusId";
import "../css/RebuildDialog.css";

interface Props {
  /** What's in project.json now. */
  metadata: Metadata;
  /** The linked files that aren't there, as the steps' links have them. */
  missingFiles: string[];
  statusName: (id: StatusId) => string;
  /** Called with what to leave out of the new project.json: project types, the audio settings,
   * and steps by id. */
  onRebuild: (
    leaveOutTypes: ProjectType[],
    leaveOutAudio: boolean,
    leaveOutSteps: string[],
  ) => void;
  /** Cancel or Escape. May be called again as the dialog closes. */
  onCancel: () => void;
}

/** Asks what to keep from a project's project.json before it's rebuilt: its types, its audio
 * settings and its steps, each with a checkbox. Steps keep their linked files, which are read again. */
export default function RebuildDialog(props: Props) {
  const { projectTypes, settings, steps } = props.metadata;
  const dialog = useRef<HTMLDialogElement>(null);
  // What's left out rather than what's kept: everything is kept until the user says otherwise
  const [leaveOutTypes, setLeaveOutTypes] = useState<ProjectType[]>([]);
  const [leaveOutAudio, setLeaveOutAudio] = useState(false);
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
    setLeaveOutAudio(false);
    setLeaveOutSteps([]);
  };

  const keepNone = () => {
    setLeaveOutTypes(projectTypes);
    setLeaveOutAudio(settings.audio !== null);
    setLeaveOutSteps(steps.map((step) => step.id));
  };

  const checkbox = (
    key: string,
    isKept: boolean,
    onToggle: () => void,
    label: ReactNode,
    isDisabled = false,
  ) => (
    <li key={key}>
      <label className="checkbox">
        <input type="checkbox" checked={isKept} onChange={onToggle} disabled={isDisabled} />
        {label}
      </label>
    </li>
  );

  /** Every type is unticked: worth a warning, but allowed. */
  const losesTypes = projectTypes.length > 0 && leaveOutTypes.length === projectTypes.length;

  /** Audio settings go with the audio type. */
  const losesAudioType =
    leaveOutTypes.includes(ProjectType.audio) || !projectTypes.includes(ProjectType.audio);

  const hasItems = projectTypes.length > 0 || settings.audio !== null || steps.length > 0;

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
        A new project.json will be made from what you keep and the files linked to the steps.
        {props.missingFiles.length > 0 && (
          <>
            {" "}
            What was read from missing files (
            <strong>{props.missingFiles.map(fileText).join(", ")}</strong>) won't be kept, but the
            steps stay linked to them.
          </>
        )}
        {hasItems && " Choose what to keep:"}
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
                {losesTypes && (
                  <p className="dialog-warning" role="status">
                    The project will have no type.
                  </p>
                )}
              </section>
            )}
            {settings.audio && (
              <section>
                <h3>Settings</h3>
                <ul>
                  {checkbox(
                    "audio",
                    !leaveOutAudio && !losesAudioType,
                    () => setLeaveOutAudio(!leaveOutAudio),
                    <>
                      Audio
                      <span className="rebuild-status">
                        {audioText(settings.audio.tempo, settings.audio.timeSignature) || "Not set"}
                      </span>
                    </>,
                    losesAudioType,
                  )}
                </ul>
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
          onClick={() => answer(() => props.onRebuild(leaveOutTypes, leaveOutAudio, leaveOutSteps))}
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
