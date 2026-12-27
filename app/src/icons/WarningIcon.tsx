import "../css/icons.css";

/** A warning sign (a triangle with "!") in the text's color. */
export default function WarningIcon() {
  return (
    <svg className="warning-icon" viewBox="0 0 16 16" aria-hidden="true">
      <path
        d="M8 1.75 14.75 13.75H1.25Z"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinejoin="round"
      />
      <path d="M8 6v3.75" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
      <circle cx="8" cy="11.75" r="0.85" fill="currentColor" />
    </svg>
  );
}
