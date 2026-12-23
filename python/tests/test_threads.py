#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent calls with serial bits and retain errors across threads."""

import ctypes as ct
import struct
import time
from concurrent.futures import Future, ThreadPoolExecutor
from threading import Barrier

import pytest
from test_replay import FUNCTIONS, Record, from_bits, read_records, require

import pyrmathsections as sections
from pyrmathsections._errors import check
from pyrmathsections._native import LIB, STRUCTS

MAX_SECONDS = 20


def snapshot(result: object) -> tuple[object, ...]:
    """Keep every float's bits, including signed zero and any NaN payload."""
    values = [result] if isinstance(result, float) else vars(result).values()
    return tuple(
        None if value is None else struct.pack("<d", value) for value in values
    )


def evaluate(record: Record) -> tuple[object, ...]:
    """Decode one R line with the replay table and capture its result or error."""
    function, decoder = FUNCTIONS[record.item]
    if record.kind == "f32":
        function = getattr(sections, record.item + "_f32")
    args = (
        []
        if record.args == "-"
        else [from_bits(bits) for bits in record.args.split(",")]
    )
    try:
        return snapshot(function(*decoder(args)))
    except sections.SectionsError as error:
        return (
            type(error),
            error.status,
            error.name,
            error.status_name,
            error.reason,
            error.count,
        )


def transform(index: int) -> tuple[object, ...]:
    """Exercise all three transforms in both precisions, which have no R lines."""
    suffix = "_f32" if index % 2 else ""
    moments = sections.Moments(4.0, 1.0, 0.5)
    name, args = (
        ("shift", (moments, 2.0, -1.0, 3.0)),
        ("rotate", (moments, 0.5)),
        ("principal", (moments,)),
    )[index // 2]
    return snapshot(getattr(sections, name + suffix)(*args))


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every function runs four times, then serial bits agree."""
    started = time.monotonic()
    records, _ = read_records()
    serial = [evaluate(record) for record in records]
    transforms = [transform(index) for index in range(6)]
    # docs/c-api.md: the C library has no state; every Python call owns its detail
    # struct and output, so no call can read another call's error. ctypes releases
    # the Python lock during a CDLL call, allowing these C calls to overlap.
    with ThreadPoolExecutor(max_workers=8) as pool:
        require(
            list(pool.map(evaluate, records * 4)) == serial * 4,
            "concurrent R results differ",
        )
        require(
            list(pool.map(transform, list(range(6)) * 4)) == transforms * 4,
            "concurrent transforms differ",
        )
    require(
        time.monotonic() - started < MAX_SECONDS, "thread replay exceeded 20 seconds"
    )


def test_error_code_decoded_on_another_thread() -> None:
    """Given a saved code, when another thread fails then decodes it, its origin survives."""
    barrier = Barrier(2)

    def fail_rectangle() -> int:
        output = STRUCTS["section"]()
        code = LIB.rm_sections_rectangle(0.0, 6.0, ct.byref(output), None)
        barrier.wait(timeout=5)
        return code

    def decode_rectangle(first: Future[int]) -> tuple[object, ...]:
        barrier.wait(timeout=5)
        with pytest.raises(sections.InvalidInputError) as other:
            sections.circle(0.0)
        require(other.value.name == "diameter", "second call must fail on diameter")
        code = first.result(timeout=5)
        require(
            LIB.rm_sections_error_kind(code) == 1, "saved code must be invalid_input"
        )
        with pytest.raises(sections.InvalidInputError) as caught:
            check(code, ("width", "height", "out"))
        error = caught.value
        return type(error), error.status, error.name

    with ThreadPoolExecutor(max_workers=2) as pool:
        first = pool.submit(fail_rectangle)
        result = pool.submit(decode_rectangle, first).result(timeout=10)
    require(
        result == (sections.InvalidInputError, 1, "width"), "saved error was replaced"
    )
