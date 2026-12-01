# Copyright (c) 2026 Kevin J. Rice
"""C ABI layouts and one prototype table for both floating point precisions."""

import ctypes as ct
import os
import sys
from pathlib import Path

FIELDS = (
    (
        "area cx cy ixx iyy ixy polar i1 i2 theta rx ry r1 r2 "
        "c_left c_right c_bottom c_top zx_bottom zx_top zy_left zy_right zpx zpy"
    )
    .strip()
    .split()
)


def structure(name: str, layout: list[tuple[str, object]]) -> type[ct.Structure]:
    """Create a ctypes structure in header field order."""
    return type("rm_sections_" + name, (ct.Structure,), {"_fields_": layout})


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
        STRUCTS[kind + suffix] = structure(kind + suffix, layout)
ERROR = structure(
    "error",
    list(
        zip(
            ("count", "status", "name", "reason"),
            (ct.c_uint64, ct.c_int32, ct.c_char * 28, ct.c_char * 80),
            strict=True,
        )
    ),
)

# Lowercase: scalar, uint32, size; uppercase: pointers to scalar or ABI structs.
PROTOTYPES = """rectangle:ddS circle:dS hollow_circle:ddS hollow_rectangle:dddS ellipse:ddS
hollow_ellipse:ddddS triangle:dddS trapezoid:dddS regular_polygon:udS circular_sector:ddS
circular_segment:ddS semicircle:dS i_shape:ddddddS i_shape_symmetric:ddddS channel:ddddS
tee:ddddS angle:dddS angle_equal:ddS z_shape:ddddS polygon:DnS polygon_plastic:DnP
composite:AnS torsion_circle:dD torsion_hollow_circle:ddD torsion_ellipse:ddD
torsion_equilateral_triangle:dD torsion_rectangle:ddD torsion_thin_wall_closed:dDnD
torsion_thin_wall_open_approx:DnD shift:ddddddM rotate:ddddM principal:dddR""".strip().split()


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
        message = (
            f"Cannot load RICEMATH_SECTIONS_LIB={explicit!r}; "
            f"repository library: {default}: {error}"
        )
        raise LibraryNotFoundError(message) from error
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        names = ("section", "plastic", "part", "moments", "principal")
        types = {"d": scalar, "u": ct.c_uint32, "n": ct.c_size_t}
        types["D"] = ct.POINTER(scalar)
        types.update(
            {
                code: ct.POINTER(STRUCTS[name + suffix])
                for code, name in zip("SPAMR", names, strict=True)
            },
        )
        for row in PROTOTYPES:
            name, params = row.split(":")
            function = getattr(library, "rm_sections_" + name + suffix)
            function.argtypes = [types[token] for token in params]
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
