import { type KeyboardEvent, useEffect, useState } from "react";

interface Props {
  /** The text as it's saved. */
  value: string;
  /** Called with the new text when the user leaves the field or presses Enter, if it changed. If
   * it's refused, the field shows the saved text again. */
  onSave: (text: string) => void;
  /** While something else is being saved, a finished change waits. */
  isBusy: boolean;
  placeholder: string;
}

/** A text field that saves itself. Escape takes back what was typed. Goes inside its label. */
export default function SavedInput(props: Props) {
  /** What the user typed; undefined when they haven't changed anything. */
  const [draft, setDraft] = useState<string>();
  /** The user is done typing, so the draft can be saved. */
  const [isFinished, setIsFinished] = useState(false);

  useEffect(() => {
    if (!isFinished || props.isBusy) return;
    setIsFinished(false);
    setDraft(undefined);
    if (draft !== undefined && draft.trim() !== props.value) props.onSave(draft.trim());
  });

  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Enter") setIsFinished(true);
    if (e.key === "Escape") setDraft(undefined);
  };

  return (
    <input
      value={draft ?? props.value}
      placeholder={props.placeholder}
      onChange={(e) => {
        setIsFinished(false); // typing again while the last change waits
        setDraft(e.target.value);
      }}
      onBlur={() => setIsFinished(true)}
      onKeyDown={onKeyDown}
    />
  );
}
