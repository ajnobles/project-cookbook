import CrossIcon from "../icons/CrossIcon";
import "../css/RemoveButton.css";

interface Props {
  /** What it removes, for screen readers: "Remove Mix from this project". */
  ariaLabel: string;
  title: string;
  isDisabled: boolean;
  onClick: () => void;
}

/** A small × at the end of a row, which takes the row out of its list. */
export default function RemoveButton(props: Props) {
  return (
    <button
      type="button"
      className="remove-button"
      aria-label={props.ariaLabel}
      title={props.title}
      disabled={props.isDisabled}
      onClick={props.onClick}
    >
      <CrossIcon />
    </button>
  );
}
