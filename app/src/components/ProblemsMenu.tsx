import { useEffect, useRef, useState } from "react";
import DropdownIcon from "../icons/DropdownIcon";
import WarningIcon from "../icons/WarningIcon";
import type { Project } from "../generated/Project";
import "../css/ProblemsMenu.css";

/** A problem to show: with the project it's about, or none for the list's own problems. */
export interface Problem {
  project?: Project;
  text: string;
}

/** The largest count the button shows in full. */
const MAX_SHOWN = 999;

interface Props {
  problems: Problem[];
  /** Called with the project's folder. */
  onSelectProject: (folder: string) => void;
}

/** The header's problem indicator: grayed out when all is well, else a count that opens a list. */
export default function ProblemsMenu(props: Props) {
  const [isOpen, setIsOpen] = useState(false);
  const menu = useRef<HTMLDivElement>(null);
  const count = props.problems.length;
  const projectCount = props.problems.filter((problem) => problem.project).length;
  const otherCount = count - projectCount;

  // With no problems left there's nothing to show, so close the list; otherwise it would open
  // again by itself when the next problem appears
  useEffect(() => {
    if (count === 0) setIsOpen(false);
  }, [count]);

  // Close the list on a click outside it, or on Escape
  useEffect(() => {
    if (!isOpen) return;
    const onClick = (e: MouseEvent) => {
      if (!menu.current?.contains(e.target as Node)) setIsOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setIsOpen(false);
    };
    document.addEventListener("mousedown", onClick);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onClick);
      document.removeEventListener("keydown", onKey);
    };
  }, [isOpen]);

  const keys = problemKeys(props.problems);
  const countText = problemsText(count);
  // The button has room for 4 characters, so a bigger count shows as 999+
  const shortCount = count > MAX_SHOWN ? `${MAX_SHOWN}+` : String(count);
  return (
    <div className="problems" ref={menu}>
      <button
        className="problems-button"
        aria-expanded={isOpen}
        disabled={count === 0}
        onClick={() => setIsOpen(!isOpen)}
        title={countText}
      >
        <WarningIcon />
        <span className="problems-count">{shortCount}</span>
        <DropdownIcon />
      </button>
      {isOpen && (
        <div className="problems-panel" role="dialog" aria-label={countText}>
          <div className="problems-panel-title">
            <h3>{countText}</h3>
            <p>
              {projectCount} in projects · {otherCount} other
            </p>
          </div>
          <ul className="problems-list">
            {props.problems.map((problem, i) => {
              const project = problem.project;
              return (
                <li key={keys[i]} data-key={keys[i]}>
                  {project ? (
                    <button
                      onClick={() => {
                        props.onSelectProject(project.folder);
                        setIsOpen(false);
                      }}
                    >
                      <strong>{project.name}:</strong> {problem.text}
                    </button>
                  ) : (
                    <span>{problem.text}</span>
                  )}
                </li>
              );
            })}
          </ul>
        </div>
      )}
    </div>
  );
}

/** "No problems", "1 problem", "12 problems". */
function problemsText(count: number): string {
  if (count === 0) return "No problems";
  return `${count} ${count === 1 ? "problem" : "problems"}`;
}

/** A key per problem, from its project's folder and its text; a repeat gets a number added. */
function problemKeys(problems: Problem[]): string[] {
  const seen = new Map<string, number>();
  return problems.map(({ project, text }) => {
    const key = `${project?.folder ?? ""}\n${text}`;
    const repeats = seen.get(key) ?? 0;
    seen.set(key, repeats + 1);
    return repeats === 0 ? key : `${key}\n${repeats}`;
  });
}
