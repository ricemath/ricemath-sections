"""Generate thin-wall angle/Z references; independent quadrature recovers the Z pole."""

import argparse
import platform
from pathlib import Path

import mpmath as mp
import numpy as np


def segment_oracle(p: list[mp.mpf]) -> list[mp.mpf]:
    """Integrate linear sectorial coordinates by endpoint sums (route O)."""
    d, bf, tf, tw = p
    b, h = bf - tw / 2, d - tf
    w = b * h / 2
    segments = [(tf * b, mp.mpf(0), w), (tw * h, w, w), (tf * b, w, mp.mpf(0))]
    area = sum(a for a, _, _ in segments)
    mean = sum(a * (u + v) / 2 for a, u, v in segments) / area
    cw = sum(
        a * ((u - mean) ** 2 + (u - mean) * (v - mean) + (v - mean) ** 2) / 3
        for a, u, v in segments
    )
    return [b, d / 2, cw]


def quadrature(p: list[mp.mpf]) -> list[mp.mpf]:
    """Recover another pole and starting value by orthogonality (route S)."""
    d, bf, tf, tw = p
    b, h = bf - tw / 2, d - tf
    px, py = b / 3, h / 7
    points = [(b, h / 2), (mp.mpf(0), h / 2), (mp.mpf(0), -h / 2), (-b, -h / 2)]
    walls = []
    start = mp.mpf(7)
    for (x, y), (ex, ey), t in zip(points, points[1:], [tf, tw, tf], strict=False):
        dx, dy = ex - x, ey - y
        length = mp.sqrt(dx * dx + dy * dy)
        increment = mp.quad(
            lambda u, x=x, y=y, dx=dx, dy=dy: (x + u * dx - px) * dy - (y + u * dy - py) * dx,
            [0, 1],
        )
        walls.append((x, y, dx, dy, t * length, start, increment))
        start += increment

    def integral(ax: int, ay: int, power: int, sx: mp.mpf, sy: mp.mpf) -> mp.mpf:
        return sum(
            area
            * mp.quad(
                lambda u, x=x, y=y, dx=dx, dy=dy, w=w, dw=dw: (
                    (x + u * dx) ** ax
                    * (y + u * dy) ** ay
                    * (w + u * dw + sy * (x + u * dx) - sx * (y + u * dy)) ** power
                ),
                [0, 1],
            )
            for x, y, dx, dy, area, w, dw in walls
        )

    zero = mp.mpf(0)
    xx, xy, yy = [integral(a, c, 0, zero, zero) for a, c in [(2, 0), (1, 1), (0, 2)]]
    sx, sy = mp.lu_solve(
        mp.matrix([[-xy, xx], [-yy, xy]]),
        mp.matrix([-integral(1, 0, 1, zero, zero), -integral(0, 1, 1, zero, zero)]),
    )
    assert abs(px + sx) + abs(py + sy) < mp.mpf("1e-40") * (b + d)
    area = integral(0, 0, 0, sx, sy)
    mean = integral(0, 0, 1, sx, sy) / area
    cw = sum(
        a
        * mp.quad(
            lambda u, x=x, y=y, dx=dx, dy=dy, w=w, dw=dw: (
                (w + u * dw + sy * (x + u * dx) - sx * (y + u * dy) - mean) ** 2
            ),
            [0, 1],
        )
        for x, y, dx, dy, a, w, dw in walls
    )
    return [b + px + sx, d / 2 + py + sy, cw]


def float_values(p: np.ndarray) -> list:
    """Evaluate the stable endpoint sums in the row's numpy type for k."""
    d, bf, tf, tw = p
    one = np.ones_like(d)
    two, three = one + one, one + one + one
    b, h = bf - tw / two, d - tf
    flange, web = tf * b, tw * h
    area, w = two * flange + web, b * (h / two)
    a, c = -w * ((flange + web) / area), w * (flange / area)
    cw = two * (flange * ((a * a + a * c + c * c) / three)) + web * (
        (c * c + c * c + c * c) / three
    )
    return [b, d / two, cw]


def main() -> None:
    """Write typed rows only after both independent routes agree."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    header = [
        (
            f"# generator: tools/oracle/gen_z_warping.py 1.0; python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; date {args.date}; "
            "precision 60 digits"
        ),
        "# bounds: |cw-o| <= k eps |o|; |centre-o| <= k eps (bf+d); eps=2^-52 or 2^-23",
        "# k: smallest power of two >= 4 * largest numpy error / (eps scale), at least 32",
        (
            "# route S: reversed path, different start and pole; quadrature and orthogonality; "
            "agreement with O <= 1e-40 relative; angle midline intersection has zero Cw"
        ),
        "# type item case d bf tf tw cx cy cw k; angle inputs: leg_y leg_x t t; cw=-",
    ]
    cases = [
        (8, 3, 0.5, 0.25),
        (0.7, 0.2, 0.001, 0.002),
        (2, 4, 0.99, 3.9),
        (100, 0.01, 0.0001, 0.00001),
        (0.01, 100, 0.0001, 0.00001),
        (10, 2, 1e-6, 0.1),
        (10, 2, 0.1, 1e-6),
        (1, 1, 0.499, 0.999),
        (1e-4, 3e-5, 1e-6, 2e-6),
        (1e4, 3e3, 1e2, 2e2),
        (3, 7, 0.03, 0.02),
        (7, 3, 0.02, 0.03),
    ]
    rows = []
    for dtype in [np.float64, np.float32]:
        eps = mp.mpf(float(np.finfo(dtype).eps))
        for case, dimensions in enumerate(cases):
            p = np.array(dimensions, dtype=dtype)
            exact = [mp.mpf(float(v)) for v in p]
            o, s = segment_oracle(exact), quadrature(exact)
            assert all(abs(a - b) <= mp.mpf("1e-40") * abs(a) for a, b in zip(o, s, strict=True))
            scales = [exact[0] + exact[1], exact[0] + exact[1], abs(o[2])]
            errors = [
                abs(mp.mpf(float(v)) - a) / (eps * scale)
                for v, a, scale in zip(float_values(p), o, scales, strict=True)
            ]
            k = 32
            while k < 4 * max(errors):
                k *= 2
            assert k * eps <= mp.mpf(2) ** -4
            values = [
                dtype.__name__.replace("float", "f"),
                "z",
                str(case),
                *[repr(float(v)) for v in p],
                *[mp.nstr(v, 55) for v in o],
                str(k),
            ]
            rows.append("\t".join(values))
        for case, dims in enumerate([(5, 3, 0.4), (3, 3, 0.001), (2, 8, 1.9)]):
            d, bf, t = [float(dtype(v)) for v in dims]
            centre = mp.mpf(t) / 2
            rows.append(
                "\t".join(
                    [
                        dtype.__name__.replace("float", "f"),
                        "angle",
                        str(case),
                        repr(d),
                        repr(bf),
                        repr(t),
                        repr(t),
                        mp.nstr(centre, 55),
                        mp.nstr(centre, 55),
                        "-",
                        "32",
                    ]
                )
            )
    path = Path(__file__).resolve().parents[2] / "tests/data/z_warping.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join([*header, *rows, ""]), encoding="utf-8")


if __name__ == "__main__":
    main()
