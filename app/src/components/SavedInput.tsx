import { type KeyboardEvent, useRef, useState } from "react";

interface Props {
  /** The text as it's saved. */
  value: string;
  /** Saves the new text, when the user leaves the field or presses Enter, if it changed. May take a
   * while, and is done once `value` is the new text or the text was refused. */
  onSave: (text: string) => Promise<void>;
  placeholder: string;
}

/** A text field that saves itself. It shows what the user typed until that's saved; if it's
 * refused, the saved text comes back. Escape takes back what was typed. Goes inside its label. */
export default function SavedInput(props: Props) {
  /** What the user typed; undefined when they haven't changed anything. */
  const [draft, setDraft] = useState<string>();
  /** The draft that's being saved, if any. */
  const saving = useRef<string>(undefined);

  // Straight away, never later: the field may be gone by then, as the user can switch projects
  const save = async () => {
    if (draft === undefined || draft === saving.current) return;
    const isUnchanged = draft.trim() === props.value && saving.current === undefined;
    if (!isUnchanged) {
      saving.current = draft;
      await props.onSave(draft.trim());
      if (saving.current === draft) saving.current = undefined;
    }
    setDraft((newest) => (newest === draft ? undefined : newest)); // unless they typed again
  };

  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Enter") save();
    if (e.key === "Escape") setDraft(undefined);
  };

  return (
    <input
      value={draft ?? props.value}
      placeholder={props.placeholder}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={save}
      onKeyDown={onKeyDown}
    />
  );
}
