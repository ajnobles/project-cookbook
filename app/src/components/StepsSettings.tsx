import { useState } from "react";
import type { ExternalApp } from "../generated/ExternalApp";
import type { Step } from "../generated/Step";
import type { WorkflowSettings } from "../generated/WorkflowSettings";
import "../css/WorkflowsSettings.css";

interface Props {
  settings: WorkflowSettings;
  /** The apps a step can use. */
  apps: ExternalApp[];
  onChange: (settings: WorkflowSettings) => void;
  /** The ids of the steps that ship with the app: their names can't be changed. */
  releasedSteps: string[];
}

/** The Settings dialog's Steps tab: the steps workflows are made from. Removing a step takes it
 * out of every workflow too. */
export default function StepsSettings(props: Props) {
  const { steps, workflows } = props.settings;
  /** The step added last, by id: its name gets the focus when its row appears. */
  const [newStepId, setNewStepId] = useState<string>();

  const changeStep = (id: string, changed: Partial<Step>) =>
    props.onChange({
      ...props.settings,
      steps: steps.map((s) => (s.id === id ? { ...s, ...changed } : s)),
    });

  // A new step gets its lasting id now, so a workflow can list it before Save; it uses no app
  // until the user picks one
  const onAddStep = () => {
    const id = crypto.randomUUID();
    setNewStepId(id);
    props.onChange({ ...props.settings, steps: [...steps, { id, name: "", app: null }] });
  };

  const onRemoveStep = (id: string) =>
    props.onChange({
      ...props.settings,
      steps: steps.filter((s) => s.id !== id),
      workflows: workflows.map((w) => ({ ...w, steps: w.steps.filter((s) => s !== id) })),
    });

  return (
    <section>
      <p className="hint">
        The steps workflows are made from, each done in one app or none. Removing a step takes it
        out of every workflow; projects that have it keep theirs.
      </p>
      {steps.length === 0 && <p className="empty">No steps yet.</p>}
      <ul className="settings-rows">
        {steps.map((step, i) => {
          const isReleased = props.releasedSteps.includes(step.id);
          return (
            <li key={step.id} className="step-setting">
              <input
                autoFocus={step.id === newStepId}
                aria-label={`Step ${i + 1} name`}
                value={step.name}
                readOnly={isReleased}
                title={isReleased ? "A released step: its name can't be changed." : undefined}
                onChange={(e) => changeStep(step.id, { name: e.target.value })}
                placeholder="Step name"
              />
              <select
                aria-label={`Step ${i + 1} app`}
                value={step.app ?? ""}
                onChange={(e) => changeStep(step.id, { app: e.target.value || null })}
              >
                <option value="">No app</option>
                {props.apps.map((app) => (
                  <option key={app.id} value={app.id}>
                    {app.name}
                  </option>
                ))}
              </select>
              <button type="button" onClick={() => onRemoveStep(step.id)}>
                Remove
              </button>
            </li>
          );
        })}
      </ul>
      <button type="button" onClick={onAddStep}>
        Add step
      </button>
    </section>
  );
}
