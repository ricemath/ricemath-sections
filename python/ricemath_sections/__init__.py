# Copyright (c) 2026 Kevin J. Rice
"""Plane section geometry through the standard-library ctypes C binding."""

from . import _errors, _native, _shapes

__version__: str = _native.LIB.rm_sections_version().decode()
_exports = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "OutOfRangeError",
    "Section",
    "SectionsError",
    "TooFewVerticesError",
    "ZeroAreaError",
]
Section = _shapes.Section
LibraryNotFoundError = _native.LibraryNotFoundError
for _name in set(_exports) - {"Section", "LibraryNotFoundError"}:
    globals()[_name] = getattr(_errors, _name)
for _name, _parameters in _shapes.PARAMETERS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _shapes.constructor(_name, _parameters, _suffix)
        _exports.append(_name + _suffix)

__all__ = []
__all__.extend(_exports)
