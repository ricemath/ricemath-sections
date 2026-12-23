# Copyright (c) 2026 Kevin J. Rice
"""Immutable geometry and basic shape constructors in both precisions."""

import ctypes as ct
import math
from collections.abc import Callable
from dataclasses import dataclass
from inspect import Parameter, Signature
from typing import Any

from ._errors import check
from ._native import ERROR_DETAIL, FIELDS, LIB, STRUCTS


@dataclass(frozen=True)
class Section:
    """Geometric properties; missing closed forms have None plastic moduli."""

    area: float
    cx: float
    cy: float
    ixx: float
    iyy: float
    ixy: float
    polar: float
    i1: float
    i2: float
    theta: float
    rx: float
    ry: float
    r1: float
    r2: float
    c_left: float
    c_right: float
    c_bottom: float
    c_top: float
    zx_bottom: float
    zx_top: float
    zy_left: float
    zy_right: float
    zpx: float | None
    zpy: float | None


Section.__module__ = "pyrmathsections"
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
    "i_shape": "depth top_width top_thickness bottom_width bottom_thickness web_thickness",
    "i_shape_symmetric": "depth flange_width flange_thickness web_thickness",
    "i_shape_symmetric_filleted": "depth flange_width flange_thickness web_thickness root_radius",
    "channel_filleted": "depth flange_width flange_thickness web_thickness root_radius",
    "tee_filleted": "depth flange_width flange_thickness web_thickness root_radius",
    "angle_filleted": "leg_x leg_y thickness root_radius",
    "i_shape_symmetric_tapered": "depth flange_width flange_thickness web_thickness slope",
    "channel_tapered": "depth flange_width flange_thickness web_thickness slope",
    "hollow_rectangle_rounded": "width height thickness outer_radius",
    "channel": "depth flange_width flange_thickness web_thickness",
    "tee": "depth flange_width flange_thickness web_thickness",
    "z_shape": "depth flange_width flange_thickness web_thickness",
    "angle": "leg_x leg_y thickness",
    "angle_equal": "leg thickness",
}


def to_section(output: ct.Structure) -> Section:
    """Convert a C section struct, mapping NaN plastic moduli to None."""
    values: list[Any] = [getattr(output, field) for field in FIELDS]
    mapped: list[Any] = [None if math.isnan(value) else value for value in values]
    return Section(*mapped)


def constructor(name: str, parameters: str, suffix: str) -> Callable[..., Section]:
    """Build a checked constructor with the public named Python signature."""
    signature = Signature(
        [
            Parameter(
                p,
                Parameter.POSITIONAL_OR_KEYWORD,
                annotation=int if p == "sides" else float,
            )
            for p in parameters.split()
        ],
        return_annotation=Section,
    )

    def shape(*args: float, **kwargs: float) -> Section:
        bound = signature.bind(*args, **kwargs)
        output = STRUCTS["section" + suffix]()
        detail = ERROR_DETAIL()
        check(
            getattr(LIB, "rm_sections_" + name + suffix)(
                *bound.args,
                ct.byref(output),
                ct.byref(detail),
            ),
            [*parameters.split(), "out"],
            detail,
        )
        return to_section(output)

    shape.__name__ = name + suffix
    shape.__doc__ = f"Return {name} geometry; invalid inputs raise InvalidInputError."
    shape.__signature__ = signature
    return shape
