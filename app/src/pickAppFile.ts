import { open } from "@tauri-apps/plugin-dialog";
import type { ExternalApp } from "./generated/ExternalApp";

/** Lets the user pick one of an app's project files in the system's file picker, which opens in
 * `folder`. Returns the file's full path, or null if the user cancelled. */
export function pickAppFile(folder: string, app: ExternalApp): Promise<string | null> {
  const lowerCase = app.projectExtensions;
  const upperCase = lowerCase.map((extension) => extension.toUpperCase());
  const appFiles = {
    name: `${app.name} files`,
    extensions: [...lowerCase, ...upperCase], // Linux pickers tell .rpp and .RPP apart
  };
  return open({ defaultPath: folder, filters: [appFiles] });
}
