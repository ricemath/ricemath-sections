#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the examples shared by the Python and C documents."""

import sys

import pyrmathsections as sections

s = sections.hollow_circle(100.0, 5.0)
sys.stdout.write(
    f"pipe: area={s.area:.17g} ixx={s.ixx:.17g} zx_top={s.zx_top:.17g} zpx={s.zpx:.17g}\n",
)
f = sections.i_shape_symmetric_f32(10.0, 6.0, 1.0, 0.5)
sys.stdout.write(f"i_shape f32: area={f.area:.9g} ixx={f.ixx:.9g} zpx={f.zpx:.9g}\n")
p = sections.polygon([(0, 0), (4, 0), (4, 6), (0, 6)])
zpx = "none" if p.zpx is None else f"{p.zpx:.17g}"
sys.stdout.write(
    f"polygon: area={p.area:.17g} cx={p.cx:.17g} cy={p.cy:.17g} zpx={zpx}\n"
)
c = sections.composite(
    [
        sections.Part(sections.ShapeKind.RECTANGLE, (4.0, 6.0)),
        sections.Part(
            sections.ShapeKind.RECTANGLE, (2.0, 2.0), dx=1.0, dy=2.0, weight=-1.0
        ),
    ],
)
sys.stdout.write(f"composite: area={c.area:.17g} cy={c.cy:.17g} ixx={c.ixx:.17g}\n")
j = sections.torsion_rectangle(4.0, 6.0)
sys.stdout.write(f"torsion rectangle: j={j:.17g}\n")
r = sections.principal(sections.Moments(4.0, 1.0, 0.5))
sys.stdout.write(f"principal: i1={r.i1:.17g} i2={r.i2:.17g} theta={r.theta:.17g}\n")
try:
    sections.rectangle(0.0, 6.0)
except sections.InvalidInputError as error:
    sys.stdout.write(
        f"bad rectangle: status={error.status} {error.status_name} "
        f"name={error.name} reason={error.reason}\n",
    )
