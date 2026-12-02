"""Generate annular-sector references checked by polar double integration."""

import argparse
import importlib
import math
import platform
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any, TypeAlias

mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
MPFloat: TypeAlias = Any


def closed(p: list[MPFloat]) -> list[MPFloat]:
    """Route O: evaluate the specified factored annular forms at 60 digits."""
    radius, inner, a = p
    d = (radius - inner) * (radius + inner)
    h = radius**2 + radius * inner + inner**2
    area = a * d
    yb = 2 * mp.sin(a) * h / (3 * a * (radius + inner))
    fourth = d * (radius**2 + inner**2) / 8
    low = (inner if a <= mp.pi / 2 else radius) * mp.cos(a)
    width = radius if a >= mp.pi / 2 else radius * mp.sin(a)
    return [
        area,
        width,
        yb - low,
        fourth * (2 * a + mp.sin(2 * a)) - area * yb**2,
        fourth * (2 * a - mp.sin(2 * a)),
        4 * (radius - inner) * h * mp.sin(a / 2) ** 2 / 3,
        radius - low,
    ]


def integrated(p: list[MPFloat]) -> list[MPFloat]:
    """Route S: integrate 1, y, y squared, x squared and absolute x in polar coordinates."""
    radius, inner, a = p
    integrals = []
    for power_x, power_y in [(0, 0), (0, 1), (0, 2), (2, 0), (1, 0)]:
        integrals.append(
            mp.quad(
                lambda phi, px=power_x, py=power_y: mp.quad(
                    lambda rho: abs(rho * mp.sin(phi)) ** px * (rho * mp.cos(phi)) ** py * rho,
                    [inner, radius],
                    method="gauss-legendre",
                ),
                [-a, 0, a],
                method="gauss-legendre",
            )
        )
    area, first, second_y, second_x, plastic = integrals
    # Sample both arcs, straight edges and included stationary angles for the box.
    angles = [a * j / 32 for j in range(-32, 33)]
    angles += [v for v in [-mp.pi / 2, 0, mp.pi / 2] if abs(v) <= a]
    points = [(rho * mp.sin(phi), rho * mp.cos(phi)) for rho in [inner, radius] for phi in angles]
    xmin = min(x for x, _ in points)
    ymin = min(y for _, y in points)
    ymax = max(y for _, y in points)
    return [
        area,
        -xmin,
        first / area - ymin,
        second_y - first**2 / area,
        second_x,
        plastic,
        ymax - ymin,
    ]


def evaluated(p: list, kind: Callable) -> list:
    """Evaluate the Rust operation order with every arithmetic step in the row type."""
    radius, inner, a = p
    two, three, eight = kind(2), kind(3), kind(8)
    diff, total = radius - inner, radius + inner
    radial = radius * radius + radius * inner + inner * inner
    area = a * diff * total
    yb = two * np.sin(a) * radial / (three * a * total)
    fourth = diff * total * (radius * radius + inner * inner) / eight
    x = two * a
    g = x - np.sin(x)
    if x < kind(1):
        acc = kind(1)
        for n in range(9, 1, -1):
            acc = kind(1) - x * x / kind(2 * n * (2 * n + 1)) * acc
        g = x * (x * x) / kind(6) * acc
    low = (inner if a <= kind(np.pi) / two else radius) * np.cos(a)
    width = radius if a >= kind(np.pi) / two else radius * np.sin(a)
    sh = np.sin(a / two)
    return [
        area,
        width,
        yb - low,
        fourth * (two * a + np.sin(two * a)) - area * yb * yb,
        fourth * g,
        two * two * diff * radial * sh * sh / three,
        radius - low,
    ]


def rows() -> Iterator[str]:
    """Cover thin and thick rings, small and large angles and dimensional scales."""
    cases = [
        (2, 1, 1),
        (1, 0.9999, 1),
        (1, 0.2, 0.001),
        (2, 1, math.pi / 2),
        (2, 1.999, math.pi / 2),
        (1, 0.1, math.pi - 1e-5),
        (1, 0.99, 2.5),
        (0.01, 0.002, 0.2),
        (100, 20, 2),
        (3, 1e-8, 0.7),
    ]
    for kind in (np.float64, np.float32):
        for index, case in enumerate(cases):
            rounded = [kind(x) for x in case]
            p = [mp.mpf(float(x)) for x in rounded]
            reference = closed(p)
            independent = integrated(p)
            assert all(
                abs(x - y) <= mp.mpf("1e-40") for x, y in zip(reference, independent, strict=True)
            )
            scales = [reference[0], p[0], p[0], *reference[3:6], p[0]]
            error = max(
                abs(mp.mpf(float(x)) - y) / (mp.mpf(float(np.finfo(kind).eps)) * s)
                for x, y, s in zip(evaluated(rounded, kind), reference, scales, strict=True)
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
        "# generator: tools/oracle/gen_annular_sector.py version 1",
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}",
        f"# date: {args.date}; precision: 60 decimal digits; O/S absolute agreement <= 1e-40",
        "# k: power of two >= 32 and >= 4 * numpy error / (eps * scale)",
        "# bound: area ixx iyy zpy k*eps*abs(reference); cx cy height k*eps*radius",
        "# type case radius inner_radius half_angle area cx cy ixx iyy zpy height k",
    ]
    output = Path(__file__).resolve().parents[2] / "tests/data/annular_sector.tsv"
    with mp.workdps(60):
        output.write_text("\n".join([*header, *rows()]) + "\n", encoding="utf-8")
