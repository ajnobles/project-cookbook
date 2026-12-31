import "../css/icons.css";

interface Props {
  /** Drawn with its shackle open: unlocked. */
  isOpen: boolean;
}

/** A padlock, closed or open, in the text's color. */
export default function LockIcon(props: Props) {
  return (
    <svg className="lock-icon" viewBox="0 0 16 16" aria-hidden="true">
      <rect x="3" y="7" width="10" height="7" rx="1.2" fill="currentColor" />
      <path
        d={props.isOpen ? "M5 7V4.8a3 3 0 0 1 5.8 -1" : "M5 7V4.8a3 3 0 0 1 6 0V7"}
        fill="none"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
      />
    </svg>
  );
}
