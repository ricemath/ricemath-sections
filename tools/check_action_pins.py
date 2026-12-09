"""Gate check of the GitHub Action pins (standard library only).

Run as: python3 -I tools/check_action_pins.py.

A `uses: owner/repo@<ref>` line in a workflow must pin a full 40-character lowercase hex commit.
A short sha is rejected. The pin of pypa/gh-action-pypi-publish at aef6c9b6... does not exist in
that repository (manifest unknown on publish), so no workflow file may name it.
The check never calls the network.
Usage: check_action_pins.py [folder]   or   check_action_pins.py --self-test
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[^@\s]*)?)@(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
HEX_REF = re.compile(r"[0-9a-fA-F]{4,}")


def fault_lines(text: str) -> list[tuple[int, str]]:
    """Return (1-based line number, reason) for each bad action pin in a workflow text."""
    faults = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            reason = "pins pypa/gh-action-pypi-publish to a commit that does not exist"
            faults.append((number, reason))
            continue
        match = USES.search(line)
        if match:
            ref = match.group(2).split()[0]
            # A hex-looking ref is a sha: it must be 40 lowercase hex characters.
            # Tags such as v4 pass.
            if HEX_REF.fullmatch(ref) and not FULL_SHA.fullmatch(ref):
                reason = f"action ref {ref!r} is not a 40-character lowercase sha"
                faults.append((number, reason))
    return faults


def check_texts(texts: dict[str, str]) -> list[str]:
    """Return one fault line for each bad pin in a map of file name -> text."""
    return [
        f"{name}:{number}: {reason}"
        for name, text in sorted(texts.items())
        for number, reason in fault_lines(text)
    ]


def check_folder(folder: pathlib.Path) -> list[str]:
    """Check the workflow files of a folder."""
    paths = [*folder.glob("*.yml"), *folder.glob("*.yaml")]
    return check_texts({p.name: p.read_text(encoding="utf-8") for p in paths})


def self_test() -> None:
    """Prove the check fails on the bad pin and on a short sha, and passes a correct file."""
    bad = f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    assert fault_lines(bad) and fault_lines(bad)[0][0] == 1
    short = "      - uses: actions/checkout@1234abc\n"
    assert fault_lines(short) and fault_lines(short)[0][0] == 1
    good = (
        "      - uses: pypa/gh-action-pypi-publish@"
        "7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
        "      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4\n"
        "      - run: echo uses: x@y\n"
    )
    assert fault_lines(good) == []
    assert check_texts({"a.yml": good, "b.yml": "x\n" + bad}) == [
        "b.yml:2: pins pypa/gh-action-pypi-publish to a commit that does not exist"
    ]
    print("check_action_pins self-test: ok")


def main(argv: list[str]) -> int:
    """Run the self-test or check a workflow folder; return the exit code."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    errors = check_folder(pathlib.Path(argv[1]) if len(argv) > 1 else WORKFLOWS)
    for error in errors:
        print(f"check_action_pins: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
