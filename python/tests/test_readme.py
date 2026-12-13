#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given python/README.md, when checked, then its example, links and text are right for PyPI."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path
from unittest import TestCase

expect = TestCase().assertTrue
PYTHON_DIR = Path(__file__).resolve().parents[1]
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
README_TEXT = re.sub(r"(?m)^ {2}", "", README)
TOP = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def test_every_example_runs_and_prints_the_documented_output(tmp_path: Path) -> None:
    """Given each python block, when run, then it prints the text block that follows it."""
    blocks = FENCE.findall(README_TEXT)
    pairs = [
        (code, blocks[i + 1][1])
        for i, (kind, code) in enumerate(blocks[:-1])
        if kind == "python" and blocks[i + 1][0] == "text"
    ]
    expect(len(pairs) >= 30)
    for number, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(script))
        expect(out.getvalue() == expected)


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Given pyproject.toml, when read, then it names the readme file, a short description, URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    expect('readme = "README.md"' in text)
    project = tomllib.loads(text)["project"]
    expect(isinstance(project["readme"], str))
    expect(len(project["description"]) <= MAX_DESCRIPTION)
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        expect(project["urls"][key].startswith("https://"))


def test_every_link_is_absolute() -> None:
    """Given the readme, when its links are read, then each is absolute or inside the page."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    expect(bool(targets))
    expect(all(target.startswith(("https://", "#")) for target in targets))
    anchors = {
        re.sub(r"[^a-z0-9_ -]", "", h.lower()).replace(" ", "-")
        for h in re.findall(r"^#+ (.*)$", README, re.MULTILINE)
    }
    expect(all(t[1:] in anchors for t in targets if t.startswith("#")))


def test_first_line_and_sections() -> None:
    """Given the readme, when read, then the title, the sections and the install command match."""
    expect(README.splitlines()[0] == "# pyrmathsections")
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    top = [h for h in headings if h in TOP]
    expect(top == TOP)
    expect(headings.index("Functions") < headings.index("Errors"))
    expect("pip install pyrmathsections" in README)


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        expect(banned not in README)


def test_every_public_function_has_a_section() -> None:
    """Given the type stubs, when compared with the page, then each function has a section."""
    stub = (PYTHON_DIR / "pyrmathsections" / "__init__.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")]
    for name in names:
        section = README.split(f"### `{name}`\n", 1)[1].split("\n### ", 1)[0].split("\n## ", 1)[0]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            expect(f"**{label}:**" in section)
        expect(f"`{name}_f32`" in section)


def test_footer_and_release_notes() -> None:
    """Given the readme, when read, then it has the footer line and the release notes."""
    expect(README.rstrip().endswith("<!-- user-page -->"))
    expect("justanyone.com" in README)
    expect("### Python 0.1.1 - 2026-12-11" in README)
