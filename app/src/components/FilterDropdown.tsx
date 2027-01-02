import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import DropdownIcon from "../icons/DropdownIcon";
import type { Option } from "./MultiSelectDropdown";
import "../css/MultiSelectDropdown.css";
import "../css/FilterDropdown.css";

interface Props<T> {
  options: Option<T>[];
  /** Called with the option the user picks. */
  onPick: (value: T) => void;
  /** Called when the list opens, e.g. to look up its options, which may come later. */
  onOpen?: () => void;
  /** The button's text when nothing is chosen. */
  placeholder: string;
  /** What's chosen now, shown on the button. Left out by a dropdown that only adds things. */
  chosen?: string;
  /** The button's tooltip. */
  title?: string;
  /** Names the button and the list for screen readers. */
  ariaLabel: string;
  isDisabled: boolean;
  /** Shown in place of the filter and the list when there are no options. */
  emptyText?: string;
  /** A button under the list, for something that isn't in it. */
  more?: { label: string; onClick: () => void };
}

/** A button that opens a list to pick one option from, with a box above it that filters the
 * list as the user types. Arrow keys move through the list and Enter picks; it closes on a pick,
 * a click outside it or Escape. */
export default function FilterDropdown<T>(props: Props<T>) {
  const [isOpen, setIsOpen] = useState(false);
  const [filter, setFilter] = useState("");
  /** The highlighted option, by its place in the filtered list. */
  const [active, setActive] = useState(0);
  const root = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const filterInput = useRef<HTMLInputElement>(null);
  const moreButton = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!isOpen) return;
    const onClick = (e: MouseEvent) => {
      if (!root.current?.contains(e.target as Node)) setIsOpen(false);
    };
    document.addEventListener("mousedown", onClick);
    return () => document.removeEventListener("mousedown", onClick);
  }, [isOpen]);

  // The panel may open below the visible part, or grow past it when its options come later
  useEffect(() => {
    if (isOpen) panel.current?.scrollIntoView({ block: "nearest" });
  }, [isOpen, props.options.length]);

  // When the filter appears, which may be a while after the list opened: by then the user may have
  // moved on, e.g. to the button under the list, and keeps the focus there
  const hasOptions = props.options.length > 0;
  useEffect(() => {
    const focused = document.activeElement;
    // Not every web view gives a clicked button the focus: then the page's body has it
    if (isOpen && (focused === button.current || focused === document.body)) {
      filterInput.current?.focus();
    }
  }, [isOpen, hasOptions]);

  const words = filter.trim().toLowerCase();
  const shown = props.options.filter((option) => option.label.toLowerCase().includes(words));

  const open = () => {
    setFilter("");
    setActive(0);
    setIsOpen(true);
    props.onOpen?.();
  };

  const close = () => {
    setIsOpen(false);
    button.current?.focus();
  };

  const pick = (option?: Option<T>) => {
    if (!option) return;
    props.onPick(option.value);
    close();
  };

  const onKeyDown = (e: KeyboardEvent) => {
    if (!isOpen) return;
    if (e.key === "Escape") {
      e.stopPropagation(); // closes only the list, not a dialog it's in
      e.preventDefault();
      close();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const step = e.key === "ArrowDown" ? 1 : -1;
      setActive((i) => Math.min(Math.max(i + step, 0), Math.max(shown.length - 1, 0)));
    } else if (e.key === "Enter" && e.target !== moreButton.current) {
      e.preventDefault(); // not the form's submit
      pick(shown[active]);
    }
  };

  return (
    <div className="multi-select filter-dropdown" ref={root} onKeyDown={onKeyDown}>
      <button
        type="button"
        ref={button}
        className={`multi-select-button${props.chosen === undefined ? " placeholder" : ""}`}
        aria-label={props.ariaLabel}
        title={props.title}
        aria-expanded={isOpen}
        disabled={props.isDisabled}
        onClick={() => (isOpen ? close() : open())}
      >
        <span className="multi-select-text">{props.chosen ?? props.placeholder}</span>
        <DropdownIcon />
      </button>
      {isOpen && (
        <div className="multi-select-panel" ref={panel}>
          {hasOptions && (
            <input
              ref={filterInput}
              aria-label={`Filter: ${props.ariaLabel}`}
              placeholder="Filter"
              value={filter}
              onChange={(e) => {
                setFilter(e.target.value);
                setActive(0);
              }}
            />
          )}
          {shown.length === 0 ? (
            <p className="empty" role="status">
              {props.options.length === 0
                ? (props.emptyText ?? "Nothing to choose from.")
                : "Nothing matches."}
            </p>
          ) : (
            <ul role="listbox" aria-label={props.ariaLabel}>
              {shown.map((option, i) => (
                <li
                  key={option.label}
                  role="option"
                  aria-selected={i === active}
                  className={i === active ? "active" : ""}
                  onMouseEnter={() => setActive(i)}
                  onClick={() => pick(option)}
                >
                  {option.label}
                </li>
              ))}
            </ul>
          )}
          {props.more && (
            <button
              type="button"
              ref={moreButton}
              className="filter-dropdown-more"
              onClick={() => {
                close();
                props.more?.onClick();
              }}
            >
              {props.more.label}
            </button>
          )}
        </div>
      )}
    </div>
  );
}
