# Copyright (c) 2026 Kevin J. Rice
"""The overhead benchmark prints its table and machine line in quick mode."""

import subprocess
import sys
import time
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[3]
HEADER = "| function | ctypes ns/call | pyo3 ns/call | ratio |"
TIME_LIMIT = 10.0
DATA_ROWS = 4


def test_quick_benchmark_output() -> None:
    """Given --quick, then it ends in under 10 s with the header, 4 positive rows, Machine line."""
    start = time.monotonic()
    done = subprocess.run(
        [sys.executable, "python/pyo3/bench/overhead.py", "--quick"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    elapsed = time.monotonic() - start
    if done.returncode != 0:
        pytest.fail(f"exit {done.returncode}: {done.stderr}")
    if elapsed >= TIME_LIMIT:
        pytest.fail(f"took {elapsed:.1f} s")
    lines = done.stdout.splitlines()
    if HEADER not in lines:
        pytest.fail(f"header missing: {lines}")
    table = [ln for ln in lines if ln.startswith("| ") and ln != HEADER]
    if len(table) != DATA_ROWS:
        pytest.fail(f"expected 4 rows, got {table}")
    for row in table:
        numbers = [float(cell) for cell in row.strip("| ").split("|")[1:]]
        if len(numbers) != DATA_ROWS - 1 or min(numbers) <= 0:
            pytest.fail(f"bad row: {row}")
    if not any(ln.startswith("Machine: ") for ln in lines):
        pytest.fail("Machine line missing")
