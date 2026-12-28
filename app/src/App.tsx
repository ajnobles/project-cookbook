import { type CSSProperties, useEffect, useState } from "react";
import "./css/base.css";
import "./css/App.css";
import { loadStartData, type StartData } from "./api";
import Header from "./components/Header";
import type { Problem } from "./components/ProblemsMenu";
import ProjectList from "./components/ProjectList";
import ProjectPane from "./components/ProjectPane";
import Splitter from "./components/Splitter";
import {
  layoutForWidth,
  listLimits,
  listSizeCss,
  type Layout,
  type ListSizes,
  NARROW,
  savedListSizes,
  saveListSizes,
} from "./layout";

// Started once, here rather than in an effect: in development React's StrictMode runs effects
// twice, and two scans at once would compete for the locks on new project.json files.
const startDataLoading = loadStartData();

function App() {
  const [startData, setStartData] = useState<StartData>();
  const [loadError, setLoadError] = useState<string>();
  const [layout, setLayout] = useState<Layout>(layoutForWidth);
  const [isListCollapsed, setIsListCollapsed] = useState(false);
  const [selectedFolder, setSelectedFolder] = useState<string>();
  const [listSizes, setListSizes] = useState<ListSizes>(savedListSizes);
  const [isDraggingSplitter, setIsDraggingSplitter] = useState(false);

  useEffect(() => {
    startDataLoading.then(setStartData, (error) => setLoadError(String(error)));
  }, []);

  // Save the list sizes when they change, but during a drag only once it ends
  useEffect(() => {
    if (!isDraggingSplitter) saveListSizes(listSizes);
  }, [listSizes, isDraggingSplitter]);

  // Resizing the window past NARROW sets the layout again, replacing a choice made with the
  // button. (A setting to turn this off comes with the settings screen.)
  useEffect(() => {
    const narrow = window.matchMedia(NARROW);
    const onChange = () => setLayout(layoutForWidth());
    narrow.addEventListener("change", onChange);
    return () => narrow.removeEventListener("change", onChange);
  }, []);

  const projects = startData?.projectList.projects ?? [];
  const problems: Problem[] = [
    ...(startData?.projectList.problems ?? []).map((text) => ({ text })),
    ...projects.flatMap((project) => project.problems.map((text) => ({ project, text }))),
  ];

  return (
    <div className="app">
      <Header
        layout={layout}
        onLayoutChange={setLayout}
        problems={problems}
        onSelectProject={setSelectedFolder}
      />
      {!startData && (
        <main className="start-message">
          {loadError ? (
            <p role="alert">Couldn't load the projects. {loadError}</p>
          ) : (
            <p className="empty">Loading projects…</p>
          )}
        </main>
      )}
      {startData && (
        <main
          className={`main layout-${layout}${isListCollapsed ? " list-collapsed" : ""}`}
          style={{ "--list-size": listSizeCss(layout, listSizes[layout]) } as CSSProperties}
        >
          <ProjectList
            projects={projects}
            selected={selectedFolder}
            onSelect={setSelectedFolder}
            isCollapsed={isListCollapsed}
            onCollapsedChange={setIsListCollapsed}
            layout={layout}
          />
          {!isListCollapsed && (
            <Splitter
              layout={layout}
              onResize={(size) => setListSizes({ ...listSizes, [layout]: size })}
              onDraggingChange={setIsDraggingSplitter}
              onReset={() => {
                // Back to the default: this layout's saved size is removed, the other's kept
                const sizes = { ...listSizes };
                delete sizes[layout];
                setListSizes(sizes);
              }}
              limits={(box) => listLimits(layout, box)}
            />
          )}
          <ProjectPane
            project={projects.find((project) => project.folder === selectedFolder)}
            workflow={startData.workflow}
            apps={startData.apps}
          />
        </main>
      )}
    </div>
  );
}

export default App;
