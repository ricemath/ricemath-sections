# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture record through the pyo3 package, scalar and batch."""

import array
import math
import os
import struct
from collections import defaultdict
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import pytest

from pyrmathsections import _native_pyo3 as py

PART_WIDTH = 11
BIT_WIDTH = 16
COLUMN_COUNT = 8
LANE_VALUES = 24
REPORT_LIMIT = 10
PLASTIC_FIELDS = ["zpx", "zpy", "x_pna", "y_pna"]
ERROR_TYPES = {
    1: py.InvalidInputError,
    2: py.TooFewVerticesError,
    3: py.ZeroAreaError,
    4: py.OutOfRangeError,
}


def require(condition: object, message: str) -> None:
    """Raise a replay difference with its message."""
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
    rows = [
        args[start : start + PART_WIDTH] for start in range(0, len(args), PART_WIDTH)
    ]
    return ([py.Part(int(row[0]), row[1:7], *row[7:11]) for row in rows],)


# Fixture item to argument decoder; the function has the item's name in the pyo3 module.
DECODERS: dict[str, Callable[[list[float]], tuple[object, ...]]] = {
    "regular_polygon": regular_polygon,
    "polygon": pairs,
    "polygon_plastic": pairs,
    "composite": parts,
    "torsion_thin_wall_closed": closed_segments,
    "torsion_thin_wall_open_approx": pairs,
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
    return struct.unpack(">d", bytes.fromhex(bits))[0]


def to_bits(value: float) -> str:
    """Encode a float as the record's bit string."""
    return struct.pack(">d", value).hex()


def read_records() -> list[Record]:
    """Read the R lines of the file named by the gate's results variable."""
    path = os.environ.get("RICEMATH_SECTIONS_RESULTS")
    if not path:
        pytest.fail(
            "RICEMATH_SECTIONS_RESULTS must be set to the Rust fixture results file"
        )
    records = []
    for line in Path(path).read_text().splitlines():
        if line.startswith("END "):
            continue
        columns = line.split("\t")
        require(
            len(columns) == COLUMN_COUNT and columns[0] == "R",
            f"invalid R record: {line}",
        )
        _, kind, item, case, args, status, results, name = columns
        records.append(Record(kind, item, case, args, int(status), results, name))
    return records


def record_args(record: Record) -> list[float]:
    """Decode the flat arguments of a record."""
    return (
        []
        if record.args == "-"
        else [from_bits(bits) for bits in record.args.split(",")]
    )


def compare_error(error: py.SectionsError, record: Record) -> None:
    """Check a raised error's class, status and core field name."""
    require(
        error.status == record.status,
        f"status: expected {record.status}, got {error.status}",
    )
    require(
        isinstance(error, ERROR_TYPES[record.status]), f"class: {type(error).__name__}"
    )
    expected = record.name if record.status in {1, 4} else ""
    require(error.name == expected, f"name: expected {expected!r}, got {error.name!r}")


def compare_results(result: object, expected: str) -> None:
    """Compare every result field bit for bit; None stands for a NaN modulus."""
    if isinstance(result, float):
        values = [("torsion", result)]
    else:
        fields = PLASTIC_FIELDS if isinstance(result, py.Plastic) else py.SECTION_FIELDS
        values = [(field, getattr(result, field)) for field in fields]
    bits = expected.split(",") if expected != "-" else []
    require(
        len(values) == len(bits),
        f"result count: expected {len(bits)}, got {len(values)}",
    )
    for (field, value), reference in zip(values, bits, strict=True):
        if value is None:
            nan = math.isnan(from_bits(reference))
            require(
                field in {"zpx", "zpy"} and nan, f"{field}: None requires a NaN record"
            )
        else:
            actual = to_bits(value)
            require(actual == reference, f"{field}: expected {reference}, got {actual}")


def replay_record(record: Record) -> None:
    """Call one pyo3 function and compare its outputs or its raised core error."""
    name = record.item + ("_f32" if record.kind == "f32" else "")
    args = record_args(record)
    try:
        result = getattr(py, name)(*DECODERS.get(record.item, tuple)(args))
    except py.SectionsError as error:
        compare_error(error, record)
        require(record.results == "-", "error record has results")
    else:
        require(record.status == 0, f"status: expected {record.status}, got success")
        compare_results(result, record.results)


def report(failures: list[str]) -> None:
    """Fail with the first ten differences."""
    shown = "\n".join(failures[:REPORT_LIMIT])
    require(not failures, f"{len(failures)} replay differences:\n{shown}")


def test_fixture_rows_pyo3() -> None:
    """Given all R lines, when replayed through pyo3, then statuses, names and bits agree."""
    failures = []
    for record in read_records():
        try:
            replay_record(record)
        except (AssertionError, KeyError, TypeError, ValueError) as error:
            failures.append(f"{record.kind} {record.item} {record.case}: {error}")
    report(failures)


def check_lane(record: Record, values: list[float], status: int) -> None:
    """Compare one batch lane with its line: status first, then the 24 values."""
    require(status == record.status, f"status: expected {record.status}, got {status}")
    if record.status != 0:
        return
    bits = record.results.split(",")
    require(len(bits) == LANE_VALUES, f"line has {len(bits)} values")
    for field, value, reference in zip(py.SECTION_FIELDS, values, bits, strict=True):
        if math.isnan(from_bits(reference)):
            same = math.isnan(value)
        else:
            same = to_bits(value) == reference
        require(same, f"{field}: expected {reference}, got {to_bits(value)}")


def run_group(kind: str, group: list[Record], vertices: int | None) -> list[str]:
    """Run the lines of one precision (and vertex count) as lanes of one batch call."""
    code = "f" if kind == "f32" else "d"
    suffix = "_f32" if kind == "f32" else ""
    lanes = len(group)
    columns = list(zip(*[record_args(record) for record in group], strict=True))
    out = array.array("d", [0.0] * (LANE_VALUES * lanes))
    status = array.array("i", [0] * lanes)
    if vertices is None:
        width, height = (array.array(code, column) for column in columns)
        getattr(py, "rectangle_batch" + suffix)(width, height, out, status)
    else:
        # Vertex-major layout: vertex i of lane k is at i * lanes + k.
        xs = array.array(code, [v for i in range(vertices) for v in columns[2 * i]])
        ys = array.array(code, [v for i in range(vertices) for v in columns[2 * i + 1]])
        getattr(py, "polygon_batch" + suffix)(xs, ys, lanes, out, status)
    failures = []
    for k, record in enumerate(group):
        try:
            check_lane(
                record, list(out[LANE_VALUES * k : LANE_VALUES * (k + 1)]), status[k]
            )
        except AssertionError as error:
            failures.append(f"{record.kind} {record.item} {record.case}: {error}")
    return failures


def test_fixture_rows_batch() -> None:
    """Given rectangle and polygon lines as lanes, when batched, then every lane equals its line."""
    groups: dict[tuple[str, int | None], list[Record]] = defaultdict(list)
    for record in read_records():
        if record.item == "rectangle":
            groups[record.kind, None].append(record)
        elif record.item == "polygon":
            groups[record.kind, len(record_args(record)) // 2].append(record)
    require(groups, "no rectangle or polygon lines")
    failures = []
    for (kind, vertices), group in groups.items():
        failures += run_group(kind, group, vertices)
    report(failures)
