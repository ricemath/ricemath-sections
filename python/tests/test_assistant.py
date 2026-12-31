# Copyright (c) 2026 Kevin J. Rice
"""Given the assistant description, the installed package holds the same file as docs/."""

import json
from importlib.resources import files
from pathlib import Path

import pyrmathsections as sections


def test_package_has_assistant_json() -> None:
    """Given the package, when assistant.json is opened, then it equals docs/assistant/functions.json."""
    packaged = files("pyrmathsections").joinpath("assistant.json").read_bytes()
    assert packaged == Path("docs/assistant/functions.json").read_bytes()
    data = json.loads(packaged)
    assert data["library"] == "ricemath-sections"
    assert "rectangle" in {entry["function"] for entry in data["functions"]}
    assert hasattr(sections, "rectangle")
