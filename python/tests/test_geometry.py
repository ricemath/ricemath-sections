#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the bound geometry functions, results equal the Rust core and the C example."""

import dataclasses
import math
import os
import struct
from pathlib import Path

import pytest

import pyrmathsections as sections

SQUARE = [(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0)]
HOLE = [
    sections.Part(sections.ShapeKind.RECTANGLE, (4.0, 6.0)),
    sections.Part(
        sections.ShapeKind.RECTANGLE, (2.0, 2.0), dx=1.0, dy=2.0, weight=-1.0
    ),
]
NEW = [
    "i_shape",
    "i_shape_symmetric",
    "channel",
    "tee",
    "angle",
    "angle_equal",
    "z_shape",
    "polygon",
    "polygon_plastic",
    "composite",
    "torsion_circle",
    "torsion_hollow_circle",
    "torsion_ellipse",
    "torsion_equilateral_triangle",
    "torsion_rectangle",
    "torsion_thin_wall_closed",
    "torsion_thin_wall_open_approx",
]
MIN_CASES = 2
PART_WIDTH = 11


def decode(value: str) -> float:
    """Read a big-endian hex double of the Rust replay file."""
    return struct.unpack(">d", bytes.fromhex(value))[0]


def call(function: object, name: str, args: list[float]) -> object:
    """Call a bound function with the arguments of one replay row."""
    pairs = list(zip(args[::2], args[1::2], strict=False))
    if name in {"polygon", "polygon_plastic", "torsion_thin_wall_open_approx"}:
        return function(pairs)
    if name == "torsion_thin_wall_closed":
        return function(args[0], list(zip(args[1::2], args[2::2], strict=False)))
    if name == "composite":
        rows = [args[i : i + PART_WIDTH] for i in range(0, len(args), PART_WIDTH)]
        return function([sections.Part(int(r[0]), r[1:7], *r[7:]) for r in rows])
    return function(*args)


def values(result: object) -> list[float]:
    """Flatten a result to floats, with NaN for a missing value."""
    if isinstance(result, float):
        return [result]
    return [math.nan if v is None else v for v in vars(result).values()]


def test_rust_core_bits() -> None:
    """Given Rust replay results, each new function returns the same bits in both precisions."""
    path = Path(
        os.environ.get("RICEMATH_SECTIONS_RESULTS", "target/python/fixture_results.tsv")
    )
    counts: dict[tuple[str, str], int] = {}
    for line in path.read_text().splitlines()[:-1]:
        _, kind, name, case, params, status, expected, _ = line.split("\t")
        if name not in NEW or status != "0":
            continue
        function = getattr(sections, name + ("_f32" if kind == "f32" else ""))
        args = [decode(v) for v in params.split(",")] if params != "-" else []
        actual = values(call(function, name, args))
        for index, (value, bits) in enumerate(
            zip(actual, expected.split(","), strict=True)
        ):
            if struct.pack(">d", value).hex() != bits and not (
                math.isnan(value) and math.isnan(decode(bits))
            ):
                pytest.fail(f"{kind} {name} {case}: value {index} bits")
        counts[kind, name] = counts.get((kind, name), 0) + 1
    if len(counts) != 2 * len(NEW) or min(counts.values()) < MIN_CASES:
        pytest.fail(f"Insufficient native coverage: {counts}")


def test_c_example_lines() -> None:
    """Given the inputs of the C example, the formatted values equal docs/c-api.md."""
    text = Path("docs/c-api.md").read_text()
    block = text.split("expected output of capi/examples/example.c -->")[1].split(
        "```"
    )[1]
    expected = {line.split(":")[0]: line for line in block.splitlines()[1:]}
    s = sections.i_shape_symmetric_f32(10, 6, 1, 0.5)
    got = [
        f"i_shape f32: area={s.area:.9g} ixx={s.ixx:.9g} zpx={s.zpx:.9g}",
    ]
    p = sections.polygon(SQUARE)
    zpx = "none" if p.zpx is None else f"{p.zpx:.17g}"
    got.append(f"polygon: area={p.area:.17g} cx={p.cx:.17g} cy={p.cy:.17g} zpx={zpx}")
    c = sections.composite(HOLE)
    got.append(f"composite: area={c.area:.17g} cy={c.cy:.17g} ixx={c.ixx:.17g}")
    j = sections.torsion_rectangle(4, 6)
    got.append(f"torsion rectangle: j={j:.17g}")
    r = sections.principal(sections.Moments(4, 1, 0.5))
    got.append(f"principal: i1={r.i1:.17g} i2={r.i2:.17g} theta={r.theta:.17g}")
    for line in got:
        if expected[line.split(":")[0]] != line:
            pytest.fail(line)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_transforms(suffix: str) -> None:
    """Given simple moments, a zero shift or turn keeps them and a quarter turn swaps axes."""
    moments = sections.Moments(4.0, 1.0, 0.0)
    shift = getattr(sections, "shift" + suffix)
    rotate = getattr(sections, "rotate" + suffix)
    if shift(moments, 2.0, 0.0, 0.0) != moments or rotate(moments, 0.0) != moments:
        pytest.fail("identity")
    turned = rotate(moments, math.pi / 2)
    if dataclasses.astuple(turned) != pytest.approx((1.0, 4.0, 0.0), abs=1e-6):
        pytest.fail(str(turned))
    plastic = getattr(sections, "polygon_plastic" + suffix)(SQUARE)
    if not isinstance(plastic, sections.Plastic):
        pytest.fail(str(plastic))


def raises(error: type[Exception], function: object, *args: object) -> Exception:
    """Return the caught error of a failing call."""
    with pytest.raises(error) as caught:
        function(*args)
    return caught.value


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid inputs, the matching errors carry the core name, reason and count."""
    polygon = getattr(sections, "polygon" + suffix)
    plastic = getattr(sections, "polygon_plastic" + suffix)
    error = raises(sections.TooFewVerticesError, polygon, [(0.0, 0.0), (1.0, 0.0)])
    if (error.status, error.count) != (2, 2):
        pytest.fail(str(error))
    raises(sections.TooFewVerticesError, plastic, [])
    raises(sections.ZeroAreaError, polygon, [(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)])
    error = raises(
        sections.InvalidInputError, polygon, [(0.0, 0.0), (math.nan, 0.0), (1.0, 1.0)]
    )
    if (error.name, error.reason) != ("vertices", "must be finite"):
        pytest.fail(str(error))
    raises(sections.ZeroAreaError, getattr(sections, "composite" + suffix), [])
    bad = sections.Part(sections.ShapeKind.RECTANGLE, (4.0, 6.0), dx=math.nan)
    error = raises(
        sections.InvalidInputError, getattr(sections, "composite" + suffix), [bad]
    )
    if (error.name, error.reason) != ("dx", "must be finite"):
        pytest.fail(str(error))
    error = raises(
        sections.InvalidInputError,
        getattr(sections, "torsion_thin_wall_open_approx" + suffix),
        [],
    )
    if (error.name, error.reason) != ("segments", "must not be empty"):
        pytest.fail(str(error))


def test_shape_kind_numbers() -> None:
    """Given the header, the 19 shape numbers run from 0 in order."""
    names = [kind.name for kind in sections.ShapeKind]
    kinds, last = 19, 18
    if (
        len(names) != kinds
        or last != sections.ShapeKind.Z_SHAPE
        or names[12] != "I_SHAPE"
    ):
        pytest.fail(str(names))
