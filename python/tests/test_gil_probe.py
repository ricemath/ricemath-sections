# Copyright (c) 2026 Kevin J. Rice
"""Given a fresh process, the import of the package leaves the GIL state as it was."""

import importlib
import json
import subprocess
import sys
import sysconfig
from pathlib import Path
from types import ModuleType

PROBE = Path(__file__).with_name("gil_probe.py")


def load_probe() -> ModuleType:
    """Return the probe module (the tests folder is not a package)."""
    sys.path.insert(0, str(PROBE.parent))
    try:
        return importlib.import_module("gil_probe")
    finally:
        sys.path.pop(0)


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the two values agree."""
    done = subprocess.run(
        ["/usr/bin/env", "python3", "-I", "gil_probe.py"],
        cwd=PROBE.parent,
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    seen = json.loads(done.stdout.strip().splitlines()[-1])
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert load_probe().same((seen["before"], seen["after"]), free_threaded=free), seen


def test_compare_rejects_a_wrong_pair() -> None:
    """Given a pair that differs, or a lock on a free-threaded build, then the compare says no."""
    same = load_probe().same
    assert same((True, True), free_threaded=False)
    assert same((False, False), free_threaded=True)
    assert not same((False, True), free_threaded=False)
    assert not same((True, False), free_threaded=False)
    assert not same((True, True), free_threaded=True)
    assert not same((False, True), free_threaded=True)
