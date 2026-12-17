# Copyright (c) 2026 Kevin J. Rice
"""Plane section geometry through the standard-library ctypes C binding."""

from . import _errors, _fem, _geometry, _native, _shapes

__version__: str = _native.LIB.rm_sections_version().decode()
_exports: list[str] = [
    "Section",
    "SectionsError",
    "InvalidInputError",
    "TooFewVerticesError",
    "ZeroAreaError",
    "OutOfRangeError",
    "LibraryNotFoundError",
]
Section = _shapes.Section
LibraryNotFoundError = _native.LibraryNotFoundError
for _name in set(_exports) - {"Section", "LibraryNotFoundError"}:
    globals()[_name] = getattr(_errors, _name)
for _name, _parameters in _shapes.PARAMETERS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _shapes.constructor(_name, _parameters, _suffix)
        _exports.append(_name + _suffix)

for _suffix in ("", "_f32"):
    for _name, _function in _geometry.make(_suffix).items():
        globals()[_name + _suffix] = _function
        _exports.append(_name + _suffix)
for _suffix in ("", "_f32"):
    for _name, _function in _fem.make(_suffix).items():
        globals()[_name] = _function
        _exports.append(_name)
globals()["ShearAreas"] = _fem.ShearAreas
_exports.append("ShearAreas")
for _name in ("Plastic", "Part", "Moments", "Principal", "ShapeKind"):
    globals()[_name] = getattr(_geometry, _name)
    _exports.append(_name)

# The export list is built at import time, so it is set through globals().
globals()["__all__"] = list(_exports)
