#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the documented Python example against its program and the C example."""

import subprocess
import sys
from pathlib import Path

from test_replay import require

import pyrmathsections as sections

ROOT = Path(__file__).resolve().parents[2]


def expected_output(path: str, program: str) -> str:
    """Extract the first text fence after the example marker, as the gate does."""
    text = (ROOT / path).read_text()
    marker = f"<!-- expected output of {program} -->"
    block = text.split(marker, 1)[1].split("```text\n", 1)[1].split("```", 1)[0]
    require(block.strip(), "expected output must not be empty")
    return block


def test_example_output() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    expected = expected_output("docs/python.md", "python/examples/example.py")
    result = subprocess.run(  # Inherit the gate's library and PYTHONPATH environment.
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    require(
        result.stdout == expected, "Python example output differs from its document"
    )
    require(
        expected == expected_output("docs/c-api.md", "capi/examples/example.c"),
        "Python and C documented examples differ",
    )


def test_documented_api() -> None:
    """Given the document, when checked, then all sections and public exports appear."""
    text = (ROOT / "docs/python.md").read_text()
    for heading in (
        "Status",
        "Why ctypes",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    ):
        require(f"\n## {heading}\n" in text, f"missing section: {heading}")
    api = text.split("\n## API\n", 1)[1].split("\n## Threads\n", 1)[0]
    for name in sections.__all__:
        require(f"`{name}`" in api, f"undocumented export: {name}")


def test_rounded_and_filleted_shapes_are_callable() -> None:
    """Given built rounded shapes, when called, then they return positive sections."""
    rounded = sections.hollow_rectangle_rounded(100.0, 200.0, 5.0, 10.0)
    filleted = sections.i_shape_symmetric_filleted(300.0, 150.0, 12.0, 8.0, 10.0)
    require(rounded.area > 0.0, "rounded hollow rectangle area must be positive")
    require(filleted.area > 0.0, "filleted I shape area must be positive")
