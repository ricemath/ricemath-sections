# Copyright (c) 2026 Kevin J. Rice
"""Immutable geometry and basic shape constructors in both precisions."""

import ctypes as ct
import math
from collections.abc import Callable
from dataclasses import make_dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import FIELDS, LIB, STRUCTS

Section = make_dataclass(
    "Section",
    [(name, float | None if name in ("zpx", "zpy") else float) for name in FIELDS],
    frozen=True,
)
Section.__module__ = "ricemath_sections"
PARAMETERS = {
    "rectangle": "width height",
    "circle": "diameter",
    "hollow_circle": "diameter thickness",
    "hollow_rectangle": "width height thickness",
    "ellipse": "width height",
    "hollow_ellipse": "width height inner_width inner_height",
    "triangle": "base height apex_offset",
    "trapezoid": "bottom_width top_width height",
    "regular_polygon": "sides circumradius",
    "circular_sector": "radius half_angle",
    "circular_segment": "radius half_angle",
    "semicircle": "diameter",
}


def constructor(name: str, parameters: str, suffix: str) -> Callable[..., Section]:
    """Build a checked constructor with the public named Python signature."""
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=int if p == "sides" else float)
            for p in parameters.split()
        ],
        return_annotation=Section,
    )

    def shape(*args: float, **kwargs: float) -> Section:
        bound = signature.bind(*args, **kwargs)
        output = STRUCTS["section" + suffix]()
        check(getattr(LIB, "rm_sections_" + name + suffix)(*bound.args, ct.byref(output)))
        values = [getattr(output, field) for field in FIELDS]
        return Section(*(None if math.isnan(value) else value for value in values))

    shape.__name__ = name + suffix
    shape.__doc__ = f"Return {name} geometry; invalid inputs raise InvalidInputError."
    shape.__annotations__ = {
        parameter.name: parameter.annotation for parameter in signature.parameters.values()
    } | {"return": Section}
    shape.__signature__ = signature
    return shape
