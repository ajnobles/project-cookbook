import ProblemsMenu, { type Problem } from "./ProblemsMenu";
import { APP_NAME } from "../appInfo";
import HamburgerIcon from "../icons/HamburgerIcon";
import { Layout } from "../layout";
import "../css/Header.css";

const LAYOUT_NAMES: Record<Layout, string> = {
  [Layout.SideBySide]: "Side by side",
  [Layout.Stacked]: "Stacked",
};

interface Props {
  /** Opens the New project dialog. */
  onNewProject: () => void;
  /** Turns the New project button off, e.g. until the projects folders are known. */
  isNewProjectLocked: boolean;
  /** Opens the Settings dialog. */
  onSettings: () => void;
  /** Turns the Settings button off, e.g. until the settings are read. */
  isSettingsLocked: boolean;
  /** Whether resizing the window switches the layout, for the layout button's text. */
  isAutoLayout: boolean;
  layout: Layout;
  onLayoutChange: (layout: Layout) => void;
  problems: Problem[];
  /** Called with the project's folder. */
  onSelectProject: (folder: string) => void;
}

/** The bar across the top: the title, then New project, Settings, the layout and the problems.
 * Every button keeps its width, so none of them moves when the layout or the count changes. */
export default function Header(props: Props) {
  const isSideBySide = props.layout === Layout.SideBySide;
  const layoutLabel =
    `Layout: ${LAYOUT_NAMES[props.layout]}. Click to switch` +
    (props.isAutoLayout ? " (resizing the window switches it too)." : ".");
  return (
    <header className="header">
      <h1>{APP_NAME}</h1>
      <div className="header-actions">
        <button onClick={props.onNewProject} disabled={props.isNewProjectLocked}>
          New project
        </button>
        <button onClick={props.onSettings} disabled={props.isSettingsLocked}>
          Settings
        </button>
        <button
          className="layout-button"
          onClick={() => props.onLayoutChange(isSideBySide ? Layout.Stacked : Layout.SideBySide)}
          title={layoutLabel}
          aria-label={layoutLabel}
        >
          {/* Upright bars side by side, flat bars stacked: a picture of the current layout */}
          <HamburgerIcon isRotated={isSideBySide} />
        </button>
        <ProblemsMenu problems={props.problems} onSelectProject={props.onSelectProject} />
      </div>
    </header>
  );
}
