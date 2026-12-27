import DoubleAngleIcon, { Direction } from "../icons/DoubleAngleIcon";
import { Layout } from "../layout";
import "../css/CollapseButton.css";

interface Props {
  isCollapsed: boolean;
  layout: Layout;
  onCollapsedChange: (isCollapsed: boolean) => void;
}

/** The button that hides or shows the list. Its arrows point the way the list will move. */
export default function CollapseButton(props: Props) {
  const label = props.isCollapsed ? "Show the projects" : "Hide the projects";
  return (
    <button
      className="collapse-button"
      onClick={() => props.onCollapsedChange(!props.isCollapsed)}
      title={label}
      aria-label={label}
    >
      <DoubleAngleIcon direction={collapseDirection(props.layout, props.isCollapsed)} />
    </button>
  );
}

/** Stacked, the list hides upward and shows downward; side by side, left and right. */
function collapseDirection(layout: Layout, isCollapsed: boolean): Direction {
  if (layout === Layout.Stacked) return isCollapsed ? Direction.Down : Direction.Up;
  return isCollapsed ? Direction.Right : Direction.Left;
}
