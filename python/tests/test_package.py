#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a package, exports, signatures, version and loader diagnostics agree."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_sections as sections


def test_public_interface() -> None:
    """Given the stub, every exported name and constructor parameter is declared."""
    tree = ast.parse(Path("python/ricemath_sections/__init__.pyi").read_text())
    functions = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    declared = {getattr(node, "name", None) for node in ast.walk(tree)}
    if set(sections.__all__) - declared:
        pytest.fail("Missing stub exports")
    for name, node in functions.items():
        if list(inspect.signature(getattr(sections, name)).parameters) != [
            arg.arg for arg in node.args.args
        ]:
            pytest.fail(name)
    version = Path("Cargo.toml").read_text().split('version = "')[1].split('"')[0]
    if sections.__version__ != version:
        pytest.fail("Package version differs from Cargo.toml")


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing library, import fails with both search locations."""
    missing = tmp_path / "absent.so"
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_sections"],
        env={**os.environ, "RICEMATH_SECTIONS_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
    )
    messages = ("LibraryNotFoundError", str(missing), "target/release")
    if not result.returncode or not all(message in result.stderr for message in messages):
        pytest.fail(result.stderr)
