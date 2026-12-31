import SavedInput from "./SavedInput";
import { audioText } from "../audioText";
import type { AudioSettings } from "../generated/AudioSettings";
import type { ProjectFile } from "../generated/ProjectFile";
import "../css/AudioSettingsEditor.css";

interface Props {
  /** Null if the project has none yet. */
  settings: AudioSettings | null;
  /** The project's file, to say where it differs; null if there's none or it's missing. */
  projectFile: ProjectFile | null;
  /** While the project is being saved or read. */
  isBusy: boolean;
  /** Called with what the user typed; empty clears it. */
  onTempoChange: (tempo: string) => void;
  onTimeSignatureChange: (timeSignature: string) => void;
}

/** A project's tempo and time signature. Each is saved by itself. */
export default function AudioSettingsEditor(props: Props) {
  const file = props.projectFile;
  const tempo = props.settings?.tempo ?? null;
  const timeSignature = props.settings?.timeSignature ?? null;
  // What the project file has, where it differs from a setting; empty if nothing does
  const difference =
    file &&
    audioText(
      tempo !== null && file.startTempo !== tempo ? file.startTempo : null,
      timeSignature !== null && file.startTimeSignature !== timeSignature
        ? file.startTimeSignature
        : null,
    );

  return (
    <div className="audio-settings">
      <label>
        Tempo (BPM)
        <SavedInput
          value={tempo === null ? "" : String(tempo)}
          onSave={props.onTempoChange}
          isBusy={props.isBusy}
          placeholder="Not set"
        />
      </label>
      <label>
        Time signature
        <SavedInput
          value={timeSignature ?? ""}
          onSave={props.onTimeSignatureChange}
          isBusy={props.isBusy}
          placeholder="Not set"
        />
      </label>
      {difference && (
        <p>
          {file.file} has {difference}.
        </p>
      )}
    </div>
  );
}
