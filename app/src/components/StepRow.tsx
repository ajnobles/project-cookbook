import type { Status } from "../generated/Status";
import "../css/StepRow.css";

interface Props {
  stepName: string;
  status: Status;
  appName: string;
  /** Opens the project in the step's app. */
  onOpen: () => void;
  /** Turns the Open button off while an app starts. */
  isOpening: boolean;
}

/** One step of a project: its name, its status and an "Open in <App>" button. The row's
 * status-<id> class sets its color, for the left edge and the status's dot. */
export default function StepRow(props: Props) {
  return (
    <li className={`step status-${props.status.id}`}>
      <span className="step-name">{props.stepName}</span>
      <span className="status">{props.status.name}</span>
      <button disabled={props.isOpening} onClick={props.onOpen}>
        Open in {props.appName}
      </button>
    </li>
  );
}
