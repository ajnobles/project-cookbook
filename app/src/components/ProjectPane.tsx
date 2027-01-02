import { useState } from "react";
import AddStepPicker from "./AddStepPicker";
import AudioSettingsEditor from "./AudioSettingsEditor";
import Card from "./Card";
import ConfirmDialog from "./ConfirmDialog";
import DragList from "./DragList";
import ProjectTypeEditor from "./ProjectTypeEditor";
import RebuildDialog from "./RebuildDialog";
import RefreshIcon from "../icons/RefreshIcon";
import WarningIcon from "../icons/WarningIcon";
import Spinner from "./Spinner";
import StepRow from "./StepRow";
import type { ExternalApp } from "../generated/ExternalApp";
import type { Project } from "../generated/Project";
import type { ProjectStep } from "../generated/ProjectStep";
import { ProjectType } from "../generated/ProjectType";
import type { Status } from "../generated/Status";
import type { Step } from "../generated/Step";
import { StatusId } from "../generated/StatusId";
import { audioText } from "../audioText";
import { fileText, fullPath } from "../filePath";
import "../css/ProjectPane.css";

interface Props {
  project?: Project;
  /** The statuses a step can have. */
  statuses: Status[];
  /** The settings' steps, which can be added. */
  steps: Step[];
  apps: ExternalApp[];
  /** Called with the project's folder. */
  onRefresh: (folder: string) => void;
  /** Turns the refresh button, the status pickers and changing the steps off while the whole list
   * is refreshed. */
  isRefreshing: boolean;
  /** What's being done to this project, e.g. "Saving…"; undefined for nothing. Meanwhile a wheel
   * spins and the project can't be changed. */
  busyText?: string;
  /** Called with the project's folder, the step and its new status. */
  onStatusChange: (folder: string, step: string, status: StatusId) => void;
  /** Called with the project's folder and the step's id. */
  onAddStep: (folder: string, step: string) => void;
  onRemoveStep: (folder: string, step: string) => void;
  /** Called with the project's folder, the step's id and its new place, counted from 0. */
  onMoveStep: (folder: string, step: string, to: number) => void;
  /** Finds the files in the project's folder that an app (by its id) opens. */
  onListFiles: (folder: string, app: string) => Promise<string[]>;
  /** Called with the project's folder, the step's id and the file to link to it. */
  onLinkFile: (folder: string, step: string, file: string) => void;
  /** Called with the project's folder, the step's id and its app's id: lets the user pick one of
   * the app's files anywhere, and links it. */
  onBrowseFile: (folder: string, step: string, app: string) => void;
  onUnlinkFile: (folder: string, step: string) => void;
  /** Called with the project's folder, one type, and whether the project now has it. */
  onTypeChange: (folder: string, type: ProjectType, isOn: boolean) => void;
  /** Saves what the user typed for the project in this folder; empty clears it. Works while the
   * project is busy too. */
  onTempoChange: (folder: string, tempo: string) => Promise<void>;
  onTimeSignatureChange: (folder: string, timeSignature: string) => Promise<void>;
  /** Called with the project's folder, to rebuild its project.json, and what to leave out of it:
   * project types, the audio settings, and steps by id. */
  onRebuildMetadata: (
    folder: string,
    leaveOutTypes: ProjectType[],
    leaveOutAudio: boolean,
    leaveOutSteps: string[],
  ) => void;
  /** Called with the project's folder and the id of the step whose file to open. */
  onOpen: (folder: string, step: string) => void;
  /** Turns the Open buttons off while an app starts. */
  isOpening: boolean;
}

/** One project: its types, then a card for its audio settings and one for its own steps, each with a status picker and an "Open in <App>" button. Steps
 * can be dragged into another order, removed, and added from the settings' steps. */
export default function ProjectPane(props: Props) {
  const project = props.project;
  /** A step to remove, until the user confirms it. */
  const [stepToRemove, setStepToRemove] = useState<ProjectStep>();
  /** Whether the dialog that rebuilds project.json is open. */
  const [isRebuildOpen, setIsRebuildOpen] = useState(false);
  if (!project) {
    return (
      <section className="project-pane">
        <p className="empty">Choose a project.</p>
      </section>
    );
  }

  const isBusy = props.busyText !== undefined;
  const { projectTypes, steps } = project.metadata;
  const audio = project.metadata.settings.audio;
  const isAudio = projectTypes.includes(ProjectType.audio);
  const audioSummary = (audio && audioText(audio.tempo, audio.timeSignature)) || "Not set";
  const missingFiles = project.missingFiles;
  const filesThere = project.metadata.files.filter((file) => !missingFiles.includes(file.file));
  const statusName = (id: StatusId) => props.statuses.find((s) => s.id === id)?.name ?? id;

  // Looked up by id once, not once per step
  const appNames = new Map(props.apps.map((app) => [app.id, app.name]));

  /** What adding a step again would give instead of the step as it is here, as a sentence for the
   * user; undefined if it would be the same. The project has its own copy of the step's name and
   * app, so the settings' step may have changed since, or be gone. */
  const lossOnAddingBack = (step: ProjectStep): string | undefined => {
    const inSettings = props.steps.find((s) => s.id === step.id);
    if (!inSettings) return "It isn't one of the steps in Settings, so you couldn't add it back.";
    if (inSettings.name === step.name && inSettings.app === step.app) return undefined;
    const app =
      inSettings.app === null
        ? "with no app"
        : `using ${appNames.get(inSettings.app) ?? inSettings.app}`;
    return `In Settings it's now "${inSettings.name}", ${app}, so adding it back would give you that version.`;
  };

  const onTempoChange = (tempo: string) => props.onTempoChange(project.folder, tempo);
  const onTimeSignatureChange = (timeSignature: string) =>
    props.onTimeSignatureChange(project.folder, timeSignature);

  const onOpenRebuild = () => {
    if (!isBusy) setIsRebuildOpen(true);
  };

  /** Asks first if adding the step again wouldn't bring back what was there. */
  const onRemove = (step: ProjectStep) => {
    if (isBusy) return; // its status may be about to change
    const losesSomething =
      step.status !== StatusId["not-started"] || step.file !== null || lossOnAddingBack(step);
    if (losesSomething) setStepToRemove(step);
    else props.onRemoveStep(project.folder, step.id);
  };

  return (
    <section className={`project-pane${isBusy ? " busy" : ""}`}>
      <div className="pane-title">
        <h2 className="project-title">
          {project.problems.length > 0 && (
            <span className="problem-mark" title={project.problems.join("\n")}>
              <WarningIcon />
            </span>
          )}
          {project.name}
        </h2>
        {(isBusy || props.isRefreshing) && <Spinner label={props.busyText ?? "Refreshing…"} />}
        <button
          disabled={props.isRefreshing}
          onClick={() => props.onRefresh(project.folder)}
          title="Refresh this project"
          aria-label="Refresh this project"
        >
          <RefreshIcon />
        </button>
      </div>
      <ProjectTypeEditor
        key={project.folder} // locked again for each project
        projectTypes={projectTypes}
        audio={audio}
        onChange={(type, isOn) => props.onTypeChange(project.folder, type, isOn)}
        isDisabled={props.isRefreshing}
      />
      {isAudio && (
        <Card title="Audio settings" summary={audioSummary}>
          <AudioSettingsEditor
            key={project.folder} // nothing typed for one project carries over to another
            settings={audio}
            files={filesThere}
            onTempoChange={onTempoChange}
            onTimeSignatureChange={onTimeSignatureChange}
          />
        </Card>
      )}
      <Card title="Steps" summary={steps.length === 1 ? "1 step" : `${steps.length} steps`}>
        {steps.length === 0 && <p className="empty">This project has no steps yet.</p>}
        <DragList
          key={project.folder} // another project may have the same steps: no open list carries over
          className="steps"
          items={steps}
          keyOf={(step) => step.id}
          itemClass={(step) => `step status-${step.status}`}
          onMove={(from, to) => {
            const moved = steps[from];
            if (moved) props.onMoveStep(project.folder, moved.id, to);
          }}
          isLocked={props.isRefreshing || isBusy}
          isVertical
        >
          {(step) => {
            const onOpen = () => props.onOpen(project.folder, step.id);
            /** The app's files in the project's folder, then those its other steps have from
             * elsewhere. */
            const onListFiles = async () => {
              const inFolder = await props.onListFiles(project.folder, step.app ?? "");
              const linked = steps
                .filter((other) => other.app === step.app)
                .flatMap((other) => other.file ?? [])
                .filter((file) => !missingFiles.includes(file));
              return [...new Set([...inFolder, ...linked])];
            };
            return (
              <StepRow
                stepName={step.name}
                statusId={step.status}
                statuses={props.statuses}
                onStatusChange={(status) => props.onStatusChange(project.folder, step.id, status)}
                isLocked={props.isRefreshing}
                appName={step.app === null ? undefined : (appNames.get(step.app) ?? step.app)}
                file={step.file}
                filePath={step.file ? fullPath(project.folder, step.file) : undefined}
                isFileMissing={step.file !== null && missingFiles.includes(step.file)}
                onListFiles={onListFiles}
                onLinkFile={(file) => props.onLinkFile(project.folder, step.id, file)}
                onBrowseFile={() => props.onBrowseFile(project.folder, step.id, step.app ?? "")}
                onUnlinkFile={() => props.onUnlinkFile(project.folder, step.id)}
                onOpen={onOpen}
                isOpening={props.isOpening}
                onRemove={() => onRemove(step)}
              />
            );
          }}
        </DragList>
        <AddStepPicker
          steps={props.steps}
          usedIds={steps.map((step) => step.id)}
          onAdd={(id) => props.onAddStep(project.folder, id)}
          owner="this project"
          isDisabled={props.isRefreshing}
        />
      </Card>
      <button className="rebuild-button" onClick={onOpenRebuild} disabled={props.isRefreshing}>
        Rebuild project metadata…
      </button>
      {isRebuildOpen && (
        <RebuildDialog
          metadata={project.metadata}
          missingFiles={missingFiles}
          statusName={statusName}
          onRebuild={(leaveOutTypes, leaveOutAudio, leaveOutSteps) => {
            setIsRebuildOpen(false);
            props.onRebuildMetadata(project.folder, leaveOutTypes, leaveOutAudio, leaveOutSteps);
          }}
          onCancel={() => setIsRebuildOpen(false)}
        />
      )}
      {stepToRemove && (
        <ConfirmDialog
          title="Remove the step?"
          confirmLabel="Remove step"
          onConfirm={() => {
            setStepToRemove(undefined);
            props.onRemoveStep(project.folder, stepToRemove.id);
          }}
          onCancel={() => setStepToRemove(undefined)}
        >
          <strong>{stepToRemove.name}</strong> will be removed from this project.
          {stepToRemove.status !== StatusId["not-started"] &&
            ` Its status, ${statusName(stepToRemove.status)}, will be lost.`}
          {stepToRemove.file !== null && (
            <>
              {" "}
              Its link to <strong>{fileText(stepToRemove.file)}</strong> will be lost; the file
              itself isn't touched.
            </>
          )}{" "}
          {lossOnAddingBack(stepToRemove)}
        </ConfirmDialog>
      )}
    </section>
  );
}
