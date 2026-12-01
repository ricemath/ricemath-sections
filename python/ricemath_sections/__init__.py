"""Plane section geometry through the standard-library ctypes C binding."""

from . import _errors, _shapes
from ._native import LIB

__version__: str = LIB.rm_sections_version().decode()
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
for _name in __all__[1:]:
    globals()[_name] = getattr(_errors, _name)
for _name, _parameters in _shapes.PARAMETERS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _shapes.constructor(_name, _parameters, _suffix)
        __all__.append(_name + _suffix)
