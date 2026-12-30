# Copyright (c) 2026 Kevin J. Rice
"""Given a fresh process, the import of the package leaves the GIL state as it was."""

import importlib
import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path
from types import ModuleType

import pyrmathsections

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
    where = str(Path(pyrmathsections.__file__).resolve().parent.parent)
    env = os.environ | {"PYTHONPATH": where} | {"PROBE": str(PROBE)}
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            "import os, runpy; runpy.run_path(os.environ['PROBE'], run_name='__main__')",
        ],
        cwd=PROBE.parent,
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
        env=env,
    )
    assert done.returncode == 0, done.stderr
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
