# Copyright (c) 2026 Kevin J. Rice
"""Measure call overhead: ctypes package against the pyo3 package."""

import argparse
import array
import math
import platform
import statistics
import sys
import timeit

from pyrmathsections import _ctypes as ctypes_package
from pyrmathsections import _native_pyo3 as pyo3_package

REPEATS = 5
LANES = 10_000
SIDES = 16


def nanoseconds(call: object, number: int) -> float:
    """Return the median of five repeats, in nanoseconds per call."""
    runs = timeit.repeat(call, number=number, repeat=REPEATS)
    return statistics.median(runs) / number * 1e9


def rows(number: int, batch_number: int) -> list[tuple[str, float, float]]:
    """Return (function, ctypes ns, pyo3 ns) for the four measured cases."""
    gon = [
        (5 * math.cos(2 * math.pi * i / SIDES), 5 * math.sin(2 * math.pi * i / SIDES))
        for i in range(SIDES)
    ]
    cases = [
        ("rectangle(4.0, 6.0)", lambda p: lambda: p.rectangle(4.0, 6.0)),
        ("polygon (16-gon)", lambda p: lambda: p.polygon(gon)),
        (
            "torsion_rectangle(4.0, 6.0)",
            lambda p: lambda: p.torsion_rectangle(4.0, 6.0),
        ),
    ]
    result = [
        (
            name,
            nanoseconds(make(ctypes_package), number),
            nanoseconds(make(pyo3_package), number),
        )
        for name, make in cases
    ]
    xs = array.array("d", [gon[i % SIDES][0] for i in range(SIDES * LANES)])
    ys = array.array("d", [gon[i % SIDES][1] for i in range(SIDES * LANES)])
    out = array.array("d", [0.0] * (24 * LANES))
    status = array.array("i", [0] * LANES)

    def loop() -> None:
        for _ in range(LANES):
            pyo3_package.polygon(gon)

    def batch() -> None:
        pyo3_package.polygon_batch(xs, ys, LANES, out, status)

    # Here the first column is the Python loop of pyo3 `polygon`, the second is one batch call.
    result.append(
        (
            f"polygon_batch ({LANES} lanes) vs loop",
            nanoseconds(loop, batch_number) / LANES,
            nanoseconds(batch, batch_number) / LANES,
        ),
    )
    return result


def main() -> int:
    """Print the Markdown table and the machine line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--quick", action="store_true", help="fewer calls per repeat")
    arguments = parser.parse_args()
    number, batch_number = (200, 1) if arguments.quick else (20_000, 20)
    lines = [
        "| function | ctypes ns/call | pyo3 ns/call | ratio |",
        "|---|---|---|---|",
    ]
    lines += [
        f"| {name} | {slow:.0f} | {fast:.1f} | {slow / fast:.1f} |"
        for name, slow, fast in rows(number, batch_number)
    ]
    lines.append(
        "(last row: first column is a Python loop of pyo3 `polygon`, second is the batch)"
    )
    lines.append(
        f"Machine: {platform.machine()}, Python {platform.python_version()}, "
        f"batch kernel {pyo3_package.batch_kernel()}",
    )
    sys.stdout.write("\n".join(lines) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
