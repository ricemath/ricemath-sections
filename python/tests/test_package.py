#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a package, exports, signatures, version and loader diagnostics agree."""

import ast
import ctypes as ct
import inspect
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pytest

import pyrmathsections as sections
from pyrmathsections._errors import check
from pyrmathsections._native import ERROR_DETAIL, LIB, STRUCTS


def test_public_interface(tmp_path: Path) -> None:
    """Given the stub, every exported name and constructor parameter is declared."""
    tree = ast.parse(Path("python/pyrmathsections/__init__.pyi").read_text())
    functions = {
        node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)
    }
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
    missing = tmp_path / "absent.so"
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathsections"],
        env={**os.environ, "RICEMATH_SECTIONS_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
    )
    messages = ("LibraryNotFoundError", str(missing), "target/release")
    if not result.returncode or not all(
        message in result.stderr for message in messages
    ):
        pytest.fail(result.stderr)


def test_code_decodes_on_another_thread() -> None:
    """Given a finished caller, when another thread decodes, its error survives."""

    def first() -> int:
        output = STRUCTS["section"]()
        return LIB.rm_sections_rectangle(4.0, 0.0, ct.byref(output), None)

    def second(code: int) -> None:
        output = STRUCTS["section"]()
        LIB.rm_sections_rectangle(0.0, 6.0, ct.byref(output), None)
        with pytest.raises(sections.InvalidInputError) as caught:
            check(code, ("width", "height", "out"))
        error = caught.value
        if (error.status, error.status_name, error.name) != (
            1,
            "invalid_input",
            "height",
        ):
            pytest.fail(str(error))

    with ThreadPoolExecutor(max_workers=1) as origin:
        code = origin.submit(first).result()
    with ThreadPoolExecutor(max_workers=1) as decoder:
        decoder.submit(second, code).result()


@pytest.mark.parametrize("code", [4, 513, 2305, 99])
def test_code_without_argument(code: int) -> None:
    """Given absent or unknown positions, decoding keeps only available diagnostics."""
    with pytest.raises(sections.SectionsError) as caught:
        check(code, ("width",))
    if caught.value.name:
        pytest.fail(str(caught.value))


def test_error_detail_layout() -> None:
    """Given the shared ABI, the Python layout matches all nine C fields."""
    expected_size = 208
    if ct.sizeof(ERROR_DETAIL) != expected_size or [
        getattr(ERROR_DETAIL, field[0]).offset for field in ERROR_DETAIL._fields_
    ] != [0, 4, 8, 16, 24, 32, 40, 48, 80]:
        pytest.fail("Error detail ABI differs")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("shape", "args", "name", "reason"),
    [
        ("rectangle", (0.0, 6.0), "width", "must be finite and greater than 0"),
        ("regular_polygon", (2, 1.0), "sides", "must be at least 3"),
    ],
)
def test_error_details(
    suffix: str,
    shape: str,
    args: tuple[float, ...],
    name: str,
    reason: str,
) -> None:
    """Given invalid geometry, both precisions retain core diagnostic text."""
    with pytest.raises(sections.InvalidInputError) as caught:
        getattr(sections, shape + suffix)(*args)
    error = caught.value
    if (error.name, error.reason, error.count) != (name, reason, 0):
        pytest.fail(str(error))
    if str(error) != f"invalid_input: {name} {reason}":
        pytest.fail(str(error))
