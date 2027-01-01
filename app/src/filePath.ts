/** A linked file in a few words: its name, then where it is unless it's in the project's folder
 * itself, e.g. "Drums.RPP (../Shared)". The name comes first, as a long text is cut off at the
 * end. */
export function fileText(link: string): string {
  const slash = link.lastIndexOf("/");
  return slash < 0 ? link : `${link.slice(slash + 1)} (${link.slice(0, slash) || "/"})`;
}

/** A linked file's full path, for the user to read. `link` is as project.json has it: relative to
 * the project's folder or a full path, with "/". */
export function fullPath(folder: string, link: string): string {
  const separator = folder.includes("\\") ? "\\" : "/";
  const isFull = link.startsWith("/") || /^[A-Za-z]:/.test(link);
  const parts = isFull ? [] : folder.split(separator);
  for (const part of link.split("/")) {
    if (part === "..") parts.pop();
    else parts.push(part);
  }
  return parts.join(separator);
}
