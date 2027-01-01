# Copyright (c) 2026 Kevin J. Rice
"""Plane section geometry: the compiled pyo3 module when present, else the ctypes C binding."""

from importlib import import_module
from types import ModuleType


def _load() -> ModuleType:
    """Return the compiled module of the wheel, or the ctypes layer over a self-built C library."""
    try:
        return import_module("._native_pyo3", __name__)
    except ImportError:
        return import_module("._ctypes", __name__)


_impl: ModuleType = _load()
__version__: str = _impl.__version__
_exports: list[str] = [
    name for name in getattr(_impl, "__all__", dir(_impl)) if not name.startswith("_")
]
globals().update({name: getattr(_impl, name) for name in _exports})
# Imported after the layer is loaded; this import does not load the C library.
_uncertain: ModuleType = import_module("._uncertain", __name__)

# The plain functions keep their calls; the wrapper adds a path for uncertain arguments.
for _name in _uncertain.install(globals()):
    globals()[_name] = getattr(_uncertain, _name)
    _exports.append(_name)
# The export list depends on the loaded layer, so it is set through globals().
globals()["__all__"] = list(_exports)

_number_forms = import_module("._number_forms", __name__)
_number_forms._install(globals())
