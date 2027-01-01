import { useState } from "react";
import FilterDropdown from "./FilterDropdown";
import { fileText } from "../filePath";
import "../css/StepFile.css";

interface Props {
  stepName: string;
  /** The name of the step's app: its files can be linked. */
  appName: string;
  /** The linked file, as project.json has it; null for none. */
  file: string | null;
  /** The linked file's full path, for the tooltip. */
  filePath?: string;
  /** Finds the files in the project's folder that can be linked. Rejects with a message if it
   * can't. */
  onListFiles: () => Promise<string[]>;
  onLink: (file: string) => void;
  /** Lets the user pick a file anywhere, and links it. */
  onBrowse: () => void;
  onUnlink: () => void;
  isDisabled: boolean;
}

/** The file linked to a step: a dropdown that shows it and picks another, from the
 * project's folder or anywhere else, and an Unlink button. */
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
        options={others.map((file) => ({ value: file, label: file }))}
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
    </div>
  );
}
