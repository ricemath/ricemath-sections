# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 shapes equal the ctypes shapes bit for bit; stub and version match."""

import ast
import dataclasses
import inspect
import math
import tomllib
from pathlib import Path

import pytest

from pyrmathsections import _ctypes as ct
from pyrmathsections import _native_pyo3 as py

NAMES = {
    "rectangle": 2,
    "circle": 1,
    "hollow_circle": 2,
    "hollow_rectangle": 3,
    "ellipse": 2,
    "hollow_ellipse": 4,
    "triangle": 3,
    "trapezoid": 3,
    "circular_sector": 2,
    "circular_segment": 2,
    "semicircle": 1,
    "regular_polygon": 2,
}
FIELDS = [f.name for f in dataclasses.fields(ct.Section)]
SUFFIXES = ("", "_f32")


def values(section: object) -> str:
    """Return the exact text (round-trip repr) of every field."""
    return repr([getattr(section, f) for f in FIELDS])


def inputs(name: str, seed: int) -> list[float]:
    """Return a valid input list drawn from a hash stream of the seed."""
    state = [seed + 1]

    def draw(low: float, high: float) -> float:
        state[0] = (state[0] * 6364136223846793005 + 1442695040888963407) % 2**64
        return low + (high - low) * (state[0] >> 11) / 2**53

    def dim() -> float:
        return 10 ** draw(-3, 3)

    if name == "regular_polygon":
        return [3 + int(draw(0, 10)), dim()]
    if name in ("circular_sector", "circular_segment"):
        return [dim(), draw(0.05, 1.5)]
    large = [dim() for _ in range(NAMES[name])]
    if name == "hollow_circle":
        large[1] = large[0] * draw(0.01, 0.4)
    elif name == "hollow_rectangle":
        large[2] = min(large[:2]) * draw(0.01, 0.4)
    elif name == "hollow_ellipse":
        large[2] = large[0] * draw(0.1, 0.9)
        large[3] = large[1] * draw(0.1, 0.9)
    return large


def outcome(module: object, function: str, args: list[float]) -> object:
    """Return the error fields of a failed call."""
    try:
        return getattr(module, function)(*args)
    except (ct.SectionsError, py.SectionsError) as error:
        return (
            type(error).__name__,
            error.status,
            error.status_name,
            error.name,
            error.reason,
        )


@pytest.mark.parametrize("suffix", SUFFIXES)
@pytest.mark.parametrize("name", sorted(NAMES))
def test_bit_for_bit(name: str, suffix: str) -> None:
    """Given 40 inputs, every field equals the ctypes field bit for bit."""
    for seed in range(40):
        args = inputs(name, seed)
        expected = getattr(ct, name + suffix)(*args)
        actual = getattr(py, name + suffix)(*args)
        if values(actual) != values(expected):
            pytest.fail(f"{name} {args}")


@pytest.mark.parametrize("suffix", SUFFIXES)
@pytest.mark.parametrize("name", sorted(NAMES))
@pytest.mark.parametrize("bad", [0.0, -1.0, math.nan, math.inf])
def test_invalid_inputs_match(name: str, suffix: str, bad: float) -> None:
    """Given a bad dimension, both packages raise the same class and fields."""
    args = inputs(name, 1)
    args[0 if name == "triangle" else 1 if name == "regular_polygon" else -1] = bad
    expected = outcome(ct, name + suffix, args)
    actual = outcome(py, name + suffix, args)
    if not isinstance(expected, tuple) or actual != expected:
        pytest.fail(f"{name}{suffix} {bad}: {actual} != {expected}")


ROOT = Path(__file__).resolve().parents[1]
STUB = ast.parse(
    (ROOT.parent / "pyrmathsections" / "_native_pyo3.pyi").read_text()
).body


def test_every_function_has_a_stub_with_the_same_parameters() -> None:
    """Given the module, each function has a stub with equal parameter names."""
    funcs = (n for n in STUB if isinstance(n, ast.FunctionDef))
    stubs = {n.name: [a.arg for a in n.args.args] for n in funcs}
    public = [
        n
        for n in dir(py)
        if not n.startswith("_") and inspect.isbuiltin(getattr(py, n))
    ]
    bad = [
        n
        for n in public
        if stubs[n] != list(inspect.signature(getattr(py, n)).parameters)
    ]
    if bad or len(public) < len(NAMES) * 2:
        pytest.fail(f"stub mismatch {bad} {len(public)}")


def test_version_matches_cargo_toml() -> None:
    """Given Cargo.toml, the module version equals its package version."""
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text())
    if py.__version__ != cargo["package"]["version"]:
        pytest.fail("version differs from Cargo.toml")
