# Copyright (c) 2026 Kevin J. Rice
"""The batch functions fill buffers with the same 24 values and status as the scalar functions."""

import array
import math
import random

import pytest

from pyrmathsections import _native_pyo3 as py

NAN_LANE = 5
DEGENERATE_LANE = 7
SUFFIXES = ("", "_f32")
LANES = (0, 1, 63, 64, 65, 200)
STATUS = {py.InvalidInputError: 1, py.TooFewVerticesError: 2, py.ZeroAreaError: 3}


class BatchSamples(random.Random):
    """Seeded samples for reproducible geometry checks, never for security."""


def lane_values(section: object) -> list[float]:
    """Return the 24 values of a section, with NaN for a missing modulus."""
    values = [getattr(section, name) for name in py.SECTION_FIELDS]
    return [math.nan if value is None else value for value in values]


def same(actual: list[float], expected: list[float]) -> bool:
    """Compare bit for bit, with NaN equal to NaN."""
    return repr(actual) == repr(expected)


def expect(function: object, *args: object) -> tuple[list[float], int]:
    """Return the scalar values and status of one lane."""
    try:
        return lane_values(function(*args)), 0
    except py.SectionsError as error:
        return [math.nan] * 24, STATUS.get(type(error), error.status)


def buffers(lanes: int, wrap: type) -> tuple[object, object, array.array, array.array]:
    """Return the output buffers, wrapped, and the arrays behind them."""
    values, codes = (
        array.array("d", [0.0] * (24 * lanes)),
        array.array("i", [0] * lanes),
    )
    return wrap(values), wrap(codes), values, codes


def rectangle_inputs(rng: random.Random, lanes: int) -> tuple[list[float], list[float]]:
    """Return widths and heights, with some invalid lanes."""
    width = [rng.uniform(0.5, 50) for _ in range(lanes)]
    height = [rng.uniform(0.5, 50) for _ in range(lanes)]
    for k in range(0, lanes, 9):
        width[k] = rng.choice([0.0, -1.0, math.nan])
    return width, height


@pytest.mark.parametrize("wrap", [lambda a: a, memoryview])
@pytest.mark.parametrize("suffix", SUFFIXES)
@pytest.mark.parametrize("lanes", LANES)
def test_rectangle_batch_equals_scalar(lanes: int, suffix: str, wrap: type) -> None:
    """Given rectangles in array or memoryview buffers, each lane equals `rectangle`."""
    kind = "f" if suffix else "d"
    width, height = rectangle_inputs(BatchSamples(lanes), lanes)
    out, status, values, codes = buffers(lanes, wrap)
    w, h = array.array(kind, width), array.array(kind, height)
    getattr(py, "rectangle_batch" + suffix)(wrap(w), wrap(h), out, status)
    scalar = getattr(py, "rectangle" + suffix)
    for k in range(lanes):
        expected, code = expect(scalar, w[k], h[k])
        if not same(list(values[24 * k : 24 * k + 24]), expected) or codes[k] != code:
            pytest.fail(f"rectangle lane {k}")


@pytest.mark.parametrize("wrap", [lambda a: a, memoryview])
@pytest.mark.parametrize("suffix", SUFFIXES)
@pytest.mark.parametrize("vertices", [3, 7, 16])
@pytest.mark.parametrize("lanes", LANES)
def test_polygon_batch_equals_scalar(
    lanes: int, vertices: int, suffix: str, wrap: type
) -> None:
    """Given polygons in vertex-major buffers, each lane equals `polygon`."""
    rng, kind = BatchSamples(lanes * 100 + vertices), "f" if suffix else "d"
    xs, ys = (
        array.array(kind, [0.0] * (lanes * vertices)),
        array.array(kind, [0.0] * (lanes * vertices)),
    )
    for k in range(lanes):
        for i in range(vertices):
            angle, radius = (
                2 * math.pi * (i + rng.uniform(0, 0.8)) / vertices,
                rng.uniform(1, 9),
            )
            xs[i * lanes + k], ys[i * lanes + k] = (
                radius * math.cos(angle),
                radius * math.sin(angle),
            )
        if k % 11 == NAN_LANE:
            xs[k] = math.nan
        if k % 13 == DEGENERATE_LANE:
            for i in range(vertices):
                xs[i * lanes + k], ys[i * lanes + k] = float(i), float(i)
    out, status, values, codes = buffers(lanes, wrap)
    getattr(py, "polygon_batch" + suffix)(wrap(xs), wrap(ys), lanes, out, status)
    scalar = getattr(py, "polygon" + suffix)
    for k in range(lanes):
        pairs = [(xs[i * lanes + k], ys[i * lanes + k]) for i in range(vertices)]
        expected, code = expect(scalar, pairs)
        if not same(list(values[24 * k : 24 * k + 24]), expected) or codes[k] != code:
            pytest.fail(f"polygon lane {k}")


def test_two_vertex_lanes_give_too_few_vertices() -> None:
    """Given 2 vertices per lane, each lane has status 2 and NaN fields."""
    out, status, values, codes = buffers(2, lambda a: a)
    py.polygon_batch(
        array.array("d", [0.0, 0.0, 1.0, 1.0]),
        array.array("d", [0.0, 0.0, 0.0, 0.0]),
        2,
        out,
        status,
    )
    if list(codes) != [2, 2] or not all(math.isnan(v) for v in values):
        pytest.fail("two vertices")


def test_batch_kernel_names_a_kernel() -> None:
    """Given the build, batch_kernel returns one of the known names."""
    if py.batch_kernel() not in ("scalar", "x86-64-v3 avx2", "aarch64 neon"):
        pytest.fail(py.batch_kernel())


def fields(error: BaseException) -> tuple[object, ...]:
    """Return the class name and the documented fields of a batch error."""
    names = {
        "LengthMismatchError": ("argument", "expected", "found"),
        "VertexLayoutError": ("len", "polygons"),
    }
    return (
        type(error).__name__,
        *(getattr(error, n) for n in names[type(error).__name__]),
    )


def run(function: str, *args: object) -> tuple[object, ...]:
    """Call a batch function that must fail with a layout error and return its fields."""
    try:
        getattr(py, function)(*args)
    except (py.LengthMismatchError, py.VertexLayoutError) as error:
        return fields(error)
    pytest.fail(f"{function} did not fail")


def test_layout_faults_raise_before_writing() -> None:
    """Given each length or layout fault, the batch raises and writes nothing."""
    d, i = (
        (lambda n: array.array("d", [1.0] * n)),
        (lambda n: array.array("i", [0] * n)),
    )
    out, status = d(48), i(2)
    cases = [
        (
            ("rectangle_batch", d(2), d(3), out, status),
            ("LengthMismatchError", "height", 2, 3),
        ),
        (
            ("rectangle_batch", d(2), d(2), d(47), status),
            ("LengthMismatchError", "out", 48, 47),
        ),
        (
            ("rectangle_batch", d(2), d(2), out, i(3)),
            ("LengthMismatchError", "out_status", 2, 3),
        ),
        (
            ("polygon_batch", d(6), d(5), 2, out, status),
            ("LengthMismatchError", "y", 6, 5),
        ),
        (
            ("polygon_batch", d(6), d(6), 2, d(47), status),
            ("LengthMismatchError", "out", 48, 47),
        ),
        (("polygon_batch", d(7), d(7), 2, out, status), ("VertexLayoutError", 7, 2)),
        (("polygon_batch", d(3), d(3), 0, d(0), i(0)), ("VertexLayoutError", 3, 0)),
    ]
    for args, expected in cases:
        if run(*args) != expected:
            pytest.fail(f"{args[0]}: {run(*args)} != {expected}")
    if not any(out) or any(status):
        pytest.fail("a failed call wrote to a buffer")
    if set(out) != {1.0}:
        pytest.fail("out changed")


@pytest.mark.parametrize("name", ["rectangle_batch", "rectangle_batch_f32"])
def test_bad_buffers_raise_buffer_error(name: str) -> None:
    """Given a bytes, read-only, wrong-format or strided buffer, BufferError and no write."""
    kind = "f" if name.endswith("f32") else "d"
    data = array.array(kind, [1.0, 2.0])
    status = array.array("i", [9, 9])
    out = array.array("d", [7.0] * 48)
    good = (data, data, out, status)
    bad = [
        (data, data, bytes(48 * 8), status),
        (data, data, memoryview(out).toreadonly(), status),
        (data, data, out, memoryview(status).toreadonly()),
        (data, data, memoryview(out)[::2], status),
        (data, data, array.array("f", [0.0] * 48), status),
        (data, data, out, array.array("l", [0, 0])),
        (b"1234", data, out, status),
    ]
    for args in bad:
        with pytest.raises(BufferError):
            getattr(py, name)(*args)
    if set(out) != {7.0} or list(status) != [9, 9]:
        pytest.fail("a failed call wrote to a buffer")
    getattr(py, name)(*good)
    if out[0] != py.rectangle(data[0], data[0]).area or status[0] != 0:
        pytest.fail("the good call did not write")


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_empty_buffers_still_validate_format_and_writeability(suffix: str) -> None:
    """Given empty lanes, wrong formats and read-only outputs still raise BufferError."""
    data = array.array("f" if suffix else "d")
    out, status = array.array("d"), array.array("i")
    rectangle = getattr(py, "rectangle_batch" + suffix)
    polygon = getattr(py, "polygon_batch" + suffix)
    for values, codes in (
        (b"", status),
        (memoryview(out).toreadonly(), status),
        (out, memoryview(status).toreadonly()),
        (array.array("f"), status),
        (array.array("u"), status),
    ):
        with pytest.raises(BufferError):
            rectangle(data, data, values, codes)
        with pytest.raises(BufferError):
            polygon(data, data, 0, values, codes)
    if out or status:
        pytest.fail("empty outputs changed")
