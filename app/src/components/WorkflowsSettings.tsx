import { useState } from "react";
import DragList from "./DragList";
import FilterDropdown from "./FilterDropdown";
import CrossIcon from "../icons/CrossIcon";
import DropdownIcon from "../icons/DropdownIcon";
import { moveItem } from "../lists";
import type { Workflow } from "../generated/Workflow";
import type { WorkflowSettings } from "../generated/WorkflowSettings";
import "../css/WorkflowsSettings.css";

interface Props {
  settings: WorkflowSettings;
  onChange: (settings: WorkflowSettings) => void;
  /** Turns dragging off while saving (the dialog's fieldset turns off the rest). */
  isLocked: boolean;
}

/** The Settings dialog's Workflows tab: each workflow a collapsible list of steps from the
 * Steps tab, in order. Renaming a step there renames it here. */
export default function WorkflowsSettings(props: Props) {
  const { steps, workflows, defaultWorkflow } = props.settings;
  const stepNames = new Map(steps.map((step) => [step.id, step.name.trim() || "(no name)"]));
  /** The workflows shown open, by id. All start closed; a new one opens. */
  const [openIds, setOpenIds] = useState<Set<string>>(() => new Set());

  const change = (changed: Partial<WorkflowSettings>) =>
    props.onChange({ ...props.settings, ...changed });

  const changeWorkflow = (id: string, changed: Partial<Workflow>) =>
    change({ workflows: workflows.map((w) => (w.id === id ? { ...w, ...changed } : w)) });

  const setOpen = (id: string, isOpen: boolean) =>
    setOpenIds((ids) => {
      const next = new Set(ids);
      if (isOpen) next.add(id);
      else next.delete(id);
      return next;
    });

  // A new workflow gets its lasting id now
  const onAddWorkflow = () => {
    const id = crypto.randomUUID();
    change({ workflows: [...workflows, { id, name: "", steps: [] }] });
    setOpen(id, true);
  };

  const onRemoveWorkflow = (id: string) =>
    change({
      workflows: workflows.filter((w) => w.id !== id),
      defaultWorkflow: defaultWorkflow === id ? null : defaultWorkflow,
    });

  return (
    <section>
      <p className="hint">
        A new project can start with a workflow's steps. Drag a step to change its place.
      </p>
      <label className="default-workflow">
        Default workflow
        <select
          value={defaultWorkflow ?? ""}
          onChange={(e) =>
            change({ defaultWorkflow: e.target.value || null })
          }
        >
          <option value="">None</option>
          {workflows.map((w) => (
            <option key={w.id} value={w.id}>
              {w.name.trim() || "(no name)"}
            </option>
          ))}
        </select>
      </label>
      {workflows.length === 0 && <p className="empty">No workflows yet.</p>}
      <ul className="settings-rows">
        {workflows.map((workflow, i) => {
          const isOpen = openIds.has(workflow.id);
          const count = workflow.steps.length;
          const unused = steps.filter((s) => !workflow.steps.includes(s.id));
          return (
            <li key={workflow.id} className={`workflow-setting${isOpen ? " open" : ""}`}>
              <div className="workflow-head">
                <button
                  type="button"
                  className="workflow-toggle"
                  aria-expanded={isOpen}
                  aria-label={isOpen ? "Hide its steps" : "Show its steps"}
                  title={isOpen ? "Hide its steps" : "Show its steps"}
                  onClick={() => setOpen(workflow.id, !isOpen)}
                >
                  <DropdownIcon />
                </button>
                <input
                  aria-label={`Workflow ${i + 1} name`}
                  value={workflow.name}
                  onChange={(e) => changeWorkflow(workflow.id, { name: e.target.value })}
                  placeholder="Workflow name"
                />
                <span className="step-count">
                  {count === 1 ? "1 step" : `${count} steps`}
                </span>
                <button type="button" onClick={() => onRemoveWorkflow(workflow.id)}>
                  Remove
                </button>
              </div>
              {isOpen && (
                <div className="workflow-steps">
                  {count === 0 && <p className="empty">No steps yet.</p>}
                  <DragList
                    items={workflow.steps}
                    keyOf={(id) => id}
                    onMove={(from, to) =>
                      changeWorkflow(workflow.id, { steps: moveItem(workflow.steps, from, to) })
                    }
                    isLocked={props.isLocked}
                    isVertical
                  >
                    {(stepId) => (
                      <>
                        <span className="workflow-step-name">{stepNames.get(stepId)}</span>
                        <button
                          type="button"
                          className="step-remove"
                          aria-label={`Take ${stepNames.get(stepId)} out of this workflow`}
                          title="Take it out of this workflow"
                          onClick={() =>
                            changeWorkflow(workflow.id, {
                              steps: workflow.steps.filter((s) => s !== stepId),
                            })
                          }
                        >
                          <CrossIcon />
                        </button>
                      </>
                    )}
                  </DragList>
                  {unused.length > 0 && (
                    <FilterDropdown
                      options={unused.map((s) => ({ value: s.id, label: stepNames.get(s.id) ?? "" }))}
                      onPick={(id) => changeWorkflow(workflow.id, { steps: [...workflow.steps, id] })}
                      placeholder="Add a step…"
                      ariaLabel={`Add a step to workflow ${i + 1}`}
                      isDisabled={props.isLocked}
                    />
                  )}
                </div>
              )}
            </li>
          );
        })}
      </ul>
      <button type="button" onClick={onAddWorkflow}>
        Add workflow
      </button>
    </section>
  );
}
