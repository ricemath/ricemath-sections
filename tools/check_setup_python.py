"""Gate check: a job that runs `pip install` sets up its own Python first (standard library only).

Run as: python3 -I tools/check_setup_python.py [folder]
    or: python3 -I tools/check_setup_python.py --self-test

In each job of a workflow file, every line that runs `pip install` must come after a step
`uses: actions/setup-python@...` of the same job. Otherwise the runner's system python3 may refuse
the install (externally-managed-environment on macOS). The check never calls the network.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
SETUP_PYTHON = re.compile(r"uses:\s*actions/setup-python@")
PIP_INSTALL = re.compile(r"\bpip3?\s+install\b")


def fault_lines(text: str) -> list[tuple[int, str]]:
    """Return (1-based line number, job name) for each pip install with no earlier setup-python."""
    faults = []
    in_jobs = False
    job = None
    has_setup = False
    for number, line in enumerate(text.splitlines(), 1):
        if line.rstrip() == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        starts_job = JOB.match(line)
        if starts_job:
            job = starts_job.group(1)
            has_setup = False
            continue
        if job is None or line.lstrip().startswith("#"):
            continue
        if SETUP_PYTHON.search(line):
            has_setup = True
        elif PIP_INSTALL.search(line) and not has_setup:
            faults.append((number, job))
    return faults


def check_texts(texts: dict[str, str]) -> list[str]:
    """Return one fault line for each pip install without setup-python, in a map of name -> text."""
    return [
        f"{name}:{number}: job {job} runs pip install before actions/setup-python"
        for name, text in sorted(texts.items())
        for number, job in fault_lines(text)
    ]


def check_folder(folder: pathlib.Path) -> list[str]:
    """Check the workflow files of a folder."""
    paths = [*folder.glob("*.yml"), *folder.glob("*.yaml")]
    return check_texts({p.name: p.read_text(encoding="utf-8") for p in paths})


def self_test() -> None:
    """Prove the check fails on a job with no setup-python and passes when it comes first."""
    bad = (
        "name: x\n"
        "jobs:\n"
        "  build:\n"
        "    steps:\n"
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
        "      - run: python3 -m pip install maturin\n"
    )
    assert fault_lines(bad) == [(6, "build")]
    good = (
        "name: x\n"
        "jobs:\n"
        "  build:\n"
        "    steps:\n"
        "      - uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v7.1.0\n"
        "      - run: python3 -m pip install maturin\n"
        "  test:\n"
        "    steps:\n"
        "      - run: echo ok\n"
    )
    assert fault_lines(good) == []
    # A setup-python in one job does not cover a pip install in another job.
    other = good.replace("  test:\n    steps:\n      - run: echo ok\n",
                         "  test:\n    steps:\n      - run: python -m pip install pytest\n")
    assert fault_lines(other) == [(8, "test")]
    # A file with no pip install passes.
    assert fault_lines("jobs:\n  a:\n    steps:\n      - run: echo\n") == []
    print("check_setup_python self-test: ok")


def main(argv: list[str]) -> int:
    """Run the self-test or check a workflow folder; return the exit code."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    errors = check_folder(pathlib.Path(argv[1]) if len(argv) > 1 else WORKFLOWS)
    for error in errors:
        print(f"check_setup_python: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
