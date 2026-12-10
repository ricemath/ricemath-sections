"""Gate check of the npm publish workflow (standard library only).

Run as: python3 -I tools/check_npm_workflow.py [file]
    or: python3 -I tools/check_npm_workflow.py --self-test

The workflow file must:
  - run on a push of tags npm-v* and on workflow_dispatch;
  - run every `npm publish` without --dry-run only on a tag npm-v*;
  - run that publish in a job with `environment: npm`;
  - check the tag against the version in wasm/js/package.json;
  - pin every action by a 40-character commit sha;
  - install an exact npm 11.x version, 11.5.1 or later.
The check reads the file only. It never calls the network.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT = ROOT / ".github" / "workflows" / "npm.yml"
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
USES = re.compile(r"uses:\s*\S+@(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
TAG_TRIGGER = re.compile(r"^\s+tags:\s*(.*)$")
NPM_PIN = re.compile(r"npm@(\S+)")
TAG_COND = "github.ref_type == 'tag'"
NO_DRY_RUN = "npm publish without --dry-run can run on workflow_dispatch"


def record_key(job: dict, step: dict | None, line: str) -> None:
    """Store a job-level if or environment key, or a step-level if key, from one line."""
    if line.startswith("    if:"):
        job["if"] = line.split("if:", 1)[1].strip()
    elif line.startswith("    environment:"):
        job["env"] = line.split("environment:", 1)[1].strip()
    elif step is not None:
        step["body"].append(line)
        if line.startswith("        if:"):
            step["if"] = line.split("if:", 1)[1].strip()


def parse_jobs(lines: list[str]) -> dict[str, dict]:
    """Return {job name: {'line', 'if', 'env', 'steps': [{'line', 'if', 'body'}]}}."""
    jobs: dict[str, dict] = {}
    job = None
    step = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if not in_jobs or not line.strip():
            continue
        found = JOB.match(line)
        if found:
            job = {"line": number, "if": "", "env": None, "steps": [], "body": []}
            jobs[found.group(1)] = job
            step = None
            continue
        if job is None:
            continue
        job["body"].append(line)
        if line.startswith("      - "):
            step = {"line": number, "if": "", "body": [line]}
            job["steps"].append(step)
            continue
        record_key(job, step, line)
    return jobs


def trigger_faults(lines: list[str]) -> list[tuple[int, str]]:
    """Report a tag pattern other than npm-v*, or a missing manual run."""
    faults = []
    for number, line in enumerate(lines, 1):
        found = TAG_TRIGGER.match(line)
        if found and found.group(1).strip() != "['npm-v*']":
            faults.append((number, "tag pattern is not npm-v*"))
    if not any(re.match(r"^  workflow_dispatch:\s*$", line) for line in lines):
        faults.append((1, "workflow_dispatch trigger is missing"))
    return faults


def publish_faults(jobs: dict[str, dict]) -> list[tuple[int, str]]:
    """Report each npm publish without --dry-run that lacks a tag or environment guard."""
    faults = []
    for name, job in jobs.items():
        for step in job["steps"]:
            for offset, line in enumerate(step["body"]):
                if "npm publish" not in line or "--dry-run" in line:
                    continue
                number = step["line"] + offset
                condition = job["if"] + " " + step["if"]
                if TAG_COND not in condition or "npm-v" not in condition:
                    faults.append((number, NO_DRY_RUN))
                if job["env"] != "npm":
                    faults.append((number, f"job {name} publishes but has no environment: npm"))
    return faults


def tag_check_faults(lines: list[str]) -> list[tuple[int, str]]:
    """Report a missing tag and version check."""
    for needle in ("GITHUB_REF_NAME", "npm-v", "package.json"):
        if not any(needle in line for line in lines):
            return [(1, "tag/version check is missing")]
    return []


def npm_version_ok(version_text: str) -> bool:
    """Return True for an exact npm 11.x version, 11.5.1 or later."""
    version = version_text.split(".")
    return (len(version) == 3 and version[0] == "11" and version[1].isdigit()
            and version[2].isdigit() and (int(version[1]), int(version[2])) >= (5, 1))


def pin_faults(lines: list[str]) -> list[tuple[int, str]]:
    """Report an action without a 40-character sha, or a bad fixed npm version."""
    faults = []
    for number, line in enumerate(lines, 1):
        found = USES.search(line)
        if found and not FULL_SHA.fullmatch(found.group(1).split()[0]):
            faults.append((number, "action is not pinned by a 40-character sha"))
        npm = NPM_PIN.search(line)
        if npm and "npm install" in line and not npm_version_ok(npm.group(1)):
            faults.append((number, "npm must be a fixed 11.x version, 11.5.1 or later"))
    return faults


def check(text: str) -> list[tuple[int, str]]:
    """Return a list of (line number, message) faults for a workflow text."""
    lines = text.splitlines()
    return (trigger_faults(lines) + publish_faults(parse_jobs(lines))
            + tag_check_faults(lines) + pin_faults(lines))


GOOD = """name: npm

on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:

permissions:
  contents: read

jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        run: |
          expected="npm-v$(node -p "require('./wasm/js/package.json').version")"
          if [ "$GITHUB_REF_NAME" != "$expected" ]; then exit 1; fi
      - run: npm install -g npm@11.5.1
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js

  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm install -g npm@11.5.1
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def mutate(old: str, new: str) -> str:
    """Return GOOD with one replacement, which must exist in GOOD."""
    assert old in GOOD, old
    return GOOD.replace(old, new, 1)


CASES = [
    ("publish without dry-run on dispatch",
     mutate("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
            "    if: true"), "can run on workflow_dispatch"),
    ("publish job without environment", mutate("    environment: npm\n", ""),
     "no environment: npm"),
    ("wrong tag pattern", mutate("tags: ['npm-v*']", "tags: ['v*']"),
     "tag pattern is not npm-v*"),
    ("tag check missing", mutate('"$GITHUB_REF_NAME" != "$expected"', '"x" != "$expected"'),
     "tag/version check is missing"),
    ("unpinned action", mutate("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
                               "actions/checkout@v4"), "not pinned by a 40-character sha"),
    ("bare npm@11", mutate("npm install -g npm@11.5.1\n      - name: Dry",
                           "npm install -g npm@11\n      - name: Dry"),
     "npm must be a fixed 11.x version"),
]


def self_test() -> None:
    """Check the good file, then check that each failure case is reported."""
    good = check(GOOD)
    if good:
        msg = f"self-test: good file has faults: {good}"
        raise SystemExit(msg)
    for label, text, expected in CASES:
        found = check(text)
        if not any(expected in message for _, message in found):
            msg = f"self-test: case '{label}' did not report {expected!r}: {found}"
            raise SystemExit(msg)
    print(f"check_npm_workflow self-test: {len(CASES)} failure cases and one good file pass")


def main(argv: list[str]) -> int:
    """Run the self-test, or check the given workflow file (default: npm.yml)."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    path = pathlib.Path(argv[1]) if len(argv) > 1 else DEFAULT
    faults = check(path.read_text(encoding="utf-8"))
    for number, message in faults:
        print(f"{path}:{number}: {message}", file=sys.stderr)
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
