import { useState } from "react";
import ConfirmDialog from "./ConfirmDialog";
import MultiSelectDropdown from "./MultiSelectDropdown";
import LockIcon from "../icons/LockIcon";
import { audioText } from "../audioText";
import type { AudioSettings } from "../generated/AudioSettings";
import { ProjectType } from "../generated/ProjectType";
import { PROJECT_TYPES } from "../projectTypes";
import "../css/ProjectTypeEditor.css";

interface Props {
  /** The project's types. */
  projectTypes: ProjectType[];
  /** The project's audio settings, which go when it's no longer an audio project. */
  audio: AudioSettings | null;
  /** Called with one type, and whether the project now has it. */
  onChange: (type: ProjectType, isOn: boolean) => void;
  isDisabled: boolean;
}

/** What a project is: its types. Locked until the user unlocks it, as a type's settings go with
 * the type. Each change is saved by itself, at once. */
export default function ProjectTypeEditor(props: Props) {
  const [isLocked, setIsLocked] = useState(true);
  /** A type to take away, until the user confirms that its settings go too. */
  const [typeToRemove, setTypeToRemove] = useState<ProjectType>();

  /** The settings that would go with a type, in a few words; empty if there are none. */
  const settingsOf = (type: ProjectType) =>
    type === ProjectType.audio && props.audio
      ? audioText(props.audio.tempo, props.audio.timeSignature)
      : "";

  /** The dropdown gives the whole choice: find the one type that changed. */
  const onChange = (chosen: ProjectType[]) => {
    const changed = PROJECT_TYPES.map((option) => option.value).find(
      (type) => chosen.includes(type) !== props.projectTypes.includes(type),
    );
    if (!changed) return;
    const isOn = chosen.includes(changed);
    if (!isOn && settingsOf(changed)) setTypeToRemove(changed);
    else props.onChange(changed, isOn);
  };

  const typeName = PROJECT_TYPES.find((option) => option.value === typeToRemove)?.label;
  const lockText = isLocked ? "Unlock the project type to change it" : "Lock the project type";
  return (
    <div className="project-type">
      Project type
      <MultiSelectDropdown
        // Locking also closes its list
        key={String(isLocked)}
        options={PROJECT_TYPES}
        selected={props.projectTypes}
        onChange={onChange}
        placeholder={isLocked ? "None" : "Choose the types"}
        ariaLabel="Project type"
        isDisabled={isLocked || props.isDisabled}
      />
      <button
        className="project-type-lock"
        title={lockText}
        aria-label={lockText}
        onClick={() => setIsLocked(!isLocked)}
      >
        <LockIcon isOpen={!isLocked} />
      </button>
      {props.projectTypes.length === 0 && (
        <span className="project-type-warning">This project has no type.</span>
      )}
      {typeToRemove && (
        <ConfirmDialog
          title={`Remove the ${typeName} type?`}
          confirmLabel="Remove type"
          onConfirm={() => {
            setTypeToRemove(undefined);
            props.onChange(typeToRemove, false);
          }}
          onCancel={() => setTypeToRemove(undefined)}
        >
          This project's {typeName} settings (<strong>{settingsOf(typeToRemove)}</strong>) will be
          deleted from its project.json. Its other files aren't changed.
        </ConfirmDialog>
      )}
    </div>
  );
}
