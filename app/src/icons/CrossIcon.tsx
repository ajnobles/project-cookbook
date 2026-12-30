import "../css/icons.css";

/** An X (remove, take out) in the text's color. */
export default function CrossIcon() {
  return (
    <svg className="cross-icon" viewBox="0 0 16 16" aria-hidden="true">
      <path
        d="M4 4L12 12M12 4L4 12"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
      />
    </svg>
  );
}
