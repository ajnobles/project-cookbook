import RemoveButton from "./RemoveButton";
import StepFile from "./StepFile";
import type { Status } from "../generated/Status";
import type { StatusId } from "../generated/StatusId";
import "../css/StepRow.css";

interface Props {
  stepName: string;
  statusId: StatusId;
  /** The statuses to choose from. */
  statuses: Status[];
  onStatusChange: (status: StatusId) => void;
  /** Turns the status picker and the remove button off, e.g. during a refresh. */
  isLocked: boolean;
  /** The name of the step's app; undefined for a step done outside any app, which has no file and
   * no Open button. */
  appName?: string;
  /** Whether there's a file to open: without one there's no Open button. */
  hasFile: boolean;
  /** The file linked to the step; null for none. */
  file: string | null;
  /** Its full path, for the tooltip. */
  filePath?: string;
  /** Finds the files that can be linked. */
  onListFiles: () => Promise<string[]>;
  onLinkFile: (file: string) => void;
  /** Lets the user pick a file anywhere, and links it. */
  onBrowseFile: () => void;
  onUnlinkFile: () => void;
  /** Opens the project in the step's app. */
  onOpen: () => void;
  /** Turns the Open button off while an app starts. */
  isOpening: boolean;
  onRemove: () => void;
}

/** What a project's step shows in its row (a DragList item): its name, a status picker, an
 * "Open in <App>" button and a remove button, with the step's file under them. The row's status-<id> class sets its color, for
 * the left edge and the status's dot. */
export default function StepRow(props: Props) {
  // The browser gives the choice as plain text: find the status it stands for
  const onChange = (chosen: string) => {
    const status = props.statuses.find((status) => status.id === chosen);
    if (status) props.onStatusChange(status.id);
  };

  return (
    <>
      <span className="step-name">{props.stepName}</span>
      <span className="status">
        <select
          aria-label={`Status of ${props.stepName}`}
          value={props.statusId}
          disabled={props.isLocked}
          onChange={(e) => onChange(e.target.value)}
        >
          {props.statuses.map((status) => (
            <option key={status.id} value={status.id}>
              {status.name}
            </option>
          ))}
        </select>
      </span>
      {props.appName !== undefined && props.hasFile && (
        <button disabled={props.isOpening} onClick={props.onOpen}>
          Open in {props.appName}
        </button>
      )}
      <RemoveButton
        ariaLabel={`Remove ${props.stepName} from this project`}
        title="Remove it from this project"
        isDisabled={props.isLocked}
        onClick={props.onRemove}
      />
      {props.appName !== undefined && (
        <StepFile
          stepName={props.stepName}
          appName={props.appName}
          file={props.file}
          filePath={props.filePath}
          onListFiles={props.onListFiles}
          onLink={props.onLinkFile}
          onBrowse={props.onBrowseFile}
          onUnlink={props.onUnlinkFile}
          isDisabled={props.isLocked}
        />
      )}
    </>
  );
}
