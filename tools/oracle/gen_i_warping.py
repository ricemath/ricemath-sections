"""Generate thin-wall I-shape references, checked by sectorial integration."""

import argparse
import importlib
import math
import platform
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any, TypeAlias

# Optional oracle packages, loaded only when regenerating data.
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
# mpmath has no type stubs; keep its scalar boundary explicit.
MPFloat: TypeAlias = Any


def closed(p: list[MPFloat]) -> tuple[MPFloat, MPFloat]:
    """Evaluate route O from the specified flange formulas."""
    d, bt, tt, bb, tb, _ = p
    h = d - tt / 2 - tb / 2
    i1, i2 = tt * bt**3 / 12, tb * bb**3 / 12
    return tb / 2 + h * i1 / (i1 + i2), h**2 * i1 * i2 / (i1 + i2)


def sectorial(p: list[MPFloat]) -> tuple[MPFloat, MPFloat]:
    """Integrate the branched midline and remove constant and linear modes."""
    d, bt, tt, bb, tb, tw = p
    yb, yt = tb / 2, d - tt / 2
    # Arbitrary pole and starting coordinate, deliberately off both axes.
    px, py, start = bt / 7, -d / 3, d * bb / 11

    web_end = start + mp.quad(lambda _y: -px, [yb, yt], method="gauss-legendre")
    # Each edge stores endpoints, starting sectorial coordinate and thickness.
    edges = [(0, yb, sign * bb / 2, yb, start, tb) for sign in (-1, 1)]
    edges += [(0, yb, 0, yt, start, tw)]
    edges += [(0, yt, sign * bt / 2, yt, web_end, tt) for sign in (-1, 1)]

    def sample(s: MPFloat, edge: tuple) -> list:
        ax, ay, bx, by, omega, _ = edge
        dx, dy = bx - ax, by - ay
        w = omega + mp.quad(
            lambda u: (ax + u * dx - px) * dy - (ay + u * dy - py) * dx,
            [0, s],
            method="gauss-legendre",
        )
        return [1, ax + s * dx, ay + s * dy, w]

    def integrate(function: Callable) -> MPFloat:
        return sum(
            mp.hypot(edge[2] - edge[0], edge[3] - edge[1])
            * edge[5]
            * mp.quad(
                lambda s, edge=edge: function(sample(s, edge)),
                [0, 1],
                method="gauss-legendre",
            )
            for edge in edges
        )

    gram = mp.matrix(3, 3)
    rhs = mp.matrix(3, 1)
    for i in range(3):
        rhs[i] = integrate(lambda v, i=i: v[i] * v[3])
        for j in range(3):
            gram[i, j] = integrate(lambda v, i=i, j=j: v[i] * v[j])
    c = mp.lu_solve(gram, rhs)

    for i in range(3):
        residual = integrate(lambda v, i=i: (v[3] - mp.fdot(c, v[:3])) * v[i])
        assert abs(residual) < mp.mpf("1e-40")
    assert abs(px + c[2]) < mp.mpf("1e-40")
    return py - c[1], integrate(lambda v: (v[3] - mp.fdot(c, v[:3])) ** 2)


def rows() -> Iterator[str]:
    """Cover symmetry, unequal flanges, thickness and dimensional scales."""
    cases = [
        (10, 6, 1, 6, 1, 0.5),
        (10, 6, 1, 4, 0.5, 0.5),
        (10, 4, 0.5, 6, 1, 0.5),
        (1, 1, 0.001, 1, 0.001, 0.001),
        (10, 9, 4, 8, 5, 2),
        (10, 1, 0.1, 20, 0.2, 0.01),
        (10, 20, 0.2, 1, 0.1, 0.01),
        (3, 2, 0.2, 2, 0.4, 0.1),
        (3, 2, 0.4, 2, 0.2, 0.1),
        (0.01, 0.006, 0.001, 0.004, 0.0005, 0.0002),
        (1000, 600, 10, 400, 5, 2),
        (7.3, 4.7, 0.13, 2.9, 0.27, 0.09),
        (2, 0.3, 0.0001, 0.7, 0.0002, 0.00001),
        (12, 8, 2, 8, 2, 1),
        (1.1, 5.3, 0.49, 2.7, 0.6, 0.2),
    ]
    for kind in (np.float64, np.float32):
        for index, case in enumerate(cases):
            rounded = [kind(x) for x in case]
            p = [mp.mpf(float(x)) for x in rounded]
            reference, independent = closed(p), sectorial(p)
            assert all(
                abs(a - b) < mp.mpf("1e-40")
                for a, b in zip(reference, independent, strict=True)
            )
            # Force every arithmetic operation to the row's numpy type.
            d, bt, tt, bb, tb, _ = rounded
            h = d - tt / kind(2) - tb / kind(2)
            i1 = tt * bt * bt * bt / kind(12)
            i2 = tb * bb * bb * bb / kind(12)
            fraction = i1 / (i1 + i2)
            evaluated = tb / kind(2) + h * fraction, h * h * fraction * i2
            scales = p[0], abs(reference[1])
            error = max(
                abs(mp.mpf(float(a)) - b) / (mp.mpf(float(np.finfo(kind).eps)) * s)
                for a, b, s in zip(evaluated, reference, scales, strict=True)
            )
            k = 2 ** math.ceil(math.log2(max(32, float(4 * error))))
            fields = [kind.__name__.replace("float", "f"), str(index)]
            fields += [format(float(x), ".17g") for x in rounded]
            fields += [mp.nstr(x, 50) for x in reference] + [str(k)]
            yield "\t".join(fields)


def main() -> None:
    """Write reproducible data with explicit versions and tolerance rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = [
        "# generator: tools/oracle/gen_i_warping.py version 1",
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}",
        f"# date: {args.date}; precision: 60 decimal digits; O/S absolute agreement <= 1e-40",
        "# k: power of two >= 32 and >= 4 * numpy error / (eps * scale)",
        "# bound: Cw k*eps*abs(reference); y_sc k*eps*depth",
        "# type case d bt tt bb tb tw y_sc Cw k",
    ]
    output = Path(__file__).resolve().parents[2] / "tests/data/i_warping.tsv"
    with mp.workdps(60):
        output.write_text("\n".join([*header, *rows()]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
