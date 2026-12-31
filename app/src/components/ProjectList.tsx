import { useState } from "react";
import CollapseButton from "./CollapseButton";
import RefreshIcon from "../icons/RefreshIcon";
import WarningIcon from "../icons/WarningIcon";
import type { Layout } from "../layout";
import type { Project } from "../generated/Project";
import "../css/ProjectList.css";

interface Props {
  projects: Project[];
  /** The selected project's folder. */
  selected?: string;
  onSelect: (folder: string) => void;
  onRefresh: () => void;
  /** Turns the refresh button off while a refresh runs. */
  isRefreshing: boolean;
  /** Whether refreshing has to wait, as a project is being saved. */
  isRefreshBlocked: boolean;
  isCollapsed: boolean;
  onCollapsedChange: (isCollapsed: boolean) => void;
  /** Picks the collapse button's arrows: sideways when side by side, up and down when stacked. */
  layout: Layout;
}

/** The list of projects, with a filter. Collapses to a thin strip. */
export default function ProjectList(props: Props) {
  const [filterText, setFilterText] = useState("");

  const collapseButton = (
    <CollapseButton
      isCollapsed={props.isCollapsed}
      layout={props.layout}
      onCollapsedChange={props.onCollapsedChange}
    />
  );

  if (props.isCollapsed) {
    return (
      <nav className="project-list collapsed">
        <div className="pane-title">
          {collapseButton}
          <h2>Projects</h2>
        </div>
      </nav>
    );
  }

  const nameFilter = filterText.trim().toLowerCase();
  const visibleProjects = props.projects.filter((project) =>
    project.name.toLowerCase().includes(nameFilter),
  );
  return (
    <nav className="project-list">
      <div className="pane-title">
        {/* First, so it stays in place when the list collapses */}
        {collapseButton}
        <h2>Projects</h2>
        <button
          className={props.isRefreshBlocked ? "busy" : undefined}
          disabled={props.isRefreshing}
          onClick={props.onRefresh}
          title="Refresh the list"
          aria-label="Refresh the list"
        >
          <RefreshIcon />
        </button>
      </div>
      <input
        type="search"
        placeholder="Filter"
        aria-label="Filter projects"
        value={filterText}
        onChange={(e) => setFilterText(e.target.value)}
      />
      <ul>
        {visibleProjects.map((project) => (
          <li key={project.folder}>
            <button
              className={[
                project.folder === props.selected && "selected",
                project.problems.length > 0 && "has-problems",
              ]
                .filter(Boolean)
                .join(" ")}
              aria-current={project.folder === props.selected}
              title={project.problems.join("\n") || undefined}
              onClick={() => props.onSelect(project.folder)}
            >
              <span className="project-name">{project.name}</span>
              {project.problems.length > 0 && (
                <span className="problem-mark">
                  <WarningIcon />
                </span>
              )}
            </button>
          </li>
        ))}
      </ul>
      {visibleProjects.length === 0 && (
        <p className="empty">{props.projects.length === 0 ? "No projects found." : "No match."}</p>
      )}
    </nav>
  );
}
