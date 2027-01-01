# Copyright (c) 2026 Kevin J. Rice
# pyright: reportOverlappingOverload=false

import enum
from collections.abc import Sequence
from dataclasses import dataclass
from fractions import Fraction
from typing import Protocol, SupportsFloat, TypeAlias, overload

from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._shapes import Section as Section

_Real: TypeAlias = float | int | SupportsFloat
_Ratio: TypeAlias = _Real | Fraction

class SectionsError(Exception):
    status: int
    status_name: str
    name: str
    reason: str
    count: int
    def __init__(
        self,
        status: int,
        status_name: str,
        name: str,
        reason: str = "",
        count: int = 0,
    ) -> None: ...

class InvalidInputError(SectionsError, ValueError): ...
class TooFewVerticesError(SectionsError, ValueError): ...
class ZeroAreaError(SectionsError, ValueError): ...
class OutOfRangeError(SectionsError, ArithmeticError): ...

__all__ = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "Moments",
    "NearLimitWarning",
    "OutOfRangeError",
    "Part",
    "Plastic",
    "Principal",
    "Section",
    "SectionsError",
    "ShapeKind",
    "ShearAreas",
    "TooFewVerticesError",
    "UncertainMoments",
    "ZeroAreaError",
    "angle",
    "angle_equal",
    "angle_equal_f32",
    "angle_f32",
    "angle_filleted",
    "angle_filleted_f32",
    "channel",
    "channel_f32",
    "channel_filleted",
    "channel_filleted_f32",
    "channel_tapered",
    "channel_tapered_f32",
    "circle",
    "circle_f32",
    "circular_sector",
    "circular_sector_f32",
    "circular_segment",
    "circular_segment_f32",
    "composite",
    "composite_f32",
    "ellipse",
    "ellipse_f32",
    "hollow_circle",
    "hollow_circle_f32",
    "hollow_ellipse",
    "hollow_ellipse_f32",
    "hollow_rectangle",
    "hollow_rectangle_f32",
    "hollow_rectangle_rounded",
    "hollow_rectangle_rounded_f32",
    "i_shape",
    "i_shape_f32",
    "i_shape_symmetric",
    "i_shape_symmetric_f32",
    "i_shape_symmetric_filleted",
    "i_shape_symmetric_filleted_f32",
    "i_shape_symmetric_tapered",
    "i_shape_symmetric_tapered_f32",
    "polygon",
    "polygon_f32",
    "polygon_plastic",
    "polygon_plastic_f32",
    "principal",
    "principal_f32",
    "rectangle",
    "rectangle_f32",
    "regular_polygon",
    "regular_polygon_f32",
    "rotate",
    "rotate_f32",
    "semicircle",
    "semicircle_f32",
    "shear_areas_cowper",
    "shear_areas_cowper_f32",
    "shear_areas_pilkey",
    "shear_areas_pilkey_f32",
    "shear_centre_trefftz",
    "shear_centre_trefftz_f32",
    "shift",
    "shift_f32",
    "tee",
    "tee_f32",
    "tee_filleted",
    "tee_filleted_f32",
    "torsion_circle",
    "torsion_circle_f32",
    "torsion_constant_fem",
    "torsion_constant_fem_f32",
    "torsion_ellipse",
    "torsion_ellipse_f32",
    "torsion_equilateral_triangle",
    "torsion_equilateral_triangle_f32",
    "torsion_hollow_circle",
    "torsion_hollow_circle_f32",
    "torsion_rectangle",
    "torsion_rectangle_f32",
    "torsion_thin_wall_closed",
    "torsion_thin_wall_closed_f32",
    "torsion_thin_wall_open_approx",
    "torsion_thin_wall_open_approx_f32",
    "trapezoid",
    "trapezoid_f32",
    "triangle",
    "triangle_f32",
    "warping_constant_fem",
    "warping_constant_fem_f32",
    "z_shape",
    "z_shape_f32",
]
__version__: str

def rectangle(width: float, height: float) -> Section: ...
def rectangle_f32(width: float, height: float) -> Section: ...
def circle(diameter: float) -> Section: ...
def circle_f32(diameter: float) -> Section: ...
def hollow_circle(diameter: float, thickness: float) -> Section: ...
def hollow_circle_f32(diameter: float, thickness: float) -> Section: ...
def hollow_rectangle(width: float, height: float, thickness: float) -> Section: ...
def hollow_rectangle_f32(width: float, height: float, thickness: float) -> Section: ...
def channel_filleted(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    root_radius: float,
) -> Section: ...
def channel_filleted_f32(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    root_radius: float,
) -> Section: ...
def tee_filleted(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    root_radius: float,
) -> Section: ...
def tee_filleted_f32(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    root_radius: float,
) -> Section: ...
def angle_filleted(
    leg_x: float,
    leg_y: float,
    thickness: float,
    root_radius: float,
) -> Section: ...
def angle_filleted_f32(
    leg_x: float,
    leg_y: float,
    thickness: float,
    root_radius: float,
) -> Section: ...
def i_shape_symmetric_tapered(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    slope: float,
) -> Section: ...
def i_shape_symmetric_tapered_f32(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    slope: float,
) -> Section: ...
def channel_tapered(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    slope: float,
) -> Section: ...
def channel_tapered_f32(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    slope: float,
) -> Section: ...
def hollow_rectangle_rounded(
    width: float, height: float, thickness: float, outer_radius: float
) -> Section: ...
def hollow_rectangle_rounded_f32(
    width: float, height: float, thickness: float, outer_radius: float
) -> Section: ...
def i_shape_symmetric_filleted(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    root_radius: float,
) -> Section: ...
def i_shape_symmetric_filleted_f32(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
    root_radius: float,
) -> Section: ...
def ellipse(width: float, height: float) -> Section: ...
def ellipse_f32(width: float, height: float) -> Section: ...
def hollow_ellipse(
    width: float,
    height: float,
    inner_width: float,
    inner_height: float,
) -> Section: ...
def hollow_ellipse_f32(
    width: float,
    height: float,
    inner_width: float,
    inner_height: float,
) -> Section: ...
def triangle(base: float, height: float, apex_offset: float) -> Section: ...
def triangle_f32(base: float, height: float, apex_offset: float) -> Section: ...
def trapezoid(bottom_width: float, top_width: float, height: float) -> Section: ...
def trapezoid_f32(bottom_width: float, top_width: float, height: float) -> Section: ...
def regular_polygon(sides: int, circumradius: float) -> Section: ...
def regular_polygon_f32(sides: int, circumradius: float) -> Section: ...
def circular_sector(radius: float, half_angle: float) -> Section: ...
def circular_sector_f32(radius: float, half_angle: float) -> Section: ...
def circular_segment(radius: float, half_angle: float) -> Section: ...
def circular_segment_f32(radius: float, half_angle: float) -> Section: ...
def semicircle(diameter: float) -> Section: ...
def semicircle_f32(diameter: float) -> Section: ...
def i_shape(
    depth: float,
    top_width: float,
    top_thickness: float,
    bottom_width: float,
    bottom_thickness: float,
    web_thickness: float,
) -> Section: ...
def i_shape_f32(
    depth: float,
    top_width: float,
    top_thickness: float,
    bottom_width: float,
    bottom_thickness: float,
    web_thickness: float,
) -> Section: ...
def i_shape_symmetric(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
) -> Section: ...
def i_shape_symmetric_f32(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
) -> Section: ...
def channel(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
) -> Section: ...
def channel_f32(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
) -> Section: ...
def tee(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
) -> Section: ...
def tee_f32(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
) -> Section: ...
def z_shape(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
) -> Section: ...
def z_shape_f32(
    depth: float,
    flange_width: float,
    flange_thickness: float,
    web_thickness: float,
) -> Section: ...
def angle(leg_x: float, leg_y: float, thickness: float) -> Section: ...
def angle_f32(leg_x: float, leg_y: float, thickness: float) -> Section: ...
def angle_equal(leg: float, thickness: float) -> Section: ...
def angle_equal_f32(leg: float, thickness: float) -> Section: ...

class ShapeKind(enum.IntEnum):
    RECTANGLE = 0
    CIRCLE = 1
    HOLLOW_CIRCLE = 2
    HOLLOW_RECTANGLE = 3
    ELLIPSE = 4
    HOLLOW_ELLIPSE = 5
    TRIANGLE = 6
    TRAPEZOID = 7
    REGULAR_POLYGON = 8
    CIRCULAR_SECTOR = 9
    CIRCULAR_SEGMENT = 10
    SEMICIRCLE = 11
    I_SHAPE = 12
    I_SHAPE_SYMMETRIC = 13
    CHANNEL = 14
    TEE = 15
    ANGLE = 16
    ANGLE_EQUAL = 17
    Z_SHAPE = 18

@dataclass(frozen=True)
class Plastic:
    zpx: float
    zpy: float
    x_pna: float
    y_pna: float

@dataclass(frozen=True)
class Part:
    shape: ShapeKind
    params: Sequence[float]
    dx: float = 0.0
    dy: float = 0.0
    angle: float = 0.0
    weight: float = 1.0

    def __init__(
        self,
        shape: int | ShapeKind,
        params: Sequence[float],
        dx: float = 0.0,
        dy: float = 0.0,
        angle: float = 0.0,
        weight: float = 1.0,
    ) -> None: ...

@dataclass(frozen=True)
class Moments:
    ixx: float
    iyy: float
    ixy: float

class _Measured(Protocol):
    # Any object with the number attributes, such as pyrmathuncertain.Uncertain.
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_Number: TypeAlias = float | _Measured

class NearLimitWarning(UserWarning): ...

@dataclass(frozen=True)
class UncertainMoments:
    ixx: object
    iyy: object
    ixy: object
    unavailable: dict[str, str]

@dataclass(frozen=True)
class ShearAreas:
    asy: float
    asz: float
    ky: float
    kz: float

@dataclass(frozen=True)
class Principal:
    i1: float
    i2: float
    theta: float

def polygon(vertices: Sequence[tuple[float, float]]) -> Section: ...
def polygon_f32(vertices: Sequence[tuple[float, float]]) -> Section: ...
def polygon_plastic(vertices: Sequence[tuple[float, float]]) -> Plastic: ...
def polygon_plastic_f32(vertices: Sequence[tuple[float, float]]) -> Plastic: ...
def composite(parts: Sequence[Part]) -> Section: ...
def composite_f32(parts: Sequence[Part]) -> Section: ...
@overload
def torsion_circle(diameter: _Ratio) -> float: ...
@overload
def torsion_circle(diameter: _Number) -> _Measured: ...
@overload
def torsion_circle_f32(diameter: float) -> float: ...
@overload
def torsion_circle_f32(diameter: _Number) -> _Measured: ...
@overload
def torsion_hollow_circle(diameter: _Ratio, thickness: _Ratio) -> float: ...
@overload
def torsion_hollow_circle(diameter: _Number, thickness: _Number) -> _Measured: ...
@overload
def torsion_hollow_circle_f32(diameter: float, thickness: float) -> float: ...
@overload
def torsion_hollow_circle_f32(diameter: _Number, thickness: _Number) -> _Measured: ...
@overload
def torsion_ellipse(width: _Ratio, height: _Ratio) -> float: ...
@overload
def torsion_ellipse(width: _Number, height: _Number) -> _Measured: ...
@overload
def torsion_ellipse_f32(width: float, height: float) -> float: ...
@overload
def torsion_ellipse_f32(width: _Number, height: _Number) -> _Measured: ...
@overload
def torsion_equilateral_triangle(side: _Ratio) -> float: ...
@overload
def torsion_equilateral_triangle(side: _Number) -> _Measured: ...
@overload
def torsion_equilateral_triangle_f32(side: float) -> float: ...
@overload
def torsion_equilateral_triangle_f32(side: _Number) -> _Measured: ...
@overload
def torsion_rectangle(width: _Ratio, height: _Ratio) -> float: ...
@overload
def torsion_rectangle(width: _Number, height: _Number) -> _Measured: ...
@overload
def torsion_rectangle_f32(width: float, height: float) -> float: ...
@overload
def torsion_rectangle_f32(width: _Number, height: _Number) -> _Measured: ...
def torsion_thin_wall_closed(
    enclosed_area: float,
    segments: Sequence[tuple[float, float]],
) -> float: ...
def torsion_thin_wall_closed_f32(
    enclosed_area: float,
    segments: Sequence[tuple[float, float]],
) -> float: ...
def torsion_thin_wall_open_approx(segments: Sequence[tuple[float, float]]) -> float: ...
def torsion_thin_wall_open_approx_f32(
    segments: Sequence[tuple[float, float]],
) -> float: ...
@overload
def shift(moments: Moments, area: _Ratio, dx: _Ratio, dy: _Ratio) -> Moments: ...
@overload
def shift(moments: Moments, area: _Number, dx: _Number, dy: _Number) -> UncertainMoments: ...
@overload
def shift_f32(moments: Moments, area: float, dx: float, dy: float) -> Moments: ...
@overload
def shift_f32(moments: Moments, area: _Number, dx: _Number, dy: _Number) -> UncertainMoments: ...
@overload
def rotate(moments: Moments, angle: _Ratio) -> Moments: ...
@overload
def rotate(moments: Moments, angle: _Number) -> UncertainMoments: ...
@overload
def rotate_f32(moments: Moments, angle: float) -> Moments: ...
@overload
def rotate_f32(moments: Moments, angle: _Number) -> UncertainMoments: ...
def principal(moments: Moments) -> Principal: ...
def principal_f32(moments: Moments) -> Principal: ...
def torsion_constant_fem(
    nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]
) -> float: ...
def torsion_constant_fem_f32(
    nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]
) -> float: ...
def warping_constant_fem(
    nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]
) -> float: ...
def warping_constant_fem_f32(
    nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]
) -> float: ...
def shear_centre_trefftz(
    nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]
) -> tuple[float, float]: ...
def shear_centre_trefftz_f32(
    nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]
) -> tuple[float, float]: ...
def shear_areas_pilkey(
    nodes: Sequence[tuple[float, float]],
    triangles: Sequence[tuple[int, int, int]],
    poisson_ratio: float,
) -> ShearAreas: ...
def shear_areas_pilkey_f32(
    nodes: Sequence[tuple[float, float]],
    triangles: Sequence[tuple[int, int, int]],
    poisson_ratio: float,
) -> ShearAreas: ...
def shear_areas_cowper(
    nodes: Sequence[tuple[float, float]],
    triangles: Sequence[tuple[int, int, int]],
    poisson_ratio: float,
) -> ShearAreas: ...
def shear_areas_cowper_f32(
    nodes: Sequence[tuple[float, float]],
    triangles: Sequence[tuple[int, int, int]],
    poisson_ratio: float,
) -> ShearAreas: ...
