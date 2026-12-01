# Copyright (c) Kevin J. Rice
"""Plane section geometry through the standard-library ctypes C binding."""

from . import _errors, _shapes
from . import _native

__version__: str = _native.LIB.rm_sections_version().decode()
__all__ = [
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
for _name in set(__all__) - {"Section", "LibraryNotFoundError"}:
    globals()[_name] = getattr(_errors, _name)
for _name, _parameters in _shapes.PARAMETERS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _shapes.constructor(_name, _parameters, _suffix)
        __all__ += [_name + _suffix]
