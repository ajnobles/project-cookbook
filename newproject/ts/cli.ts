/**
 * cli.ts - start a new Reaper recording session from a template (same job as newproject.py).
 *
 *     node newproject/ts/cli.ts "Project Name"
 *     node newproject/ts/cli.ts "Project Name" --tempo 72 --timesig 6/8
 *     node newproject/ts/cli.ts "Project Name" --template AcousticDemo --no-open
 *     node newproject/ts/cli.ts "Project Name" --folder "D:/Projects"   which projects folder (else it
 *                                      asks, if config.json lists more than one)
 *     node newproject/ts/cli.ts --check   only check config.json and its paths (check.ps1 /
 *                                      check.sh also check that Python or Node.js is installed)
 *
 * Handles config.json (one folder up, shared with newproject.py), files and launching Reaper.
 * The project edits are in newproject.ts, which stays free of Node imports so the GUI can use
 * it too.
 */
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline/promises";
import { parseArgs } from "node:util";
import {
  appPath,
  checkPathLength,
  checkProjectName,
  checkTempo,
  findTemplate,
  newProjectText,
  NewProjectError,
  parseTimesig,
  projectsFolders,
  templateNames,
} from "./newproject.ts";

const CONFIG = join(import.meta.dirname, "..", "config.json");
const USAGE =
  'Usage: node newproject/ts/cli.ts "Project Name" [--template NAME] [--tempo BPM] [--timesig 6/8]\n' +
  "                              [--folder PATH] [--no-open]\n" +
  "       node newproject/ts/cli.ts --check [--template NAME] [--no-open]";

function readArgs() {
  try {
    const { values, positionals } = parseArgs({
      allowPositionals: true,
      options: {
        template: { type: "string" },
        tempo: { type: "string" },
        timesig: { type: "string" },
        folder: { type: "string" },
        "no-open": { type: "boolean", default: false },
        check: { type: "boolean", default: false },
        help: { type: "boolean", short: "h", default: false },
      },
    });
    if (!values.help && !values.check && positionals.length !== 1) {
      throw new Error("Give one project name (in quotes if it has spaces).");
    }
    return { ...values, name: positionals[0] };
  } catch (e) {
    throw new NewProjectError(`${(e as Error).message}\n${USAGE}`);
  }
}

function isDir(path: string): boolean {
  return existsSync(path) && statSync(path).isDirectory();
}

function isFile(path: string): boolean {
  return existsSync(path) && statSync(path).isFile();
}

/** The folder the new project goes in: --folder if given, the only one, or ask. */
async function chooseFolder(folders: string[], name: string, given?: string): Promise<string> {
  if (given !== undefined) {
    if (!given.trim()) throw new NewProjectError("--folder is empty.");
    return given;
  }
  if (folders.length === 1) return folders[0];
  const choices = folders.map((f, i) => `\n  ${i + 1}  ${f}`).join("");
  if (!process.stdin.isTTY) {
    throw new NewProjectError(`Several projects folders are set; choose one with --folder:${choices}`);
  }
  console.log(`Where should "${name}" go?${choices}`);
  const rl = createInterface({ input: process.stdin, output: process.stdout });
  try {
    for (;;) {
      const answer = (await rl.question("Number (Enter to cancel): ")).trim();
      if (!answer) throw new NewProjectError("Cancelled.");
      const index = folders.findIndex((_, i) => answer === String(i + 1));
      if (index >= 0) return folders[index];
    }
  } finally {
    rl.close();
  }
}

async function main(): Promise<void> {
  const args = readArgs();
  if (args.help) {
    console.log(USAGE);
    return;
  }
  if (!existsSync(CONFIG)) {
    throw new NewProjectError(
      `Missing ${CONFIG}. Copy config.example.json to config.json and fill in your paths.`,
    );
  }
  let cfg;
  try {
    cfg = JSON.parse(readFileSync(CONFIG, "utf8"));
  } catch (e) {
    throw new NewProjectError(`${CONFIG} isn't valid JSON: ${(e as Error).message}`);
  }

  // Validate everything before touching any files
  const name = args.name;
  if (!args.check) checkProjectName(name);
  const tempo = args.tempo === undefined ? undefined : Number(args.tempo);
  if (tempo !== undefined) checkTempo(tempo);
  if (args.timesig) parseTimesig(args.timesig);

  const templatesDir = cfg.templates_dir;
  if (!templatesDir) {
    throw new NewProjectError(`No templates folder set. Add "templates_dir" to ${CONFIG}`);
  }
  if (!isDir(templatesDir)) {
    throw new NewProjectError(
      `Templates folder not found: ${templatesDir}. Fix "templates_dir" in ${CONFIG}`,
    );
  }
  const folders = projectsFolders(cfg.projects_root).map((f) => f.path);
  // --check checks every projects folder; a new project needs only the one it goes in
  for (const folder of args.check ? folders : []) {
    if (!isDir(folder)) {
      throw new NewProjectError(
        `Projects folder not found: ${folder}. ` +
          `Fix "projects_root" in ${CONFIG} (or connect the drive)`,
      );
    }
  }
  const reaperExe = appPath(cfg, "reaper");
  const open = !args["no-open"];
  if (open && !reaperExe) {
    throw new NewProjectError(
      `No Reaper path set. Add "apps": {"reaper": {"path": "..."}} to ${CONFIG}, or use --no-open`,
    );
  }
  if (open && !isFile(reaperExe)) {
    throw new NewProjectError(
      `Reaper not found: ${reaperExe}. Fix "apps" > "reaper" > "path" in ${CONFIG}, or use --no-open`,
    );
  }

  const pickTemplate = () =>
    findTemplate(
      readdirSync(templatesDir),
      args.template ?? cfg.default_template ?? "Demo",
      templateNames(cfg.exclude_templates),
    );
  if (args.check) {
    console.log(`Ready: config.json is fine, and new projects will start from ${pickTemplate()}.`);
    return;
  }

  const template = pickTemplate();
  const projectsFolder = await chooseFolder(folders, name, args.folder); // may ask, so after the checks
  if (!isDir(projectsFolder)) {
    throw new NewProjectError(`Projects folder not found: ${projectsFolder} (or connect the drive)`);
  }
  const folder = join(projectsFolder, name);
  const rpp = join(folder, `${name}.RPP`);
  checkPathLength(join(folder, "Render", `${name}.wav`)); // the longest path the project gets
  if (existsSync(rpp)) throw new NewProjectError(`Already exists: ${rpp}`);

  // latin1 is one character per byte, so bytes we don't edit are written back unchanged
  const { text, notes } = newProjectText(readFileSync(join(templatesDir, template), "latin1"), {
    tempo,
    timesig: args.timesig,
  });
  for (const note of notes) console.log(`Note: ${note}`);

  mkdirSync(folder, { recursive: true });
  writeFileSync(rpp, text, { encoding: "latin1", flag: "wx" }); // wx: never overwrite
  console.log(`Created ${rpp} from ${template}`);

  if (open) {
    // Detached, so Reaper keeps running after this script ends
    const reaper = spawn(reaperExe, [rpp], { detached: true, stdio: "ignore" });
    reaper.on("error", (e) => {
      console.error(`Couldn't open Reaper: ${e.message}`);
      process.exitCode = 1;
    });
    reaper.unref();
  }
}

try {
  await main();
} catch (e) {
  if (!(e instanceof NewProjectError)) throw e;
  console.error(e.message);
  process.exitCode = 1;
}
