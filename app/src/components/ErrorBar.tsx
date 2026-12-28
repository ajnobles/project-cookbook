import "../css/ErrorBar.css";

interface Props {
  message: string;
  onDismiss: () => void;
}

/** A bar under the header saying what went wrong with the last thing the user did. */
export default function ErrorBar(props: Props) {
  return (
    <div className="error-bar" role="alert">
      <span className="error-message">{props.message}</span>
      <button onClick={props.onDismiss}>Dismiss</button>
    </div>
  );
}
