# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON.

Run it in a fresh process: python3 gil_probe.py. The import must not turn the lock on.
"""

import importlib
import json
import sys


def enabled() -> bool:
    """Return True when this interpreter holds a global lock now."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def same(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the import left the lock as it was (and off on a free-threaded build)."""
    if free_threaded:
        return pair == (False, False)
    return pair[0] == pair[1]


def main() -> None:
    """Read the lock state, import the package, read it again."""
    before = enabled()
    importlib.import_module("pyrmathsections")

    print(json.dumps({"before": before, "after": enabled()}))


if __name__ == "__main__":
    main()
