# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 geometry, torsion and transform functions equal the ctypes ones bit for bit."""

import copy
import io
import math
import pickle
import pickletools
import random
from collections.abc import Callable

import pyrmathsections
import pytest
from pyrmathsections import _ctypes as ct
from pyrmathsections import _native_pyo3 as py

SUFFIXES = ("", "_f32")
FIELDS = {
    "Section": py.SECTION_FIELDS,
    "Plastic": ("zpx", "zpy", "x_pna", "y_pna"),
    "Moments": ("ixx", "iyy", "ixy"),
    "Principal": ("i1", "i2", "theta"),
}
SHAPES = {  # shape number: parameter count
    ct.ShapeKind.RECTANGLE: 2,
    ct.ShapeKind.CIRCLE: 1,
    ct.ShapeKind.HOLLOW_CIRCLE: 2,
    ct.ShapeKind.ELLIPSE: 2,
    ct.ShapeKind.TRIANGLE: 3,
}
TORSION = {
    "torsion_circle": 1,
    "torsion_hollow_circle": 2,
    "torsion_ellipse": 2,
    "torsion_equilateral_triangle": 1,
    "torsion_rectangle": 2,
}


class GeometrySamples(random.Random):
    """Seeded samples for reproducible geometry checks, never for security."""


def outcome(function: Callable[..., object], *args: object) -> str:
    """Return the exact text of a result, or the class and fields of the error."""
    try:
        result = function(*args)
    except (ct.SectionsError, py.SectionsError) as error:
        name = type(error).__name__
        fields = (error.status, error.status_name, error.name, error.reason, error.count)
        return f"{name} {fields}"
    names = FIELDS.get(type(result).__name__)
    if names is None:
        return repr(result)
    return repr([getattr(result, name) for name in names])


def check(name: str, *args: object) -> None:
    """Fail unless both packages give the same outcome, and it is an error when `fail`."""
    expected = outcome(getattr(ct, name), *args)
    actual = outcome(getattr(py, name), *args)
    if actual != expected:
        pytest.fail(f"{name}{args}: {actual} != {expected}")


def polygon_points(rng: random.Random) -> list[tuple[float, float]]:
    """Return a star-shaped polygon of 3 to 40 vertices."""
    count = rng.randint(3, 40)
    return [
        (r * math.cos(a), r * math.sin(a))
        for i in range(count)
        for r, a in ((rng.uniform(1, 10), 2 * math.pi * (i + rng.uniform(0, 0.8)) / count),)
    ]


def parts(rng: random.Random, part: Callable[..., object]) -> list[object]:
    """Return 1 to 4 parts: a large solid first, then solids and holes."""
    items = [part(ct.ShapeKind.RECTANGLE, [20.0, 20.0])]
    for _ in range(rng.randint(0, 3)):
        shape = rng.choice(list(SHAPES))
        size = [rng.uniform(1, 5) for _ in range(SHAPES[shape])]
        if shape == ct.ShapeKind.HOLLOW_CIRCLE:
            size[1] = size[0] / 4
        items.append(
            part(
                int(shape),
                size,
                rng.uniform(-3, 3),
                rng.uniform(-3, 3),
                rng.uniform(-1, 1),
                rng.choice([1.0, -1.0, 0.5]),
            ),
        )
    return items


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_polygon_and_plastic_match(suffix: str) -> None:
    """Given 20 polygons, polygon and polygon_plastic equal the ctypes results."""
    rng = GeometrySamples(7)
    for _ in range(20):
        points = polygon_points(rng)
        check("polygon" + suffix, points)
        check("polygon_plastic" + suffix, points)


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_composite_matches_with_either_part_class(suffix: str) -> None:
    """Given 20 composites with holes, both part classes give the ctypes result."""
    rng = GeometrySamples(11)
    for _ in range(20):
        seed = rng.random()
        expected = outcome(getattr(ct, "composite" + suffix), parts(GeometrySamples(seed), ct.Part))
        for part in (py.Part, ct.Part):
            actual = outcome(
                getattr(py, "composite" + suffix),
                parts(GeometrySamples(seed), part),
            )
            if actual != expected:
                pytest.fail(f"composite{suffix} {seed}: {actual} != {expected}")


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_torsion_matches(suffix: str) -> None:
    """Given 20 inputs each, every torsion function equals the ctypes function."""
    rng = GeometrySamples(13)
    for _ in range(20):
        for name, count in TORSION.items():
            args = sorted(rng.uniform(1, 10) for _ in range(count))[::-1]
            check(name + suffix, *args)
        segments = [(rng.uniform(1, 9), rng.uniform(0.1, 1)) for _ in range(rng.randint(1, 6))]
        check("torsion_thin_wall_closed" + suffix, rng.uniform(5, 50), segments)
        check("torsion_thin_wall_open_approx" + suffix, segments)


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_transforms_match(suffix: str) -> None:
    """Given 20 moment sets, shift, rotate and principal equal the ctypes results."""
    rng = GeometrySamples(17)
    for _ in range(20):
        a, b, c = (rng.uniform(1, 100) for _ in range(3))
        values = (a + b, a + c, rng.uniform(-a, a))
        for name, extra in (("shift", (3.0, 1.5, -2.0)), ("rotate", (0.7,)), ("principal", ())):
            expected = outcome(getattr(ct, name + suffix), ct.Moments(*values), *extra)
            actual = outcome(getattr(py, name + suffix), py.Moments(*values), *extra)
            if actual != expected:
                pytest.fail(f"{name}{suffix}: {actual} != {expected}")


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_errors_match(suffix: str) -> None:
    """Given the error inputs, both packages raise the same class and fields."""
    nan = math.nan
    bad = {
        "polygon": [
            [(0.0, 0.0), (1.0, 0.0)],
            [(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)],
            [(0.0, 0.0), (1.0, nan), (0.0, 1.0)],
        ],
        "polygon_plastic": [[(0.0, 0.0), (1.0, 0.0)], [(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)]],
        "composite": [[]],
        "torsion_thin_wall_open_approx": [[]],
    }
    for name, cases in bad.items():
        for case in cases:
            expected = outcome(getattr(ct, name + suffix), case)
            if "Error" not in expected:
                pytest.fail(f"{name}{suffix}{case} did not fail in ctypes")
            check(name + suffix, case)
    check("torsion_thin_wall_closed" + suffix, 4.0, [])
    check("composite" + suffix, [py.Part(0, [1.0, 1.0], weight=0.0)])
    check("composite" + suffix, [py.Part(99, [1.0])])


@pytest.mark.parametrize("suffix", SUFFIXES)
@pytest.mark.parametrize(
    "sides",
    [3.0, 40.0, 65.0, -0.0, 0.0, 2.0, 2.5, -1.0, math.nan, math.inf, 4294967296.0],
)
def test_composite_regular_polygon_sides_match(suffix: str, sides: float) -> None:
    """Given side-count boundaries, composite results and typed errors match ctypes."""
    part = py.Part(py.ShapeKind.REGULAR_POLYGON, [sides, 2.0])
    check("composite" + suffix, [part])


def test_shape_kind_numbers_and_records() -> None:
    """Given the classes, the shape numbers and record fields equal the ctypes ones."""
    for member in ct.ShapeKind:
        if int(getattr(py.ShapeKind, member.name)) != member.value:
            pytest.fail(member.name)
    if py.Plastic(1.0, 2.0, 3.0, 4.0) != py.Plastic(1.0, 2.0, 3.0, 4.0):
        pytest.fail("Plastic equality")
    part = py.Part(py.ShapeKind.RECTANGLE, (2.0, 3.0))
    if (part.shape, part.params, part.weight) != (0, [2.0, 3.0], 1.0):
        pytest.fail("Part fields")


def test_shape_kind_is_shared_integer_enum_and_round_trips() -> None:
    """Given either binding, enum members act as ints and support copy and pickle."""
    shape_kind_name = "ShapeKind"
    part_name = "Part"
    assert pyrmathsections.ShapeKind is getattr(ct, shape_kind_name) is py.ShapeKind
    member = py.ShapeKind.RECTANGLE
    assert isinstance(member, int)
    assert copy.copy(member) is member
    # This pickle contains only the locally created enum member.
    stream = io.BytesIO()
    pickle.Pickler(stream).dump(member)
    operations = list(pickletools.genops(stream.getvalue()))
    assert operations[-1][0].name == "STOP"
    assert any(operation.name == "REDUCE" for operation, _, _ in operations)
    for suffix in SUFFIXES:
        for layer in (ct, py):
            from_member = getattr(layer, "composite" + suffix)(
                [layer.Part(member, [2.0, 3.0])],
            )
            from_int = getattr(layer, "composite" + suffix)(
                [layer.Part(int(member), [2.0, 3.0])],
            )
            assert from_member == from_int
            assert tuple(
                getattr(from_member, field).hex()
                if isinstance(getattr(from_member, field), float)
                else getattr(from_member, field)
                for field in FIELDS["Section"]
            ) == tuple(
                getattr(from_int, field).hex()
                if isinstance(getattr(from_int, field), float)
                else getattr(from_int, field)
                for field in FIELDS["Section"]
            )
        errors = []
        for layer in (ct, py):
            with pytest.raises(layer.SectionsError) as caught:
                getattr(layer, "composite" + suffix)([layer.Part(99, [2.0, 3.0])])
            errors.append((type(caught.value).__name__, str(caught.value)))
        assert errors[0] == errors[1]
    assert py.Part(member, [2.0, 3.0]).shape is member
    assert getattr(ct, part_name)(int(member), [2.0, 3.0]).shape is member
