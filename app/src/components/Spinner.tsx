import "../css/Spinner.css";

interface Props {
  /** What's going on, for screen readers and as a tooltip: "Saving…". */
  label: string;
}

/** A spinning wheel for work the user has to wait for. It shows only once the work has taken a
 * moment, so quick work doesn't make it flash. */
export default function Spinner(props: Props) {
  return <span className="spinner" role="status" aria-label={props.label} title={props.label} />;
}
