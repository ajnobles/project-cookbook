import { type ReactNode, useEffect, useRef } from "react";
import "../css/ConfirmDialog.css";

interface Props {
  title: string;
  /** What will happen, in a sentence or two. */
  children: ReactNode;
  /** The text of the button that goes ahead: what it does, e.g. "Replace steps". */
  confirmLabel: string;
  onConfirm: () => void;
  /** Cancel or Escape. May be called again as the dialog closes. */
  onCancel: () => void;
}

/** A small dialog that asks before going ahead with something. It opens over the window, or
 * over another dialog, and the parent removes it once it's answered. */
export default function ConfirmDialog(props: Props) {
  const dialog = useRef<HTMLDialogElement>(null);

  // The browser focuses the first button, Cancel, so Enter alone changes nothing
  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  /** Closes the dialog, which gives the focus back to where it was, then reports the answer. */
  const answer = (report: () => void) => {
    dialog.current?.close();
    report();
  };

  return (
    <dialog
      ref={dialog}
      className="dialog confirm"
      role="alertdialog"
      aria-labelledby="confirm-title"
      aria-describedby="confirm-text"
      onClose={props.onCancel}
    >
      <h2 id="confirm-title">{props.title}</h2>
      <p id="confirm-text">{props.children}</p>
      <div className="dialog-buttons">
        <button type="button" onClick={() => answer(props.onCancel)}>
          Cancel
        </button>
        <button type="button" onClick={() => answer(props.onConfirm)}>
          {props.confirmLabel}
        </button>
      </div>
    </dialog>
  );
}
