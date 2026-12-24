# Copyright (c) 2026 Kevin J. Rice
"""The installed package uses the pyo3 module, which has every public name of the ctypes layer."""

import inspect

import pyrmathsections
import pytest
from pyrmathsections import _ctypes as ct
from pyrmathsections import _native_pyo3 as py

ERRORS = [
    "SectionsError",
    "InvalidInputError",
    "TooFewVerticesError",
    "ZeroAreaError",
    "OutOfRangeError",
    "LibraryNotFoundError",
]


def shape_of(function: object) -> list[tuple[str, object, object]]:
    """Return name, kind and default of every parameter (annotations are not compared)."""
    parameters = inspect.signature(function).parameters.values()
    return [(p.name, p.kind, p.default) for p in parameters]


def package_bases(error: type, names: set[str]) -> list[str]:
    """Return the names of the direct bases that are package error classes."""
    return [base.__name__ for base in error.__bases__ if base.__name__ in names]


def test_package_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathsections is imported, then _native_pyo3 is in use."""
    loaded = vars(pyrmathsections)["_impl"]
    if loaded is not py:
        pytest.fail(f"pyrmathsections uses {loaded!r}")
    for name in pyrmathsections.__all__:
        if name in ("NearLimitWarning", "UncertainMoments"):
            continue  # Python classes of the package; no native module has them.
        found = getattr(pyrmathsections, name)
        if getattr(found, "__wrapped__", found) is not getattr(py, name):
            pytest.fail(f"pyrmathsections.{name} is not the pyo3 object")


@pytest.mark.parametrize("name", ct.__all__)
def test_name_exists_with_the_same_signature(name: str) -> None:
    """Given both layers, then each ctypes name exists in pyo3 with the same signature."""
    if not hasattr(py, name):
        pytest.fail(f"{name} is missing in the pyo3 module")
    if name not in pyrmathsections.__all__:
        pytest.fail(f"{name} is missing in pyrmathsections.__all__")
    ours, theirs = getattr(ct, name), getattr(py, name)
    if inspect.isclass(ours):
        if not inspect.isclass(theirs):
            pytest.fail(f"{name} is a class in ctypes only")
        return
    if shape_of(theirs) != shape_of(ours):
        pytest.fail(f"{name}: pyo3 {shape_of(theirs)} != ctypes {shape_of(ours)}")


@pytest.mark.parametrize("name", ERRORS)
def test_error_classes_match(name: str) -> None:
    """Given both layers, then each error class has the same package base and built-in kind."""
    ours, theirs = getattr(ct, name), getattr(py, name)
    names = set(ERRORS)
    if package_bases(theirs, names) != package_bases(ours, names):
        pytest.fail(f"{name}: bases {theirs.__bases__} != {ours.__bases__}")
    if not issubclass(theirs, Exception):
        pytest.fail(f"{name} is not an Exception")
    if issubclass(ours, OSError) != issubclass(theirs, OSError):
        pytest.fail(f"{name}: OSError kind differs")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_same_error_class_is_raised(suffix: str) -> None:
    """Given a negative width, when both layers run, then both raise InvalidInputError."""
    for layer in (ct, py):
        with pytest.raises(layer.InvalidInputError):
            getattr(layer, "rectangle" + suffix)(-1.0, 2.0)
