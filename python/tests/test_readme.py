#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given python/README.md, when checked, then its example, links and text are right for PyPI."""

import ast
import contextlib
import copy
import io
import re
import runpy
import tomllib
from pathlib import Path
from unittest import TestCase

import pytest

expect = TestCase().assertTrue
PYTHON_DIR = Path(__file__).resolve().parents[1]
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def examples() -> list[tuple[str, str]]:
    """Extract every Python example and require an adjacent printed output block."""
    blocks = FENCE.findall(README)
    pairs = []
    for index, (kind, code) in enumerate(blocks):
        if kind == "python":
            expect(index + 1 < len(blocks) and blocks[index + 1][0] == "text")
            pairs.append((code, blocks[index + 1][1]))
    return pairs


@pytest.mark.parametrize(("code", "expected"), examples())
def test_example_runs_and_prints_the_documented_output(
    code: str, expected: str, tmp_path: Path
) -> None:
    """Given each Python example, when run alone, then it prints the output that follows."""
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    expect(out.getvalue() == expected)


def test_every_function_has_complete_documentation() -> None:
    """Given the public stubs, when compared, then all functions have complete sections."""
    stub = ast.parse((PYTHON_DIR / "pyrmathsections/__init__.pyi").read_text())
    # The first overload is the plain signature; the later overload for uncertain numbers has its
    # own section in the readme.
    plain = {}
    for node in stub.body:
        if isinstance(node, ast.FunctionDef):
            if node.name not in plain:
                bare = copy.copy(node)
                bare.decorator_list = []
                plain[node.name] = bare
    functions = list(plain.values())
    sections = dict(
        re.findall(
            r"^### `(\w+)`\n(.*?)(?=^### |^## |\Z)", README, re.MULTILINE | re.DOTALL
        )
    )
    for node in functions:
        name = node.name.removesuffix("_f32")
        expect(name in sections, name)
        body = sections[name]
        signature = ast.unparse(node).split(":\n", 1)[0].removeprefix("def ")
        expect(signature in body, node.name)
        for label in (
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ):
            expect(f"**{label}:**" in body, f"{name}: {label}")
        expect("| Name | Type | Unit | Meaning | Limits |" in body, name)
        for arg in node.args.args:
            expect(f"| `{arg.arg}` |" in body, f"{name}: {arg.arg}")
        expect(f"[{name}](#{name})" in README, name)
    expect(len(examples()) >= len(functions) // 2 + 2)


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Given pyproject.toml, when read, then it names the readme file, a short description, URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    expect('readme = "README.md"' in text)
    project = tomllib.loads(text)["project"]
    expect(isinstance(project["readme"], str))
    expect(len(project["description"]) <= MAX_DESCRIPTION)
    expect(bool(project["keywords"]))
    expect(not any(c.startswith("License ::") for c in project["classifiers"]))
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        expect(project["urls"][key].startswith("https://"))


def test_every_link_is_absolute() -> None:
    """Given page links, when checked, then each is absolute or names a page heading."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    expect(bool(targets))
    expect(all(target.startswith(("https://", "#")) for target in targets))
    anchors = {
        re.sub(r"[^\w -]", "", heading.lower()).replace(" ", "-")
        for heading in re.findall(r"^#{1,6} (.*)$", README, re.MULTILINE)
    }
    for target in targets:
        if target.startswith("#"):
            expect(target[1:] in anchors, target)


def test_first_line_and_sections() -> None:
    """Given the readme, when read, then the title, the sections and the install command match."""
    expect(README.splitlines()[0] == "# pyrmathsections")
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    expect(
        headings
        == [
            "Install",
            "Quick start",
            "Functions",
            "Errors",
            "Number types",
            "Numbers with an uncertainty",
            "Accuracy",
            "Release notes",
            "Help",
        ],
    )
    expect("pip install pyrmathsections" in README)


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        expect(banned not in README)
