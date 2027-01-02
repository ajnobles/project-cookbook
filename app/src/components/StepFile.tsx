import { useState } from "react";
import FilterDropdown from "./FilterDropdown";
import { fileText } from "../filePath";
import WarningIcon from "../icons/WarningIcon";
import "../css/StepFile.css";

interface Props {
  stepName: string;
  /** The name of the step's app: its files can be linked. */
  appName: string;
  /** The linked file, as project.json has it; null for none. */
  file: string | null;
  /** The linked file's full path, for the tooltip. */
  filePath?: string;
  /** Whether the linked file isn't there. It stays linked until the user changes that. */
  isMissing: boolean;
  /** Finds the files to offer: those in the project's folder or linked to its other steps. Rejects with a message if it
   * can't. */
  onListFiles: () => Promise<string[]>;
  onLink: (file: string) => void;
  /** Lets the user pick a file anywhere, and links it. */
  onBrowse: () => void;
  onUnlink: () => void;
  isDisabled: boolean;
}

/** The file linked to a step: a dropdown that shows it and picks another, from the
 * project's own files or anywhere else, an Unlink button, and a warning if the file is missing. */
export default function StepFile(props: Props) {
  /** The files to choose from; undefined until they've been looked for. */
  const [files, setFiles] = useState<string[]>();
  const [error, setError] = useState<string>();

  // Each time the list opens: files may have been added or renamed since
  const onOpen = async () => {
    setFiles(undefined);
    setError(undefined);
    try {
      setFiles(await props.onListFiles());
    } catch (error) {
      setError(String(error));
    }
  };

  const others = files?.filter((file) => file !== props.file) ?? [];
  const noneText = `No ${props.file ? "other " : ""}${props.appName} files in the project's folder.`;
  return (
    <div className="step-file">
      <FilterDropdown
        options={others.map((file) => ({ value: file, label: fileText(file) }))}
        onPick={props.onLink}
        onOpen={onOpen}
        placeholder="Link a file…"
        chosen={props.file ? fileText(props.file) : undefined}
        title={props.filePath}
        ariaLabel={
          props.file ? `File of ${props.stepName}: ${props.file}` : `Link a file to ${props.stepName}`
        }
        isDisabled={props.isDisabled}
        emptyText={error ?? (files ? noneText : "Looking for files…")}
        more={{ label: "Browse…", onClick: props.onBrowse }}
      />
      {props.file && (
        <button
          aria-label={`Unlink the file from ${props.stepName}`}
          title="Take the link off this step. The file stays where it is."
          disabled={props.isDisabled}
          onClick={props.onUnlink}
        >
          Unlink
        </button>
      )}
      {props.isMissing && (
        <span className="step-file-missing" title={props.filePath}>
          <WarningIcon /> File not found
        </span>
      )}
    </div>
  );
}
