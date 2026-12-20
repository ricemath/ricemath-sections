#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture record through the public Python package."""

import math
import os
import struct
from collections import Counter
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import pyrmathsections as sections
import pytest

PART_WIDTH = 11
BIT_WIDTH = 16
COLUMN_COUNT = 8
ROW_COUNT = 1338

SECTION_FIELDS = [
    "area",
    "cx",
    "cy",
    "ixx",
    "iyy",
    "ixy",
    "polar",
    "i1",
    "i2",
    "theta",
    "rx",
    "ry",
    "r1",
    "r2",
    "c_left",
    "c_right",
    "c_bottom",
    "c_top",
    "zx_bottom",
    "zx_top",
    "zy_left",
    "zy_right",
    "zpx",
    "zpy",
]
PLASTIC_FIELDS = ["zpx", "zpy", "x_pna", "y_pna"]


def require(condition: object, message: str) -> None:
    """Raise a replay difference with its contextual message."""
    if not condition:
        raise AssertionError(message)


def regular_polygon(args: list[float]) -> tuple[object, ...]:
    """Decode the unsigned side count before the circumradius."""
    return int(args[0]), args[1]


def pairs(args: list[float]) -> tuple[object, ...]:
    """Decode consecutive coordinates or segment length/thickness pairs."""
    return (list(zip(args[::2], args[1::2], strict=True)),)


def closed_segments(args: list[float]) -> tuple[object, ...]:
    """Decode enclosed area followed by segment pairs."""
    return args[0], pairs(args[1:])[0]


def parts(args: list[float]) -> tuple[object, ...]:
    """Decode shape, six parameters, dx, dy, angle and weight for each part."""
    require(len(args) % PART_WIDTH == 0, "incomplete composite part")
    return (
        [
            sections.Part(int(row[0]), row[1:7], *row[7:11])
            for start in range(0, len(args), PART_WIDTH)
            for row in (args[start : start + PART_WIDTH],)
        ],
    )


# One entry per fixture item: public function and flat-argument decoder.
FUNCTIONS: dict[str, tuple[Callable[..., object], Callable[[list[float]], tuple[object, ...]]]] = {
    "rectangle": (sections.rectangle, tuple),
    "circle": (sections.circle, tuple),
    "hollow_circle": (sections.hollow_circle, tuple),
    "hollow_rectangle": (sections.hollow_rectangle, tuple),
    "ellipse": (sections.ellipse, tuple),
    "hollow_ellipse": (sections.hollow_ellipse, tuple),
    "triangle": (sections.triangle, tuple),
    "trapezoid": (sections.trapezoid, tuple),
    "regular_polygon": (sections.regular_polygon, regular_polygon),
    "circular_sector": (sections.circular_sector, tuple),
    "circular_segment": (sections.circular_segment, tuple),
    "semicircle": (sections.semicircle, tuple),
    "i_shape": (sections.i_shape, tuple),
    "i_shape_symmetric": (sections.i_shape_symmetric, tuple),
    "i_shape_symmetric_filleted": (sections.i_shape_symmetric_filleted, tuple),
    "hollow_rectangle_rounded": (sections.hollow_rectangle_rounded, tuple),
    "i_shape_symmetric_filleted": (sections.i_shape_symmetric_filleted, tuple),
    "hollow_rectangle_rounded": (sections.hollow_rectangle_rounded, tuple),
    "channel": (sections.channel, tuple),
    "tee": (sections.tee, tuple),
    "angle": (sections.angle, tuple),
    "angle_equal": (sections.angle_equal, tuple),
    "z_shape": (sections.z_shape, tuple),
    "polygon": (sections.polygon, pairs),
    "composite": (sections.composite, parts),
    "torsion_circle": (sections.torsion_circle, tuple),
    "torsion_hollow_circle": (sections.torsion_hollow_circle, tuple),
    "torsion_ellipse": (sections.torsion_ellipse, tuple),
    "torsion_equilateral_triangle": (sections.torsion_equilateral_triangle, tuple),
    "torsion_rectangle": (sections.torsion_rectangle, tuple),
    "torsion_thin_wall_closed": (sections.torsion_thin_wall_closed, closed_segments),
    "torsion_thin_wall_open_approx": (sections.torsion_thin_wall_open_approx, pairs),
    "polygon_plastic": (sections.polygon_plastic, pairs),
}


@dataclass(frozen=True)
class Record:
    """One R line, preserving its expected result bit strings."""

    kind: str
    item: str
    case: str
    args: str
    status: int
    results: str
    name: str


def from_bits(bits: str) -> float:
    """Decode the f64 bit container used for both record precisions."""
    require(len(bits) == BIT_WIDTH, f"invalid bit pattern: {bits}")
    return struct.unpack("<d", int(bits, 16).to_bytes(8, "little"))[0]


def read_records() -> tuple[list[Record], int]:
    """Require the gate's results path and validate the R/END record framing."""
    path = os.environ.get("RICEMATH_SECTIONS_RESULTS")
    if not path:
        pytest.fail("RICEMATH_SECTIONS_RESULTS must be set to the Rust fixture results file")
    records = []
    end = None
    for line in Path(path).read_text().splitlines():
        require(end is None, "record after END")
        if line.startswith("END "):
            end = int(line[4:])
            continue
        columns = line.split("\t")
        require(len(columns) == COLUMN_COUNT and columns[0] == "R", f"invalid R record: {line}")
        _, kind, item, case, args, status, results, name = columns
        require(kind in {"f64", "f32"}, f"unknown precision: {kind}")
        require(status in {"0", "1", "2", "3", "4"}, f"unknown status: {status}")
        records.append(Record(kind, item, case, args, int(status), results, name))
    if end is None:
        pytest.fail("missing END count")
    return records, end


def compare_error(error: sections.SectionsError, status: int, name: str) -> None:
    """Check a replay error's class, status and core name, reusable by thread tests."""
    error_types = {
        1: sections.InvalidInputError,
        2: sections.TooFewVerticesError,
        3: sections.ZeroAreaError,
        4: sections.OutOfRangeError,
    }
    require(error.status == status, f"status: expected {status}, got {error.status}")
    require(isinstance(error, error_types[status]), f"error class: {type(error).__name__}")
    expected_name = name if status in {1, 4} else ""
    require(error.name == expected_name, f"name: expected {expected_name!r}, got {error.name!r}")


def compare_results(result: object, expected: str) -> None:
    """Compare every result field, allowing None only for absent plastic moduli."""
    if isinstance(result, float):
        values = [("torsion", result)]
    else:
        fields = PLASTIC_FIELDS if isinstance(result, sections.Plastic) else SECTION_FIELDS
        values = [(field, getattr(result, field)) for field in fields]
    bits = expected.split(",") if expected != "-" else []
    require(len(values) == len(bits), f"result count: expected {len(bits)}, got {len(values)}")
    for (field, value), reference in zip(values, bits, strict=True):
        if value is None:
            require(
                field in {"zpx", "zpy"} and math.isnan(from_bits(reference)),
                f"{field}: None requires a NaN record",
            )
        else:
            actual = struct.pack("<d", value)[::-1].hex()
            require(actual == reference, f"{field}: expected {reference}, got {actual}")


def replay_record(record: Record) -> None:
    """Call one public function and compare all outputs or its raised core error."""
    function, decoder = FUNCTIONS[record.item]
    if record.kind == "f32":
        function = getattr(sections, record.item + "_f32")
    args = [] if record.args == "-" else [from_bits(bits) for bits in record.args.split(",")]
    try:
        result = function(*decoder(args))
    except sections.SectionsError as error:
        compare_error(error, record.status, record.name)
        require(record.results == "-", "error record has results")
    else:
        require(record.status == 0, f"status: expected {record.status}, got success")
        compare_results(result, record.results)


def test_fixture_rows_replay() -> None:
    """Given all R lines, when replayed, then statuses, names and result bits agree."""
    records, _ = read_records()
    failures = []
    for record in records:
        try:
            replay_record(record)
        except (AssertionError, KeyError, TypeError, ValueError) as error:
            failures.append(f"{record.kind} {record.item} {record.case}: {error}")
    require(not failures, f"{len(failures)} replay differences:\n" + "\n".join(failures[:10]))


def test_every_item_covered() -> None:
    """Given the file, when counted, then all items and both precisions cover 1338 rows."""
    records, end = read_records()
    require(len(records) == end == ROW_COUNT, f"R count {len(records)}, END {end}; expected 1338")
    require(
        Counter(record.kind for record in records) == {"f64": 669, "f32": 669},
        "comparison failed",
    )
    for kind in ("f64", "f32"):
        seen = {record.item for record in records if record.kind == kind}
        require(
            seen == FUNCTIONS.keys(),
            f"{kind} item coverage differs: {seen ^ FUNCTIONS.keys()}",
        )
        for item in seen:
            function, _ = FUNCTIONS[item]
            require(callable(function), f"missing function: {item}")
            require(callable(getattr(sections, item + "_f32")), f"missing f32 function: {item}")
