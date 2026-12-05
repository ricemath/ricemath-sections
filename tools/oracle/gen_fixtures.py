"""Write the fixtures of tests/fixtures/ and their MANIFEST.

Run from the repository root (needs mpmath and numpy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: the closed forms of tools/oracle/formulas.py in mpmath at 60 digits.
Route S: a second calculation in mpmath that does not use the closed form of the shape:
  - a shape with straight edges: the exact polygon sums (triangle fan) over its outline
    vertices; plastic moduli by the width function of the outline (Simpson on each piece,
    the neutral axis by bisection);
  - a shape with curved edges: mpmath.quad of the boundary integrals of Green's theorem over
    the outline (arcs and segments); plastic moduli from the first moment of the half region;
  - a composite: the polygon sums of each turned part outline, with its weight;
  - torsion: the Prandtl stress function integrated by mpmath.quad (ellipse, triangle), the
    polar moment by boundary integrals (circle, hollow circle), the direct sum of tanh terms
    by mpmath.nsum (rectangle), exact rational arithmetic (thin-wall formulas);
  - plastic file (polygons): route O is the width function of the polygon with the exact
    solution of the quadratic in its piece; route S is the edge integrals of Green's theorem
    with a bisection (formulas.polygon_plastic in mpmath).
  The generator stops with an error when route O and route S differ by more than 1e-40
  (relative, with the scales of RULES).
Route X: numpy float64 polygon sums of the outline (straight edges only), a coarse check
  (1e-9); its result is written in the header. There is no independent section package on
  this machine.
Tolerance factor k: from the error of the float evaluation (numpy, same type) of the stable
  forms of formulas.py (for the circular sector and segment also at 16 half angles next to the
  row; for the plastic file also with other start vertices and the other vertex order). The
  naive forms of formulas.py (differences of powers for a hollow shape, 2a - sin 2a as written
  for a sector, the closed forms of a segment, polygon sums about the origin of the frame) must
  miss that tolerance on at least one row of each file type; the generator stops with an error
  otherwise.
"""

from __future__ import annotations

import argparse
import fractions
import hashlib
import importlib
import itertools
import math
import pathlib
import platform
import sys
import warnings
from collections.abc import Callable, Iterable, Sequence
from typing import TypedDict

from formulas import Backend, Box, Fields, Num, Pt

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import formulas
from formulas import F32, F64, FIELDS, MP

# These packages are needed only when regenerating fixtures, not by the gate.
mpmath = importlib.import_module("mpmath")
numpy = importlib.import_module("numpy")
mpf = mpmath.mpf


Ring = Sequence[Pt]
Rings = Sequence[tuple[Ring, int]]
Piece = tuple[str, Pt, Pt] | tuple[str, Num, Num, Num, Num, Num, Num]
LinearPiece = tuple[Num, Num, Num, Num]
ScalarFn = Callable[[Num], Num]
ClosedForm = Callable[..., Fields | Num]
Route = Callable[[Sequence[Num]], Fields | Num]
Case = list[float] | dict[str, list[float]]
PlasticValues = dict[str, tuple[Num, Num, Num]]
Row = tuple[str, Fields | Num | PlasticValues | None, int | None]


class Stats(TypedDict):
    """Counts and maximum errors accumulated while building one float type."""

    s_rows: int
    x_rows: int
    x_max: float
    near: int
    naive: dict[str, float]


class Item(TypedDict):
    """Formula routes, input rules, and cases for one fixture item."""

    file: str
    names: list[str]
    mask: str
    closed: ClosedForm | None
    route_s: Route | None
    cases: list[Case]
    rel: Callable[[Sequence[Num]], str | None] | None


GENERATOR_VERSION = "1.0"
DPS = 60
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
TYPES = {"f64": (numpy.float64, F64), "f32": (numpy.float32, F32)}
LIMITS = {
    "f64": (2.0**-1022, float(numpy.finfo(numpy.float64).max)),
    "f32": (2.0**-126, float(numpy.finfo(numpy.float32).max)),
}
K_MIN = 32
K_MIN_PLASTIC = 64
S_TOL = mpf(10) ** -40
X_TOL = 1e-9
MARGIN = 100.0
POSITIVE = [
    "area",
    "ixx",
    "iyy",
    "polar",
    "i1",
    "rx",
    "ry",
    "r1",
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
PI = mpmath.pi

RULES = [
    (
        "one row per case; params: the inputs in the order of the signature, comma-separated, as the "
        "nearest value of the file type (f32 file: rounded to binary32); mask: one letter per param "
        "(L length, Q area, A angle, N count, W weight) for the scale check of route P"
    ),
    (
        "error: '-' (the call gives a value) or the error the call must return: InvalidInput:<name>, "
        "TooFewVertices, ZeroArea, OutOfRange; the value columns of an error row are '-'"
    ),
    (
        "OutOfRange rule: the call returns Error::OutOfRange when a field of the exact result is not "
        "finite in the type, or when a positive field (all but cx, cy, ixy, theta, i2, r2) is below the "
        "smallest normal value of the type; every row is at least a factor 100 from those limits"
    ),
    (
        "values: route O (mpmath, 60 digits) rounded to the nearest binary64 value; zpx, zpy '-' = None "
        "(no closed form in this crate); theta '*' = the exact i1 equals i2 (any angle in range passes)"
    ),
    (
        "checks (y computed, o fixture, eps = 2^-52 or 2^-23): area ixx iyy polar i1 rx ry r1 c_* zx_* "
        "zy_* zpx zpy: |y - o| <= k eps |o|; cx: k eps (|o| + c_left + c_right); cy: k eps (|o| + "
        "c_bottom + c_top); ixy: k eps polar; i2: k eps i1; r2: |y^2 - o^2| <= k eps r1^2; theta: the "
        "difference reduced to (-pi/2, pi/2] is at most k eps (1 + (i1 + i2) / (i1 - i2))"
    ),
    (
        f"k (per row and file): the smallest power of two >= 4 * (largest error of the float "
        f"evaluation of the formulas of formulas.py in this type, numpy, in the units of the checks), "
        f"at least {K_MIN}; plastic file: at least {K_MIN_PLASTIC} and >= 8 * vertices; circular sector "
        f"and segment: the largest error of the row and of 16 half angles next to it; plastic file: the "
        f"largest error of at most 8 start vertices and both vertex orders; k eps is at most 2^-4 on "
        f"every row"
    ),
    (
        "a row may not change a fixture; the stable forms reach each tolerance; the naive forms "
        "(a difference of powers for a hollow shape, 2a - sin 2a as written for a sector, the closed "
        "forms of a segment at a small half angle, polygon sums about the origin of the frame) do not "
        "(the generator checks this, see the last header line)"
    ),
    (
        "route S (mpmath, an independent calculation, see the generator doc) agrees with route O to "
        "1e-40 on every value row of the f64 files and of both plastic files (the other f32 rows use "
        "the same formulas at other inputs); the generator fails otherwise"
    ),
]


def fmt(v: Num | None) -> str:
    """Format a fixture value, using a dash for an absent value."""
    if v is None:
        return "-"
    return repr(float(v))


def rnd(v: Num, kind: str) -> float:
    """Round an input to the selected binary float type."""
    t, _ = TYPES[kind]
    with numpy.errstate(all="ignore"):
        return float(t(float(v)))


def pi_t(kind: str) -> Num:
    """Return pi rounded to the selected float type."""
    return mpf(rnd(math.pi, kind))


# ---------------------------------------------------------------- input checks (exact)


def bad(v: Num) -> bool:
    """Return whether an input is nonfinite."""
    return not mpmath.isfinite(v)


def need_pos(names: Sequence[str], vals: Sequence[Num]) -> str | None:
    """Return the first error for nonpositive or nonfinite dimensions."""
    for n, v in zip(names, vals, strict=False):
        if bad(v) or v <= 0:
            return f"InvalidInput:{n}"
    return None


def _check_polygon(p: Sequence[Num]) -> str | None:
    if len(p) < 6:
        return "TooFewVertices"
    if any(bad(v) for v in p):
        return "InvalidInput:vertices"
    v = [(p[i], p[i + 1]) for i in range(0, len(p), 2)]
    if formulas.polygon_sums(MP, v)[2] == 0:
        return "ZeroArea"
    return None


def _check_composite(p: Sequence[Num]) -> str | None:
    if not p:
        return "ZeroArea"
    tot = mpf(0)
    for i in range(0, len(p), 6):
        b, h, dx, dy, a, w = p[i : i + 6]
        e = need_pos(["width", "height"], [b, h])
        if e:
            return e
        for n, val in (("dx", dx), ("dy", dy), ("angle", a)):
            if bad(val):
                return f"InvalidInput:{n}"
        if bad(w) or w == 0:
            return "InvalidInput:weight"
        tot += w * b * h
    return "ZeroArea" if tot <= 0 else None


def _check_segments(item: str, p: Sequence[Num]) -> str | None:
    off = 1 if item == "torsion_thin_wall_closed" else 0
    if off and (bad(p[0]) or p[0] <= 0):
        return "InvalidInput:enclosed_area"
    segs = p[off:]
    if not segs or any(bad(v) or v <= 0 for v in segs):
        return "InvalidInput:segments"
    return None


def checks(item: str, p: Sequence[Num], kind: str) -> str | None:
    """Return the input error for an item, or None for valid inputs."""
    names = ITEMS[item]["names"]
    if item in ("polygon", "polygon_plastic"):
        return _check_polygon(p)
    if item == "composite":
        return _check_composite(p)
    if item in ("torsion_thin_wall_closed", "torsion_thin_wall_open_approx"):
        return _check_segments(item, p)
    return _check_dimensions(item, p, kind, names)


def _check_dimensions(item: str, p: Sequence[Num], kind: str, names: Sequence[str]) -> str | None:
    if item == "regular_polygon":
        n, r = p
        if bad(n) or n < 3 or n != int(n) or n > 2**32 - 1:
            return "InvalidInput:sides"
        return need_pos(["circumradius"], [r])
    if item == "triangle":
        e = need_pos(names[:2], p[:2])
        if e:
            return e
        return "InvalidInput:apex_offset" if bad(p[2]) else None
    if item in ("circular_sector", "circular_segment"):
        e = need_pos(names[:1], p[:1])
        if e:
            return e
        a = p[1]
        if bad(a) or a <= 0 or a > pi_t(kind):
            return "InvalidInput:half_angle"
        return None
    e = need_pos(names, p)
    if e:
        return e
    rel = ITEMS[item].get("rel")
    return rel(p) if rel else None


# ---------------------------------------------------------------- route S: Green over pieces


def seg(p0: Pt, p1: Pt) -> Piece:
    """Describe a directed straight boundary segment."""
    return ("seg", p0, p1)


def arc(cx: Num, cy: Num, ra: Num, rb: Num, *limits: Num) -> Piece:
    """Describe an elliptical arc; limits gives the start and end parameters."""
    t0, t1 = limits
    return ("arc", cx, cy, ra, rb, t0, t1)


def piece_xy(pc: Piece) -> tuple[ScalarFn, ScalarFn, ScalarFn, Num, Num]:
    """Return coordinate and dy functions and parameter limits for a piece."""
    if pc[0] == "seg":
        (x0, y0), (x1, y1) = pc[1], pc[2]
        return (
            lambda t: x0 + (x1 - x0) * t,
            lambda t: y0 + (y1 - y0) * t,
            lambda _t: y1 - y0,
            mpf(0),
            mpf(1),
        )
    _, cx, cy, ra, rb, t0, t1 = pc
    return (
        lambda t: cx + ra * mpmath.cos(t),
        lambda t: cy + rb * mpmath.sin(t),
        lambda t: rb * mpmath.cos(t),
        t0,
        t1,
    )


def green_pieces(pieces: Sequence[Piece]) -> list[Num]:
    """Return [A, int x, int y, int y^2, int x^2, int x y] by Green's theorem (all with dy)."""
    out = [mpf(0)] * 6
    fs = [
        lambda x, _y: x,
        lambda x, _y: x * x / 2,
        lambda x, y: x * y,
        lambda x, y: x * y * y,
        lambda x, _y: x**3 / 3,
        lambda x, y: x * x * y / 2,
    ]
    for pc in pieces:
        X, Y, DY, t0, t1 = piece_xy(pc)
        for i, f in enumerate(fs):
            out[i] += mpmath.quad(lambda t, f=f, X=X, Y=Y, DY=DY: f(X(t), Y(t)) * DY(t), [t0, t1])
    return out


def bbox_pieces(pieces: Sequence[Piece]) -> Box:
    """Return the extreme coordinates of boundary segments and arcs."""
    xs, ys = [], []
    for pc in pieces:
        X, Y, _, t0, t1 = piece_xy(pc)
        ts = [t0, t1]
        if pc[0] == "arc":
            lo, hi = min(t0, t1), max(t0, t1)
            k = mpmath.floor(lo / (PI / 2)) - 1
            while k * PI / 2 <= hi:
                if lo <= k * PI / 2 <= hi:
                    ts.append(k * PI / 2)
                k += 1
        for t in ts:
            xs.append(X(t))
            ys.append(Y(t))
    return min(xs), max(xs), min(ys), max(ys)


def from_sums(
    sums: Sequence[Num], bbox: Box, zpx: Num | None, zpy: Num | None, *origin: Num
) -> Fields:
    """Finish section fields; optional origin gives the local x and y offsets."""
    ox, oy = origin or (0, 0)
    a, sx, sy, sxx, syy, sxy = sums
    cx, cy = sx / a, sy / a
    return formulas.finish(
        MP,
        mpf(ox),
        mpf(oy),
        a,
        cx,
        cy,
        sxx - a * cy * cy,
        syy - a * cx * cx,
        sxy - a * cx * cy,
        bbox,
        zpx,
        zpy,
    )


def fan_sums(ring: Ring) -> list[Num]:
    """Polygon sums by a fan of triangles from the origin.

    Each triangle (0, p, q) uses its own moment formulas.
    """
    out = [mpf(0)] * 6
    n = len(ring)
    for i in range(n):
        (x1, y1), (x2, y2) = ring[i], ring[(i + 1) % n]
        a = (x1 * y2 - x2 * y1) / 2
        out[0] += a
        out[1] += a * (x1 + x2) / 3
        out[2] += a * (y1 + y2) / 3
        out[3] += a * (y1 * y1 + y1 * y2 + y2 * y2) / 6
        out[4] += a * (x1 * x1 + x1 * x2 + x2 * x2) / 6
        out[5] += a * (2 * x1 * y1 + x1 * y2 + x2 * y1 + 2 * x2 * y2) / 12
    return out


def chord(ring: Ring, y: Num) -> Num:
    """Return the total polygon width at a horizontal cut."""
    xs = []
    n = len(ring)
    for i in range(n):
        (x0, y0), (x1, y1) = ring[i], ring[(i + 1) % n]
        if (y0 <= y < y1) or (y1 <= y < y0):
            xs.append(x0 + (x1 - x0) * (y - y0) / (y1 - y0))
    xs.sort()
    return sum((xs[i + 1] - xs[i] for i in range(0, len(xs) - 1, 2)), mpf(0))


def width_fn(rings: Rings, axis: int) -> tuple[ScalarFn, list[Num]]:
    """Width of the region along lines y = c (axis 1) or x = c (axis 0); rings: (ring, sign)."""
    if axis == 0:
        rings = [([(y, x) for (x, y) in r], s) for (r, s) in rings]

    def w(c: Num) -> Num:
        return sum((s * chord(r, c) for (r, s) in rings), mpf(0))

    cuts = sorted({y for (r, _) in rings for (_, y) in r})
    return w, cuts


def simpson(f: ScalarFn, a: Num, b: Num) -> Num:
    """Integrate a quadratic over an interval with the Simpson rule."""
    return (b - a) / 6 * (f(a) + 4 * f((a + b) / 2) + f(b))


def _exact_pna(pieces: Sequence[LinearPiece], half: Num) -> Num | None:
    acc = mpf(0)
    pna = None
    for pc in pieces:
        a, b, w0, sl = pc
        piece = simpson(lambda u, pc=pc: lin(pc, u), a, b)
        if acc + piece >= half:
            need = half - acc
            # w0 s + sl s^2 / 2 = need
            s = need / w0 if sl == 0 else 2 * need / (w0 + mpmath.sqrt(w0 * w0 + 2 * sl * need))
            pna = a + s
            break
        acc += piece
    return pna


def strip_plastic(rings: Rings, axis: int, exact_solve: bool = False) -> tuple[Num, Num]:
    """Return (zp, pna) of a polygon region by its width function (piecewise linear).

    Simpson on each piece is exact. pna by bisection (route S) or by the exact quadratic in
    the piece.
    """
    w, cuts = width_fn(rings, axis)
    eps = mpf(10) ** -30

    pieces = []
    for a, b in itertools.pairwise(cuts):
        if b - a <= 0:
            continue
        wa = w(a + (b - a) * eps)
        wb = w(b - (b - a) * eps)
        # exact ends of the linear piece by extrapolation from the two inner samples
        sl = (wb - wa) / ((b - a) * (1 - 2 * eps))
        w0 = wa - sl * (b - a) * eps
        pieces.append((a, b, w0, sl))

    def lin(pc: LinearPiece, c: Num) -> Num:
        a, _, w0, sl = pc
        return w0 + sl * (c - a)

    total = sum((simpson(lambda c, pc=pc: lin(pc, c), pc[0], pc[1]) for pc in pieces), mpf(0))
    half = total / 2

    def below(c: Num) -> Num:
        s = mpf(0)
        for pc in pieces:
            a, b = pc[0], pc[1]
            if c <= a:
                break
            hi = min(b, c)
            s += simpson(lambda u, pc=pc: lin(pc, u), a, hi)
        return s

    if exact_solve:
        pna = _exact_pna(pieces, half)
    else:
        lo, hi = cuts[0], cuts[-1]
        for _ in range(240):
            mid = (lo + hi) / 2
            if below(mid) < half:
                lo = mid
            else:
                hi = mid
        pna = (lo + hi) / 2
    assert pna is not None, "neutral axis must lie in a width interval"
    zp = mpf(0)
    for pc in pieces:
        a, b = pc[0], pc[1]

        def f(u: Num, pc: LinearPiece = pc) -> Num:
            return abs(u - pna) * lin(pc, u)

        if a < pna < b:
            zp += simpson(f, a, pna) + simpson(f, pna, b)
        else:
            zp += simpson(f, a, b)
    return zp, pna


def rings_route_s(rings: Rings, plastic: tuple[bool, bool]) -> Fields:
    """rings: list of (vertex list, sign); sign -1 for a hole (vertices in any order)."""
    sums = [mpf(0)] * 6
    for ring, s in rings:
        fs = fan_sums(ring)
        if fs[0] < 0:
            fs = [-v for v in fs]
        sums = [a + s * b for a, b in zip(sums, fs, strict=False)]
    outer = [r for r, s in rings if s > 0]
    xs = [x for r in outer for x, _ in r]
    ys = [y for r in outer for _, y in r]
    zpx = strip_plastic(rings, 1)[0] if plastic[0] else None
    zpy = strip_plastic(rings, 0)[0] if plastic[1] else None
    return from_sums(sums, (min(xs), max(xs), min(ys), max(ys)), zpx, zpy)


def rect_ring(x0: Num, y0: Num, w: Num, h: Num) -> list[Pt]:
    """Return four counterclockwise rectangle vertices."""
    return [(x0, y0), (x0 + w, y0), (x0 + w, y0 + h), (x0, y0 + h)]


def ring_shift(r: Ring, dx: Num, dy: Num) -> list[Pt]:
    """Translate every vertex of a ring."""
    return [(x + dx, y + dy) for x, y in r]


# ---------------------------------------------------------------- route S per item


def s_rectangle(p: Sequence[Num]) -> Fields:
    """Calculate route S for the rectangle inputs."""
    b, h = p
    return rings_route_s([(rect_ring(0, 0, b, h), 1)], (True, True))


def circle_pieces(cx: Num, cy: Num, ra: Num, rb: Num, ccw: bool = True) -> list[Piece]:
    """Return an elliptical boundary with the selected orientation."""
    t0, t1 = (mpf(0), 2 * PI) if ccw else (2 * PI, mpf(0))
    return [arc(cx, cy, ra, rb, t0, t1)]


def half_q(pieces_half: Sequence[Piece], axis_c: Num, axis: int) -> Num:
    """|first moment| of a half region about the line x = c (axis 0) or y = c (axis 1)."""
    g = green_pieces(pieces_half)
    if axis == 1:
        return abs(g[2] - axis_c * g[0])
    return abs(g[1] - axis_c * g[0])


def ellipse_half(cx: Num, cy: Num, ra: Num, rb: Num, axis: int, sign: int = 1) -> list[Piece]:
    """Return the pieces of the half ellipse below y = cy (axis 1) or right of x = cx (axis 0).

    The pieces run ccw; sign -1 gives them clockwise (a hole).
    """
    if axis == 1:
        pcs = [arc(cx, cy, ra, rb, PI, 2 * PI), seg((cx + ra, cy), (cx - ra, cy))]
    else:
        pcs = [arc(cx, cy, ra, rb, -PI / 2, PI / 2), seg((cx, cy + rb), (cx, cy - rb))]
    if sign < 0:
        pcs = [reverse_piece(pc) for pc in reversed(pcs)]
    return pcs


def reverse_piece(pc: Piece) -> Piece:
    """Reverse the direction of a boundary piece."""
    if pc[0] == "seg":
        return seg(pc[2], pc[1])
    _, cx, cy, ra, rb, t0, t1 = pc
    return arc(cx, cy, ra, rb, t1, t0)


def s_ellipse_family(w: Num, h: Num, wi: Num | None = None, hi: Num | None = None) -> Fields:
    """Integrate the boundary of a solid or hollow ellipse."""
    assert (wi is None) == (hi is None), "inner axes must be supplied together"
    a, b = w / 2, h / 2
    pcs = circle_pieces(a, b, a, b)
    if wi is not None:
        assert hi is not None
        pcs += circle_pieces(a, b, wi / 2, hi / 2, ccw=False)
    sums = green_pieces(pcs)
    zp = []
    for axis in (1, 0):
        half = ellipse_half(a, b, a, b, axis)
        if wi is not None:
            assert hi is not None
            half += ellipse_half(a, b, wi / 2, hi / 2, axis, sign=-1)
        zp.append(2 * half_q(half, b if axis == 1 else a, axis))
    return from_sums(sums, bbox_pieces(pcs), zp[0], zp[1])


def s_circle(p: Sequence[Num]) -> Fields:
    """Calculate route S for the circle inputs."""
    return s_ellipse_family(p[0], p[0])


def s_hollow_circle(p: Sequence[Num]) -> Fields:
    """Calculate route S for the hollow circle inputs."""
    d, t = p
    return s_ellipse_family(d, d, d - 2 * t, d - 2 * t)


def s_ellipse(p: Sequence[Num]) -> Fields:
    """Calculate route S for the ellipse inputs."""
    return s_ellipse_family(p[0], p[1])


def s_hollow_ellipse(p: Sequence[Num]) -> Fields:
    """Calculate route S for the hollow ellipse inputs."""
    return s_ellipse_family(*p)


def s_hollow_rectangle(p: Sequence[Num]) -> Fields:
    """Calculate route S for the hollow rectangle inputs."""
    b, h, t = p
    return rings_route_s(
        [(rect_ring(0, 0, b, h), 1), (rect_ring(t, t, b - 2 * t, h - 2 * t), -1)], (True, True)
    )


def s_triangle(p: Sequence[Num]) -> Fields:
    """Calculate route S for the triangle inputs."""
    b, h, a = p
    x0 = min(mpf(0), a)
    ring = [(-x0, mpf(0)), (b - x0, mpf(0)), (a - x0, h)]
    return rings_route_s([(ring, 1)], (True, False))


def s_trapezoid(p: Sequence[Num]) -> Fields:
    """Calculate route S for the trapezoid inputs."""
    b1, b2, h = p
    x0 = min(mpf(0), (b1 - b2) / 2)
    ring = [(-x0, mpf(0)), (b1 - x0, mpf(0)), ((b1 + b2) / 2 - x0, h), ((b1 - b2) / 2 - x0, h)]
    return rings_route_s([(ring, 1)], (True, True))


def s_regular_polygon(p: Sequence[Num]) -> Fields:
    """Calculate route S for the regular polygon inputs."""
    n, r = p
    v = formulas.regular_polygon_vertices(MP, n, r)
    x0 = min(x for x, _ in v)
    y0 = min(y for _, y in v)
    return rings_route_s([(ring_shift(v, -x0, -y0), 1)], (False, False))


def sector_pieces(r: Num, alpha: Num, dx: Num, dy: Num) -> tuple[list[Piece], list[Piece]]:
    """Return the full sector boundary and its right half."""
    a0, a1 = PI / 2 - alpha, PI / 2 + alpha
    o = (dx, dy)
    p0 = (dx + r * mpmath.cos(a0), dy + r * mpmath.sin(a0))
    p1 = (dx + r * mpmath.cos(a1), dy + r * mpmath.sin(a1))
    full = [seg(o, p0), arc(dx, dy, r, r, a0, a1), seg(p1, o)]
    half = [seg(o, p0), arc(dx, dy, r, r, a0, PI / 2), seg((dx, dy + r), o)]
    return full, half


def segment_pieces(r: Num, alpha: Num, dx: Num, dy: Num) -> tuple[list[Piece], list[Piece]]:
    """Return the full segment boundary and its right half."""
    a0, a1 = PI / 2 - alpha, PI / 2 + alpha
    p0 = (dx + r * mpmath.cos(a0), dy + r * mpmath.sin(a0))
    p1 = (dx + r * mpmath.cos(a1), dy + r * mpmath.sin(a1))
    m = (dx, dy + r * mpmath.cos(alpha))
    full = [arc(dx, dy, r, r, a0, a1), seg(p1, p0)]
    half = [seg(m, p0), arc(dx, dy, r, r, a0, PI / 2), seg((dx, dy + r), m)]
    return full, half


def s_curved_sym(
    make: Callable[..., tuple[list[Piece], list[Piece]]], r: Num, alpha: Num
) -> Fields:
    """Integrate a symmetric curved shape after shifting its bounding box."""
    full, _ = make(r, alpha, mpf(0), mpf(0))
    x_min, _, y_min, _ = bbox_pieces(full)
    full, half = make(r, alpha, -x_min, -y_min)
    sums = green_pieces(full)
    zpy = 2 * half_q(half, -x_min, 0)
    return from_sums(sums, bbox_pieces(full), None, zpy)


def s_circular_sector(p: Sequence[Num]) -> Fields:
    """Calculate route S for the circular sector inputs."""
    return s_curved_sym(sector_pieces, p[0], p[1])


def s_circular_segment(p: Sequence[Num]) -> Fields:
    """Calculate route S for the circular segment inputs."""
    return s_curved_sym(segment_pieces, p[0], p[1])


def s_semicircle(p: Sequence[Num]) -> Fields:
    """Calculate route S for the semicircle inputs."""
    return s_curved_sym(segment_pieces, p[0] / 2, PI / 2)


def outline_i(*dimensions: Num) -> list[Pt]:
    """Return an I outline from depth, top width/thickness, bottom width/thickness, web."""
    d, bt, tt, bb, tb, tw = dimensions
    w = max(bt, bb)
    c = w / 2
    return [
        (c - bb / 2, 0),
        (c + bb / 2, 0),
        (c + bb / 2, tb),
        (c + tw / 2, tb),
        (c + tw / 2, d - tt),
        (c + bt / 2, d - tt),
        (c + bt / 2, d),
        (c - bt / 2, d),
        (c - bt / 2, d - tt),
        (c - tw / 2, d - tt),
        (c - tw / 2, tb),
        (c - bb / 2, tb),
    ]


def mpl(ring: Ring) -> list[Pt]:
    """Convert ring coordinates to mpmath numbers."""
    return [(mpf(x), mpf(y)) for x, y in ring]


def s_i_shape(p: Sequence[Num]) -> Fields:
    """Calculate route S for the i shape inputs."""
    return rings_route_s([(mpl(outline_i(*p)), 1)], (True, True))


def s_i_shape_symmetric(p: Sequence[Num]) -> Fields:
    """Calculate route S for the i shape symmetric inputs."""
    d, bf, tf, tw = p
    return s_i_shape([d, bf, tf, bf, tf, tw])


def s_channel(p: Sequence[Num]) -> Fields:
    """Calculate route S for the channel inputs."""
    d, bf, tf, tw = p
    ring = [(0, 0), (bf, 0), (bf, tf), (tw, tf), (tw, d - tf), (bf, d - tf), (bf, d), (0, d)]
    return rings_route_s([(mpl(ring), 1)], (True, True))


def s_tee(p: Sequence[Num]) -> Fields:
    """Calculate route S for the tee inputs."""
    d, bf, tf, tw = p
    c = bf / 2
    ring = [
        (c - tw / 2, 0),
        (c + tw / 2, 0),
        (c + tw / 2, d - tf),
        (bf, d - tf),
        (bf, d),
        (0, d),
        (0, d - tf),
        (c - tw / 2, d - tf),
    ]
    return rings_route_s([(mpl(ring), 1)], (True, True))


def s_angle(p: Sequence[Num]) -> Fields:
    """Calculate route S for the angle inputs."""
    bx, by, t = p
    ring = [(0, 0), (bx, 0), (bx, t), (t, t), (t, by), (0, by)]
    return rings_route_s([(mpl(ring), 1)], (True, True))


def s_angle_equal(p: Sequence[Num]) -> Fields:
    """Calculate route S for the angle equal inputs."""
    return s_angle([p[0], p[0], p[1]])


def s_z_shape(p: Sequence[Num]) -> Fields:
    """Calculate route S for the z shape inputs."""
    d, bf, tf, tw = p
    ring = [
        (0, 0),
        (bf, 0),
        (bf, d - tf),
        (2 * bf - tw, d - tf),
        (2 * bf - tw, d),
        (bf - tw, d),
        (bf - tw, tf),
        (0, tf),
    ]
    return rings_route_s([(mpl(ring), 1)], (True, True))


def verts_of(p: Sequence[Num]) -> list[Pt]:
    """Pair flat coordinates into polygon vertices."""
    return [(p[i], p[i + 1]) for i in range(0, len(p), 2)]


def s_polygon(p: Sequence[Num]) -> Fields:
    """Calculate route S for the polygon inputs."""
    v = verts_of(p)
    mx = sum(x for x, _ in v) / len(v)
    my = sum(y for _, y in v) / len(v)
    v = [(x - mx, y - my) for x, y in v]
    fs = fan_sums(v)
    if fs[0] < 0:
        fs = [-x for x in fs]
    xs = [x for x, _ in v]
    ys = [y for _, y in v]
    return from_sums(fs, (min(xs), max(xs), min(ys), max(ys)), None, None, mx, my)


def turned_rect(b: Num, h: Num, dx: Num, dy: Num, a: Num) -> list[Pt]:
    """Return rectangle vertices after rotation and translation."""
    c, s = mpmath.cos(a), mpmath.sin(a)
    return [(dx + c * u - s * v, dy + s * u + c * v) for (u, v) in rect_ring(0, 0, b, h)]


def s_composite(p: Sequence[Num]) -> Fields:
    """Calculate route S for the composite inputs."""
    sums = [mpf(0)] * 6
    box = None
    mx, my = p[2], p[3]
    for i in range(0, len(p), 6):
        b, h, dx, dy, a, w = p[i : i + 6]
        ring = turned_rect(b, h, dx - mx, dy - my, a)
        fs = fan_sums(ring)
        sums = [x + w * y for x, y in zip(sums, fs, strict=False)]
        if w > 0:
            for x, y in ring:
                box = (
                    [x, x, y, y]
                    if box is None
                    else [min(box[0], x), max(box[1], x), min(box[2], y), max(box[3], y)]
                )
    assert box is not None, "composite must contain a positive-weight part"
    return from_sums(sums, tuple(box), None, None, mx, my)


# torsion route S


def s_torsion_circle(p: Sequence[Num]) -> Num:
    """Calculate route S for the torsion circle inputs."""
    d = p[0]
    g = green_pieces(circle_pieces(mpf(0), mpf(0), d / 2, d / 2))
    return g[3] + g[4]


def s_torsion_hollow_circle(p: Sequence[Num]) -> Num:
    """Calculate route S for the torsion hollow circle inputs."""
    d, t = p
    g = green_pieces(
        circle_pieces(mpf(0), mpf(0), d / 2, d / 2)
        + circle_pieces(mpf(0), mpf(0), d / 2 - t, d / 2 - t, ccw=False)
    )
    return g[3] + g[4]


def s_torsion_ellipse(p: Sequence[Num]) -> Num:
    """Calculate route S for the torsion ellipse inputs."""
    a, b = p[0] / 2, p[1] / 2
    k = a * a * b * b / (a * a + b * b)

    def phi(x: Num, y: Num) -> Num:
        return -k * (x * x / (a * a) + y * y / (b * b) - 1)

    assert (
        abs(
            mpmath.diff(lambda x: phi(x, mpf(0)), mpf(0), 2)
            + mpmath.diff(lambda y: phi(mpf(0), y), mpf(0), 2)
            + 2
        )
        < mpf(10) ** -30
    )
    return 2 * mpmath.quad(
        lambda x: mpmath.quad(
            lambda y: phi(x, y),
            [-b * mpmath.sqrt(1 - x * x / (a * a)), b * mpmath.sqrt(1 - x * x / (a * a))],
        ),
        [-a, a],
    )


def s_torsion_equilateral_triangle(p: Sequence[Num]) -> Num:
    """Calculate route S for the torsion equilateral triangle inputs."""
    s = p[0]
    h = s * mpmath.sqrt(3) / 2
    r3 = mpmath.sqrt(3)

    def phi(x: Num, y: Num) -> Num:
        return (x - r3 * y - 2 * h / 3) * (x + r3 * y - 2 * h / 3) * (x + h / 3) / (2 * h)

    lap = mpmath.diff(lambda x: phi(x, mpf(1) / 10), mpf(1) / 7, 2) + mpmath.diff(
        lambda y: phi(mpf(1) / 7, y), mpf(1) / 10, 2
    )
    assert abs(lap + 2) < mpf(10) ** -30, lap
    return 2 * mpmath.quad(
        lambda x: mpmath.quad(lambda y: phi(x, y), [-(2 * h / 3 - x) / r3, (2 * h / 3 - x) / r3]),
        [-h / 3, 2 * h / 3],
    )


def s_torsion_rectangle(p: Sequence[Num]) -> Num:
    """Calculate route S for the torsion rectangle inputs."""
    big, small = max(p), min(p)
    tot = mpmath.nsum(
        lambda k: mpmath.tanh((2 * k + 1) * PI * big / (2 * small)) / (2 * k + 1) ** 5,
        [0, mpmath.inf],
    )
    return big * small**3 / 3 * (1 - 192 / PI**5 * (small / big) * tot)


def frac(v: Num) -> fractions.Fraction:
    """Return the exact rational value of a binary64 input."""
    return fractions.Fraction(float(v))


def s_torsion_thin_wall_closed(p: Sequence[Num]) -> Num:
    """Calculate route S for the torsion thin wall closed inputs."""
    a = frac(p[0])
    s = sum(frac(p[i]) / frac(p[i + 1]) for i in range(1, len(p), 2))
    r = 4 * a * a / s
    return mpf(r.numerator) / r.denominator


def s_torsion_thin_wall_open_approx(p: Sequence[Num]) -> Num:
    """Calculate route S for the torsion thin wall open approx inputs."""
    r = (
        sum((frac(p[i]) * frac(p[i + 1]) ** 3 for i in range(0, len(p), 2)), fractions.Fraction(0))
        / 3
    )
    return mpf(r.numerator) / r.denominator


# ---------------------------------------------------------------- the items


def rel_wall(name: str, t_idx: int, dims: Sequence[int]) -> Callable[[Sequence[Num]], str | None]:
    """Build a check that twice a wall thickness fits its dimensions."""

    def f(p: Sequence[Num]) -> str | None:
        t = p[t_idx]
        if any(not (2 * t < p[i]) for i in dims):
            return f"InvalidInput:{name}"
        return None

    return f


def rel_hollow_ellipse(p: Sequence[Num]) -> str | None:
    """Return the first dimensional relation error for hollow ellipse."""
    if not p[2] < p[0]:
        return "InvalidInput:inner_width"
    if not p[3] < p[1]:
        return "InvalidInput:inner_height"
    return None


def rel_i(p: Sequence[Num]) -> str | None:
    """Return the first dimensional relation error for i."""
    d, bt, tt, bb, tb, tw = p
    if not tt + tb < d:
        return "InvalidInput:top_thickness"
    if not (tw < bt and tw < bb):
        return "InvalidInput:web_thickness"
    return None


def rel_i_sym(p: Sequence[Num]) -> str | None:
    """Return the first dimensional relation error for i sym."""
    d, bf, tf, tw = p
    if not 2 * tf < d:
        return "InvalidInput:flange_thickness"
    if not tw < bf:
        return "InvalidInput:web_thickness"
    return None


def rel_two_flanges(p: Sequence[Num]) -> str | None:
    """Return the first dimensional relation error for two flanges."""
    return rel_i_sym(p)


def rel_tee(p: Sequence[Num]) -> str | None:
    """Return the first dimensional relation error for tee."""
    d, bf, tf, tw = p
    if not tf < d:
        return "InvalidInput:flange_thickness"
    if not tw < bf:
        return "InvalidInput:web_thickness"
    return None


def rel_angle(p: Sequence[Num]) -> str | None:
    """Return the first dimensional relation error for angle."""
    bx, by, t = p
    return None if (t < bx and t < by) else "InvalidInput:thickness"


def rel_angle_equal(p: Sequence[Num]) -> str | None:
    """Return the first dimensional relation error for angle equal."""
    return None if p[1] < p[0] else "InvalidInput:thickness"


def g(seq: Iterable[Sequence[Num]]) -> list[list[float]]:
    """Convert case sequences to lists of binary64 inputs."""
    return [list(map(float, c)) for c in seq]


# Scale factors of the size cases, per file type: two in range and two out of range on each
# side (a fourth power of the factor must pass the range limit of the type by far).
SIZES = {
    "f64": (1e-8, 1e-10, 1e-70, 1e-80, 1e8, 1e10, 1e70, 1e80),
    "f32": (1e-3, 1e-6, 1e-12, 1e-15, 1e3, 1e6, 1e12, 1e15),
}

ITEMS: dict[str, Item] = {}


def item(
    name: str,
    file: str,
    names: list[str],
    mask: str,
    *,
    closed: ClosedForm | None,
    route_s: Route | None,
    cases: list[Case],
    rel: Callable[[Sequence[Num]], str | None] | None = None,
) -> None:
    """Register a fixture item and its routes, cases, and input relation."""
    ITEMS[name] = {
        "file": file,
        "names": names,
        "mask": mask,
        "closed": closed,
        "route_s": route_s,
        "cases": cases,
        "rel": rel,
    }


def bad_cases(good: Sequence[float], _names: Sequence[str]) -> list[list[float]]:
    """Return cases with each input replaced by an invalid dimension."""
    out = []
    for i in range(len(good)):
        for v in (0.0, -1.0, float("nan"), float("inf")):
            c = list(good)
            c[i] = v
            out.append(c)
    return out


def size_cases(which: int | Sequence[int], base: Sequence[float]) -> list[dict[str, list[float]]]:
    """Return very large and very small dimensions: one case per scale factor of SIZES.

    A case is a dict by file type. which: the number of leading inputs that are lengths, or
    their indexes.
    """
    idx = set(range(which)) if isinstance(which, int) else set(which)
    return [
        {
            kind: [v * SIZES[kind][j] if i in idx else v for i, v in enumerate(base)]
            for kind in SIZES
        }
        for j in range(len(SIZES["f64"]))
    ]


item(
    "rectangle",
    "sections",
    ["width", "height"],
    "LL",
    closed=formulas.rectangle,
    route_s=s_rectangle,
    cases=g([(1, 1), (2, 0.5), (0.3, 7), (1e-3, 5e3), (3, 1 + 1e-9), (12.5, 0.75)])
    + size_cases(2, [1.0, 2.0])
    + bad_cases([1.0, 2.0], ["width", "height"]),
)
item(
    "circle",
    "sections",
    ["diameter"],
    "L",
    closed=formulas.circle,
    route_s=s_circle,
    cases=g([(1,), (2,), (0.1,), (1e-3,), (1e3,), (7.25,)])
    + size_cases(1, [1.0])
    + bad_cases([1.0], ["diameter"]),
)
item(
    "hollow_circle",
    "sections",
    ["diameter", "thickness"],
    "LL",
    closed=formulas.hollow_circle,
    route_s=s_hollow_circle,
    cases=g([(1, 0.1), (1, 0.4999), (1, 1e-3), (1, 1e-6), (2, 1e-9), (0.3, 0.01), (100, 0.25)])
    + size_cases(2, [1.0, 0.1])
    + bad_cases([1.0, 0.1], ["diameter", "thickness"])
    + g([(1, 0.5), (1, 0.6)]),
    rel=rel_wall("thickness", 1, [0]),
)
item(
    "hollow_rectangle",
    "sections",
    ["width", "height", "thickness"],
    "LLL",
    closed=formulas.hollow_rectangle,
    route_s=s_hollow_rectangle,
    cases=g(
        [(1, 2, 0.1), (3, 1, 0.25), (1, 1, 1e-3), (1, 1, 1e-6), (0.2, 0.4, 0.0999), (10, 4, 0.5)]
    )
    + size_cases(3, [1.0, 2.0, 0.1])
    + bad_cases([1.0, 2.0, 0.1], [])
    + g([(1, 2, 0.5), (2, 1, 0.5), (1, 2, 0.7)]),
    rel=rel_wall("thickness", 2, [0, 1]),
)
item(
    "ellipse",
    "sections",
    ["width", "height"],
    "LL",
    closed=formulas.ellipse,
    route_s=s_ellipse,
    cases=g([(2, 1), (1, 3), (1, 1), (0.01, 5), (6, 6.5)])
    + size_cases(2, [2.0, 1.0])
    + bad_cases([2.0, 1.0], []),
)
item(
    "hollow_ellipse",
    "sections",
    ["width", "height", "inner_width", "inner_height"],
    "LLLL",
    closed=formulas.hollow_ellipse,
    route_s=s_hollow_ellipse,
    cases=g(
        [
            (2, 1, 1.8, 0.8),
            (4, 2, 1, 1),
            (1, 1, 0.5, 0.5),
            (2, 1, 2 - 1e-6, 1 - 1e-6),
            (3, 2, 2.9, 1.0),
        ]
    )
    + size_cases(4, [2.0, 1.0, 1.8, 0.8])
    + bad_cases([2.0, 1.0, 1.8, 0.8], [])
    + g([(2, 1, 2, 0.5), (2, 1, 1, 1), (2, 1, 3, 0.5)]),
    rel=rel_hollow_ellipse,
)
item(
    "triangle",
    "sections",
    ["base", "height", "apex_offset"],
    "LLL",
    closed=formulas.triangle,
    route_s=s_triangle,
    cases=g(
        [(1, 1, 0.5), (2, 1, 0), (2, 1, 2), (1, 2, -0.5), (1, 1, 3), (1, 1e-6, 0.3), (3, 4, 1.25)]
    )
    + size_cases(3, [1.0, 1.0, 0.25])
    + bad_cases([1.0, 1.0, 0.25], []),
)
item(
    "trapezoid",
    "sections",
    ["bottom_width", "top_width", "height"],
    "LLL",
    closed=formulas.trapezoid,
    route_s=s_trapezoid,
    cases=g([(2, 1, 1), (1, 2, 1), (1, 1, 1), (3, 1e-3, 2), (1, 1 + 1e-9, 0.5), (5, 4, 0.2)])
    + size_cases(3, [2.0, 1.0, 1.0])
    + bad_cases([2.0, 1.0, 1.0], [])
    # Interior density-10 cases: asymmetric widths and a nearly pointed top.
    + g([(1.9, 1.1, 1), (2.8, 0.10089999999999999, 1.9)]),
)
item(
    "regular_polygon",
    "sections",
    ["sides", "circumradius"],
    "NL",
    closed=formulas.regular_polygon,
    route_s=s_regular_polygon,
    cases=g([(3, 1), (4, 1), (5, 2), (6, 1), (7, 0.5), (12, 1), (100, 1)])
    + size_cases([1], [6.0, 1.0])
    + g([(2, 1), (0, 1), (3, 0), (3, -1), (3, float("nan")), (3, float("inf"))])
    # An interior density-10 case with an integer side count.
    + g([(8, 0.6)]),
)
item(
    "circular_sector",
    "sections",
    ["radius", "half_angle"],
    "LA",
    closed=formulas.circular_sector,
    route_s=s_circular_sector,
    cases=g(
        [
            (1, 0.5),
            (1, math.pi / 4),
            (2, math.pi / 2),
            (1, 2.0),
            (1, 3.0),
            (1, 0.05),
            (3, 1.2),
            (1, 0.01),
        ]
    )
    + size_cases(1, [1.0, 1.0])
    + g(
        [
            (0, 1),
            (-1, 1),
            (float("nan"), 1),
            (float("inf"), 1),
            (1, 0),
            (1, -0.5),
            (1, 3.5),
            (1, float("nan")),
        ]
    ),
)
item(
    "circular_segment",
    "sections",
    ["radius", "half_angle"],
    "LA",
    closed=formulas.circular_segment,
    route_s=s_circular_segment,
    cases=g(
        [
            (1, 0.5),
            (1, math.pi / 4),
            (2, 1.0),
            (1, 2.0),
            (1, 3.0),
            (1, 0.3),
            (3, 1.2),
            (1, 0.01),
            (2, math.pi / 2),
        ]
    )
    + size_cases(1, [1.0, 1.0])
    + g([(0, 1), (-1, 1), (float("nan"), 1), (1, 0), (1, 4), (1, float("inf"))]),
)
item(
    "semicircle",
    "sections",
    ["diameter"],
    "L",
    closed=formulas.semicircle,
    route_s=s_semicircle,
    cases=g([(1,), (2,), (0.5,), (13,)]) + size_cases(1, [1.0]) + bad_cases([1.0], []),
)
I_GOOD = [0.3, 0.15, 0.012, 0.15, 0.012, 0.008]
item(
    "i_shape",
    "sections",
    ["depth", "top_width", "top_thickness", "bottom_width", "bottom_thickness", "web_thickness"],
    "LLLLLL",
    closed=formulas.i_shape,
    route_s=s_i_shape,
    cases=g(
        [
            I_GOOD,
            (0.3, 0.1, 0.01, 0.2, 0.02, 0.008),
            (0.5, 0.3, 0.03, 0.1, 0.01, 0.01),
            (1, 0.5, 1e-4, 0.5, 1e-4, 1e-4),
            (0.2, 0.2, 0.05, 0.12, 0.08, 0.1),
            (1, 1, 0.25, 1, 0.25, 0.5),
        ]
    )
    + size_cases(6, I_GOOD)
    + bad_cases(I_GOOD, [])
    + g(
        [
            (1, 0.5, 0.5, 0.5, 0.5, 0.1),
            (1, 0.5, 0.25, 0.5, 0.25, 0.5),
            (1, 0.5, 0.25, 0.4, 0.25, 0.45),
        ]
    ),
    rel=rel_i,
)
IS_GOOD = [0.3, 0.15, 0.012, 0.008]
item(
    "i_shape_symmetric",
    "sections",
    ["depth", "flange_width", "flange_thickness", "web_thickness"],
    "LLLL",
    closed=formulas.i_shape_symmetric,
    route_s=s_i_shape_symmetric,
    cases=g([IS_GOOD, (0.6, 0.2, 0.02, 0.012), (1, 1, 1e-3, 1e-3)])
    + size_cases(4, IS_GOOD)
    + bad_cases(IS_GOOD, [])
    + g([(1, 0.5, 0.5, 0.1), (1, 0.5, 0.1, 0.5)]),
    rel=rel_i_sym,
)
item(
    "channel",
    "sections",
    ["depth", "flange_width", "flange_thickness", "web_thickness"],
    "LLLL",
    closed=formulas.channel,
    route_s=s_channel,
    cases=g(
        [
            (0.3, 0.1, 0.012, 0.008),
            (0.2, 0.2, 0.02, 0.15),
            (1, 0.3, 1e-3, 1e-3),
            (0.1, 0.05, 0.01, 0.04),
        ]
    )
    + size_cases(4, [0.3, 0.1, 0.012, 0.008])
    + bad_cases([0.3, 0.1, 0.012, 0.008], [])
    + g([(1, 0.5, 0.5, 0.1), (1, 0.5, 0.1, 0.5)]),
    rel=rel_two_flanges,
)
item(
    "tee",
    "sections",
    ["depth", "flange_width", "flange_thickness", "web_thickness"],
    "LLLL",
    closed=formulas.tee,
    route_s=s_tee,
    cases=g(
        [
            (0.3, 0.2, 0.02, 0.01),
            (0.1, 0.3, 0.05, 0.02),
            (1, 0.4, 1e-3, 1e-3),
            (0.2, 0.1, 0.15, 0.09),
        ]
    )
    + size_cases(4, [0.3, 0.2, 0.02, 0.01])
    + bad_cases([0.3, 0.2, 0.02, 0.01], [])
    + g([(1, 0.5, 1, 0.1), (1, 0.5, 0.1, 0.5)]),
    rel=rel_tee,
)
item(
    "angle",
    "sections",
    ["leg_x", "leg_y", "thickness"],
    "LLL",
    closed=formulas.angle,
    route_s=s_angle,
    cases=g(
        [(0.1, 0.1, 0.01), (0.15, 0.1, 0.012), (0.1, 0.2, 0.005), (1, 1, 1e-4), (0.05, 0.1, 0.045)]
    )
    + size_cases(3, [0.15, 0.1, 0.012])
    + bad_cases([0.15, 0.1, 0.012], [])
    + g([(0.1, 0.2, 0.1), (0.2, 0.1, 0.15)]),
    rel=rel_angle,
)
item(
    "angle_equal",
    "sections",
    ["leg", "thickness"],
    "LL",
    closed=formulas.angle_equal,
    route_s=s_angle_equal,
    cases=g([(0.1, 0.01), (1, 0.1), (1, 1e-5)])
    + size_cases(2, [0.1, 0.01])
    + bad_cases([0.1, 0.01], [])
    + g([(0.1, 0.1), (0.1, 0.2)]),
    rel=rel_angle_equal,
)
item(
    "z_shape",
    "sections",
    ["depth", "flange_width", "flange_thickness", "web_thickness"],
    "LLLL",
    closed=formulas.z_shape,
    route_s=s_z_shape,
    cases=g(
        [
            (0.2, 0.08, 0.01, 0.006),
            (0.3, 0.1, 0.002, 0.002),
            (0.1, 0.1, 0.03, 0.05),
            (1, 0.4, 1e-4, 1e-4),
        ]
    )
    + size_cases(4, [0.2, 0.08, 0.01, 0.006])
    + bad_cases([0.2, 0.08, 0.01, 0.006], [])
    + g([(1, 0.5, 0.5, 0.1), (1, 0.5, 0.1, 0.5)]),
    rel=rel_two_flanges,
)


def flat(vs: Ring) -> list[float]:
    """Flatten vertices into binary64 input coordinates."""
    return [float(c) for v in vs for c in v]


def rot_square(a: Num, e: Num) -> list[Pt]:
    """Return a rotated square with the specified perturbation."""
    c, s = math.cos(a), math.sin(a)
    pts = [(0, 0), (1, 0), (1, 1 + e), (0, 1 + e)]
    return [(c * x - s * y + 0.5, s * x + c * y + 0.25) for x, y in pts]


POLY_GOOD = [
    [(0, 0), (1, 0), (1, 1), (0, 1)],
    [(0, 0), (0, 1), (1, 1), (1, 0)],
    [(0, 0), (3, 0), (3, 0.5), (0.5, 0.5), (0.5, 2), (0, 2)],
    [(1e6, 1e6), (1e6 + 1, 1e6), (1e6 + 1, 1e6 + 2), (1e6, 1e6 + 2)],
    [(-3e5, 2e5), (-3e5 + 0.5, 2e5), (-3e5 + 0.25, 2e5 + 0.75)],
    [(0, 0), (1, 0), (0.5, 1e-7)],
    [(0, 0), (1, 1), (2, 2 + 1e-6)],
    [(0, 0), (2, 0), (2, 2), (1, 0.5), (0, 2)],
    [(-1, -1), (2, -0.5), (3, 2), (0.5, 3), (-2, 1.5)],
    rot_square(math.pi / 6, 0.0),
    rot_square(math.pi / 6, 1e-6),
    rot_square(0.3, 0.5),
    formulas.regular_polygon_vertices(formulas.F64, 64, 1.0),
]
item(
    "polygon",
    "sections",
    ["vertices"],
    "V",
    closed=formulas.polygon,
    route_s=s_polygon,
    cases=[flat(v) for v in POLY_GOOD]
    + size_cases(12, flat(POLY_GOOD[2]))
    + [
        [],
        flat([(0, 0), (1, 0)]),
        flat([(0, 0), (1, 0), (float("nan"), 1)]),
        flat([(0, 0), (1, 0), (1, float("inf"))]),
        flat([(0, 0), (1, 1), (2, 2)]),
        flat([(0, 0), (1, 0), (1, 0), (0, 0)]),
    ],
)
COMP_GOOD = [
    [(0.2, 0.02, 0, 0.28, 0, 1), (0.01, 0.28, 0.095, 0, 0, 1)],
    [(1, 2, 0, 0, 0, 1), (0.8, 1.8, 0.1, 0.1, 0, -1)],
    [(1, 0.1, 0, 0, math.pi / 6, 1)],
    [(0.3, 0.2, 0, 0, 0, 1), (0.3, 0.01, 0, 0.2, 0, 8)],
    [(1, 1, 1e6, 1e6, 0, 1), (1, 1, 1e6 + 1, 1e6, 0, 1), (1, 1, 1e6, 1e6 + 1, 0, 1)],
    [(0.1, 0.1, 0, 0, 0, 1), (0.1, 0.01, 0.1, 0, math.pi / 2, 1), (0.05, 0.05, -1, 2, 0.7, 2.5)],
    [(2, 1, 0, 0, -0.4, 1), (0.5, 0.5, 0.5, 0.2, -0.4, -1)],
]
item(
    "composite",
    "sections",
    ["parts"],
    "C",
    closed=formulas.composite,
    route_s=s_composite,
    cases=[flat(c) for c in COMP_GOOD]
    + size_cases(
        [0, 1, 2, 3, 6, 7, 8, 9], [1.0, 2.0, 0.25, 0.5, 0.3, 1.0, 0.5, 0.5, 0.75, 1.0, 0.0, 2.0]
    )
    + [
        [],
        flat([(1, 1, 0, 0, 0, 0)]),
        flat([(1, 1, float("nan"), 0, 0, 1)]),
        flat([(1, 1, 0, 0, float("inf"), 1)]),
        flat([(1, 1, 0, 0, 0, float("nan"))]),
        flat([(1, 1, 0, 0, 0, 1), (2, 2, 0, 0, 0, -1)]),
        flat([(0, 1, 0, 0, 0, 1)]),
    ],
)

item(
    "torsion_circle",
    "torsion",
    ["diameter"],
    "L",
    closed=formulas.torsion_circle,
    route_s=s_torsion_circle,
    cases=g([(1,), (0.1,), (3,)]) + size_cases(1, [1.0]) + bad_cases([1.0], []),
)
item(
    "torsion_hollow_circle",
    "torsion",
    ["diameter", "thickness"],
    "LL",
    closed=formulas.torsion_hollow_circle,
    route_s=s_torsion_hollow_circle,
    cases=g([(1, 0.1), (1, 1e-6), (2, 0.9)])
    + size_cases(2, [1.0, 0.1])
    + bad_cases([1.0, 0.1], [])
    + g([(1, 0.5)]),
    rel=rel_wall("thickness", 1, [0]),
)
item(
    "torsion_ellipse",
    "torsion",
    ["width", "height"],
    "LL",
    closed=formulas.torsion_ellipse,
    route_s=s_torsion_ellipse,
    cases=g([(2, 1), (1, 1), (0.1, 3)]) + size_cases(2, [2.0, 1.0]) + bad_cases([2.0, 1.0], []),
)
item(
    "torsion_equilateral_triangle",
    "torsion",
    ["side"],
    "L",
    closed=formulas.torsion_equilateral_triangle,
    route_s=s_torsion_equilateral_triangle,
    cases=g([(1,), (0.2,), (5,)]) + size_cases(1, [1.0]) + bad_cases([1.0], []),
)
item(
    "torsion_rectangle",
    "torsion",
    ["width", "height"],
    "LL",
    closed=formulas.torsion_rectangle,
    route_s=s_torsion_rectangle,
    cases=g([(1, 1), (2, 1), (1, 2), (1, 1.1), (10, 1), (1, 1000), (0.3, 0.05)])
    + size_cases(2, [2.0, 1.0])
    + bad_cases([2.0, 1.0], []),
)
item(
    "torsion_thin_wall_closed",
    "torsion",
    ["enclosed_area", "segments"],
    "QS",
    closed=formulas.torsion_thin_wall_closed,
    route_s=s_torsion_thin_wall_closed,
    cases=[
        *g([(0.0288, 0.2, 0.01, 0.18, 0.008, 0.2, 0.01, 0.18, 0.008), (1, 4, 0.1), (0.5, 3, 0.02)]),
        [2.0, 3.0, 0.01, 1e-06, 0.001],
        *g(
            [
                (0, 1, 0.1),
                (-1, 1, 0.1),
                (float("nan"), 1, 0.1),
                (1,),
                (1, 0, 0.1),
                (1, 1, -0.1),
                (1, 1, float("inf")),
            ]
        ),
    ],
)
item(
    "torsion_thin_wall_open_approx",
    "torsion",
    ["segments"],
    "S",
    closed=formulas.torsion_thin_wall_open_approx,
    route_s=s_torsion_thin_wall_open_approx,
    cases=g([(0.2, 0.01, 0.28, 0.008, 0.2, 0.01), (1, 0.1), (0.5, 0.003, 0.25, 0.002)])
    + g([(), (0, 0.1), (1, -1), (1, float("nan"))]),
)
# The sliver case of the plastic file: its area is 5e-7 (f64) or 5e-4 (f32) of the square of its
# size, so that the tolerance of the row stays a real check in each file type.
PLASTIC_SLIVER = {"f64": flat(POLY_GOOD[6]), "f32": flat([(0, 0), (1, 1), (2, 2 + 1e-3)])}
item(
    "polygon_plastic",
    "plastic",
    ["vertices"],
    "V",
    closed=None,
    route_s=None,
    cases=[flat(v) for v in POLY_GOOD[:6]]
    + [PLASTIC_SLIVER]
    + [flat(v) for v in POLY_GOOD[7:10]]
    + [flat(POLY_GOOD[12])]
    + [
        [],
        flat([(0, 0), (1, 0)]),
        flat([(0, 0), (1, 0), (float("nan"), 1)]),
        flat([(0, 0), (1, 1), (2, 2)]),
    ],
)


# ---------------------------------------------------------------- evaluation


def unpack(name: str, p: Sequence[Num], B: Backend) -> list[Num | list[Pt] | list[tuple[Num, ...]]]:
    """Convert flat fixture inputs into arguments for a formula backend."""
    vals = [B.v(x) for x in p]
    if name == "polygon":
        return [verts_of(vals)]
    if name == "composite":
        return [[tuple(vals[i : i + 6]) for i in range(0, len(vals), 6)]]
    if name == "torsion_thin_wall_closed":
        return [vals[0], [tuple(vals[i : i + 2]) for i in range(1, len(vals), 2)]]
    if name == "torsion_thin_wall_open_approx":
        return [[tuple(vals[i : i + 2]) for i in range(0, len(vals), 2)]]
    return vals


def scales(o: Fields) -> dict[str, Num]:
    """Return the check scale of each field (see RULES)."""
    s = {}
    for f in POSITIVE:
        if o.get(f) is not None:
            s[f] = abs(o[f])
    s["cx"] = abs(o["cx"]) + o["c_left"] + o["c_right"]
    s["cy"] = abs(o["cy"]) + o["c_bottom"] + o["c_top"]
    s["ixy"] = o["polar"]
    s["i2"] = o["i1"]
    return s


def theta_scale(o: Fields) -> Num | None:
    """Return the comparison scale for distinct principal moments."""
    if o["theta"] is None or o["i1"] - o["i2"] <= mpf(10) ** -45 * o["i1"]:
        return None
    return 1 + (o["i1"] + o["i2"]) / (o["i1"] - o["i2"])


def wrap(d: Num) -> Num:
    """Reduce an angle difference modulo pi."""
    return d - mpmath.pi * mpmath.nint(d / mpmath.pi)


def compare(o: Fields, y: Fields, eps_units: Num | None = None) -> Num:
    """Return the largest error of y against o in the units of the checks.

    eps_units is the eps of the type; with eps_units None the error is relative.
    """
    unit = eps_units or 1
    sc = scales(o)
    worst = mpf(0)
    for f, scale in sc.items():
        if o[f] is None:
            if y[f] is not None:
                return mpf("inf")
            continue
        if scale == 0:
            continue
        if y[f] is None:
            return mpf("inf")
        e = abs(mpf(y[f]) - o[f]) / (unit * scale)
        if not mpmath.isfinite(e):
            return mpf("inf")
        worst = max(worst, e)
    r1 = o["r1"]
    e = abs(mpf(y["r2"]) ** 2 - o["r2"] ** 2) / (unit * r1 * r1)
    ts = theta_scale(o)
    if ts is not None:
        e = max(e, abs(wrap(mpf(y["theta"]) - o["theta"])) / (unit * ts))
    if not mpmath.isfinite(e):
        return mpf("inf")
    return max(worst, e)


def snap(o: Fields) -> Fields:
    """Exact zeros: ixy below 1e-45 polar, theta of an exact equal pair."""
    if abs(o["ixy"]) <= mpf(10) ** -45 * o["polar"]:
        o["ixy"] = mpf(0)
        if abs(o["theta"]) <= mpf(10) ** -40:
            o["theta"] = mpf(0)
        elif abs(abs(o["theta"]) - mpmath.pi / 2) <= mpf(10) ** -40:
            o["theta"] = mpmath.pi / 2
    if abs(o["i1"] - o["i2"]) <= mpf(10) ** -45 * o["i1"]:
        o["theta"] = None
    return o


class NearLimitError(Exception):
    """A reference value lies too close to a float range boundary."""


def range_status(o: Fields, kind: str) -> str:
    """Classify section fields as in range, far outside, or near a type limit."""
    lo, hi = LIMITS[kind]
    lo, hi = mpf(lo), mpf(hi)
    out = near = None
    for f in [*POSITIVE, "cx", "cy", "ixy"]:
        v = o.get(f)
        if v is None:
            continue
        a = abs(v)
        if a >= hi * MARGIN:
            out = f
        elif a > hi / MARGIN:
            near = f
        elif f in POSITIVE and a <= lo / MARGIN:
            out = f
        elif f in POSITIVE and a < lo * MARGIN:
            near = f
    if out:
        # One field is out of range by far: the call returns OutOfRange whatever the others do.
        return "out"
    if near:
        raise NearLimitError(near)
    return "ok"


def float_eval(fn: ClosedForm, name: str, p: Sequence[Num], kind: str) -> Fields | Num:
    """Evaluate a formula with numpy warnings suppressed."""
    _, B = TYPES[kind]
    with numpy.errstate(all="ignore"), warnings.catch_warnings():
        warnings.simplefilter("ignore")
        return fn(B, *unpack(name, p, B))


POWER = {
    "area": 2,
    "cx": 1,
    "cy": 1,
    "ixx": 4,
    "iyy": 4,
    "ixy": 4,
    "polar": 4,
    "i1": 4,
    "i2": 4,
    "theta": 0,
    "rx": 1,
    "ry": 1,
    "r1": 1,
    "r2": 1,
    "c_left": 1,
    "c_right": 1,
    "c_bottom": 1,
    "c_top": 1,
    "zx_bottom": 3,
    "zx_top": 3,
    "zy_left": 3,
    "zy_right": 3,
    "zpx": 3,
    "zpy": 3,
}


def route_s_scaled(name: str, p: Sequence[Num]) -> Fields | Num:
    """Run route S at a unit scale.

    The length inputs are divided by a power of 10 near their largest value (the area input
    by its square), and the results multiplied back (exact rescaling of the quadrature at 60
    digits). Rows of ordinary size are not rescaled.
    """
    it = ITEMS[name]
    mask = mask_of(name, p)
    lens = [
        abs(mpf(v))
        for v, m in zip(p, mask, strict=False)
        if m == "L" and mpmath.isfinite(v) and v != 0
    ]
    big = max(lens) if lens else mpf(1)
    sc = mpf(10) ** int(mpmath.nint(mpmath.log10(big))) if (big > 1e3 or big < 1e-3) else mpf(1)
    q = []
    for value, m in zip(p, mask, strict=False):
        v = mpf(value)
        q.append(v / sc if m == "L" else (v / sc**2 if m == "Q" else v))
    r = it["route_s"](q)
    if it["file"] == "torsion":
        return r * sc**4
    return {f: (None if r[f] is None else r[f] * sc ** POWER[f]) for f in r}


# Shapes with a half angle (PLAN.md design point S7): the factor k of such a row also covers 16
# half angles next to the angle of the row (each against its own mpmath value), so that k does
# not depend on the rounding of one input.
NEIGHBOURS = ("circular_sector", "circular_segment")
MAX_TOLERANCE = 2.0**-4


def as_floats(y: Fields) -> Fields:
    """Convert present section fields to binary64 values."""
    return {f: (None if y[f] is None else float(y[f])) for f in FIELDS}


def neighbour_error(name: str, p: Sequence[Num], kind: str) -> Num:
    """Return the largest float error at nearby valid half angles."""
    it = ITEMS[name]
    worst = mpf(0)
    for j in range(-8, 9):
        q = [p[0], rnd(p[1] * (1 + j * 2.0**-10), kind)]
        if j == 0 or checks(name, q, kind):
            continue
        o = snap(it["closed"](MP, *unpack(name, q, MP)))
        e = compare(o, as_floats(float_eval(it["closed"], name, q, kind)), EPS[kind])
        if not mpmath.isfinite(e):
            msg = f"float evaluation failed for {name} {q} ({kind}): {e}"
            raise SystemExit(msg)
        worst = max(worst, e)
    return worst


def factor(e: Num, k: int, name: str, p: Sequence[Num], kind: str) -> int:
    """Return the smallest power of two that is at least k and at least 4 e."""
    while k < 4 * e:
        k *= 2
    if k * EPS[kind] > MAX_TOLERANCE:
        msg = f"the tolerance of {name} {p} ({kind}) is no real check: k = {k}"
        raise SystemExit(msg)
    return k


def _check_route_x(name: str, p: Sequence[Num], o: Fields, stats: Stats) -> None:
    x = route_x(name, p)
    if x is not None:
        dx = max(
            abs(x[i] - float(o[f])) / float(scales(o)[f])
            for i, f in enumerate(["area", "ixx", "iyy", "ixy"])
        )
        stats["x_rows"] += 1
        stats["x_max"] = max(stats["x_max"], dx)
        if dx > X_TOL:
            msg = f"route X differs for {name} {p}: {dx}"
            raise SystemExit(msg)


def section_row(name: str, p: Sequence[Num], kind: str, stats: Stats) -> Row:
    """Validate and evaluate a section fixture row through its routes."""
    it = ITEMS[name]
    err = checks(name, p, kind)
    if err:
        return err, None, None
    args = unpack(name, p, MP)
    o = it["closed"](MP, *args)
    if kind == "f64":
        s = route_s_scaled(name, p)
        d = compare(o, s)
        if d > S_TOL:
            msg = f"route O and route S differ for {name} {p}: {d}"
            raise SystemExit(msg)
        stats["s_rows"] += 1
    o = snap(o)
    if range_status(o, kind) == "out":
        return "OutOfRange", None, None
    e = compare(o, as_floats(float_eval(it["closed"], name, p, kind)), EPS[kind])
    if not mpmath.isfinite(e):
        msg = f"float evaluation failed for {name} {p} ({kind}): {e}"
        raise SystemExit(msg)
    if name in NEIGHBOURS:
        e = max(e, neighbour_error(name, p, kind))
    k = factor(e, K_MIN, name, p, kind)
    if name in NAIVE:
        en = compare(o, as_floats(float_eval(NAIVE[name], name, p, kind)), EPS[kind])
        stats["naive"][name] = max(stats["naive"].get(name, 0.0), float(min(en / k, mpf(10) ** 30)))
    if kind == "f64" and name in X_ITEMS:
        _check_route_x(name, p, o, stats)
    return "-", o, k


def torsion_row(name: str, p: Sequence[Num], kind: str, stats: Stats) -> Row:
    """Validate and evaluate a torsion fixture row through its routes."""
    it = ITEMS[name]
    err = checks(name, p, kind)
    if err:
        return err, None, None
    o = it["closed"](MP, *unpack(name, p, MP))
    if kind == "f64":
        s = route_s_scaled(name, p)
        if abs(o - s) > S_TOL * abs(o):
            msg = f"route O and route S differ for {name} {p}: {o} {s}"
            raise SystemExit(msg)
        stats["s_rows"] += 1
    lo, hi = (mpf(v) for v in LIMITS[kind])
    if o >= hi * MARGIN or o <= lo / MARGIN:
        return "OutOfRange", None, None
    if o > hi / MARGIN or o < lo * MARGIN:
        msg = "j"
        raise NearLimitError(msg)
    y = float_eval(it["closed"], name, p, kind)
    e = abs(mpf(float(y)) - o) / (EPS[kind] * o)
    k = factor(e, K_MIN, name, p, kind)
    if name in NAIVE:
        yn = float(float_eval(NAIVE[name], name, p, kind))
        en = abs(mpf(yn) - o) / (EPS[kind] * o) if math.isfinite(yn) else mpf(10) ** 30
        stats["naive"][name] = max(stats["naive"].get(name, 0.0), float(min(en / k, mpf(10) ** 30)))
    return "-", o, k


def plastic_variants(v: Ring) -> list[Ring]:
    """Return the same polygon with other first vertices (at most 8) and in the other order.

    The exact result is the same, the rounding of the float evaluation is not.
    """
    n = len(v)
    out = []
    for s in sorted({(i * n) // 8 for i in range(8)}):
        r = v[s:] + v[:s]
        out += [r, [r[0], *r[:0:-1]]]
    return out


def plastic_row(name: str, p: Sequence[Num], kind: str, stats: Stats) -> Row:
    """Validate and evaluate a polygon plastic fixture row through both routes."""
    err = checks(name, p, kind)
    if err:
        return err, None, None
    v = verts_of([mpf(x) for x in p])
    rings = [(v, 1)]
    s = formulas.polygon_plastic(MP, v)
    area = abs(formulas.polygon_sums(MP, v)[2])
    out = {}
    for axis, key in ((1, "y"), (0, "x")):
        zo, po = strip_plastic(rings, axis, exact_solve=True)
        zs, ps = s["zpx" if axis == 1 else "zpy"], s[f"{key}_pna"]
        ext = max(c[axis] for c in v) - min(c[axis] for c in v)
        w, _ = width_fn(rings, axis)
        scale = abs(po) + ext + area / w(po)
        if abs(zo - zs) > S_TOL * zo or abs(po - ps) > mpf(10) ** -35 * scale:
            msg = f"plastic routes differ for {p}: {zo} {zs} {po} {ps}"
            raise SystemExit(msg)
        out[key] = (zo, po, scale)
    stats["s_rows"] += 1
    _, B = TYPES[kind]
    e = mpf(0)
    for variant in plastic_variants(verts_of([B.v(x) for x in p])):
        with numpy.errstate(all="ignore"), warnings.catch_warnings():
            warnings.simplefilter("ignore")
            y = formulas.polygon_plastic(B, variant)
        e = max(
            e,
            max(
                abs(mpf(float(y["zpx"])) - out["y"][0]) / out["y"][0],
                abs(mpf(float(y["zpy"])) - out["x"][0]) / out["x"][0],
                abs(mpf(float(y["x_pna"])) - out["x"][1]) / out["x"][2],
                abs(mpf(float(y["y_pna"])) - out["y"][1]) / out["y"][2],
            )
            / EPS[kind],
        )
    if not mpmath.isfinite(e):
        msg = f"float evaluation failed for {name} {p} ({kind})"
        raise SystemExit(msg)
    k = K_MIN_PLASTIC
    while k < 8 * len(v):
        k *= 2
    return "-", out, factor(e, k, name, p, kind)


def route_x(name: str, p: Sequence[Num]) -> list[float] | None:
    """Return the numpy float64 polygon sums of the outline (no local origin): area, ixx, iyy, ixy."""
    ring = X_OUTLINES[name]([float(x) for x in p])
    if ring is None:
        return None
    a = sx = sy = sxx = syy = sxy = 0.0
    for r, sign in ring:
        x = numpy.array([c[0] for c in r], dtype=numpy.float64)
        y = numpy.array([c[1] for c in r], dtype=numpy.float64)
        x1, y1 = numpy.roll(x, -1), numpy.roll(y, -1)
        cr = x * y1 - x1 * y
        aa = cr.sum() / 2
        sg = sign * (1.0 if aa > 0 else -1.0)
        a += sg * aa
        sx += sg * (cr * (x + x1)).sum() / 6
        sy += sg * (cr * (y + y1)).sum() / 6
        sxx += sg * (cr * (y * y + y * y1 + y1 * y1)).sum() / 12
        syy += sg * (cr * (x * x + x * x1 + x1 * x1)).sum() / 12
        sxy += sg * (cr * (x * y1 + 2 * x * y + 2 * x1 * y1 + x1 * y)).sum() / 24
    cx, cy = sx / a, sy / a
    return [a, sxx - a * cy * cy, syy - a * cx * cx, sxy - a * cx * cy]


def _x_rect(p: Sequence[Num]) -> Rings:
    return [(rect_ring(0, 0, p[0], p[1]), 1)]


def _x_box(p: Sequence[Num]) -> Rings:
    b, h, t = p
    return [(rect_ring(0, 0, b, h), 1), (rect_ring(t, t, b - 2 * t, h - 2 * t), -1)]


def _x_poly(p: Sequence[Num]) -> Rings:
    return [(verts_of(p), 1)]


X_OUTLINES = {
    "rectangle": _x_rect,
    "hollow_rectangle": _x_box,
    "i_shape": lambda p: [(outline_i(*p), 1)],
    "i_shape_symmetric": lambda p: [(outline_i(p[0], p[1], p[2], p[1], p[2], p[3]), 1)],
    "polygon": lambda p: None if abs(p[0]) > 1e5 or abs(p[1]) > 1e5 else _x_poly(p),
}
X_ITEMS = set(X_OUTLINES)

# The naive forms: each must miss the tolerance of at least one row of its item (per file type).
NAIVE = {
    "hollow_circle": formulas.naive_hollow_circle,
    "hollow_rectangle": formulas.naive_hollow_rectangle,
    "circular_sector": formulas.naive_circular_sector,
    "circular_segment": formulas.naive_circular_segment,
    "polygon": formulas.naive_polygon,
    "torsion_hollow_circle": formulas.naive_torsion_hollow_circle,
}


# ---------------------------------------------------------------- files

SEC_COLUMNS = ["item", "case", "params", "mask", "error", *FIELDS, "k"]
TOR_COLUMNS = ["item", "case", "params", "mask", "error", "j", "k"]
PLA_COLUMNS = [
    "item",
    "case",
    "params",
    "mask",
    "error",
    "zpx",
    "zpy",
    "x_pna",
    "y_pna",
    "x_scale",
    "y_scale",
    "k",
]


def header(date: str, kind: str, what: str, rows: int, extra: Sequence[str]) -> list[str]:
    """Return generator metadata and validation rules for a fixture file."""
    lines = [
        (
            f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; python "
            f"{platform.python_version()}; mpmath {mpmath.__version__}; numpy {numpy.__version__}; "
            f"date {date}; precision {DPS} digits"
        ),
        f"# file: {kind} {what}; {rows} rows",
    ]
    lines += [f"# {r}" for r in RULES]
    lines += [f"# {e}" for e in extra]
    return lines


def params_text(p: Sequence[Num], kind: str) -> str:
    """Format rounded fixture inputs as comma-separated values."""
    return ",".join(fmt(rnd(v, kind)) for v in p) if p else "-"


def mask_of(name: str, p: Sequence[Num]) -> str:
    """Return the dimensional scale mask for an item and its inputs."""
    m = ITEMS[name]["mask"]
    if m == "V":
        return "L" * len(p) if p else "-"
    if m == "C":
        return "LLLLAW" * (len(p) // 6) if p else "-"
    if m == "S":
        return "L" * len(p) if p else "-"
    if m == "QS":
        return ("Q" + "L" * (len(p) - 1)) if p else "-"
    return m


def row_of(file: str, name: str, p: Sequence[Num], kind: str, stats: Stats) -> Row:
    """Dispatch a fixture row to its section, torsion, or plastic calculation."""
    if file == "sections":
        return section_row(name, p, kind, stats)
    if file == "torsion":
        return torsion_row(name, p, kind, stats)
    return plastic_row(name, p, kind, stats)


def _plain(c: Case, zero_ok: bool = False) -> bool:
    """Return True when c is a list of finite numbers, non-zero unless zero_ok (a good case)."""
    return (
        isinstance(c, list)
        and len(c) > 0
        and all(isinstance(v, (int, float)) and math.isfinite(v) and (zero_ok or v != 0) for v in c)
    )


def _fat(c: Sequence[float]) -> bool:
    """Return True when polygon c is no sliver (a shear of a sliver has no real float32 check)."""
    xs, ys = c[0::2], c[1::2]
    area = abs(sum(xs[i] * ys[i - 1] - xs[i - 1] * ys[i] for i in range(len(xs)))) / 2
    ext = max(max(xs) - min(xs), max(ys) - min(ys))
    return area > 1e-2 * ext * ext


def _leading_run(cases: Sequence[Case], mask: str) -> list[list[float]]:
    """Return the leading good cases (fat ones only, for polygons)."""
    run = []
    for c in cases:
        if not _plain(c, zero_ok=mask == "V"):
            break
        run.append(c)
    return [c for c in run if _fat(c)] if mask == "V" else run


def _between(run: Sequence[Sequence[float]], density: int) -> list[list[float]]:
    """Return density - 1 points on the line between each two neighbours of equal length."""
    return [
        [x + (y - x) * (j / density) for x, y in zip(a, b, strict=False)]
        for a, b in itertools.pairwise(run)
        if len(a) == len(b)
        for j in range(1, density)
    ]


def _shears(run: Sequence[Sequence[float]], density: int) -> list[list[float]]:
    """Return shears of each polygon, in x by y and in y by x (area and orientation stay)."""
    out = []
    for c in run:
        for j in range(1, density):
            s = 0.25 * j / density
            out.append([v + s * c[i + 1] if i % 2 == 0 else v for i, v in enumerate(c)])
            out.append([v + s * c[i - 1] if i % 2 == 1 else v for i, v in enumerate(c)])
    return out


def dense_cases(name: str, cases: Sequence[Case], density: int) -> list[Case]:
    """Return the cases of an item with density - 1 new points between today's points.

    Today's cases stay first and unchanged. New cases lie on the straight line between two
    neighbours of the leading run of good cases (equal length); where the lengths differ
    (polygons), they are shears of a case. The leading run stops at the first size case or bad
    case, so no new case is a size case or an out-of-range input.
    """
    mask = ITEMS[name]["mask"]
    run = _leading_run(cases, mask)
    extra = [] if mask == "C" else _between(run, density)
    if mask == "V":
        extra.extend(_shears(run, density))
    elif mask not in ("C", "QS", "S"):
        # the bad inputs of each new good case, as for today's good cases
        for c in list(extra):
            extra.extend(bad_cases(c, []))
    return list(cases) + extra


def _values(file: str, row: Row) -> list[str]:
    """Return the value columns of a row."""
    _, o, k = row
    if file == "sections":
        if o is None:
            return ["-"] * (len(FIELDS) + 1)
        return [("*" if (f == "theta" and o[f] is None) else fmt(o[f])) for f in FIELDS] + [str(k)]
    if file == "torsion":
        return ["-", "-"] if o is None else [fmt(o), str(k)]
    if o is None:
        return ["-"] * 7
    return [
        fmt(o["y"][0]),
        fmt(o["x"][0]),
        fmt(o["x"][1]),
        fmt(o["y"][1]),
        fmt(o["x"][2]),
        fmt(o["y"][2]),
        str(k),
    ]


def _file_notes(f: str, density: int) -> list[str]:
    """Return the header lines that only one file, or only a dense run, has."""
    ex = []
    if f == "torsion":
        ex.append("torsion check: |y - j| <= k eps j")
    elif f == "plastic":
        ex.append(
            "plastic checks: zpx, zpy: |y - o| <= k eps |o|; x_pna: |y - o| <= k "
            "eps x_scale; y_pna: |y - o| <= k eps y_scale (scale = |o| + extent + "
            "area / width at the axis); k also >= 4 * the error of the float "
            "evaluation of formulas.polygon_plastic (edge integrals, bisection); "
            "the sliver case 07 is thinner in the f64 file than in the f32 file"
        )
    if density != 1:
        ex.append(
            f"density: {density} (every grid has {density} times the points; "
            f"today's points are a subset)"
        )
    return ex


def build(date: str, density: int = 1) -> tuple[dict[str, tuple[str, int]], dict[str, Stats]]:
    """Build fixture text and validation summaries without writing files."""
    out = {}
    summary = {}
    for kind in ("f64", "f32"):
        stats = {"s_rows": 0, "x_rows": 0, "x_max": 0.0, "near": 0, "naive": {}}
        files = {"sections": [], "torsion": [], "plastic": []}
        for name, it in ITEMS.items():
            cases = it["cases"] if density == 1 else dense_cases(name, it["cases"], density)
            for n, case_inputs in enumerate(cases):
                p0 = case_inputs[kind] if isinstance(case_inputs, dict) else case_inputs
                p = [rnd(v, kind) for v in p0]
                case = f"{name}-{n + 1:02d}"
                ptxt = params_text(p, kind)
                mtxt = mask_of(name, p)
                try:
                    row = row_of(it["file"], name, p, kind, stats)
                except NearLimitError:
                    stats["near"] += 1
                    continue
                err = row[0]
                vals = _values(it["file"], row)
                files[it["file"]].append("\t".join([name, case, ptxt, mtxt, err, *vals]))
        suffix = "" if kind == "f64" else "_f32"
        cols = {"sections": SEC_COLUMNS, "torsion": TOR_COLUMNS, "plastic": PLA_COLUMNS}
        what = {
            "sections": "section properties",
            "torsion": "St. Venant torsion constants",
            "plastic": "plastic moduli and neutral axes of polygons",
        }
        for nm in NAIVE:
            if not stats["naive"].get(nm, 0.0) > 1.0:
                msg = f"the naive form of {nm} passes every {kind} row: {stats['naive'].get(nm)}"
                raise SystemExit(msg)
        naive = ", ".join(f"{nm} {stats['naive'][nm]:.3g}" for nm in NAIVE)
        extra = [
            (
                f"route S rows checked: {stats['s_rows']}; route X (numpy float64 polygon sums, "
                f"coarse check {X_TOL}): {stats['x_rows']} rows, largest relative difference "
                f"{stats['x_max']:.3e}; cases left out (within a factor {MARGIN:g} of a range limit "
                f"of the type): {stats['near']}"
            ),
            (
                f"naive forms, largest error in units of the row tolerance (above 1 = refused): "
                f"{naive}"
            ),
        ]
        for f, rows in files.items():
            ex = extra + _file_notes(f, density)
            text = [*header(date, kind, what[f], len(rows), ex), "\t".join(cols[f]), *rows]
            out[f"{f}{suffix}.tsv"] = ("\n".join(text) + "\n", len(rows))
        summary[kind] = stats
    return out, summary


def main() -> None:
    """Write generated fixtures and report their validation summaries."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=1)
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    root = pathlib.Path(__file__).resolve().parent.parent.parent
    fix = root / "tests" / "fixtures"
    if args.density < 1:
        msg = "--density must be an integer of at least 1"
        raise SystemExit(msg)
    if args.density > 1:
        if not args.out:
            msg = "--out is required when --density is above 1"
            raise SystemExit(msg)
        dest = pathlib.Path(args.out).resolve()
        if dest == fix.resolve():
            msg = "--out must not be tests/fixtures/"
            raise SystemExit(msg)
        dest.mkdir(parents=True, exist_ok=True)
        out, summary = build(args.date, args.density)
        for name, (text, rows) in sorted(out.items()):
            (dest / name).write_bytes(text.encode("utf-8"))
            print(f"{name}: {rows} rows")
        print(summary)
        return
    fix.mkdir(parents=True, exist_ok=True)
    out, summary = build(args.date)
    manifest = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = data rows (0 for "
            "a source file). Written by tools/oracle/gen_fixtures.py; checked by "
            "tools/check_fixtures.py."
        )
    ]
    for name, (text, rows) in sorted(out.items()):
        data = text.encode("utf-8")
        (fix / name).write_bytes(data)
        manifest.append(f"{hashlib.sha256(data).hexdigest()}  {rows}  tests/fixtures/{name}")
        print(f"{name}: {rows} rows")
    manifest.extend(
        f"{hashlib.sha256((root / src).read_bytes()).hexdigest()}  0  {src}"
        for src in ("tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py")
    )
    (fix / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    print(summary)


if __name__ == "__main__":
    main()
