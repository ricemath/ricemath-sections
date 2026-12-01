#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native results, Python returns the same geometry and input errors."""

import dataclasses
import math
import os
import struct
from pathlib import Path

import pytest
import ricemath_sections as sections


def test_pipe() -> None:
    """Given the documented pipe, its formatted fields match the C example."""
    pipe = sections.hollow_circle(100.0, 5.0)
    actual = " ".join(
        format(getattr(pipe, name), ".17g") for name in ("area", "ixx", "zx_top", "zpx")
    )
    if actual != "1492.2565104551518 1688115.1774523905 33762.303549047814 45166.666666666664":
        pytest.fail(actual)


@pytest.mark.parametrize("value", [0.0, -1.0, float("nan"), float("inf")])
def test_invalid(value: float) -> None:
    """Given bad dimensions, the first parameter and C reason survive."""
    with pytest.raises(sections.InvalidInputError) as caught:
        sections.rectangle(value, -6.0)
    error = caught.value
    if (error.status, error.status_name, error.name, error.reason) != (
        1,
        "invalid_input",
        "width",
        "must be finite and greater than 0",
    ):
        pytest.fail(str(error))


def test_native_bits() -> None:
    """Given Rust replay results, both precisions preserve every available field bit."""
    path = Path(os.environ.get("RICEMATH_SECTIONS_RESULTS", "target/python/fixture_results.tsv"))
    counts: dict[tuple[str, str], int] = {}
    for line in path.read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, kind, name, case, params, status, expected, _ = line.split("\t")
        function = getattr(sections, name + ("_f32" if kind == "f32" else ""), None)
        if function is None or status != "0":
            continue
        args = [struct.unpack(">d", bytes.fromhex(value))[0] for value in params.split(",")]
        if name == "regular_polygon":
            args[0] = int(args[0])
        result = function(*args)
        for field, value in zip(dataclasses.fields(result), expected.split(","), strict=True):
            actual = getattr(result, field.name)
            reference = struct.unpack(">d", bytes.fromhex(value))[0]
            if actual is None:
                if not math.isnan(reference):
                    pytest.fail(f"{kind} {name} {case}: unexpected None for {field.name}")
            elif struct.pack("<f" if kind == "f32" else "<d", actual) != struct.pack(
                "<f" if kind == "f32" else "<d",
                reference,
            ):
                pytest.fail(f"{kind} {name} {case}: {field.name}")
        counts[kind, name] = counts.get((kind, name), 0) + 1
    expected_functions, minimum_cases = 24, 2
    if len(counts) != expected_functions or min(counts.values()) < minimum_cases:
        pytest.fail(f"Insufficient native coverage: {counts}")
