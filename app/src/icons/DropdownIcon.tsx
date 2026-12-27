import "../css/icons.css";

/** A small downward angle in the text's color, for buttons that open a list. */
export default function DropdownIcon() {
  return (
    <svg className="dropdown-icon" viewBox="0 0 10 10" aria-hidden="true">
      <polyline
        points="2,3.5 5,6.5 8,3.5"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.3"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
