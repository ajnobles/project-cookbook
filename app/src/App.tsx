import { type CSSProperties, useEffect, useRef, useState } from "react";
import "./css/base.css";
import "./css/App.css";
import {
  addStep,
  createProject,
  loadStartData,
  moveStep,
  openFolder,
  openInApp,
  refreshAll,
  refreshProject,
  removeStep,
  saveSettings,
  setStepStatus,
  type StartData,
} from "./api";
import ErrorBar from "./components/ErrorBar";
import Header from "./components/Header";
import NewProjectDialog from "./components/NewProjectDialog";
import type { Problem } from "./components/ProblemsMenu";
import ProjectList from "./components/ProjectList";
import ProjectPane from "./components/ProjectPane";
import SettingsDialog, { type Settings } from "./components/SettingsDialog";
import Splitter from "./components/Splitter";
import type { Project } from "./generated/Project";
import type { ProjectList as ProjectListData } from "./generated/ProjectList";
import type { ProjectType } from "./generated/ProjectType";
import type { StatusId } from "./generated/StatusId";
import {
  layoutForWidth,
  listLimits,
  listSizeCss,
  type Layout,
  type ListSizes,
  NARROW,
  saveAutoLayout,
  savedAutoLayout,
  savedListSizes,
  saveListSizes,
} from "./layout";

// Started once, here rather than in an effect: in development React's StrictMode runs effects
// twice, and two scans at once would compete for the locks on new project.json files.
const startDataLoading = loadStartData();

/** How long the Open buttons stay off after opening an app, in milliseconds. An app can take
 * several seconds to start, and until then another open could start a second copy of it. */
const OPEN_PAUSE = 10_000;

function App() {
  const [startData, setStartData] = useState<StartData>();
  const [loadError, setLoadError] = useState<string>();
  /** What went wrong with the user's last action, if anything. */
  const [actionError, setActionError] = useState<string>();
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [isOpening, setIsOpening] = useState(false);
  const [layout, setLayout] = useState<Layout>(layoutForWidth);
  const [isListCollapsed, setIsListCollapsed] = useState(false);
  const [selectedFolder, setSelectedFolder] = useState<string>();
  const [listSizes, setListSizes] = useState<ListSizes>(savedListSizes);
  const [isDraggingSplitter, setIsDraggingSplitter] = useState(false);
  const [isNewProjectOpen, setIsNewProjectOpen] = useState(false);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);
  /** Whether resizing the window sets the layout (a setting). */
  const [isAutoLayout, setIsAutoLayout] = useState(savedAutoLayout);

  useEffect(() => {
    startDataLoading.then(setStartData, (error) => setLoadError(String(error)));
  }, []);

  // Save the list sizes when they change, but during a drag only once it ends
  useEffect(() => {
    if (!isDraggingSplitter) saveListSizes(listSizes);
  }, [listSizes, isDraggingSplitter]);

  // Resizing the window past NARROW sets the layout again, replacing a choice made with the
  // button, unless that's turned off in Settings
  useEffect(() => {
    if (!isAutoLayout) return;
    const narrow = window.matchMedia(NARROW);
    const onChange = () => setLayout(layoutForWidth());
    narrow.addEventListener("change", onChange);
    return () => narrow.removeEventListener("change", onChange);
  }, [isAutoLayout]);

  /** Runs something the user asked for, showing its error if it fails. Returns whether it worked. */
  const runAction = async (action: () => Promise<void>): Promise<boolean> => {
    setActionError(undefined);
    try {
      await action();
      return true;
    } catch (error) {
      setActionError(String(error));
      return false;
    }
  };

  /** Like runAction, with the refresh buttons and the status pickers off meanwhile. */
  const runRefresh = async (refresh: () => Promise<void>) => {
    setIsRefreshing(true);
    await runAction(refresh);
    setIsRefreshing(false);
  };

  /** Changes the project list, starting from the newest one rather than the one last drawn. */
  const updateProjectList = (update: (list: ProjectListData) => ProjectListData) =>
    setStartData((data) => data && { ...data, projectList: update(data.projectList) });

  /** Puts a project's new version in the list, in place of the one with the same folder. */
  const replaceProject = (changed: Project) =>
    updateProjectList((list) => ({
      ...list,
      projects: list.projects.map((p) => (p.folder === changed.folder ? changed : p)),
    }));

  const onRefreshAll = () =>
    runRefresh(async () => {
      const list = await refreshAll();
      updateProjectList(() => list);
    });

  const onRefreshProject = (folder: string) =>
    runRefresh(async () => replaceProject(await refreshProject(folder)));

  const onStatusChange = (folder: string, step: string, status: StatusId) =>
    runAction(async () => replaceProject(await setStepStatus(folder, step, status)));

  /** Whether a step is being added, removed or moved. A ref: nothing on screen depends on it. */
  const isChangingSteps = useRef(false);

  /** Adds, removes or moves a step. Ignored while the last one is still being saved, so a
   * double click can't remove a step twice. */
  const changeSteps = async (change: () => Promise<Project>) => {
    if (isChangingSteps.current) return;
    isChangingSteps.current = true;
    await runAction(async () => replaceProject(await change()));
    isChangingSteps.current = false;
  };

  const onAddStep = (folder: string, step: string) => changeSteps(() => addStep(folder, step));

  const onRemoveStep = (folder: string, step: string) =>
    changeSteps(() => removeStep(folder, step));

  const onMoveStep = (folder: string, step: string, to: number) =>
    changeSteps(() => moveStep(folder, step, to));

  /** Makes a new project, adds it to the list in its place by name and selects it. Errors are
   * left to the dialog, which shows them. */
  const onCreateProject = async (
    projectsFolder: string,
    name: string,
    projectTypes: ProjectType[],
    stepIds: string[],
  ): Promise<Project> => {
    const created = await createProject(projectsFolder, name, projectTypes, stepIds);
    updateProjectList((list) => ({
      ...list,
      projects: [...list.projects, created].sort(byName),
    }));
    setSelectedFolder(created.folder);
    return created;
  };

  /** Saves the settings, then reads everything again: the apps, the projects folders and the
   * projects in them. A refused save rejects, for the dialog to show; a failed reload shows in
   * the error bar, as the settings were saved. */
  const onSaveSettings = async (settings: Settings) => {
    await saveSettings(settings.projectsFolders, settings.programs, settings.workflowSettings);
    saveAutoLayout(settings.isAutoLayout);
    setIsAutoLayout(settings.isAutoLayout);
    runRefresh(async () => setStartData(await loadStartData()));
  };

  const onOpen = async (app: string, folder: string) => {
    setIsOpening(true);
    const isOpened = await runAction(() => openInApp(app, folder));
    if (isOpened) await new Promise((resolve) => setTimeout(resolve, OPEN_PAUSE));
    setIsOpening(false);
  };

  const projects = startData?.projectList.projects ?? [];
  const problems: Problem[] = [
    ...(startData?.projectList.problems ?? []).map((text) => ({ text })),
    ...projects.flatMap((project) => project.problems.map((text) => ({ project, text }))),
  ];

  return (
    <div className="app">
      <Header
        onNewProject={() => setIsNewProjectOpen(true)}
        isNewProjectLocked={!startData}
        onSettings={() => setIsSettingsOpen(true)}
        isSettingsLocked={!startData}
        isAutoLayout={isAutoLayout}
        layout={layout}
        onLayoutChange={setLayout}
        problems={problems}
        onSelectProject={setSelectedFolder}
      />
      {isNewProjectOpen && startData && (
        <NewProjectDialog
          projectsFolders={startData.projectsFolders.map((folder) => folder.path)}
          workflowSettings={startData.workflowSettings}
          onCreate={onCreateProject}
          onOpenFolder={openFolder}
          onClose={() => setIsNewProjectOpen(false)}
        />
      )}
      {isSettingsOpen && startData && (
        <SettingsDialog
          projectsFolders={startData.projectsFolders}
          apps={startData.apps}
          workflowSettings={startData.workflowSettings}
          releasedSteps={startData.releasedSteps}
          isAutoLayout={isAutoLayout}
          onSave={onSaveSettings}
          onClose={() => setIsSettingsOpen(false)}
        />
      )}
      {actionError && (
        <ErrorBar message={actionError} onDismiss={() => setActionError(undefined)} />
      )}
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
            onRefresh={onRefreshAll}
            isRefreshing={isRefreshing}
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
            statuses={startData.statuses}
            steps={startData.workflowSettings.steps}
            apps={startData.apps}
            onRefresh={onRefreshProject}
            isRefreshing={isRefreshing}
            onStatusChange={onStatusChange}
            onAddStep={onAddStep}
            onRemoveStep={onRemoveStep}
            onMoveStep={onMoveStep}
            onOpen={onOpen}
            isOpening={isOpening}
          />
        </main>
      )}
    </div>
  );
}

/** Orders projects as the Rust side lists them: by name, ignoring case. */
function byName(a: Project, b: Project): number {
  const nameA = a.name.toLowerCase();
  const nameB = b.name.toLowerCase();
  return nameA < nameB ? -1 : nameA > nameB ? 1 : 0;
}

export default App;
