"""
test_parity.py - check that newproject.py and cli.ts still do the same thing.

    py newproject\\check\\test_parity.py           made-up templates
    py newproject\\check\\test_parity.py --real    also your own templates (from config.json; read only)

Runs both commands on the same input in a temporary folder, then compares the projects byte
for byte, the notes they print, and which inputs they refuse. Reaper is never opened.
"""
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent  # the newproject folder, one up

# Includes a path with regex-special text, a byte that isn't valid UTF-8, a Unicode line
# separator and blank lines, which are easy to get wrong in one language but not the other.
FULL = b"""<REAPER_PROJECT 0.1
  RENDER_FILE "C:\\Old Song\\$& $1 \xff.wav"

  RENDER_PATTERN old
  TEMPO 120 4 4 0
  <METRONOME 6 2
    VOL 0.25 0.125
    MULT 2
  >

  MARKER 1 4 "Intro \xe2\x80\xa8 x" 0
  MARKER 2 7.33333333333333 "" 0
  <SOURCE CLICK
    BPM 120
    BPI 4 4
  >
>
"""
TEMPLATES = {
    "Full": FULL,
    "FullCRLF": FULL.replace(b"\n", b"\r\n"),
    "TempoPoints": FULL.replace(b"  <SOURCE", b"  <TEMPOENVEX\n    PT 0 120 0\n  >\n  <SOURCE"),
    "NoRender": b"  TEMPO 97.5 3 4\n",
    "NoTempo": b"<REAPER_PROJECT 0.1\n>\n",
    "Excluded": FULL,
}
# 72.03125 and 100.0625 are exact rounding ties, where Python and JavaScript differ
EDITS = [[], ["--tempo", "72", "--timesig", "6/8"], ["--tempo", "72.03125"],
         ["--tempo", "100.0625"], ["--tempo", "133.33333333"], ["--tempo", "20"],
         ["--tempo", "900"], ["--timesig", "7/8"], ["--timesig", "3/1"], ["--timesig", "5/16"]]
# Project names that every OS allows, then ones some OS refuses. A name can be 251 characters
# (255 with ".RPP"), and "é" counts as 2 on macOS and Linux; ["x" * 120] is too long for a
# full Windows path in the test's temporary folder.
NAMES = [["Song.Name"], ["Café ünïcode"], [".hidden"], ["con x"]]
REFUSED = [["a/b"], ["a:b"], ["a|b"], ["a\\b"], ['a"b'], ["tab\there"], [" x"], ["x "],
           ["x."], ["."], [".."], ["con.txt"], ["AUX"], ["lpt9"], ["x" * 120], ["x" * 252], ["é" * 126],
           [""], [], ["two", "names"],
           ["x", "--tempo", "19"], ["x", "--tempo", "901"], ["x", "--tempo", "nan"],
           ["x", "--timesig", "6"], ["x", "--timesig", "0/4"],
           ["x", "--template", "Missing"], ["x", "--template", "excluded"],
           ["--check", "--template", "Missing"], ["--check", "--template", "excluded"],
           ["--check", "--tempo", "19"]]
# --check reads the settings and creates nothing
CHECKS = [["--check"], ["--check", "--template", "NoRender"], ["--check", "ignored name"]]
# projects_root as a list: (projects_root, args, should work). {projects} is the folder whose
# output is compared, {other} another real folder, {missing} one that doesn't exist. With
# several folders and no --folder, newproject would ask, but the test gives it no terminal.
PROJECTS, OTHER, MISSING = {"path": "{projects}"}, {"path": "{other}"}, {"path": "{missing}"}
FOLDERS = [
    ([PROJECTS], ["Song"], True),
    ([{**PROJECTS, "include_subfolders": True}], ["Song"], True),
    ([PROJECTS, OTHER], ["Song", "--folder", "{projects}"], True),
    ([PROJECTS, OTHER], ["Song"], False),
    ([PROJECTS, OTHER], ["--check"], True),
    ([PROJECTS, MISSING], ["Song", "--folder", "{projects}"], True),
    ([PROJECTS, MISSING], ["--check"], False),
    ([PROJECTS], ["Song", "--folder", "{missing}"], False),
    ([PROJECTS], ["Song", "--folder", ""], False),
    ([PROJECTS], ["Song", "--folder", " "], False),
    ("{projects}", ["Song"], False),  # a plain path, not a list
    ([], ["Song"], False),
    ([{"path": ""}], ["Song"], False),
    ([{"include_subfolders": True}], ["Song"], False),
    ([{**PROJECTS, "include_subfolders": "yes"}], ["Song"], False),
    ([{**PROJECTS, "include_subfolders": None}], ["Song"], False),
    (["{projects}"], ["Song"], False),
    ([None], ["Song"], False),
]
NO_APPS = object()  # a case without "apps" in config.json; it runs with --no-open
# "apps": {"reaper": {"path": ...}}, checked by --check without --no-open (it never opens
# Reaper). {program} is a file that exists. (apps, should work)
APPS = [
    ({"reaper": {"path": "{program}"}}, True),
    ({"reaper": {"path": "{missing}"}}, False),
    ({"reaper": {"path": ""}}, False),
    ({"reaper": "{program}"}, False),
    ({"other": {"path": "{program}"}}, False),
    ({}, False),
    (None, False),
    (["{program}"], False),
]


def real_templates():
    cfg = json.loads((HERE / "config.json").read_text(encoding="utf-8"))
    return {f"Real {p.stem}": p.read_bytes() for p in Path(cfg["templates_dir"]).iterdir()
            if p.suffix.lower() == ".rpp"}


def run(command, projects, args, config, projects_root, no_open=True):
    """Run one version; return (succeeded, notes, {file: bytes}) and clear up its output.
    config, projects_root and args may hold {projects}, {other}, {missing} (see FOLDERS) and
    {program} (see APPS)."""
    root = projects.parent
    paths = {"{projects}": str(projects), "{other}": str(root / "other"),
             "{program}": str(Path(sys.executable)),
             "{missing}": str(root / "missing")}
    def fill(v):  # replace the placeholders, inside lists and objects too
        if isinstance(v, list):
            return [fill(x) for x in v]
        if isinstance(v, dict):
            return {k: fill(x) for k, x in v.items()}
        return paths.get(v, v) if isinstance(v, str) else v
    (root / "config.json").write_text(
        json.dumps(fill({**config, "projects_root": projects_root})), encoding="utf-8")
    r = subprocess.run([*command, *(["--no-open"] if no_open else []), *map(fill, args)],
                       capture_output=True,
                       stdin=subprocess.DEVNULL, encoding="utf-8", errors="replace")
    if "Traceback" in r.stderr or "\n    at " in r.stderr:
        sys.exit(f"Crashed on {args}:\n{r.stderr}")
    notes = [n.lower() for n in r.stdout.splitlines() if n.startswith(("Note:", "Ready:"))]
    files = {str(p.relative_to(projects)): p.read_bytes() for p in projects.rglob("*") if p.is_file()}
    shutil.rmtree(projects)
    projects.mkdir()
    return r.returncode == 0, notes, files


def main():
    node = shutil.which("node")
    if not node:
        sys.exit("Node.js isn't installed (or open a new terminal so it's found).")
    templates = {**TEMPLATES, **(real_templates() if "--real" in sys.argv[1:] else {})}

    # (args, should work, projects_root); most cases use one projects folder
    cases = [(["Song é", "--template", t, *edit], t != "NoTempo", [PROJECTS])
             for t in templates if t != "Excluded" for edit in EDITS]
    cases += [(args, True, [PROJECTS]) for args in NAMES]
    cases += [(args, True, [PROJECTS]) for args in CHECKS]
    cases += [(args, False, [PROJECTS]) for args in REFUSED]
    cases += [(args, works, roots) for roots, args, works in FOLDERS]
    # (..., apps): these run --check without --no-open, so the Reaper path is checked too
    cases = [(*case, NO_APPS) for case in cases]
    cases += [(["--check"], works, [PROJECTS], apps) for apps, works in APPS]
    failures = 0

    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        (tmp / "templates").mkdir()
        for name, data in templates.items():
            (tmp / "templates" / f"{name}.RPP").write_bytes(data)

        # Copies, so each version reads a test config.json instead of the real one
        versions = {}
        for name, command in (("python", [sys.executable, "-B", "newproject.py"]),
                              ("ts", [node, "cli.ts"])):
            root = tmp / name
            shutil.copytree(HERE / name, root / name)
            (root / "projects").mkdir()
            (root / "other").mkdir()
            versions[name] = ([*command[:-1], str(root / name / command[-1])], root / "projects")
        config = {"templates_dir": str(tmp / "templates"), "default_template": "Full",
                  "exclude_templates": ["Excluded"]}

        for args, should_work, projects_root, apps in cases:
            settings = config if apps is NO_APPS else {**config, "apps": apps}
            py, ts = (run(*versions[v], args, settings, projects_root, no_open=apps is NO_APPS)
                      for v in ("python", "ts"))
            problems = [what for what, a, b in zip(("accepted/refused", "notes", "project"), py, ts)
                        if a != b]
            if py[0] != should_work:
                problems.append(f"newproject.py should have {'worked' if should_work else 'refused'}")
            if "--check" in args and (py[2] or ts[2]):
                problems.append("--check created files")
            if problems:
                failures += 1
                apps_text = "" if apps is NO_APPS else f", apps {apps}"
                print(f"DIFFERENT {args} (projects_root {projects_root}{apps_text}): "
                      f"{', '.join(problems)}")

    if failures:
        sys.exit(f"{failures} of {len(cases)} cases differ.")
    print(f"All {len(cases)} cases match.")


if __name__ == "__main__":
    main()
