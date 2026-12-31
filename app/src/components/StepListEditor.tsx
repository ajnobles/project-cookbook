import type { ReactNode } from "react";
import DragList from "./DragList";
import FilterDropdown from "./FilterDropdown";
import CrossIcon from "../icons/CrossIcon";
import { moveItem } from "../lists";
import type { Step } from "../generated/Step";
import "../css/StepListEditor.css";

interface Props {
  /** The steps that can be used: the settings' steps. */
  steps: Step[];
  /** The list being edited, in order, by step id. */
  stepIds: string[];
  onChange: (stepIds: string[]) => void;
  /** What the list belongs to, for the buttons' names: "this workflow". */
  owner: string;
  /** Turns editing off, e.g. while saving. */
  isLocked: boolean;
  /** Shown beside the "Add a step…" picker. */
  children?: ReactNode;
}

/** A list of steps to edit: drag a step to change its place, take one out, or add one that
 * isn't in the list yet. */
export default function StepListEditor(props: Props) {
  const { steps, stepIds } = props;
  const names = new Map(steps.map((step) => [step.id, step.name.trim() || "(no name)"]));
  const nameOf = (id: string) => names.get(id) ?? id;
  const unused = steps.filter((step) => !stepIds.includes(step.id));

  return (
    <div className="step-list-editor">
      {stepIds.length === 0 && <p className="empty">No steps yet.</p>}
      <DragList
        items={stepIds}
        keyOf={(id) => id}
        onMove={(from, to) => props.onChange(moveItem(stepIds, from, to))}
        isLocked={props.isLocked}
        isVertical
      >
        {(stepId) => (
          <>
            <span className="step-list-name">{nameOf(stepId)}</span>
            <button
              type="button"
              className="step-remove"
              aria-label={`Take ${nameOf(stepId)} out of ${props.owner}`}
              title={`Take it out of ${props.owner}`}
              disabled={props.isLocked}
              onClick={() => props.onChange(stepIds.filter((id) => id !== stepId))}
            >
              <CrossIcon />
            </button>
          </>
        )}
      </DragList>
      <div className="step-list-actions">
        <FilterDropdown
          options={unused.map((step) => ({ value: step.id, label: nameOf(step.id) }))}
          onPick={(id) => props.onChange([...stepIds, id])}
          placeholder="Add a step…"
          ariaLabel={`Add a step to ${props.owner}`}
          isDisabled={props.isLocked}
          emptyText={
            steps.length === 0 ? "There are no steps to add yet." : "All steps are in the list."
          }
        />
        {props.children}
      </div>
    </div>
  );
}
