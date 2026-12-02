"""Generate rounded tube references with independent Green boundary integrals."""

import argparse
import importlib
import math
import platform
from collections.abc import Iterator
from pathlib import Path
from typing import Any, TypeAlias

mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
# Scalars may be mpmath or numpy values; mpmath has no type stubs.
Scalar: TypeAlias = Any


def forms(p: list[Scalar], pi: Scalar) -> list[Scalar]:
    """Route O: positive straight walls and quarter annuli."""
    b, h, t, ro = p
    n = type(b)
    ri = ro - t
    dx, dy = b / n(2) - ro, h / n(2) - ro
    a = pi * t * (ro + ri) / n(4)
    s1 = t * (ro * ro + ro * ri + ri * ri) / n(3)
    s2 = pi * t * (ro + ri) * (ro * ro + ri * ri) / n(16)

    def axis(dim: Scalar, d: Scalar, other: Scalar) -> tuple[Scalar, Scalar]:
        wall = n(4) * other * t
        offset = (dim - t) / n(2)
        inertia = (
            wall * (offset * offset + t * t / n(12))
            + n(4) / n(3) * t * d * d * d
            + n(4) * (a * d * d + n(2) * d * s1 + s2)
        )
        plastic = wall * offset + n(2) * t * d * d + n(4) * (a * d + s1)
        return inertia, plastic

    ix, zx = axis(h, dy, dx)
    iy, zy = axis(b, dx, dy)
    return [n(4) * t * (dx + dy) + n(4) * a, ix, iy, zx, zy]


def boundary(p: list[Scalar]) -> list[Scalar]:
    """Route S: integrate each quadrant outline, with no annulus formulas.

    Green primitives for area, y^2, x^2, |y| and |x| are integrated
    counterclockwise. Symmetry supplies the other three quadrants and the
    absolute first moments of both halves. Horizontal and axis edges have
    zero contribution to these x-primitives.
    """
    b, h, t, ro = p

    def outline(a: Scalar, c: Scalar, radius: Scalar) -> list[Scalar]:
        dx, dy = a - radius, c - radius

        def integrands(x: Scalar, y: Scalar) -> list[Scalar]:
            return [x, x * y**2, x**3 / 3, x * y, x**2 / 2]

        result = []
        for j in range(5):
            line = mp.quad(lambda y, j=j: integrands(a, y)[j], [0, dy])
            arc = mp.quad(
                lambda u, j=j: integrands(dx + radius * mp.cos(u), dy + radius * mp.sin(u))[j]
                * radius * mp.cos(u),
                [0, mp.pi / 2],
            )
            result.append(4 * (line + arc))
        return result

    outer = outline(b / 2, h / 2, ro)
    inner = outline(b / 2 - t, h / 2 - t, ro - t)
    return [a - b for a, b in zip(outer, inner, strict=True)]


def rows() -> Iterator[str]:
    """Cover square, wide, thin, near-thickness and near-half-width radii."""
    cases = [
        (8, 6, 0.5, 1), (6, 8, 0.5, 1), (8, 8, 0.5, 1),
        (20, 4, 0.2, 1.5), (4, 20, 0.2, 1.5),
        (10, 6, 0.00001, 1), (6, 10, 0.00001, 1),
        (8, 6, 0.5, 0.50001), (8, 6, 0.5, 2.99999),
        (6, 8, 0.5, 2.99999), (6, 6, 0.5, 2.99999),
        (8, 6, 2.9, 2.95), (1, 1, 0.499, 0.4995),
        (0.008, 0.006, 0.0005, 0.001), (800, 600, 50, 100),
        (7.3, 4.7, 0.13, 0.91), (2, 3, 0.0001, 0.2),
        (12, 8, 1, 3), (8, 12, 1, 3), (5, 5, 0.01, 2.49),
    ]
    for kind in (np.float64, np.float32):
        for index, case in enumerate(cases):
            rounded = [kind(x) for x in case]
            p = [mp.mpf(float(x)) for x in rounded]
            reference = forms(p, mp.pi)
            independent = boundary(p)
            assert all(abs(a - b) < mp.mpf("1e-40")
                       for a, b in zip(reference, independent, strict=True))
            evaluated = forms(rounded, kind(str(mp.pi)))
            error = max(
                abs(mp.mpf(float(a)) - b) / (mp.mpf(float(np.finfo(kind).eps)) * abs(b))
                for a, b in zip(evaluated, reference, strict=True)
            )
            k = 2 ** math.ceil(math.log2(max(32, float(4 * error))))
            fields = [kind.__name__.replace("float", "f"), str(index)]
            fields += [format(float(x), ".17g") for x in rounded]
            fields += [mp.nstr(x, 50) for x in reference] + [str(k)]
            yield "\t".join(fields)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = [
        "# generator: tools/oracle/gen_rounded_tube.py version 1",
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}",
        f"# date: {args.date}; precision: 60 decimal digits; O/S absolute agreement <= 1e-40",
        "# k: power of two >= 32 and >= 4 * numpy error / (eps * scale)",
        "# bound: each field k*eps*abs(reference)",
        "# type case width height thickness outer_radius area ixx iyy zpx zpy k",
    ]
    output = Path(__file__).resolve().parents[2] / "tests/data/rounded_tube.tsv"
    with mp.workdps(60):
        output.write_text("\n".join([*header, *rows()]) + "\n", encoding="utf-8")
