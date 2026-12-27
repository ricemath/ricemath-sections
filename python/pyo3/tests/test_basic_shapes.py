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
STUB = ast.parse((ROOT.parent / "pyrmathsections" / "_native_pyo3.pyi").read_text()).body


def test_every_function_has_a_stub_with_the_same_parameters() -> None:
    """Given the module, each function has a stub with equal parameter names."""
    funcs = (n for n in STUB if isinstance(n, ast.FunctionDef))
    stubs = {n.name: [a.arg for a in n.args.args] for n in funcs}
    public = [n for n in dir(py) if not n.startswith("_") and inspect.isbuiltin(getattr(py, n))]
    bad = [n for n in public if stubs[n] != list(inspect.signature(getattr(py, n)).parameters)]
    if bad or len(public) < len(NAMES) * 2:
        pytest.fail(f"stub mismatch {bad} {len(public)}")


def test_version_matches_cargo_toml() -> None:
    """Given Cargo.toml, the module version equals its package version."""
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text())
    if py.__version__ != cargo["package"]["version"]:
        pytest.fail("version differs from Cargo.toml")


def stub_symbols(source: str) -> tuple[set[str], dict[str, set[str]], dict[str, dict[str, str]]]:
    """Read public module names, class members and enum member annotations from a stub."""
    tree = ast.parse(source)
    names: set[str] = set()
    members: dict[str, set[str]] = {}
    enum_members: dict[str, dict[str, str]] = {}
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)) and not node.name.startswith("_"):
            names.add(node.name)
        if isinstance(node, (ast.Assign, ast.AnnAssign)):
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            names.update(target.id for target in targets if isinstance(target, ast.Name) and not target.id.startswith("_"))
        if isinstance(node, ast.ClassDef):
            fields = {
                item.target.id
                for item in node.body
                if isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name)
            }
            members[node.name] = fields | {
                item.name for item in node.body if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef))
            }
            if any(isinstance(base, ast.Attribute) and base.attr == "IntEnum" for base in node.bases):
                enum_members[node.name] = {
                    item.target.id: ast.unparse(item.annotation)
                    for item in node.body
                    if isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name)
                }
    return names, members, enum_members


def stub_problems(source: str) -> list[str]:
    """Compare a stub's public surface with the compiled module."""
    names, members, enums = stub_symbols(source)
    problems = [f"name:{name}" for name in names if not hasattr(py, name)]
    stub_names = names
    runtime_names = {
        name for name in dir(py) if not name.startswith("_")
    }
    problems.extend(f"stub-name:{name}" for name in runtime_names if name not in stub_names)
    for name, required in members.items():
        value = getattr(py, name, None)
        if not name.endswith("Error"):
            runtime_members = {field for field in dir(value) if not field.startswith("_")}
            if hasattr(value, "__init__"):
                runtime_members.add("__init__")
            problems.extend(f"member:{name}.{field}" for field in runtime_members if field not in required)
            problems.extend(f"member:{name}.{field}" for field in required if not hasattr(value, field))
    for name, fields in enums.items():
        value = getattr(py, name, None)
        problems.extend(
            f"enum:{name}.{field}"
            for field, annotation in fields.items()
            if not isinstance(getattr(value, field, None), int) or annotation not in (name, "int")
        )
    return problems


def test_stub_surface_detects_missing_name_field_and_non_integer_enum_member() -> None:
    """Given edited stub copies, each public API drift is reported by the AST check."""
    path = ROOT.parent / "pyrmathsections" / "_native_pyo3.pyi"
    source = path.read_text()
    assert stub_problems(source) == []
    missing_name = source.replace("def rectangle(", "def absent_rectangle(", 1)
    missing_field = source.replace("class Plastic:\n    zpx: float\n", "class Plastic:\n", 1)
    non_int_enum = source.replace("    RECTANGLE: ShapeKind\n", "    RECTANGLE: str\n", 1)
    assert any(item.startswith("name:absent_rectangle") for item in stub_problems(missing_name))
    assert "member:Plastic.zpx" in stub_problems(missing_field)
    assert "enum:ShapeKind.RECTANGLE" in stub_problems(non_int_enum)
