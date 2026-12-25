# Copyright (c) 2026 Kevin J. Rice
"""Given 4 threads, when they replay the fixture rows, then the bits equal one thread."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import read_records, require
from test_threads import evaluate

PROBE = ["import sys", "assert not sys._is_gil_enabled()", "import pyrmathsections"]
PROBE.append(PROBE[1])


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    records, _ = read_records()
    serial = [evaluate(record) for record in records]
    with ThreadPoolExecutor(max_workers=4) as pool:
        # Four whole passes, so the four threads work on the same rows at the same time.
        passes = [pool.submit(lambda: [evaluate(record) for record in records]) for _ in range(4)]
        for one in passes:
            require(
                one.result(timeout=60) == serial, "a thread result differs from the serial bits"
            )


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    probe = getattr(sys, "_is_gil_enabled", None)
    if probe is None or probe():
        pytest.skip("this Python has no switched-off GIL")
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            ";".join(PROBE),
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    require(done.returncode == 0, "the import switched the GIL on: " + done.stderr)
