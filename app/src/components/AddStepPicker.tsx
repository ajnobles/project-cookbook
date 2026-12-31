import FilterDropdown from "./FilterDropdown";
import type { Step } from "../generated/Step";

interface Props {
  /** The steps that can be used: the settings' steps. */
  steps: Step[];
  /** The ids of the steps already in the list, which aren't offered. */
  usedIds: string[];
  /** Called with the id of the step the user picks. */
  onAdd: (stepId: string) => void;
  /** What the list belongs to, for the button's name: "this workflow". */
  owner: string;
  isDisabled: boolean;
}

/** The "Add a step…" button: opens a list of the settings' steps that aren't used yet. */
export default function AddStepPicker(props: Props) {
  const unused = props.steps.filter((step) => !props.usedIds.includes(step.id));
  return (
    <FilterDropdown
      options={unused.map((step) => ({ value: step.id, label: step.name.trim() || "(no name)" }))}
      onPick={props.onAdd}
      placeholder="Add a step…"
      ariaLabel={`Add a step to ${props.owner}`}
      isDisabled={props.isDisabled}
      emptyText={
        props.steps.length === 0 ? "There are no steps to add yet." : "All steps are in the list."
      }
    />
  );
}
