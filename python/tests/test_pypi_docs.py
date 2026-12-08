#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI page documents, when checked, then files, links, URLs and examples are right."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path
from unittest import TestCase

import pytest

expect = TestCase().assertTrue
PYTHON_DIR = Path(__file__).resolve().parents[1]
ROOT = PYTHON_DIR.parent
DOCS = {
    "python-install.md": "# Install pyrmathsections",
    "python-wheels.md": "# pyrmathsections wheels",
    "python-notes.md": "# pyrmathsections: notes for Python users",
}
BASE = "https://github.com/ricemath/ricemath-sections/blob/main/"
URLS = {
    "Install": BASE + "docs/python-install.md",
    "Wheels": BASE + "docs/python-wheels.md",
    "Python notes": BASE + "docs/python-notes.md",
    "Changelog": BASE + "CHANGELOG.md",
}
FENCE = re.compile(r"^```(\w*)\n(.*?)^```", re.DOTALL | re.MULTILINE)
BANNED = ("factory-progress", "dev-0", "owner", "path/to/")


def text(name: str) -> str:
    """Return the text of one document under docs/."""
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", sorted(DOCS))
def test_document_exists_with_its_title(name: str) -> None:
    """Given a document, when read, then its first line is its level-one title."""
    first = text(name).splitlines()[0]
    expect(first.startswith("# "))
    expect(first == DOCS[name])


@pytest.mark.parametrize("name", sorted(DOCS))
def test_relative_links_point_to_files(name: str) -> None:
    """Given a document, when its relative links are read, then each target file exists."""
    for target in re.findall(r"\]\(([^)]*)\)", text(name)):
        if target.startswith(("https://", "http://", "#")):
            continue
        path = target.split("#", 1)[0]
        expect((ROOT / "docs" / path).resolve().is_file(), target)


def test_pyproject_has_the_document_urls() -> None:
    """Given pyproject.toml, when read, then [project.urls] has the absolute https URLs."""
    pyproject = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    urls = tomllib.loads(pyproject)["project"]["urls"]
    for key, url in URLS.items():
        expect(urls.get(key) == url, key)
        expect(url.startswith("https://"))
    expect((ROOT / "CHANGELOG.md").is_file())
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        expect(key in urls)


def test_readme_links_the_three_documents() -> None:
    """Given python/README.md, when read, then its install section links the three documents."""
    readme = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
    install = readme.split("## Install", 1)[1].split("\n## ", 1)[0]
    for name in DOCS:
        expect(f"({BASE}docs/{name})" in install, name)


@pytest.mark.parametrize("name", sorted(DOCS))
def test_no_repository_work_text(name: str) -> None:
    """Given a document, when searched, then no text about work on the repository is present."""
    for banned in BANNED:
        expect(banned not in text(name), banned)


def python_blocks() -> list[tuple[str, int, str]]:
    """Return every python block of the install guide and the notes, except `# not run` blocks."""
    blocks = []
    for name in ("python-install.md", "python-notes.md"):
        for number, (kind, code) in enumerate(FENCE.findall(text(name))):
            if kind == "python" and not code.startswith("# not run"):
                blocks.append((name, number, code))
    return blocks


def test_documents_have_python_blocks() -> None:
    """Given the install guide and notes, when parsed, then both have runnable python blocks."""
    expect({name for name, _, _ in python_blocks()} == {"python-install.md", "python-notes.md"})


@pytest.mark.parametrize(("name", "number", "code"), python_blocks())
def test_python_block_runs(name: str, number: int, code: str, tmp_path: Path) -> None:
    """Given a python block, when run, then it raises no error."""
    script = tmp_path / f"block_{number}.py"
    script.write_text(code, encoding="utf-8")
    with contextlib.redirect_stdout(io.StringIO()):
        runpy.run_path(str(script))
    expect(bool(name))
