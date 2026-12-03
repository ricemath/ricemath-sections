# Copyright (c) 2026 Kevin J. Rice
"""The stub matches the module and the version matches Cargo.toml."""

import ast
import inspect
import tomllib
from pathlib import Path

import ricemath_sections_pyo3 as py

ROOT = Path(__file__).resolve().parents[1]


def stub_parameters() -> dict[str, list[str]]:
    tree = ast.parse((ROOT / "ricemath_sections_pyo3.pyi").read_text())
    return {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }


def test_every_function_has_a_stub_with_the_same_parameters() -> None:
    stubs = stub_parameters()
    public = [n for n in dir(py) if not n.startswith("_") and inspect.isbuiltin(getattr(py, n))]
    assert len(public) == 24
    for name in public:
        names = list(inspect.signature(getattr(py, name)).parameters)
        assert stubs[name] == names, name


def test_classes_have_stubs() -> None:
    tree = ast.parse((ROOT / "ricemath_sections_pyo3.pyi").read_text())
    stubbed = {n.name for n in tree.body if isinstance(n, ast.ClassDef)}
    classes = {n for n in dir(py) if isinstance(getattr(py, n), type)}
    assert classes <= stubbed


def test_version_matches_cargo_toml() -> None:
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text())
    assert py.__version__ == cargo["package"]["version"]
