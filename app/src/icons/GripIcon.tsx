import "../css/icons.css";

/** Six dots in two columns: a handle to drag something by, in the text's color. */
export default function GripIcon() {
  return (
    <svg className="grip-icon" viewBox="0 0 10 16" aria-hidden="true" fill="currentColor">
      {[4, 8, 12].map((y) => (
        <g key={y}>
          <circle cx="3" cy={y} r="1.2" />
          <circle cx="7" cy={y} r="1.2" />
        </g>
      ))}
    </svg>
  );
}
