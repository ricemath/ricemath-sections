# Copyright (c) 2026 Kevin J. Rice
"""The wheel built by the gate has the abi3 tag, the module, the stub and the version."""

import re
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[3]
WHEELS = ROOT / "target" / "wheels"


def the_wheel() -> Path:
    """Return the one wheel of the gate step, or fail with the folder."""
    found = sorted(WHEELS.glob("*.whl"))
    if len(found) != 1:
        pytest.fail(f"expected one wheel in {WHEELS}, found {len(found)}")
    return found[0]


def test_wheel_tag_and_content() -> None:
    """Given the built wheel, then it has cp311-abi3, the module, stub, py.typed, ctypes layer."""
    wheel = the_wheel()
    if "-cp311-abi3-" not in wheel.name:
        pytest.fail(f"no cp311-abi3 tag: {wheel.name}")
    names = zipfile.ZipFile(wheel).namelist()
    modules = [
        n
        for n in names
        if re.fullmatch(r"pyrmathsections/_native_pyo3[^/]*\.(so|pyd)", n)
    ]
    if not modules:
        pytest.fail(f"no extension module in {names}")
    stub, typed, layer = "_native_pyo3.pyi", "py.typed", "_ctypes.py"
    pkg = "pyrmathsections"
    for required in (f"{pkg}/{stub}", f"{pkg}/{typed}", f"{pkg}/{layer}"):
        if not any(n.endswith("/" + required) or n == required for n in names):
            pytest.fail(f"{required} missing in {names}")


def test_wheel_version_equals_cargo() -> None:
    """Given the wheel, then its version equals the version in Cargo.toml."""
    cargo = (ROOT / "python/pyo3/Cargo.toml").read_text()
    match = re.search(r'^version = "([^"]+)"', cargo, re.MULTILINE)
    if match is None:
        pytest.fail("no version in Cargo.toml")
    wheel = the_wheel()
    if wheel.name.split("-")[1] != match.group(1):
        pytest.fail(f"wheel {wheel.name} differs from version {match.group(1)}")
