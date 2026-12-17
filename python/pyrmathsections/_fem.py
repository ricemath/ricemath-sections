# Copyright (c) 2026 Kevin J. Rice
"""Finite-element torsion constant, warping constant, shear centre and shear areas."""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import dataclass

from ._errors import check
from ._native import ERROR_DETAIL, LIB, STRUCTS

NAMES = ("nodes", "node_count", "triangles", "triangle_count")


@dataclass(frozen=True)
class ShearAreas:
    """Shear areas `asy`, `asz` and the coefficients `ky = asy / area`, `kz = asz / area`."""

    asy: float
    asz: float
    ky: float
    kz: float


ShearAreas.__module__ = "pyrmathsections"


def make(suffix: str) -> dict[str, Callable[..., object]]:
    """Build the five FEM functions of one precision, named with the suffix."""
    scalar = ct.c_float if suffix else ct.c_double

    def run(
        name: str,
        nodes: Sequence[tuple[float, float]],
        triangles: Sequence[tuple[int, int, int]],
        out: object,
        extra: tuple[float, ...] = (),
    ) -> None:
        values = [v for pair in nodes for v in pair]
        indices = [i for triangle in triangles for i in triangle]
        if any(i < 0 for i in indices):
            message = "triangles: negative index"
            raise ValueError(message)
        node_data = (scalar * max(len(values), 1))(*values)
        index_data = (ct.c_size_t * max(len(indices), 1))(*indices)
        detail = ERROR_DETAIL()
        function = getattr(LIB, "rm_sections_fem_" + name + suffix)
        names = [*NAMES, *(("poisson_ratio",) if extra else ()), "out"]
        code = function(
            node_data,
            len(nodes),
            index_data,
            len(triangles),
            *extra,
            out if isinstance(out, ct.Array) else ct.byref(out),
            ct.byref(detail),
        )
        check(code, names, detail)

    def scalar_result(name: str) -> Callable[..., float]:
        def evaluate(
            nodes: Sequence[tuple[float, float]],
            triangles: Sequence[tuple[int, int, int]],
        ) -> float:
            output = scalar()
            run(name, nodes, triangles, output)
            return output.value

        return evaluate

    def shear_centre(
        nodes: Sequence[tuple[float, float]],
        triangles: Sequence[tuple[int, int, int]],
    ) -> tuple[float, float]:
        output = (scalar * 2)()
        run("shear_centre", nodes, triangles, output)
        return (output[0], output[1])

    def shear_areas(name: str) -> Callable[..., ShearAreas]:
        def evaluate(
            nodes: Sequence[tuple[float, float]],
            triangles: Sequence[tuple[int, int, int]],
            poisson_ratio: float,
        ) -> ShearAreas:
            output = STRUCTS["shear_areas" + suffix]()
            run(name, nodes, triangles, output, (poisson_ratio,))
            return ShearAreas(output.asy, output.asz, output.ky, output.kz)

        return evaluate

    functions = {
        "torsion_constant_fem": scalar_result("torsion_constant"),
        "warping_constant_fem": scalar_result("warping_constant"),
        "shear_centre_trefftz": shear_centre,
        "shear_areas_pilkey": shear_areas("shear_areas_pilkey"),
        "shear_areas_cowper": shear_areas("shear_areas_cowper"),
    }
    named = {}
    for name, function in functions.items():
        function.__name__ = function.__qualname__ = name + suffix
        named[name + suffix] = function
    return named
