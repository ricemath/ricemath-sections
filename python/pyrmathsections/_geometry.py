# Copyright (c) 2026 Kevin J. Rice
"""Polygons, composites, torsion constants and moment transforms in both precisions."""

import ctypes as ct
import enum
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import ERROR_DETAIL, LIB, STRUCTS
from ._shapes import Section, to_section

SHAPES = [
    "RECTANGLE",
    "CIRCLE",
    "HOLLOW_CIRCLE",
    "HOLLOW_RECTANGLE",
    "ELLIPSE",
    "HOLLOW_ELLIPSE",
    "TRIANGLE",
    "TRAPEZOID",
    "REGULAR_POLYGON",
    "CIRCULAR_SECTOR",
    "CIRCULAR_SEGMENT",
    "SEMICIRCLE",
    "I_SHAPE",
    "I_SHAPE_SYMMETRIC",
    "CHANNEL",
    "TEE",
    "ANGLE",
    "ANGLE_EQUAL",
    "Z_SHAPE",
]
ShapeKind = enum.IntEnum(
    "ShapeKind", {name: number for number, name in enumerate(SHAPES)}
)
ShapeKind.__module__ = "pyrmathsections"
MAX_PARAMS = 6
# C values that ctypes.byref and the C calls accept.
Out = (
    ct.Structure
    | ct.Array[ct.c_double]
    | ct.Array[ct.c_float]
    | ct.c_double
    | ct.c_float
)
Scalar = type[ct.c_double] | type[ct.c_float]
TORSION = {
    "torsion_circle": "diameter",
    "torsion_hollow_circle": "diameter thickness",
    "torsion_ellipse": "width height",
    "torsion_equilateral_triangle": "side",
    "torsion_rectangle": "width height",
}


@dataclass(frozen=True)
class Plastic:
    """Plastic section moduli and the plastic neutral axis position."""

    zpx: float
    zpy: float
    x_pna: float
    y_pna: float


@dataclass(frozen=True)
class Part:
    """One part of a composite; a negative weight is a hole."""

    shape: int
    params: Sequence[float]
    dx: float = 0.0
    dy: float = 0.0
    angle: float = 0.0
    weight: float = 1.0


@dataclass(frozen=True)
class Moments:
    """Second moments and product of inertia."""

    ixx: float
    iyy: float
    ixy: float


@dataclass(frozen=True)
class Principal:
    """Principal second moments and the angle of the first axis."""

    i1: float
    i2: float
    theta: float


for _type in (Plastic, Part, Moments, Principal, ShapeKind):
    _type.__module__ = "pyrmathsections"


def call(
    name: str, suffix: str, names: Sequence[str], args: Sequence[object], out: Out
) -> None:
    """Call one C function with a new detail struct and raise on a failure code."""
    detail = ERROR_DETAIL()
    function = getattr(LIB, "rm_sections_" + name + suffix)
    check(function(*args, ct.byref(out), ct.byref(detail)), [*names, "out"], detail)


def packer(
    scalar: Scalar,
) -> Callable[[Sequence[tuple[float, float]]], tuple[Out, int]]:
    """Return a function that copies pairs into a flat C array and gives the pair count."""

    def flat(pairs: Sequence[tuple[float, float]]) -> tuple[Out, int]:
        values = [value for pair in pairs for value in pair]
        # A valid pointer is needed even for count 0, so the core reports the error.
        return (scalar * max(len(values), 1))(*values), len(pairs)

    return flat


def geometry(suffix: str) -> dict[str, Callable[..., object]]:
    """Build polygon and composite functions of one precision."""
    scalar = ct.c_float if suffix else ct.c_double
    flat = packer(scalar)

    def polygon(vertices: Sequence[tuple[float, float]]) -> Section:
        output = STRUCTS["section" + suffix]()
        data, count = flat(vertices)
        call("polygon", suffix, ("vertices", "count"), (data, count), output)
        return to_section(output)

    def polygon_plastic(vertices: Sequence[tuple[float, float]]) -> Plastic:
        output = STRUCTS["plastic" + suffix]()
        data, count = flat(vertices)
        call("polygon_plastic", suffix, ("vertices", "count"), (data, count), output)
        return Plastic(output.zpx, output.zpy, output.x_pna, output.y_pna)

    def composite(parts: Sequence[Part]) -> Section:
        items = []
        for part in parts:
            if len(part.params) > MAX_PARAMS:
                message = "params holds at most 6 values"
                raise ValueError(message)
            padded = [*part.params, *[0.0] * (MAX_PARAMS - len(part.params))]
            items.append(
                STRUCTS["part" + suffix](
                    int(part.shape),
                    (scalar * MAX_PARAMS)(*padded),
                    part.dx,
                    part.dy,
                    part.angle,
                    part.weight,
                ),
            )
        output = STRUCTS["section" + suffix]()
        data = (STRUCTS["part" + suffix] * max(len(items), 1))(*items)
        call("composite", suffix, ("parts", "count"), (data, len(items)), output)
        return to_section(output)

    return {
        function.__name__: function
        for function in (polygon, polygon_plastic, composite)
    }


def torsion(suffix: str) -> dict[str, Callable[..., object]]:
    """Build the torsion functions of one precision."""
    scalar = ct.c_float if suffix else ct.c_double
    flat = packer(scalar)

    def scalar_function(name: str, names: str) -> Callable[..., float]:
        def evaluate(*args: float) -> float:
            output = scalar()
            call(name, suffix, names.split(), args, output)
            return output.value

        evaluate.__signature__ = Signature(
            [
                Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
                for p in names.split()
            ],
        )
        return evaluate

    def torsion_thin_wall_closed(
        enclosed_area: float,
        segments: Sequence[tuple[float, float]],
    ) -> float:
        output, (data, count) = scalar(), flat(segments)
        call(
            "torsion_thin_wall_closed",
            suffix,
            ("enclosed_area", "segments", "count"),
            (enclosed_area, data, count),
            output,
        )
        return output.value

    def torsion_thin_wall_open_approx(segments: Sequence[tuple[float, float]]) -> float:
        output, (data, count) = scalar(), flat(segments)
        call(
            "torsion_thin_wall_open_approx",
            suffix,
            ("segments", "count"),
            (data, count),
            output,
        )
        return output.value

    pair: tuple[Callable[..., object], ...] = (
        torsion_thin_wall_closed,
        torsion_thin_wall_open_approx,
    )
    functions: dict[str, Callable[..., object]] = {f.__name__: f for f in pair}
    return functions | {
        name: scalar_function(name, names) for name, names in TORSION.items()
    }


def transforms(suffix: str) -> dict[str, Callable[..., object]]:
    """Build the moment transforms of one precision."""

    def shift(moments: Moments, area: float, dx: float, dy: float) -> Moments:
        output = STRUCTS["moments" + suffix]()
        names = ("ixx", "iyy", "ixy", "area", "dx", "dy")
        call("shift", suffix, names, (*vars(moments).values(), area, dx, dy), output)
        return Moments(output.ixx, output.iyy, output.ixy)

    def rotate(moments: Moments, angle: float) -> Moments:
        output = STRUCTS["moments" + suffix]()
        call(
            "rotate",
            suffix,
            ("ixx", "iyy", "ixy", "angle"),
            (*vars(moments).values(), angle),
            output,
        )
        return Moments(output.ixx, output.iyy, output.ixy)

    def principal(moments: Moments) -> Principal:
        output = STRUCTS["principal" + suffix]()
        call(
            "principal",
            suffix,
            ("ixx", "iyy", "ixy"),
            tuple(vars(moments).values()),
            output,
        )
        return Principal(output.i1, output.i2, output.theta)

    return {function.__name__: function for function in (shift, rotate, principal)}


def make(suffix: str) -> dict[str, Callable[..., object]]:
    """Build the public functions of one precision."""
    functions = geometry(suffix) | torsion(suffix) | transforms(suffix)
    for name, function in functions.items():
        function.__name__ = function.__qualname__ = name + suffix
    return functions
