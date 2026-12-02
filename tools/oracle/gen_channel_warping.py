"""Generate thin-wall oracle rows; no crate code is used (mpmath, numpy only)."""

import argparse
import datetime
import platform
from pathlib import Path

import mpmath as mp
import numpy as np


def closed(d, bf, tf, tw):
    """Route O; also evaluated in each numpy type to choose k."""
    b, h = bf - tw / 2, d - tf
    den = 6 * b * tf + h * tw
    return (tw / 2 - 3 * b * b * tf / den,
            tf * b * b * b * h * h * (3 * b * tf + 2 * h * tw) / (12 * den),
            d - tf / 2)


def sectorial(edges):
    """Route S: integrate omega = integral(x dy - y dx) on oriented edges.

    Remove its weighted projection on 1, y, -x. The two linear coefficients
    are the pole coordinates; residual omega is normal to 1, x and y.
    Each edge carries its starting sectorial coordinate, allowing branches.
    """
    def integrate(fn):
        total = mp.mpf(0)
        for (x0, y0), (x1, y1), t, start in edges:
            dx, dy = x1 - x0, y1 - y0
            cross = mp.quad(lambda u: (x0 + u*dx)*dy - (y0 + u*dy)*dx, [0, 1])
            total += t * mp.sqrt(dx*dx + dy*dy) * mp.quad(
                lambda u: fn(x0 + u*dx, y0 + u*dy, start + u*cross), [0, 1])
        return total

    basis = [lambda x, y: mp.mpf(1), lambda x, y: y, lambda x, y: -x]
    gram = mp.matrix([[integrate(lambda x, y, w: f(x, y)*g(x, y))
                       for g in basis] for f in basis])
    rhs = mp.matrix([integrate(lambda x, y, w: w*f(x, y)) for f in basis])
    c, xs, ys = mp.lu_solve(gram, rhs)
    cw = integrate(lambda x, y, w: (w - c - xs*y + ys*x)**2)
    for f in basis:
        assert abs(integrate(lambda x, y, w: (w - c - xs*y + ys*x)*f(x, y))) < mp.mpf("1e-40")
    return xs, ys, cw


def independent(d, bf, tf, tw):
    """Midline geometry only: channel path, then three tee branches."""
    points = [(bf, d-tf/2), (tw/2, d-tf/2), (tw/2, tf/2), (bf, tf/2)]
    edges, start = [], mp.mpf(0)
    for a, b, t in zip(points, points[1:], [tf, tw, tf], strict=False):
        edges.append((a, b, t, start))
        start += mp.quad(lambda u: (a[0]+u*(b[0]-a[0]))*(b[1]-a[1])
                         - (a[1]+u*(b[1]-a[1]))*(b[0]-a[0]), [0, 1])
    xs, ys, cw = sectorial(edges)
    assert abs(ys - d/2) < mp.mpf("1e-40")
    junction = (bf/2, d-tf/2)
    tx, ty, tcw = sectorial([(junction, tip, t, mp.mpf(0)) for tip, t in
                            [((mp.mpf(0), d-tf/2), tf), ((bf, d-tf/2), tf),
                             ((bf/2, mp.mpf(0)), tw)]])
    assert abs(tx - bf/2) < mp.mpf("1e-40") and abs(tcw) < mp.mpf("1e-40")
    return xs, cw, ty


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=datetime.date.fromisoformat)
    args = parser.parse_args()
    mp.mp.dps = 60
    cases = [
        ("thin", (10, 4, .01, .01)), ("stocky", (10, 4, 1, .5)),
        ("wide", (4, 20, .1, .2)), ("narrow", (20, 1, .05, .05)),
        ("unequal_walls", (10, 4, .01, .3)), ("thick_flange", (10, 4, .8, .01)),
        ("small", (.01, .004, .0001, .0002)), ("large", (1000, 400, 2, 3)),
        ("fractional", (3.7, 2.1, .13, .17)), ("near_half_depth", (2, 3, .99, .2)),
        ("near_full_web", (5, 1, .1, .99)), ("very_thin", (10, 4, .00001, .00002)),
        ("deep", (100, 2, .1, .05)), ("flat", (1, 10, .02, .01)),
        ("binary", (8, 4, .125, .25)),
    ]
    lines = [f"# generator: tools/oracle/gen_channel_warping.py v1; Python {platform.python_version()}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; date {args.date}; precision 60 digits",
             "# O: closed forms; S: sectorial midline quadrature, normal to 1,x,y; agreement < 1e-40",
             "# k: power of two >= 32 and >= 4 times numpy error/(eps*scale)",
             "# bounds: k eps scale; scale = bf+abs(x_sc), abs(Cw), d for x_sc, Cw, y_sc",
             "# type case d bf tf tw x_sc Cw y_sc k"]
    for dtype in (np.float64, np.float32):
        for name, dims in cases:
            rounded = [dtype(x) for x in dims]
            p = [mp.mpf(float(x)) for x in rounded]
            oracle = closed(*p)
            check = independent(*p)
            assert all(abs(a-b) < mp.mpf("1e-40") for a, b in zip(oracle, check, strict=True)), name
            scales = [p[1]+abs(oracle[0]), abs(oracle[1]), p[0]]
            errors = [abs(mp.mpf(float(a))-b)/(mp.mpf(float(np.finfo(dtype).eps))*s)
                      for a, b, s in zip(closed(*rounded), oracle, scales, strict=True)]
            k = 32
            while k < 4*max(errors):
                k *= 2
            fields = [dtype.__name__.replace("float", "f"), name]
            fields += [mp.nstr(x, 50) for x in (*p, *oracle)] + [str(k)]
            lines.append("\t".join(fields))
    Path("tests/data").mkdir(exist_ok=True)
    Path("tests/data/channel_warping.tsv").write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
