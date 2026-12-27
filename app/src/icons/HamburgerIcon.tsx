import "../css/icons.css";

interface Props {
  /** Turned a quarter turn: three upright bars instead of three flat ones. */
  isRotated: boolean;
}

/** Three bars (a "hamburger") in the text's color, flat or turned upright. */
export default function HamburgerIcon(props: Props) {
  return (
    <svg className="hamburger-icon" viewBox="0 0 16 16" aria-hidden="true">
      <g
        transform={props.isRotated ? "rotate(90 8 8)" : undefined}
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
      >
        <line x1="2.5" y1="4" x2="13.5" y2="4" />
        <line x1="2.5" y1="8" x2="13.5" y2="8" />
        <line x1="2.5" y1="12" x2="13.5" y2="12" />
      </g>
    </svg>
  );
}
