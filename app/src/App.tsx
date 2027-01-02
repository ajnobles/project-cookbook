import { type CSSProperties, useEffect, useState } from "react";
import "./css/base.css";
import "./css/App.css";
import {
  addStep,
  createProject,
  linkFile,
  loadStartData,
  moveStep,
  openFolder,
  openStepFile,
  projectFiles,
  rebuildMetadata,
  refreshAll,
  refreshProject,
  removeStep,
  saveSettings,
  setProjectType,
  setStepStatus,
  setTempo,
  setTimeSignature,
  type StartData,
  unlinkFile,
} from "./api";
import { clickDone } from "./clickDone";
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
import { pickAppFile } from "./pickAppFile";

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
  /** Whether the whole list is being read again. */
  const [isRefreshing, setIsRefreshing] = useState(false);
  /** The projects being saved or refreshed: what to say about it, by the project's folder. Until
   * it's done, anything else the user does to that project is ignored, as its steps are about to
   * change. Other projects can be changed meanwhile. */
  const [busyProjects, setBusyProjects] = useState<Record<string, string>>({});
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

  /** Runs something and shows its error if it fails. Returns whether it worked. What the user
   * asks for clears the last error first; refreshing a project when it's selected doesn't. */
  const runAction = async (action: () => Promise<void>): Promise<boolean> => {
    try {
      await action();
      return true;
    } catch (error) {
      setActionError(String(error));
      return false;
    }
  };

  /** Like runAction, for something done to one project: its error starts with the project's name,
   * as another project may be showing by then. */
  const runProjectAction = (folder: string, action: () => Promise<void>): Promise<boolean> => {
    const project = startData?.projectList.projects.find((p) => p.folder === folder);
    return runAction(async () => {
      try {
        await action();
      } catch (error) {
        throw `${project?.name ?? folder}: ${error}`;
      }
    });
  };

  /** Like runAction, with the refresh buttons and the status pickers off meanwhile. */
  const runRefresh = async (refresh: () => Promise<void>) => {
    setActionError(undefined);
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

  const onRefreshAll = async () => {
    if (Object.keys(busyProjects).length > 0) return;
    await runRefresh(async () => {
      const list = await refreshAll();
      updateProjectList(() => list);
    });
  };

  /** Saves or refreshes one project and shows the project that comes back. One at a time for each
   * project. */
  const updateProject = async (
    folder: string,
    busyText: string,
    update: () => Promise<Project>,
  ) => {
    if (folder in busyProjects) return;
    setBusyProjects((busy) => ({ ...busy, [folder]: busyText }));
    await runProjectAction(folder, async () => replaceProject(await update()));
    setBusyProjects((busy) => {
      const others = { ...busy };
      delete others[folder];
      return others;
    });
  };

  const onRefreshProject = (folder: string) => {
    setActionError(undefined);
    return updateProject(folder, "Refreshing…", () => refreshProject(folder));
  };

  /** Shows a project, refreshing it too: its files may have changed since they were read. */
  const onSelectProject = (folder: string) => {
    if (folder === selectedFolder) return;
    setSelectedFolder(folder);
    // While the whole list is refreshed, the project is being read already
    if (!isRefreshing) updateProject(folder, "Refreshing…", () => refreshProject(folder));
  };

  const saveProject = (folder: string, change: () => Promise<Project>) => {
    setActionError(undefined);
    return updateProject(folder, "Saving…", change);
  };

  /** Saves what the user typed in a field of a project. Leaving the field saves it, often by
   * clicking something else, so this neither blocks the project nor is refused while it's busy:
   * it waits its turn (see invokeForProject). */
  const saveTypedText = async (folder: string, change: () => Promise<Project>) => {
    await clickDone();
    setActionError(undefined);
    await runProjectAction(folder, async () => replaceProject(await change()));
  };

  const onStatusChange = (folder: string, step: string, status: StatusId) =>
    saveProject(folder, () => setStepStatus(folder, step, status));

  const onAddStep = (folder: string, step: string) =>
    saveProject(folder, () => addStep(folder, step));

  const onRemoveStep = (folder: string, step: string) =>
    saveProject(folder, () => removeStep(folder, step));

  const onMoveStep = (folder: string, step: string, to: number) =>
    saveProject(folder, () => moveStep(folder, step, to));

  const onLinkFile = (folder: string, step: string, file: string) =>
    saveProject(folder, () => linkFile(folder, step, file));

  /** Lets the user pick one of the app's files, anywhere, and links it to the step. */
  const onBrowseFile = async (folder: string, step: string, appId: string) => {
    if (folder in busyProjects) return;
    setActionError(undefined);

    await runProjectAction(folder, async () => {
      const app = startData?.apps.find((app) => app.id === appId);
      if (!app) throw `The app \`${appId}\` isn't set up in Settings.`;

      const file = await pickAppFile(folder, app);
      if (file) await onLinkFile(folder, step, file);
    });
  };

  const onUnlinkFile = (folder: string, step: string) =>
    saveProject(folder, () => unlinkFile(folder, step));

  const onTypeChange = (folder: string, type: ProjectType, isOn: boolean) =>
    saveProject(folder, () => setProjectType(folder, type, isOn));

  const onTempoChange = (folder: string, tempo: string) =>
    saveTypedText(folder, () => setTempo(folder, tempo));

  const onTimeSignatureChange = (folder: string, timeSignature: string) =>
    saveTypedText(folder, () => setTimeSignature(folder, timeSignature));

  const onRebuildMetadata = (
    folder: string,
    leaveOutTypes: ProjectType[],
    leaveOutAudio: boolean,
    leaveOutSteps: string[],
  ) =>
    saveProject(folder, () =>
      rebuildMetadata(folder, leaveOutTypes, leaveOutAudio, leaveOutSteps),
    );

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
    runRefresh(async () => setStartData(await loadStartData(true)));
  };

  const onOpen = async (folder: string, step: string) => {
    if (folder in busyProjects) return;
    setActionError(undefined);
    setIsOpening(true);
    const isOpened = await runProjectAction(folder, () => openStepFile(folder, step));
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
        onSelectProject={onSelectProject}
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
            onSelect={onSelectProject}
            onRefresh={onRefreshAll}
            isRefreshBlocked={Object.keys(busyProjects).length > 0}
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
            busyText={selectedFolder === undefined ? undefined : busyProjects[selectedFolder]}
            onStatusChange={onStatusChange}
            onAddStep={onAddStep}
            onRemoveStep={onRemoveStep}
            onMoveStep={onMoveStep}
            onListFiles={projectFiles}
            onLinkFile={onLinkFile}
            onBrowseFile={onBrowseFile}
            onUnlinkFile={onUnlinkFile}
            onTypeChange={onTypeChange}
            onTempoChange={onTempoChange}
            onTimeSignatureChange={onTimeSignatureChange}
            onRebuildMetadata={onRebuildMetadata}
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
