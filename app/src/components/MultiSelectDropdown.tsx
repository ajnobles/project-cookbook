import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import DropdownIcon from "../icons/DropdownIcon";
import "../css/MultiSelectDropdown.css";

/** One choice in the list. */
export interface Option<T> {
  value: T;
  /** What the user sees. */
  label: string;
}

interface Props<T> {
  options: Option<T>[];
  /** The chosen values, in the options' order. */
  selected: T[];
  /** Called with the new choice, in the options' order. */
  onChange: (selected: T[]) => void;
  /** The button's text when nothing is chosen. */
  placeholder: string;
  /** Names the button for screen readers, like a field's label. */
  ariaLabel: string;
  isDisabled: boolean;
}

/** A button showing what's chosen, which opens a list of checkboxes. Closes on a click outside
 * it or on Escape. */
export default function MultiSelectDropdown<T>(props: Props<T>) {
  const [isOpen, setIsOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!isOpen) return;
    const onClick = (e: MouseEvent) => {
      if (!root.current?.contains(e.target as Node)) setIsOpen(false);
    };
    document.addEventListener("mousedown", onClick);
    return () => document.removeEventListener("mousedown", onClick);
  }, [isOpen]);

  // Escape closes only the list, not a dialog the dropdown is in
  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key !== "Escape" || !isOpen) return;
    e.preventDefault();
    e.stopPropagation();
    setIsOpen(false);
    button.current?.focus();
  };

  const onToggle = (value: T, isChecked: boolean) =>
    props.onChange(
      props.options
        .map((option) => option.value)
        .filter((v) => (v === value ? isChecked : props.selected.includes(v))),
    );

  const chosen = props.options.filter((option) => props.selected.includes(option.value));
  const text = chosen.length ? chosen.map((option) => option.label).join(", ") : props.placeholder;
  return (
    <div className="multi-select" ref={root} onKeyDown={onKeyDown}>
      <button
        type="button"
        ref={button}
        className={`multi-select-button${chosen.length ? "" : " placeholder"}`}
        aria-label={`${props.ariaLabel}: ${text}`}
        aria-expanded={isOpen}
        disabled={props.isDisabled}
        onClick={() => setIsOpen(!isOpen)}
      >
        <span className="multi-select-text">{text}</span>
        <DropdownIcon />
      </button>
      {isOpen && (
        <ul className="multi-select-panel" aria-label={props.ariaLabel}>
          {props.options.map((option) => (
            <li key={option.label}>
              <label>
                <input
                  type="checkbox"
                  checked={props.selected.includes(option.value)}
                  onChange={(e) => onToggle(option.value, e.target.checked)}
                />
                {option.label}
              </label>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
