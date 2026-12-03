#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the documented Python example against its program and the C example."""

import subprocess
import sys
from pathlib import Path

import ricemath_sections as sections
from test_replay import require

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
    require(result.stdout == expected, "Python example output differs from its document")
    require(
        expected == expected_output("docs/c-api.md", "capi/examples/example.c"),
        "Python and C documented examples differ",
    )


def test_documented_api() -> None:
    """Given the document, when checked, then all sections and public exports appear."""
    text = (ROOT / "docs/python.md").read_text()
    for heading in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        require(f"\n## {heading}\n" in text, f"missing section: {heading}")
    api = text.split("\n## API\n", 1)[1].split("\n## Threads\n", 1)[0]
    for name in sections.__all__:
        require(f"`{name}`" in api, f"undocumented export: {name}")
