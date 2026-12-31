import type { Option } from "./components/MultiSelectDropdown";
import { ProjectType } from "./generated/ProjectType";

/** The project types with their names, in the order they're shown. */
export const PROJECT_TYPES: Option<ProjectType>[] = [
  { value: ProjectType.audio, label: "Audio" },
  { value: ProjectType.video, label: "Video" },
  { value: ProjectType.other, label: "Other" },
];
