"""Check number selection at the public Python boundary."""

import csv
import math
import os
import re
import subprocess
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from types import ModuleType
from typing import cast

import pyrmathsections as sections
import pytest
from pyrmathsections._number_forms_generated import ROWS

impl: ModuleType = getattr(sections, "_impl")


def test_large_integer_refused() -> None:
    """Given an inexact integer, when a rounded form runs, then conversion fails."""
    with pytest.raises(ValueError, match="representable"):
        sections.torsion_circle(2**53 + 1)


def test_fraction_and_boolean() -> None:
    """Given exact inputs or bool, when called, then dispatch converts or refuses."""
    assert sections.torsion_circle(Fraction(2)) == sections.torsion_circle(2.0)
    with pytest.raises(TypeError, match="bool"):
        sections.torsion_circle(diameter=True)


def test_index_coverage() -> None:
    """Given each index row, when checked, then a form is tested or its reason is on the page."""
    root = Path(__file__).resolve().parents[2]
    with (root / "docs/number-forms.tsv").open() as source:
        assert list(csv.DictReader(source, delimiter="\t")) == ROWS
    page = (root / "python/README.md").read_text()
    scalar = {row["function"] for row in ROWS if row["ratio"] == "rounded"}
    assert scalar == {
        "torsion_circle",
        "torsion_hollow_circle",
        "torsion_ellipse",
        "torsion_equilateral_triangle",
        "torsion_rectangle",
        "shift",
        "rotate",
        "torsion_thin_wall_closed",
        "polygon_batch",
        "rectangle_batch",
    }
    for row in ROWS:
        name = row["function"]
        if row["f64"] == "-":
            continue
        if name not in scalar or name == "torsion_thin_wall_closed":
            assert f"`{name}`" in page
        if hasattr(sections, name):
            assert hasattr(sections, name + "_f32")


def _examples() -> list[tuple[str, tuple[object, ...]]]:
    """Read scalar examples directly from the shared list, including Moments fields."""
    result = []
    for row in ROWS:
        name = row["function"]
        if row["ratio"] != "rounded" or name in {
            "torsion_thin_wall_closed",
            "polygon_batch",
            "rectangle_batch",
        }:
            continue
        text = row["example"].replace("_f64", "")
        values = [
            Fraction(value.strip())
            if "/" not in value
            else Fraction(value.split("/")[0].strip()) / Fraction(value.split("/")[1].strip())
            for value in re.findall(r"-?\d+(?:\.\d+)?(?:\s*/\s*\d+(?:\.\d+)?)?", text)
        ]
        args = (
            # Keep exact fields at runtime to exercise record conversion at the boundary.
            (sections.Moments(*(cast("float", value) for value in values[:3])), *values[3:])
            if name in {"shift", "rotate"}
            else tuple(values)
        )
        result.append((name, args))
    return result


def _numbers(args: tuple[object, ...], convert: Callable[..., float]) -> tuple[object, ...]:
    """Convert real arguments and fields with the supplied number constructor."""
    return tuple(
        sections.Moments(*(convert(getattr(arg, field)) for field in ("ixx", "iyy", "ixy")))
        if hasattr(arg, "ixx")
        else convert(arg)
        for arg in args
    )


@pytest.mark.parametrize(("name", "args"), _examples())
def test_index_examples(name: str, args: tuple[object, ...]) -> None:
    """Given each scalar list example, when each form runs, then it agrees with its backend."""
    numpy = pytest.importorskip("numpy")
    plain = getattr(sections, name)
    backend = getattr(impl, name)
    floats = _numbers(args, float)
    assert plain(*floats) == backend(*floats)
    assert plain(*args) == backend(*floats)
    integers = _numbers(args, lambda value: int(value * 60))
    assert plain(*integers) == backend(*_numbers(integers, float))
    singles = _numbers(args, numpy.float32)
    assert plain(*singles) == getattr(sections, name + "_f32")(*_numbers(singles, float))
    bad = list(floats)
    bad[-1] = 2**53 + 1
    with pytest.raises(ValueError, match="representable"):
        plain(*bad)
    bad[-1] = Fraction(2**53 + 1)
    with pytest.raises(ValueError, match="representable"):
        plain(*bad)
    with pytest.raises(ZeroDivisionError):
        plain(*floats[:-1], Fraction(1, 0))
    with pytest.raises((ValueError, OverflowError, sections.SectionsError)):
        getattr(sections, name + "_f32")(*floats[:-1], math.ldexp(1.0, 128))


def test_mixed_types_and_kwargs() -> None:
    """Given mixed floats and exact values, when called by name, then f64 is selected."""
    numpy = pytest.importorskip("numpy")
    assert sections.torsion_ellipse(width=4, height=2.0) == sections.torsion_ellipse(4.0, 2.0)
    assert sections.torsion_hollow_circle(Fraction(2), 0.1) == sections.torsion_hollow_circle(
        2.0, 0.1
    )
    assert sections.rectangle(numpy.float32(2), numpy.float32(3)) == sections.rectangle_f32(
        2.0, 3.0
    )
    with pytest.raises(ValueError, match="representable"):
        sections.torsion_ellipse(2**53 + 1, 2.0)


def test_numpy_is_not_imported() -> None:
    """Given a fresh interpreter, when the package loads, then numpy stays unloaded."""
    result = subprocess.run(
        [sys.executable, "-c", "import sys, pyrmathsections; assert 'numpy' not in sys.modules"],
        env=os.environ.copy(),
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr


@pytest.mark.parametrize("name", ["polygon", "polygon_plastic", "torsion_thin_wall_open_approx"])
def test_sequence_single_dispatch(name: str) -> None:
    """Given existing slice bindings, when all coordinates are single, then f32 is selected."""
    numpy = pytest.importorskip("numpy")
    pairs = [(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)]
    if name == "torsion_thin_wall_open_approx":
        pairs = [(8.0, 0.01)]
    singles = [(numpy.float32(a), numpy.float32(b)) for a, b in pairs]
    widened = [(float(a), float(b)) for a, b in singles]
    assert getattr(sections, name)(singles) == getattr(sections, name + "_f32")(widened)
    assert getattr(sections, name)(numpy.asarray(singles)) == getattr(sections, name + "_f32")(
        widened
    )
    with pytest.raises(TypeError, match="ratio form"):
        getattr(sections, name)([(Fraction(a), Fraction(b)) for a, b in pairs])


def test_representable_large_integer_and_overflow() -> None:
    """Given boundary values, when converted, then only exact f64 integers survive."""
    assert sections.torsion_circle(2**54) == sections.torsion_circle(float(2**54))
    with pytest.raises(ValueError, match="representable"):
        sections.torsion_circle(2**1024)
    with pytest.raises(ValueError, match="range of f32"):
        sections.rotate_f32(sections.Moments(1.0, 2.0, 0.0), 2**128)
    with pytest.raises(TypeError, match="bool"):
        sections.polygon([(False, 0.0), (2.0, 0.0), (0.0, 2.0)])
