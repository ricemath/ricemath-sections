"""Write tests/data/uncertain_reference.tsv: partial derivatives at 50 digits (mpmath).

The functions are written new from the formulas of spec/ (torsion constants, parallel axis
shift, rotation of a second moment tensor). They do not call the crate and were written
without reading its derivatives: each derivative is the mpmath numerical derivative of the
exact function at 50 digits (Richardson-free central steps of mpmath's `diff`).

Run from the repository root:  python3 tools/oracle/uncertain_reference.py
Columns: function, output, inputs (comma separated), partial derivatives (comma separated).
"""

from pathlib import Path
from typing import Any

import mpmath
from mpmath import mp, mpf

Num = Any
ROOT = Path(__file__).resolve().parents[2]


def circle(d: Num) -> Num:
    """J of a solid circle."""
    return mp.pi * d**4 / 32


def hollow(d: Num, t: Num) -> Num:
    """J of a thin or thick circular tube: pi/32 (d^4 - di^4)."""
    return mp.pi / 32 * (d**4 - (d - 2 * t) ** 4)


def ellipse(w: Num, h: Num) -> Num:
    """J of a solid ellipse with semi-axes a = w/2, b = h/2."""
    a, b = w / 2, h / 2
    return mp.pi * a**3 * b**3 / (a * a + b * b)


def triangle(s: Num) -> Num:
    """J of an equilateral triangle of side s."""
    return mp.sqrt(3) * s**4 / 80


def rectangle(w: Num, h: Num) -> Num:
    """J of a solid rectangle: the classical series (b long side, a short side)."""
    big, small = (w, h) if w >= h else (h, w)
    series = mp.nsum(
        lambda k: mp.tanh((2 * k + 1) * mp.pi * big / (2 * small)) / (2 * k + 1) ** 5,
        [0, mp.inf],
    )
    # direct sum with exact lambda5 minus the exponentially small tail, for 50 digits
    lam5 = mpf(31) / 32 * mp.zeta(5)
    tail = mp.nsum(
        lambda k: 2 / (mp.exp((2 * k + 1) * mp.pi * big / small) + 1) / (2 * k + 1) ** 5,
        [0, mp.inf],
    )
    assert abs(series - (lam5 - tail)) < mpf(10) ** -40
    return big * small**3 / 3 - 64 / mp.pi**5 * small**4 * (lam5 - tail)


def shift(*v: Num) -> Num:
    """Parallel axis theorem: the three outputs."""
    ixx, iyy, ixy, a, dx, dy = v
    return (ixx + a * dy * dy, iyy + a * dx * dx, ixy + a * dx * dy)


def rotate(ixx: Num, iyy: Num, ixy: Num, th: Num) -> Num:
    """Rotation of the tensor by th: the three outputs."""
    c, s = mp.cos(2 * th), mp.sin(2 * th)
    mean, half = (ixx + iyy) / 2, (ixx - iyy) / 2
    return (mean + half * c - ixy * s, mean - half * c + ixy * s, half * s + ixy * c)


SINGLE = [
    ("torsion_circle", circle, [[10.0], [0.37], [123.5]]),
    ("torsion_hollow_circle", hollow, [[10.0, 1.0], [3.3, 0.4], [50.0, 2.5]]),
    ("torsion_ellipse", ellipse, [[6.0, 4.0], [1.5, 9.25], [20.0, 20.0]]),
    ("torsion_equilateral_triangle", triangle, [[4.0], [0.9], [37.5]]),
    ("torsion_rectangle", rectangle, [[6.0, 4.0], [3.0, 8.5], [5.0, 1.2], [2.0, 2.5]]),
]
MULTI = [
    ("shift", shift, [[5.0, 2.0, 0.5, 3.0, 1.0, 2.0], [1.2, 3.4, -0.7, 0.9, -1.5, 0.4]]),
    ("rotate", rotate, [[5.0, 2.0, 0.5, 0.3], [1.2, 3.4, -0.7, 1.9], [4.0, 1.0, 0.0, 0.0]]),
]


def row(name: str, out: str, point: Num, grad: Num) -> str:
    """Format one row."""
    ins = ",".join(str(mpmath.nstr(mpf(x), 17)) for x in point)
    gs = ",".join(str(mpmath.nstr(g, 40)) for g in grad)
    return f"{name}\t{out}\t{ins}\t{gs}"


def gradient(f: Num, point: Num, k: int | None = None) -> list[Num]:
    """Partial derivatives of f (output k of a tuple function) at point."""
    pt = [mpf(x) for x in point]

    def g(*a: Num) -> Num:
        r = f(*a)
        return r if k is None else r[k]

    n = len(pt)
    return [mp.diff(g, tuple(pt), tuple(1 if j == i else 0 for j in range(n))) for i in range(n)]


def main() -> None:
    """Write the table."""
    head = "# function\toutput\tinputs\tgradient (mpmath, 50 digits; made by"
    lines = [head + " tools/oracle/uncertain_reference.py)"]
    for name, f, points in SINGLE:
        lines.extend(row(name, "j", p, gradient(f, p)) for p in points)
    for name, f, points in MULTI:
        for p in points:
            for k, out in enumerate(["ixx", "iyy", "ixy"]):
                lines.append(row(name, out, p, gradient(f, p, k)))
    (ROOT / "tests" / "data" / "uncertain_reference.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    with mp.workdps(50):
        main()
