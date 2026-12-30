import { type SubmitEvent, type SyntheticEvent, useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import type { ExternalApp } from "../generated/ExternalApp";
import type { ProjectsFolder } from "../generated/ProjectsFolder";
import type { WorkflowSettings } from "../generated/WorkflowSettings";
import StepsSettings from "./StepsSettings";
import WorkflowsSettings from "./WorkflowsSettings";
import "../css/SettingsDialog.css";

/** The dialog's tabs. Each value is also its name. */
enum SettingsTab {
  General = "General",
  Steps = "Steps",
  Workflows = "Workflows",
}

/** A projects folder while it's edited, with a key that stays the same as rows are added and
 * removed (a path can't be the key: it changes as it's typed, and two rows may have the same). */
interface FolderRow {
  key: number;
  path: string;
  includeSubfolders: boolean;
}

/** What the dialog saves. */
export interface Settings {
  projectsFolders: ProjectsFolder[];
  /** App id -> its program; "" for none. */
  programs: Record<string, string>;
  workflowSettings: WorkflowSettings;
  /** Whether resizing the window sets the layout. */
  isAutoLayout: boolean;
}

interface Props {
  projectsFolders: ProjectsFolder[];
  /** Every app, with its program if one is set. */
  apps: ExternalApp[];
  workflowSettings: WorkflowSettings;
  /** The ids of the released steps, whose names can't be changed. */
  releasedSteps: string[];
  isAutoLayout: boolean;
  /** Saves the settings. Rejects with a message for the user if it can't. */
  onSave: (settings: Settings) => Promise<void>;
  onClose: () => void;
}

/** A dialog over the window for the settings: the projects folders, each app's program, the
 * steps and workflows, and the automatic layout switch. Nothing changes until Save. */
export default function SettingsDialog(props: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const nextKey = useRef(0);
  /** A key for a new row, unique in the dialog. */
  const newKey = () => nextKey.current++;
  const newRow = (folder?: ProjectsFolder): FolderRow => ({
    key: newKey(),
    path: folder?.path ?? "",
    includeSubfolders: folder?.includeSubfolders ?? false,
  });
  const [folders, setFolders] = useState<FolderRow[]>(() => props.projectsFolders.map(newRow));
  const [programs, setPrograms] = useState<Record<string, string>>(() =>
    Object.fromEntries(props.apps.map((app) => [app.id, app.program ?? ""])),
  );
  const [workflowSettings, setWorkflowSettings] = useState(props.workflowSettings);
  const [isAutoLayout, setIsAutoLayout] = useState(props.isAutoLayout);
  const [tab, setTab] = useState(SettingsTab.General);
  /** What went wrong with the last Save or Browse. */
  const [error, setError] = useState<string>();
  const [isSaving, setIsSaving] = useState(false);

  // Shown as a modal dialog while this component is on the page
  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  const changeFolder = (key: number, change: Partial<FolderRow>) =>
    setFolders((rows) => rows.map((row) => (row.key === key ? { ...row, ...change } : row)));

  const removeFolder = (key: number) =>
    setFolders((rows) => rows.filter((row) => row.key !== key));

  /** Opens the system's picker for a folder or a program, starting at the current path.
   * Resolves to the chosen path, or undefined if the user cancelled. */
  const browse = async (isFolder: boolean, current: string): Promise<string | undefined> => {
    setError(undefined);
    try {
      const chosen = await open({ directory: isFolder, defaultPath: current || undefined });
      return typeof chosen === "string" ? chosen : undefined;
    } catch (error) {
      setError(String(error));
    }
  };

  const onBrowseFolder = async (row: FolderRow) => {
    const path = await browse(true, row.path);
    if (path) changeFolder(row.key, { path });
  };

  /** Add folder: picks the folder first, and adds a row only if one was chosen. */
  const onAddFolder = async () => {
    const path = await browse(true, "");
    if (path) setFolders((rows) => [...rows, { ...newRow(), path }]);
  };

  const onBrowseProgram = async (app: ExternalApp) => {
    const path = await browse(false, programs[app.id] ?? "");
    if (path) setPrograms((all) => ({ ...all, [app.id]: path }));
  };

  const onSubmit = async (e: SubmitEvent) => {
    e.preventDefault(); // the form's own submit would reload the page
    setError(undefined);
    setIsSaving(true);
    try {
      await props.onSave({
        projectsFolders: folders.map((row) => ({
          path: row.path.trim(),
          includeSubfolders: row.includeSubfolders,
        })),
        programs: Object.fromEntries(
          Object.entries(programs).map(([id, path]) => [id, path.trim()]),
        ),
        workflowSettings: {
          ...workflowSettings,
          steps: workflowSettings.steps.map((step) => ({ ...step, name: step.name.trim() })),
          workflows: workflowSettings.workflows.map((w) => ({ ...w, name: w.name.trim() })),
        },
        isAutoLayout,
      });
      props.onClose();
    } catch (error) {
      setError(String(error));
      setIsSaving(false);
    }
  };

  /** Escape: the parent closes the dialog by removing it, so the browser mustn't close it
   * itself. Ignored while saving. */
  const onCancel = (e: SyntheticEvent) => {
    e.preventDefault();
    if (!isSaving) props.onClose();
  };

  return (
    <dialog
      ref={dialog}
      className="dialog settings"
      aria-labelledby="settings-title"
      onCancel={onCancel}
      // The browser may close it anyway (Escape pressed again): then remove it too, or the
      // Settings button couldn't open it again
      onClose={props.onClose}
    >
      <h2 id="settings-title">Settings</h2>
      <div className="settings-tabs" role="tablist" aria-label="Settings">
        {Object.values(SettingsTab).map((name) => (
          <button
            key={name}
            type="button"
            role="tab"
            id={`settings-tab-${name}`}
            aria-selected={tab === name}
            aria-controls="settings-panel"
            className={tab === name ? "selected" : ""}
            onClick={() => setTab(name)}
          >
            {name}
          </button>
        ))}
      </div>
      <form onSubmit={onSubmit}>
        <fieldset disabled={isSaving}>
          {tab === SettingsTab.General && (
            <div role="tabpanel" id="settings-panel" aria-labelledby={`settings-tab-${tab}`}>
              <section>
                <h3>Projects folders</h3>
                <p className="hint">Where your projects are: one folder per project.</p>
                {folders.length === 0 && <p className="empty">No projects folders yet.</p>}
                <ul className="settings-rows">
                  {folders.map((row, i) => (
                    <li key={row.key} className="folder-row">
                      <input
                        aria-label={`Projects folder ${i + 1}`}
                        value={row.path}
                        onChange={(e) => changeFolder(row.key, { path: e.target.value })}
                        placeholder="Folder path"
                      />
                      <button type="button" onClick={() => onBrowseFolder(row)}>
                        Browse…
                      </button>
                      <label className="checkbox">
                        <input
                          type="checkbox"
                          checked={row.includeSubfolders}
                          onChange={(e) =>
                            changeFolder(row.key, { includeSubfolders: e.target.checked })
                          }
                        />
                        Include subfolders
                      </label>
                      <button type="button" onClick={() => removeFolder(row.key)}>
                        Remove
                      </button>
                    </li>
                  ))}
                </ul>
                <button type="button" onClick={onAddFolder}>
                  Add folder
                </button>
              </section>

              <section>
                <h3>Apps</h3>
                <p className="hint">The program each app runs, for its Open buttons.</p>
                <ul className="settings-rows">
                  {props.apps.map((app) => (
                    <li key={app.id} className="app-row">
                      <label htmlFor={`program-${app.id}`}>{app.name}</label>
                      <input
                        id={`program-${app.id}`}
                        value={programs[app.id] ?? ""}
                        onChange={(e) => setPrograms((all) => ({ ...all, [app.id]: e.target.value }))}
                        placeholder="Program path"
                      />
                      <button type="button" onClick={() => onBrowseProgram(app)}>
                        Browse…
                      </button>
                    </li>
                  ))}
                </ul>
              </section>

              <section>
                <h3>Window</h3>
                <label className="checkbox">
                  <input
                    type="checkbox"
                    checked={isAutoLayout}
                    onChange={(e) => setIsAutoLayout(e.target.checked)}
                  />
                  Switch the layout when the window is resized
                </label>
              </section>
            </div>
          )}
          {tab === SettingsTab.Steps && (
            <div role="tabpanel" id="settings-panel" aria-labelledby={`settings-tab-${tab}`}>
              <StepsSettings
                settings={workflowSettings}
                apps={props.apps}
                onChange={setWorkflowSettings}
                releasedSteps={props.releasedSteps}
              />
            </div>
          )}
          {tab === SettingsTab.Workflows && (
            <div role="tabpanel" id="settings-panel" aria-labelledby={`settings-tab-${tab}`}>
              <WorkflowsSettings
                settings={workflowSettings}
                onChange={setWorkflowSettings}
                isLocked={isSaving}
              />
            </div>
          )}
        </fieldset>
        {error && (
          <p className="dialog-error" role="alert">
            {error}
          </p>
        )}
        <div className="dialog-buttons">
          <button type="button" onClick={props.onClose} disabled={isSaving}>
            Cancel
          </button>
          <button type="submit" disabled={isSaving}>
            Save
          </button>
        </div>
      </form>
    </dialog>
  );
}
