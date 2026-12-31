import RemoveButton from "./RemoveButton";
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
  /** The step's app, or undefined for no Open button: the step is done outside any app, or the
   * project has no file to open. */
  appName?: string;
  /** Opens the project in the step's app. */
  onOpen: () => void;
  /** Turns the Open button off while an app starts. */
  isOpening: boolean;
  onRemove: () => void;
}

/** What a project's step shows in its row (a DragList item): its name, a status picker, an
 * "Open in <App>" button and a remove button. The row's status-<id> class sets its color, for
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
      {props.appName !== undefined && (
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
    </>
  );
}
