# Copyright (c) 2026 Kevin J. Rice
"""C ABI layouts and one prototype table for both floating point precisions."""

import ctypes as ct
import os
import sys
from pathlib import Path

FIELDS = """area cx cy ixx iyy ixy polar i1 i2 theta rx ry r1 r2
c_left c_right c_bottom c_top zx_bottom zx_top zy_left zy_right zpx zpy""".strip().split()


class ErrorDetail(ct.Structure):
    """Caller-owned diagnostics, shared by both floating point precisions."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


ERROR_DETAIL = ErrorDetail


STRUCTS: dict[str, type[ct.Structure]] = {}
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    for row in """section: plastic:zpx,zpy,x_pna,y_pna moments:ixx,iyy,ixy
principal:i1,i2,theta part:dx,dy,angle,weight""".strip().split():
        kind, names = row.split(":")
        layout = [(name, scalar) for name in (names.split(",") if names else FIELDS)]
        if kind == "part":
            layout = [("shape", ct.c_uint32), ("params", scalar * 6), *layout]
        key = kind + suffix
        STRUCTS[key] = type("rm_sections_" + key, (ct.Structure,), {"_fields_": layout})
    STRUCTS["shear_areas" + suffix] = type(
        "rm_sections_shear_areas" + suffix,
        (ct.Structure,),
        {"_fields_": [(name, scalar) for name in ("asy", "asz", "ky", "kz")]},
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
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    explicit = os.environ.get("RICEMATH_SECTIONS_LIB")
    if explicit is not None:
        path = Path(explicit).resolve()
    elif bundled.is_file():
        path = bundled
    else:
        path = default
    try:
        library = ct.CDLL(str(path))
    except OSError as error:
        message = (
            f"Cannot load RICEMATH_SECTIONS_LIB={explicit!r}; "
            f"wheel library: {bundled}; "
            f"repository library: {default}: {error}"
        )
        raise LibraryNotFoundError(message) from error
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        names = ("section", "plastic", "part", "moments", "principal")
        types = {"d": scalar, "u": ct.c_uint32, "n": ct.c_size_t}
        types["D"] = ct.POINTER(scalar)
        types |= {
            code: ct.POINTER(STRUCTS[name + suffix])
            for code, name in zip("SPAMR", names, strict=True)
        }
        for row in PROTOTYPES:
            name, params = row.split(":")
            function = getattr(library, "rm_sections_" + name + suffix)
            function.argtypes = [types[token] for token in params] + [ct.POINTER(ERROR_DETAIL)]
            function.restype = ct.c_int32
        # FEM functions: nodes, node count, triangle indices, triangle count, [nu], result.
        pointers = (ct.POINTER(scalar), ct.c_size_t, ct.POINTER(ct.c_size_t), ct.c_size_t)
        shear = ct.POINTER(STRUCTS["shear_areas" + suffix])
        for name, result, extra in (
            ("torsion_constant", ct.POINTER(scalar), ()),
            ("warping_constant", ct.POINTER(scalar), ()),
            ("shear_centre", ct.POINTER(scalar), ()),
            ("shear_areas_pilkey", shear, (scalar,)),
            ("shear_areas_cowper", shear, (scalar,)),
        ):
            function = getattr(library, "rm_sections_fem_" + name + suffix)
            function.argtypes = [*pointers, *extra, result, ct.POINTER(ERROR_DETAIL)]
            function.restype = ct.c_int32
    for name, params, result in (
        ("error_kind", [ct.c_int32], ct.c_int32),
        ("error_kind_name", [ct.c_int32], ct.c_char_p),
        ("status_name", [ct.c_int32], ct.c_char_p),
        ("version", [], ct.c_char_p),
    ):
        function = getattr(library, "rm_sections_" + name)
        function.argtypes, function.restype = params, result
    return library


LIB = load()
