"""The closed forms of the section properties, written once for three backends.

Backend MP is mpmath (route O). Backends F64 and F32 are numpy float64 and float32 (the
tolerance factor k of the fixtures, and the naive forms that must fail). The gate does not run
this file.

Frame rule (PLAN.md design point S3): every standard shape is placed so that the lower-left
corner of its bounding box is the origin. `finish` gets the centroid and the bounding box
relative to a local origin (ox, oy) and gives every field of the result type.

The forms here are the stable forms that PLAN.md names (factored differences for thin walls,
sums of positive parts about the centroid, a local origin for polygons, a series for
x - sin x, strips for a circular segment).
"""

import itertools
import math

import mpmath
import numpy as np

mpmath.mp.dps = 60

Num = float | int | mpmath.mpf | np.floating
Pt = tuple[Num, Num]
Box = tuple[Num, Num, Num, Num]
Rect = tuple[Num, Num, Num, Num]
Fields = dict[str, Num | None]


class MPBackend:
    """The mpmath backend (60 digits)."""

    name = "mp"

    def v(self, x: Num) -> Num:
        """Return x as an mpmath number."""
        return mpmath.mpf(x)

    @property
    def pi(self) -> Num:
        """Return pi at the working precision."""
        return +mpmath.pi

    sqrt = staticmethod(mpmath.sqrt)
    sin = staticmethod(mpmath.sin)
    cos = staticmethod(mpmath.cos)
    atan2 = staticmethod(mpmath.atan2)
    hypot = staticmethod(mpmath.hypot)
    tanh = staticmethod(mpmath.tanh)
    exp = staticmethod(mpmath.exp)


class NPBackend:
    """A numpy backend of one float type."""

    def __init__(self, t: type[np.floating], name: str) -> None:
        """Keep the float type t and its name."""
        self.t = t
        self.name = name
        self.pi = t(math.pi)

    def v(self, x: Num) -> Num:
        """Return x as a number of the float type."""
        return self.t(float(x))

    def sqrt(self, x: Num) -> Num:
        """Return the square root of x."""
        return np.sqrt(x)

    def sin(self, x: Num) -> Num:
        """Return the sine of x."""
        return np.sin(x)

    def cos(self, x: Num) -> Num:
        """Return the cosine of x."""
        return np.cos(x)

    def atan2(self, y: Num, x: Num) -> Num:
        """Return the angle of the point (x, y)."""
        return np.arctan2(y, x)

    def hypot(self, x: Num, y: Num) -> Num:
        """Return the length of the vector (x, y)."""
        return np.hypot(x, y)

    def tanh(self, x: Num) -> Num:
        """Return the hyperbolic tangent of x."""
        return np.tanh(x)

    def exp(self, x: Num) -> Num:
        """Return e to the power x."""
        return np.exp(x)


MP = MPBackend()
F64 = NPBackend(np.float64, "f64")
F32 = NPBackend(np.float32, "f32")

Backend = MPBackend | NPBackend

FIELDS = ["area", "cx", "cy", "ixx", "iyy", "ixy", "polar", "i1", "i2", "theta", "rx", "ry", "r1",
          "r2", "c_left", "c_right", "c_bottom", "c_top", "zx_bottom", "zx_top", "zy_left",
          "zy_right", "zpx", "zpy"]


def finish(B: Backend, *fields: Num | Box | None) -> Fields:
    """Return all fields from the centroidal moments.

    The arguments after B are, in order: ox, oy, area, cx, cy, ixx, iyy, ixy, bbox, zpx, zpy.
    cx, cy and bbox are relative to (ox, oy).
    """
    ox, oy, area, cx, cy, ixx, iyy, ixy, bbox, zpx, zpy = fields
    x_min, x_max, y_min, y_max = bbox
    two = B.v(2)
    half_sum = (ixx + iyy) / two
    half_dif = (ixx - iyy) / two
    rad = B.hypot(half_dif, ixy)
    i1 = half_sum + rad
    i2 = half_sum - rad
    if ixy == 0 and ixx == iyy:
        theta = B.v(0)
    else:
        s = -two * ixy
        if s == 0:
            s = B.v(0)
        theta = B.atan2(s, ixx - iyy) / two
    c_left = cx - x_min
    c_right = x_max - cx
    c_bottom = cy - y_min
    c_top = y_max - cy
    r2 = B.sqrt(i2 / area) if i2 > 0 else B.v(0)
    return {
        "area": area, "cx": ox + cx, "cy": oy + cy, "ixx": ixx, "iyy": iyy, "ixy": ixy,
        "polar": ixx + iyy, "i1": i1, "i2": i2, "theta": theta,
        "rx": B.sqrt(ixx / area), "ry": B.sqrt(iyy / area), "r1": B.sqrt(i1 / area), "r2": r2,
        "c_left": c_left, "c_right": c_right, "c_bottom": c_bottom, "c_top": c_top,
        "zx_bottom": ixx / c_bottom, "zx_top": ixx / c_top,
        "zy_left": iyy / c_left, "zy_right": iyy / c_right,
        "zpx": zpx, "zpy": zpy,
    }


# ---------------------------------------------------------------- rectangle unions

def _abs_moment(B: Backend, lo: Num, size: Num, c: Num) -> Num:
    """Return the integral of |s - c| ds from lo to lo + size.

    The size is used as given, so a thin part far from the origin keeps its accuracy.
    """
    two = B.v(2)
    hi = lo + size
    if c <= lo:
        return size * ((lo - c) + size / two)
    if c >= hi:
        return size * ((c - lo) - size / two)
    return ((c - lo) * (c - lo) + (hi - c) * (hi - c)) / two


def _pna_rects(B: Backend, rects: list[Rect], axis: int) -> Num:
    """Return the equal-area line of a union of disjoint axis-parallel rectangles.

    The result is exact and piecewise linear. Axis 1: a horizontal line y = c; axis 0: a
    vertical line x = c.
    """
    total = sum((w * h for (_, _, w, h) in rects), B.v(0))
    half = total / B.v(2)
    if axis == 1:
        spans = [(y0, y0 + h, w) for (_, y0, w, h) in rects]
    else:
        spans = [(x0, x0 + w, h) for (x0, _, w, h) in rects]
    cuts = sorted({s for (lo, hi, _) in spans for s in (lo, hi)})
    acc = B.v(0)
    for a, b in itertools.pairwise(cuts):
        width = sum((wd for (lo, hi, wd) in spans if lo <= a and hi >= b), B.v(0))
        piece = width * (b - a)
        if acc + piece >= half:
            return a + (half - acc) / width
        acc += piece
    return cuts[-1]


def _zp_rects(B: Backend, rects: list[Rect], axis: int) -> Num:
    """Return the plastic modulus of a union of rectangles about the equal-area line."""
    c = _pna_rects(B, rects, axis)
    z = B.v(0)
    for (x0, y0, w, h) in rects:
        if axis == 1:
            z += w * _abs_moment(B, y0, h, c)
        else:
            z += h * _abs_moment(B, x0, w, c)
    return z


def rects_section(B: Backend, rects: list[Rect], *, plastic: bool = True) -> Fields:
    """Return the section of a union of disjoint rectangles (x0, y0, w, h).

    The bounding box is at the origin. The sums are sums of positive parts about the centroid
    (the parallel-axis rule).
    """
    twelve = B.v(12)
    two = B.v(2)
    area = sum((w * h for (_, _, w, h) in rects), B.v(0))
    cx = sum((w * h * (x0 + w / two) for (x0, _, w, h) in rects), B.v(0)) / area
    cy = sum((w * h * (y0 + h / two) for (_, y0, w, h) in rects), B.v(0)) / area
    ixx = iyy = ixy = B.v(0)
    for (x0, y0, w, h) in rects:
        a = w * h
        dx = x0 + w / two - cx
        dy = y0 + h / two - cy
        ixx += w * h * h * h / twelve + a * dy * dy
        iyy += h * w * w * w / twelve + a * dx * dx
        ixy += a * dx * dy
    x_max = max(x0 + w for (x0, _, w, _) in rects)
    y_max = max(y0 + h for (_, y0, _, h) in rects)
    zpx = _zp_rects(B, rects, 1) if plastic else None
    zpy = _zp_rects(B, rects, 0) if plastic else None
    zero = B.v(0)
    return finish(B, zero, zero, area, cx, cy, ixx, iyy, ixy, (zero, x_max, zero, y_max),
                  zpx, zpy)


# ---------------------------------------------------------------- standard shapes

def rectangle(B: Backend, b: Num, h: Num) -> Fields:
    """Return the section of a rectangle b wide and h high."""
    two, four, twelve = B.v(2), B.v(4), B.v(12)
    zero = B.v(0)
    area = b * h
    return finish(B, zero, zero, area, b / two, h / two, b * h * h * h / twelve,
                  h * b * b * b / twelve, zero, (zero, b, zero, h),
                  b * h * h / four, h * b * b / four)


def circle(B: Backend, d: Num) -> Fields:
    """Return the section of a circle of diameter d."""
    zero = B.v(0)
    r = d / B.v(2)
    area = B.pi / B.v(4) * d * d
    i = B.pi / B.v(64) * (d * d) * (d * d)
    zp = d * d * d / B.v(6)
    return finish(B, zero, zero, area, r, r, i, i, zero, (zero, d, zero, d), zp, zp)


def hollow_circle(B: Backend, d: Num, t: Num) -> Fields:
    """Return the section of a circular tube of diameter d and wall t."""
    zero = B.v(0)
    di = d - B.v(2) * t
    area = B.pi * t * (d - t)
    i = B.pi / B.v(16) * t * (d - t) * (d * d + di * di)
    zp = t * (d * d + d * di + di * di) / B.v(3)
    r = d / B.v(2)
    return finish(B, zero, zero, area, r, r, i, i, zero, (zero, d, zero, d), zp, zp)


def hollow_rectangle(B: Backend, b: Num, h: Num, t: Num) -> Fields:
    """Return the section of a rectangular tube b by h with wall t."""
    return rects_section(B, [(B.v(0), B.v(0), b, t), (B.v(0), h - t, b, t),
                             (B.v(0), t, t, h - B.v(2) * t), (b - t, t, t, h - B.v(2) * t)])


def ellipse(B: Backend, w: Num, h: Num) -> Fields:
    """Return the section of an ellipse of width w and height h."""
    zero = B.v(0)
    two, four, three = B.v(2), B.v(4), B.v(3)
    a, b = w / two, h / two
    area = B.pi * a * b
    return finish(B, zero, zero, area, a, b, B.pi * a * b * b * b / four,
                  B.pi * a * a * a * b / four,
                  zero, (zero, w, zero, h), four * a * b * b / three, four * a * a * b / three)


def hollow_ellipse(B: Backend, w: Num, h: Num, wi: Num, hi: Num) -> Fields:
    """Return the section of an elliptical tube (outer w, h; inner wi, hi)."""
    zero = B.v(0)
    two, four, three = B.v(2), B.v(4), B.v(3)
    a, b, ai, bi = w / two, h / two, wi / two, hi / two
    da, db = a - ai, b - bi
    area = B.pi * (a * db + bi * da)
    ixx = B.pi / four * (a * db * (b * b + b * bi + bi * bi) + bi * bi * bi * da)
    iyy = B.pi / four * (b * da * (a * a + a * ai + ai * ai) + ai * ai * ai * db)
    zpx = four / three * (a * db * (b + bi) + bi * bi * da)
    zpy = four / three * (b * da * (a + ai) + ai * ai * db)
    return finish(B, zero, zero, area, a, b, ixx, iyy, zero, (zero, w, zero, h), zpx, zpy)


def triangle(B: Backend, b: Num, h: Num, a: Num) -> Fields:
    """Return the section of a triangle (base b, height h, apex offset a)."""
    zero = B.v(0)
    x0 = a if a < 0 else zero
    x_max = max(a, b) - x0
    area = b * h / B.v(2)
    cx = (b + a) / B.v(3) - x0
    cy = h / B.v(3)
    ixx = b * h * h * h / B.v(36)
    iyy = b * h * (b * b - a * b + a * a) / B.v(36)
    ixy = b * h * h * (B.v(2) * a - b) / B.v(72)
    zpx = b * h * h * (B.v(2) - B.sqrt(B.v(2))) / B.v(6)
    return finish(B, zero, zero, area, cx, cy, ixx, iyy, ixy, (zero, x_max, zero, h), zpx, None)


def trapezoid(B: Backend, b1: Num, b2: Num, h: Num) -> Fields:
    """Return the section of a trapezoid (bottom b1, top b2, height h)."""
    zero = B.v(0)
    two = B.v(2)
    x0 = (b1 - b2) / two if b2 > b1 else zero
    x_max = (b1 if b1 > b2 else (b1 + b2) / two) - x0
    s = b1 + b2
    area = h * s / two
    cx = b1 / two - x0
    cy = h * (b1 + two * b2) / (B.v(3) * s)
    ixx = h * h * h * ((b1 * b1 + B.v(4) * b1 * b2 + b2 * b2) / (B.v(36) * s))
    iyy = h * s * (b1 * b1 + b2 * b2) / B.v(48)
    zpy = h * (b1 * b1 + b1 * b2 + b2 * b2) / B.v(12)
    m = B.sqrt((b1 * b1 + b2 * b2) / two)
    yp = h * s / (two * (m + b1))
    k = (b2 - b1) / h

    def g(y: Num) -> Num:
        return b1 * (y * y / two - yp * y) + k * (y * y * y / B.v(3) - yp * y * y / two)

    zpx = g(h) - two * g(yp)
    return finish(B, zero, zero, area, cx, cy, ixx, iyy, zero, (zero, x_max, zero, h), zpx, zpy)


def regular_polygon_vertices(B: Backend, n: Num, r: Num) -> list[Pt]:
    """Return the n vertices of a regular polygon of circumradius r."""
    n = int(n)
    out = []
    for k in range(n):
        phi = -B.pi / B.v(2) - B.pi / B.v(n) + B.v(2) * B.pi * B.v(k) / B.v(n)
        out.append((r * B.cos(phi), r * B.sin(phi)))
    return out


def regular_polygon(B: Backend, n: Num, r: Num) -> Fields:
    """Return the section of a regular polygon with n sides and circumradius r."""
    zero = B.v(0)
    verts = regular_polygon_vertices(B, n, r)
    xs = [x for x, _ in verts]
    ys = [y for _, y in verts]
    x0, y0 = min(xs), min(ys)
    nn = B.v(int(n))
    s2 = B.sin(B.v(2) * B.pi / nn)
    area = nn * r * r * s2 / B.v(2)
    i = nn * r * r * r * r * s2 * (B.v(2) + B.cos(B.v(2) * B.pi / nn)) / B.v(24)
    return finish(B, zero, zero, area, -x0, -y0, i, i, zero,
                  (zero, max(xs) - x0, zero, max(ys) - y0), None, None)


def _arc_bbox(B: Backend, r: Num, alpha: Num) -> Pt:
    """Return the x range and the top of an arc of radius r, symmetric about +y.

    alpha is the half angle.
    """
    half_pi = B.pi / B.v(2)
    xw = r if alpha >= half_pi else r * B.sin(alpha)
    return xw, r


def x_minus_sin(B: Backend, x: Num) -> Num:
    """Return x - sin x.

    The float form for x < 1 is the series x^3/6 (1 - x^2/20 (1 - x^2/42 (1 - ...))) with the
    factors 1/((2n)(2n + 1)), n = 2 to 9 (the direct form cancels for a small x).
    """
    if B is MP or not x < 1:
        return x - B.sin(x)
    x2 = x * x
    acc = B.v(1)
    for n in range(9, 1, -1):
        acc = B.v(1) - x2 / B.v(2 * n * (2 * n + 1)) * acc
    return x * x2 / B.v(6) * acc


def circular_sector(B: Backend, r: Num, alpha: Num, *, direct: bool = False) -> Fields:
    """Return the section of a circular sector of radius r and half angle alpha.

    direct: 2 alpha - sin(2 alpha) as written (the naive form for the float types).
    """
    zero = B.v(0)
    two, three, eight = B.v(2), B.v(3), B.v(8)
    area = alpha * r * r
    q = two * r * r * r * B.sin(alpha) / three
    yb = q / area
    s2 = B.sin(two * alpha)
    ixx_o = r * r * r * r / eight * (two * alpha + s2)
    iyy = r * r * r * r / eight * ((two * alpha - s2) if direct else x_minus_sin(B, two * alpha))
    ixx = ixx_o - area * yb * yb
    xw, top = _arc_bbox(B, r, alpha)
    c = r * B.cos(alpha)
    y_min = c if c < 0 else zero
    sh = B.sin(alpha / two)
    zpy = two * (two * r * r * r * sh * sh / three)
    return finish(B, zero, zero, area, xw, yb - y_min, ixx, iyy, zero,
                  (zero, two * xw, zero, top - y_min), None, zpy)


def _gauss_legendre(n: int) -> list[tuple[Num, Num]]:
    """Return the positive nodes of the Gauss-Legendre rule with n points and their weights.

    n is even. The nodes are the roots of the Legendre polynomial in mpmath (start values from
    numpy).
    """
    start, _ = np.polynomial.legendre.leggauss(n)
    out = []
    for x0 in sorted(start)[n // 2:]:
        x = mpmath.findroot(lambda t: mpmath.legendre(n, t), mpmath.mpf(float(x0)))
        d = n * (x * mpmath.legendre(n, x) - mpmath.legendre(n - 1, x)) / (x * x - 1)
        out.append((x, 2 / ((1 - x * x) * d * d)))
    return out


GL16 = _gauss_legendre(16)


def _segment_closed(B: Backend, r: Num, alpha: Num) -> tuple[Num, Num, Num, Num]:
    """Return the closed forms of a segment about its centre.

    The result is (area, centroid above the chord, ixx, iyy). They cancel for a half angle
    below pi/2 (the naive form for the float types).
    """
    two, three, six, eight = B.v(2), B.v(3), B.v(6), B.v(8)
    sa, ca = B.sin(alpha), B.cos(alpha)
    s2 = B.sin(two * alpha)
    r2 = r * r
    r4 = r2 * r2
    area = r2 / two * (two * alpha - s2)
    q = two * r2 * r * sa * sa * sa / three
    yb = q / area
    ixx_o = r4 / eight * (two * alpha + s2) - r4 * sa * ca * ca * ca / two
    iyy = r4 / eight * (two * alpha - s2) - r4 * ca * sa * sa * sa / six
    return area, yb - r * ca, ixx_o - area * yb * yb, iyy


def _segment_strips(B: Backend, r: Num, alpha: Num) -> tuple[Num, Num, Num, Num]:
    """Return a segment with a half angle of at most pi/2 as vertical strips.

    The strips are at x = R sin t, t from -alpha to alpha. The strip height above the chord is
    R (cos t - cos alpha) = 2 R sin((alpha + t)/2) sin((alpha - t)/2): a product, no
    cancellation. The integrals of h, h^2/2, h^3/3 and x^2 h over dx = R cos t dt by the
    Gauss-Legendre rule with 16 points (the integrands are trigonometric polynomials of a
    degree of at most 4). Returns (area, centroid above the chord, ixx, iyy); ixx = (second
    moment about the chord) - area c^2 loses 1 to 2 bits only.
    """
    two, three, half = B.v(2), B.v(3), B.v(1) / B.v(2)
    a = m = i = j = B.v(0)
    for (x, w) in GL16:
        u = alpha * B.v(x)
        cu, su = B.cos(u), B.sin(u)
        h = two * B.sin((alpha + u) * half) * B.sin((alpha - u) * half)
        f = B.v(w) * alpha * cu
        a += two * f * h
        m += f * h * h
        i += two * f * h * h * h / three
        j += two * f * su * su * h
    r2 = r * r
    area = r2 * a
    cb = r * (m / a)
    return area, cb, r2 * r2 * i - area * cb * cb, r2 * r2 * j


def _segment(B: Backend, r: Num, alpha: Num, parts: tuple[Num, Num, Num, Num]) -> Fields:
    """Return the section of a segment from its closed or strip parts."""
    zero = B.v(0)
    two, three, four = B.v(2), B.v(3), B.v(4)
    area, cb, ixx, iyy = parts
    xw, _ = _arc_bbox(B, r, alpha)
    sh = B.sin(alpha / two)
    sh2 = sh * sh
    # The first moment of each half about the axis of symmetry, R^3 (1 - cos a)^2 (2 + cos a)/6,
    # with 1 - cos a = 2 sin^2(a/2).
    zpy = four * r * r * r * sh2 * sh2 * (two + B.cos(alpha)) / three
    return finish(B, zero, zero, area, xw, cb, ixx, iyy, zero,
                  (zero, two * xw, zero, two * r * sh2), None, zpy)


def circular_segment(B: Backend, r: Num, alpha: Num) -> Fields:
    """Return the section of a circular segment of radius r and half angle alpha.

    mpmath: the closed forms. Float types: strips for a half angle of at most pi/2, the closed
    forms above it (there they are sums of positive parts).
    """
    if B is MP or alpha > B.pi / B.v(2):
        return _segment(B, r, alpha, _segment_closed(B, r, alpha))
    return _segment(B, r, alpha, _segment_strips(B, r, alpha))


def semicircle(B: Backend, d: Num) -> Fields:
    """Return the section of a semicircle of diameter d."""
    zero = B.v(0)
    r = d / B.v(2)
    r4 = r * r * r * r
    area = B.pi * r * r / B.v(2)
    yb = B.v(4) * r / (B.v(3) * B.pi)
    ixx = (B.pi / B.v(8) - B.v(8) / (B.v(9) * B.pi)) * r4
    iyy = B.pi * r4 / B.v(8)
    zpy = B.v(2) * r * r * r / B.v(3)
    return finish(B, zero, zero, area, r, yb, ixx, iyy, zero, (zero, d, zero, r), None, zpy)


def i_shape_rects(B: Backend, *dims: Num) -> list[Rect]:
    """Return the rectangles of an I shape.

    The dimensions after B are d, bt, tt, bb, tb, tw (depth, top flange width and thickness,
    bottom flange width and thickness, web thickness).
    """
    d, bt, tt, bb, tb, tw = dims
    two = B.v(2)
    w = max(bb, bt)
    xc = w / two
    return [(xc - bb / two, B.v(0), bb, tb), (xc - tw / two, tb, tw, d - tb - tt),
            (xc - bt / two, d - tt, bt, tt)]


def i_shape(B: Backend, *dims: Num) -> Fields:
    """Return the section of an I shape (the dimensions of i_shape_rects)."""
    return rects_section(B, i_shape_rects(B, *dims))


def i_shape_symmetric(B: Backend, d: Num, bf: Num, tf: Num, tw: Num) -> Fields:
    """Return the section of an I shape with equal flanges."""
    return i_shape(B, d, bf, tf, bf, tf, tw)


def channel_rects(B: Backend, d: Num, bf: Num, tf: Num, tw: Num) -> list[Rect]:
    """Return the rectangles of a channel."""
    z = B.v(0)
    return [(z, z, bf, tf), (z, d - tf, bf, tf), (z, tf, tw, d - B.v(2) * tf)]


def channel(B: Backend, d: Num, bf: Num, tf: Num, tw: Num) -> Fields:
    """Return the section of a channel."""
    return rects_section(B, channel_rects(B, d, bf, tf, tw))


def tee_rects(B: Backend, d: Num, bf: Num, tf: Num, tw: Num) -> list[Rect]:
    """Return the rectangles of a tee."""
    z = B.v(0)
    return [(z, d - tf, bf, tf), (bf / B.v(2) - tw / B.v(2), z, tw, d - tf)]


def tee(B: Backend, d: Num, bf: Num, tf: Num, tw: Num) -> Fields:
    """Return the section of a tee."""
    return rects_section(B, tee_rects(B, d, bf, tf, tw))


def angle_rects(B: Backend, bx: Num, by: Num, t: Num) -> list[Rect]:
    """Return the rectangles of an angle."""
    z = B.v(0)
    return [(z, z, bx, t), (z, t, t, by - t)]


def angle(B: Backend, bx: Num, by: Num, t: Num) -> Fields:
    """Return the section of an angle."""
    return rects_section(B, angle_rects(B, bx, by, t))


def angle_equal(B: Backend, b: Num, t: Num) -> Fields:
    """Return the section of an angle with equal legs."""
    return angle(B, b, b, t)


def z_shape_rects(B: Backend, d: Num, bf: Num, tf: Num, tw: Num) -> list[Rect]:
    """Return the rectangles of a Z shape."""
    z = B.v(0)
    return [(z, z, bf, tf), (bf - tw, tf, tw, d - B.v(2) * tf), (bf - tw, d - tf, bf, tf)]


def z_shape(B: Backend, d: Num, bf: Num, tf: Num, tw: Num) -> Fields:
    """Return the section of a Z shape."""
    return rects_section(B, z_shape_rects(B, d, bf, tf, tw))


# ---------------------------------------------------------------- polygons (Green's theorem)

def polygon_sums(B: Backend, verts: list[Pt]) -> tuple:
    """Return Green's theorem sums about the first vertex (local origin).

    The result is the signed area and the moments (Sx = integral of x, Sy = integral of y,
    Sxx = of y^2, Syy = of x^2, Sxy = of x y) relative to that vertex.
    """
    ox, oy = verts[0]
    pts = [(x - ox, y - oy) for (x, y) in verts]
    a = sx = sy = sxx = syy = sxy = B.v(0)
    n = len(pts)
    for i in range(n):
        x0, y0 = pts[i]
        x1, y1 = pts[(i + 1) % n]
        cr = x0 * y1 - x1 * y0
        a += cr
        sx += cr * (x0 + x1)
        sy += cr * (y0 + y1)
        sxx += cr * (y0 * y0 + y0 * y1 + y1 * y1)
        syy += cr * (x0 * x0 + x0 * x1 + x1 * x1)
        sxy += cr * (x0 * y1 + B.v(2) * x0 * y0 + B.v(2) * x1 * y1 + x1 * y0)
    return (ox, oy, a / B.v(2), sx / B.v(6), sy / B.v(6), sxx / B.v(12), syy / B.v(12),
            sxy / B.v(24), pts)


def polygon(B: Backend, verts: list[Pt]) -> Fields:
    """Return the section of a simple polygon."""
    ox, oy, a, sx, sy, sxx, syy, sxy, pts = polygon_sums(B, verts)
    if a < 0:
        a, sx, sy, sxx, syy, sxy = -a, -sx, -sy, -sxx, -syy, -sxy
    cx, cy = sx / a, sy / a
    ixx = sxx - a * cy * cy
    iyy = syy - a * cx * cx
    ixy = sxy - a * cx * cy
    xs = [x for x, _ in pts]
    ys = [y for _, y in pts]
    return finish(B, ox, oy, a, cx, cy, ixx, iyy, ixy, (min(xs), max(xs), min(ys), max(ys)),
                  None, None)


# ---------------------------------------------------------------- composite of rectangles

def rotate_moments(B: Backend, ixx: Num, iyy: Num, ixy: Num, angle: Num) -> tuple[Num, Num, Num]:
    """Return the moments about axes turned by `angle` (counterclockwise)."""
    two = B.v(2)
    c2, s2 = B.cos(two * angle), B.sin(two * angle)
    m, d = (ixx + iyy) / two, (ixx - iyy) / two
    return m + d * c2 - ixy * s2, m - d * c2 + ixy * s2, d * s2 + ixy * c2


def composite(B: Backend, parts: list[tuple[Num, ...]]) -> Fields:
    """Return the section of a composite of rectangles.

    parts: (b, h, dx, dy, angle, weight); each part is a rectangle (bounding box at its own
    origin), turned by `angle` about its own origin, then moved by (dx, dy). One pass about the
    centroid of the first part (local origin), as an accumulator must do it.
    """
    ox = oy = None
    s0 = s1x = s1y = sxx = syy = sxy = B.v(0)
    box = None
    for (b, h, dx, dy, ang, w) in parts:
        sec = rectangle(B, b, h)
        c, s = B.cos(ang), B.sin(ang)
        gx = dx + c * sec["cx"] - s * sec["cy"]
        gy = dy + s * sec["cx"] + c * sec["cy"]
        if ox is None:
            ox, oy = gx, gy
        # A part turned by +angle has, in the fixed frame, the moments about axes turned by -angle.
        ixx, iyy, ixy = rotate_moments(B, sec["ixx"], sec["iyy"], sec["ixy"], -ang)
        a = w * sec["area"]
        px, py = gx - ox, gy - oy
        s0 += a
        s1x += a * px
        s1y += a * py
        sxx += w * ixx + a * py * py
        syy += w * iyy + a * px * px
        sxy += w * ixy + a * px * py
        if w > 0:
            for (u0, v0) in ((0, 0), (b, 0), (b, h), (0, h)):
                u = B.v(u0) if u0 == 0 else u0
                v = B.v(v0) if v0 == 0 else v0
                x = dx + c * u - s * v - ox
                y = dy + s * u + c * v - oy
                if box is None:
                    box = [x, x, y, y]
                box = [min(box[0], x), max(box[1], x), min(box[2], y), max(box[3], y)]
    cx, cy = s1x / s0, s1y / s0
    ixx = sxx - s0 * cy * cy
    iyy = syy - s0 * cx * cx
    ixy = sxy - s0 * cx * cy
    return finish(B, ox, oy, s0, cx, cy, ixx, iyy, ixy, tuple(box), None, None)


# ---------------------------------------------------------------- torsion constants

def torsion_circle(B: Backend, d: Num) -> Num:
    """Return the torsion constant of a circle."""
    return B.pi / B.v(32) * (d * d) * (d * d)


def torsion_hollow_circle(B: Backend, d: Num, t: Num) -> Num:
    """Return the torsion constant of a circular tube."""
    di = d - B.v(2) * t
    return B.pi / B.v(8) * t * (d - t) * (d * d + di * di)


def torsion_ellipse(B: Backend, w: Num, h: Num) -> Num:
    """Return the torsion constant of an ellipse."""
    a, b = w / B.v(2), h / B.v(2)
    t = a * b
    return B.pi * t * (t * t / (a * a + b * b))


def torsion_equilateral_triangle(B: Backend, s: Num) -> Num:
    """Return the torsion constant of an equilateral triangle of side s."""
    return B.sqrt(B.v(3)) * (s * s) * (s * s) / B.v(80)


def lambda5(B: Backend) -> Num:
    """Return (31/32) zeta(5) in the number type of B."""
    if B is MP:
        return mpmath.mpf(31) / 32 * mpmath.zeta(5)
    return B.v(mpmath.mpf(31) / 32 * mpmath.zeta(5))


def torsion_rectangle(B: Backend, w: Num, h: Num) -> Num:
    """Return the torsion constant of a rectangle.

    J = L S^3 [1/3 - (64 / pi^5) (S / L) (lambda5 - sum over odd n of (1 - tanh x_n) / n^5)],
    x_n = n pi L / (2 S), L the long side, S the short side; 1 - tanh x = 2 / (exp(2 x) + 1).
    Terms are added until a term is below 2^-60 times the sum (at least one term).
    """
    big, small = (w, h) if w >= h else (h, w)
    tail = B.v(0)
    n = 1
    lim = mpmath.mpf(2) ** -200 if B is MP else 2.0 ** -60
    while True:
        x = B.v(n) * B.pi * big / (B.v(2) * small)
        term = B.v(2) / (B.exp(B.v(2) * x) + B.v(1)) / B.v(n ** 5)
        tail += term
        if term <= lim * lambda5(B) or n > 4001:
            break
        n += 2
    bracket = B.v(1) / B.v(3) - B.v(64) / (B.pi ** 5) * (small / big) * (lambda5(B) - tail)
    return big * small * small * small * bracket


def torsion_thin_wall_closed(B: Backend, area: Num, segs: list[Pt]) -> Num:
    """Return the torsion constant of a closed thin wall (segments of length and thickness)."""
    s = sum((length / t for (length, t) in segs), B.v(0))
    return B.v(4) * area * area / s


def torsion_thin_wall_open_approx(B: Backend, segs: list[Pt]) -> Num:
    """Return the torsion constant of an open thin wall (sum of L t^3 / 3)."""
    return sum((length * t * t * t for (length, t) in segs), B.v(0)) / B.v(3)


# ---------------------------------------------------------------- polygon plastic (edge integrals)

def _below(B: Backend, q: list[Pt], c: Num) -> Pt:
    """Return (area, first moment about the line y = c) of the part of q with y <= c.

    q is a polygon (counterclockwise). The integrals are the boundary integrals of x dy and of
    x (c - y) dy over the parts of the edges with y <= c (the cut along y = c adds nothing:
    dy = 0 there).
    """
    two, six = B.v(2), B.v(6)
    a = m = B.v(0)
    n = len(q)
    for i in range(n):
        xa, ya = q[i]
        xb, yb = q[(i + 1) % n]
        if (ya > c and yb > c) or ya == yb:
            continue
        if ya > c:
            xa = xb + (xa - xb) * ((c - yb) / (ya - yb))
            ya = c
        elif yb > c:
            xb = xa + (xb - xa) * ((c - ya) / (yb - ya))
            yb = c
        dy = yb - ya
        ua, ub = c - ya, c - yb
        a += (xa + xb) * dy / two
        m += dy * (two * xa * ua + xa * ub + xb * ua + two * xb * ub) / six
    return a, m


def _equal_area_line(B: Backend, q: list[Pt], half: Num) -> Pt:
    """Return the line y = c with half of the area below it, and the plastic modulus about it.

    The line is found by bisection to the last bits; the result is the upper end of the last
    bracket.
    """
    ys = [y for _, y in q]
    lo, hi = min(ys), max(ys)
    two = B.v(2)
    while True:
        mid = (lo + hi) / two
        if not (lo < mid < hi):
            break
        if _below(B, q, mid)[0] < half:
            lo = mid
        else:
            hi = mid
    mirror = [(x, -y) for (x, y) in reversed(q)]
    return hi, _below(B, q, hi)[1] + _below(B, mirror, -hi)[1]


def polygon_plastic(B: Backend, verts: list[Pt]) -> Fields:
    """Return the equal-area lines and the plastic moduli of a simple polygon.

    They are about the first vertex as the local origin. This is the float reference of the row
    algorithm (tolerance factor k), and in mpmath route S of the plastic file.
    """
    ox, oy = verts[0]
    pts = [(x - ox, y - oy) for (x, y) in verts]
    n = len(pts)
    a2 = B.v(0)
    for i in range(n):
        x0, y0 = pts[i]
        x1, y1 = pts[(i + 1) % n]
        a2 += x0 * y1 - x1 * y0
    if a2 < 0:
        pts.reverse()
        a2 = -a2
    half = a2 / B.v(4)
    y_c, zpx = _equal_area_line(B, pts, half)
    x_c, zpy = _equal_area_line(B, [(y, x) for (x, y) in reversed(pts)], half)
    return {"zpx": zpx, "zpy": zpy, "x_pna": ox + x_c, "y_pna": oy + y_c}


# ---------------------------------------------------------------- naive forms (must fail)

def naive_hollow_circle(B: Backend, d: Num, t: Num) -> Fields:
    """Return the outer circle minus the inner circle: differences of powers.

    The fixtures must refuse it.
    """
    zero = B.v(0)
    di = d - B.v(2) * t
    area = B.pi / B.v(4) * (d * d - di * di)
    i = B.pi / B.v(64) * (d * d * d * d - di * di * di * di)
    zp = (d * d * d - di * di * di) / B.v(6)
    r = d / B.v(2)
    return finish(B, zero, zero, area, r, r, i, i, zero, (zero, d, zero, d), zp, zp)


def naive_hollow_rectangle(B: Backend, b: Num, h: Num, t: Num) -> Fields:
    """Return the outer rectangle minus the inner rectangle. The fixtures must refuse it."""
    zero = B.v(0)
    two, four, twelve = B.v(2), B.v(4), B.v(12)
    bi, hi = b - two * t, h - two * t
    area = b * h - bi * hi
    ixx = (b * h * h * h - bi * hi * hi * hi) / twelve
    iyy = (h * b * b * b - hi * bi * bi * bi) / twelve
    zpx = (b * h * h - bi * hi * hi) / four
    zpy = (h * b * b - hi * bi * bi) / four
    return finish(B, zero, zero, area, b / two, h / two, ixx, iyy, zero, (zero, b, zero, h),
                  zpx, zpy)


def naive_polygon(B: Backend, verts: list[Pt]) -> Fields:
    """Return the Green sums about the origin of the frame (no local origin).

    The fixtures must refuse it for a polygon far from the origin.
    """
    zero = B.v(0)
    a = sx = sy = sxx = syy = sxy = zero
    n = len(verts)
    for i in range(n):
        x0, y0 = verts[i]
        x1, y1 = verts[(i + 1) % n]
        cr = x0 * y1 - x1 * y0
        a += cr
        sx += cr * (x0 + x1)
        sy += cr * (y0 + y1)
        sxx += cr * (y0 * y0 + y0 * y1 + y1 * y1)
        syy += cr * (x0 * x0 + x0 * x1 + x1 * x1)
        sxy += cr * (x0 * y1 + B.v(2) * x0 * y0 + B.v(2) * x1 * y1 + x1 * y0)
    a, sx, sy = a / B.v(2), sx / B.v(6), sy / B.v(6)
    sxx, syy, sxy = sxx / B.v(12), syy / B.v(12), sxy / B.v(24)
    if a < 0:
        a, sx, sy, sxx, syy, sxy = -a, -sx, -sy, -sxx, -syy, -sxy
    cx, cy = sx / a, sy / a
    xs = [x for x, _ in verts]
    ys = [y for _, y in verts]
    return finish(B, zero, zero, a, cx, cy, sxx - a * cy * cy, syy - a * cx * cx,
                  sxy - a * cx * cy, (min(xs), max(xs), min(ys), max(ys)), None, None)


def naive_circular_sector(B: Backend, r: Num, alpha: Num) -> Fields:
    """Return 2 alpha - sin(2 alpha) as written. The fixtures must refuse it."""
    return circular_sector(B, r, alpha, direct=True)


def naive_circular_segment(B: Backend, r: Num, alpha: Num) -> Fields:
    """Return the closed forms of a segment at every half angle. The fixtures must refuse them."""
    return _segment(B, r, alpha, _segment_closed(B, r, alpha))


def naive_torsion_hollow_circle(B: Backend, d: Num, t: Num) -> Num:
    """Return pi (d^4 - di^4) / 32. The fixtures must refuse it."""
    di = d - B.v(2) * t
    return B.pi / B.v(32) * (d * d * d * d - di * di * di * di)
