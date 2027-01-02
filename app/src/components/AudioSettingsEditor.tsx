import SavedInput from "./SavedInput";
import { audioText } from "../audioText";
import { fileText } from "../filePath";
import type { AudioSettings } from "../generated/AudioSettings";
import type { ProjectFile } from "../generated/ProjectFile";
import "../css/AudioSettingsEditor.css";

interface Props {
  /** Null if the project has none yet. */
  settings: AudioSettings | null;
  /** The project's linked files that are there, to say where they differ. */
  files: ProjectFile[];
  /** While the project is being saved or read. */
  isBusy: boolean;
  /** Called with what the user typed; empty clears it. */
  onTempoChange: (tempo: string) => void;
  onTimeSignatureChange: (timeSignature: string) => void;
}

/** A project's tempo and time signature. Each is saved by itself. */
export default function AudioSettingsEditor(props: Props) {
  const tempo = props.settings?.tempo ?? null;
  const timeSignature = props.settings?.timeSignature ?? null;
  /** What a file has where it differs from a setting; empty if nothing does. */
  const difference = (file: ProjectFile) =>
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
      {props.files.map((file) => {
        const text = difference(file);
        return (
          text && (
            <p key={file.file}>
              {fileText(file.file)} has {text}.
            </p>
          )
        );
      })}
    </div>
  );
}
