import "../css/icons.css";

/** A circular arrow (refresh) in the text's color. */
export default function RefreshIcon() {
  return (
    <svg className="refresh-icon" viewBox="0 0 16 16" aria-hidden="true">
      <g
        fill="none"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        {/* Most of a circle, clockwise from 3 o'clock round to about half past one */}
        <path d="M13.25 8A5.25 5.25 0 1 1 11.71 4.29" />
        {/* The arrowhead at its end */}
        <polyline points="11.71,1.5 11.71,4.29 8.9,4.29" />
      </g>
    </svg>
  );
}
