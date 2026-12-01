# Copyright (c) Kevin J. Rice
"""C ABI layouts and one prototype table for both floating point precisions."""

import ctypes as ct
import os
import sys
from pathlib import Path

FIELDS = [
    "area",
    "cx",
    "cy",
    "ixx",
    "iyy",
    "ixy",
    "polar",
    "i1",
    "i2",
    "theta",
    "rx",
    "ry",
    "r1",
    "r2",
    "c_left",
    "c_right",
    "c_bottom",
    "c_top",
    "zx_bottom",
    "zx_top",
    "zy_left",
    "zy_right",
    "zpx",
    "zpy",
]
STRUCTS: dict[str, type[ct.Structure]] = {}
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    for kind, names in (
        ("section", FIELDS),
        ("plastic", ["zpx", "zpy", "x_pna", "y_pna"]),
        ("moments", ["ixx", "iyy", "ixy"]),
        ("principal", ["i1", "i2", "theta"]),
        ("part", ["dx", "dy", "angle", "weight"]),
    ):
        layout = [(name, scalar) for name in names]
        if kind == "part":
            layout = [("shape", ct.c_uint32), ("params", scalar * 6), *layout]
        STRUCTS[kind + suffix] = type(
            "rm_sections_" + kind + suffix, (ct.Structure,), {"_fields_": layout}
        )
ERROR = type(
    "rm_sections_error",
    (ct.Structure,),
    {
        "_fields_": [
            ("count", ct.c_uint64),
            ("status", ct.c_int32),
            ("name", ct.c_char * 28),
            ("reason", ct.c_char * 80),
        ]
    },
)

PROTOTYPES = [
    "rectangle:scalar,scalar,*section",
    "circle:scalar,*section",
    "hollow_circle:scalar,scalar,*section",
    "hollow_rectangle:scalar,scalar,scalar,*section",
    "ellipse:scalar,scalar,*section",
    "hollow_ellipse:scalar,scalar,scalar,scalar,*section",
    "triangle:scalar,scalar,scalar,*section",
    "trapezoid:scalar,scalar,scalar,*section",
    "regular_polygon:uint32,scalar,*section",
    "circular_sector:scalar,scalar,*section",
    "circular_segment:scalar,scalar,*section",
    "semicircle:scalar,*section",
    "i_shape:scalar,scalar,scalar,scalar,scalar,scalar,*section",
    "i_shape_symmetric:scalar,scalar,scalar,scalar,*section",
    "channel:scalar,scalar,scalar,scalar,*section",
    "tee:scalar,scalar,scalar,scalar,*section",
    "angle:scalar,scalar,scalar,*section",
    "angle_equal:scalar,scalar,*section",
    "z_shape:scalar,scalar,scalar,scalar,*section",
    "polygon:*scalar,size,*section",
    "polygon_plastic:*scalar,size,*plastic",
    "composite:*part,size,*section",
    "torsion_circle:scalar,*scalar",
    "torsion_hollow_circle:scalar,scalar,*scalar",
    "torsion_ellipse:scalar,scalar,*scalar",
    "torsion_equilateral_triangle:scalar,*scalar",
    "torsion_rectangle:scalar,scalar,*scalar",
    "torsion_thin_wall_closed:scalar,*scalar,size,*scalar",
    "torsion_thin_wall_open_approx:*scalar,size,*scalar",
    "shift:scalar,scalar,scalar,scalar,scalar,scalar,*moments",
    "rotate:scalar,scalar,scalar,scalar,*moments",
    "principal:scalar,scalar,scalar,*principal",
]


class LibraryNotFoundError(OSError):
    """The explicit or repository C library could not be loaded."""


def load() -> ct.CDLL:
    """Load the library and configure every header function before use."""
    filename = (
        "ricemath_sections_capi.dll"
        if sys.platform == "win32"
        else "libricemath_sections_capi" + (".dylib" if sys.platform == "darwin" else ".so")
    )
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    explicit = os.environ.get("RICEMATH_SECTIONS_LIB")
    try:
        library = ct.CDLL(explicit if explicit is not None else str(default))
    except OSError as error:
        message = f"Cannot load RICEMATH_SECTIONS_LIB={explicit!r}; repository library: {default}: {error}"
        raise LibraryNotFoundError(message) from error
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        types = {
            "scalar": scalar,
            "uint32": ct.c_uint32,
            "size": ct.c_size_t,
            **{
                name: STRUCTS[name + suffix]
                for name in ("section", "plastic", "part", "moments", "principal")
            },
        }
        for row in PROTOTYPES:
            name, params = row.split(":")
            function = getattr(library, "rm_sections_" + name + suffix)
            function.argtypes = [
                ct.POINTER(types[token[1:]]) if token.startswith("*") else types[token]
                for token in params.split(",")
            ]
            function.restype = ct.c_int32
    for name, params, result in (
        ("last_error", [ct.POINTER(ERROR)], ct.c_int32),
        ("status_name", [ct.c_int32], ct.c_char_p),
        ("version", [], ct.c_char_p),
    ):
        function = getattr(library, "rm_sections_" + name)
        function.argtypes, function.restype = params, result
    return library


LIB = load()
