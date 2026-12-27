# Copyright (c) 2026 Kevin J. Rice
"""Shared integer enums used by both Python binding layers."""

import enum

SHAPES = (
    "RECTANGLE",
    "CIRCLE",
    "HOLLOW_CIRCLE",
    "HOLLOW_RECTANGLE",
    "ELLIPSE",
    "HOLLOW_ELLIPSE",
    "TRIANGLE",
    "TRAPEZOID",
    "REGULAR_POLYGON",
    "CIRCULAR_SECTOR",
    "CIRCULAR_SEGMENT",
    "SEMICIRCLE",
    "I_SHAPE",
    "I_SHAPE_SYMMETRIC",
    "CHANNEL",
    "TEE",
    "ANGLE",
    "ANGLE_EQUAL",
    "Z_SHAPE",
)
ShapeKind = enum.IntEnum(
    "ShapeKind",
    {name: number for number, name in enumerate(SHAPES)},
    module="pyrmathsections",
)
