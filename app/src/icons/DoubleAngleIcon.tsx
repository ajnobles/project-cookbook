import "../css/icons.css";

/** Which way the doubled angle points. Each value is also its name as text. */
export enum Direction {
  Left = "left",
  Right = "right",
  Up = "up",
  Down = "down",
}

interface Props {
  direction: Direction;
}

// The icon is drawn once, pointing left, centered in a 10 x 10 square, and turned around the
// square's middle for the other directions, so it's symmetric and centered every way (a font's
// « » can come out lopsided at small sizes, and off-center when turned).
const TURN: Record<Direction, number> = {
  [Direction.Left]: 0,
  [Direction.Up]: 90,
  [Direction.Right]: 180,
  [Direction.Down]: 270,
};

/** A doubled angle («) in the text's color, e.g. for collapse and expand buttons. */
export default function DoubleAngleIcon(props: Props) {
  return (
    <svg className="double-angle-icon" viewBox="0 0 10 10" aria-hidden="true">
      <g
        transform={`rotate(${TURN[props.direction]} 5 5)`}
        fill="none"
        stroke="currentColor"
        strokeWidth="1.3"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        <polyline points="5,2 2,5 5,8" />
        <polyline points="8,2 5,5 8,8" />
      </g>
    </svg>
  );
}
