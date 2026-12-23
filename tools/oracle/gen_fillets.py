"""Generate root-fillet references by area strips and independent outline integration."""

import argparse
import importlib
import platform
from pathlib import Path
from typing import Any, TypeAlias

mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
Scalar: TypeAlias = Any
POWERS = ((0, 0), (1, 0), (0, 1), (0, 2), (2, 0), (1, 1))


def sharp(kind: str, p: list[Scalar]) -> tuple[list, list, list]:
    """Describe rectangles, CCW vertices and oriented reentrant corners."""
    d, b, t, w, _ = p
    if kind == "angle":
        return (
            [(0, 0, b, t), (0, t, t, d - t)],
            [(0, 0), (b, 0), (b, t), (t, t), (t, d), (0, d)],
            [(t, t, 1, 1)],
        )
    if kind == "channel":
        return (
            [(0, 0, b, t), (0, d - t, b, t), (0, t, w, d - 2 * t)],
            [(0, 0), (b, 0), (b, t), (w, t), (w, d - t), (b, d - t), (b, d), (0, d)],
            [(w, t, 1, 1), (w, d - t, 1, -1)],
        )
    left, right = (b - w) / 2, (b + w) / 2
    return (
        [(0, d - t, b, t), (left, 0, w, d - t)],
        [
            (left, 0),
            (right, 0),
            (right, d - t),
            (b, d - t),
            (b, d),
            (0, d),
            (0, d - t),
            (left, d - t),
        ],
        [(left, d - t, -1, -1), (right, d - t, 1, -1)],
    )


def strip_moments(kind: str, p: list[Scalar]) -> list:
    """Route O: integrate rectangles and the added curved region as area strips."""
    rects, _, roots = sharp(kind, p)
    radius = p[4]
    result = []
    for px, py in POWERS:
        total = sum(
            ((x + w) ** (px + 1) - x ** (px + 1))
            / (px + 1)
            * ((y + h) ** (py + 1) - y ** (py + 1))
            / (py + 1)
            for x, y, w, h in rects
        )
        for x, y, sx, sy in roots:

            def integrand(
                theta: Scalar, corner: tuple = (x, y, sx, sy), powers: tuple = (px, py)
            ) -> Scalar:
                x, y, sx, sy = corner
                px, py = powers
                u = radius * (1 - mp.cos(theta))
                height = radius * (1 - mp.sin(theta))
                vertical = ((y + sy * height) ** (py + 1) - y ** (py + 1)) / (sy * (py + 1))
                return (x + sx * u) ** px * vertical * radius * mp.sin(theta)

            total += mp.quad(integrand, [0, mp.pi / 2])
        result.append(total)
    return result


def outline(vertices: list, radius: Scalar = 0) -> list:
    """Build tangent line and clockwise circular edges at concave vertices."""
    count = len(vertices)
    starts, ends, arcs = [], [], []
    for i, (x, y) in enumerate(vertices):
        ax, ay = vertices[(i - 1) % count]
        bx, by = vertices[(i + 1) % count]
        ex, ey, fx, fy = x - ax, y - ay, bx - x, by - y
        if radius and ex * fy - ey * fx < 0:
            length, following = mp.hypot(ex, ey), mp.hypot(fx, fy)
            ex, ey, fx, fy = ex / length, ey / length, fx / following, fy / following
            start, end = (x - radius * ex, y - radius * ey), (x + radius * fx, y + radius * fy)
            center = (x - radius * ex + radius * fx, y - radius * ey + radius * fy)
            angle = mp.atan2(start[1] - center[1], start[0] - center[0])
            arcs.append((center, angle))
        else:
            start = end = (x, y)
            arcs.append(None)
        starts.append(start)
        ends.append(end)
    result = []
    for px, py in POWERS:
        total = mp.mpf(0)
        for i in range(count):
            ax, ay = ends[(i - 1) % count]
            bx, by = starts[i]

            def line(u: Scalar, edge: tuple = (ax, ay, bx, by), powers: tuple = (px, py)) -> Scalar:
                ax, ay, bx, by = edge
                px, py = powers
                return (
                    (ax + u * (bx - ax)) ** (px + 1)
                    * (ay + u * (by - ay)) ** py
                    * (by - ay)
                    / (px + 1)
                )

            total += mp.quad(line, [0, 1])
            if arcs[i] is not None:
                (cx, cy), angle = arcs[i]

                def arc(
                    u: Scalar,
                    center: tuple = (cx, cy),
                    angle: Scalar = angle,
                    powers: tuple = (px, py),
                ) -> Scalar:
                    cx, cy = center
                    px, py = powers
                    theta = angle - u * mp.pi / 2
                    x, y = cx + radius * mp.cos(theta), cy + radius * mp.sin(theta)
                    dy = -radius * mp.cos(theta) * mp.pi / 2
                    return x ** (px + 1) * y**py * dy / (px + 1)

                total += mp.quad(arc, [0, 1])
        result.append(total)
    return result


def central(raw: list) -> list:
    """Convert independent raw integrals to centroidal properties."""
    area, mx, my, xx, yy, xy = raw
    cx, cy = mx / area, my / area
    return [area, cx, cy, xx - area * cy * cy, yy - area * cx * cx, xy - area * cx * cy]


def generate(filename: str, kinds: tuple, route_o: Scalar, route_s: Scalar) -> None:
    """Write typed references after checking both routes at sixty digits."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = [
        f"# generator: tools/oracle/{filename}.py version 1",
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}",
        f"# date: {args.date}; precision: 60 decimal digits; O/S agreement <= 1e-40",
        "# bound: 128*eps*scale; scale abs(reference), ixy scale ixx+iyy",
        (
            "# type shape case depth width flange_thickness web_thickness radius_or_slope "
            "area cx cy ixx iyy ixy"
        ),
    ]
    rows = []
    with mp.workdps(60):
        for kind in kinds:
            for ty in (np.float64, np.float32):
                for index, params in enumerate(cases(filename, kind)):
                    rounded = [ty(v) for v in params]
                    values = [mp.mpf(float(v)) for v in rounded]
                    raw, second = route_o(kind, values), route_s(kind, values)
                    assert all(
                        abs(a - b) < mp.mpf("1e-40") for a, b in zip(raw, second, strict=True)
                    )
                    fields = [ty.__name__.replace("float", "f"), kind, str(index)]
                    fields += [format(float(v), ".17g") for v in rounded]
                    fields += [mp.nstr(v, 50) for v in central(raw)]
                    rows.append("\t".join(fields))
    path = Path(__file__).resolve().parents[2] / f"tests/data/{filename.removeprefix('gen_')}.tsv"
    path.write_text("\n".join([*header, *rows]) + "\n", encoding="utf-8")


def cases(filename: str, kind: str) -> list:
    """Cover zero, ordinary, thin, small and near-limit additions."""
    if filename == "gen_tapered":
        return [(10, 6, 1, 0.5, slope) for slope in (0, 0.1, 0.00001, 0.7)] + [
            (3, 2, 0.01, 0.001, 0.2),
            (0.01, 0.006, 0.001, 0.0005, 0.1),
            (7.3, 4.7, 0.13, 0.09, 0.21),
        ]
    limit = 2.74 if kind == "tee" else 3.99 if kind == "channel" else 4.99
    return [(10, 6, 1, 0.5, radius) for radius in (0, 0.4, 0.00001, limit)] + [
        (3, 2, 0.01, 0.001, 0.2),
        (0.01, 0.006, 0.001, 0.0005, 0.0004),
        (7.3, 4.7, 0.13, 0.09, 0.21),
    ]


def boundary(kind: str, p: list) -> list:
    """Route S: integrate the entire rounded outline by Green's theorem."""
    return outline(sharp(kind, p)[1], p[4])


if __name__ == "__main__":
    generate("gen_fillets", ("channel", "tee", "angle"), strip_moments, boundary)
