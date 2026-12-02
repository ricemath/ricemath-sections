"""Generate symmetric root-fillet references with independent Green integrals."""

import argparse
import importlib
import math
import platform
from itertools import pairwise
from pathlib import Path
from typing import Any, TypeAlias

mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
Scalar: TypeAlias = Any


def closed(p: list[Scalar], cast: Scalar) -> list[Scalar]:
    """Evaluate route O as three rectangles and four square-minus-disc parts."""
    d, b, t, w, r = p
    two, four, pi = cast(2), cast(4), cast(str(mp.pi))
    h, yf = d - two * t, (d - t) / two
    a = (cast(1) - pi / four) * r * r
    s1 = r * r * r / cast(6)
    s2 = (cast(1) / cast(3) - pi / cast(16)) * r * r * r * r
    dy, dx = d / two - t - r, w / two + r
    return [
        two * b * t + w * h + four * a,
        two * b * t * (t * t / cast(12) + yf * yf)
        + w * h * h * h / cast(12) + four * (a * dy * dy + two * dy * s1 + s2),
        two * t * b * b * b / cast(12) + h * w * w * w / cast(12)
        + four * (a * dx * dx - two * dx * s1 + s2),
        two * b * t * yf + w * h * h / four + four * (a * dy + s1),
        t * b * b / two + h * w * w / four + four * (a * dx - s1),
    ]


def boundary(p: list[Scalar]) -> list[Scalar]:
    """Integrate the actual curved outline of the upper right quadrant."""
    d, b, t, w, r = p
    top, outer, web = d / 2, b / 2, w / 2
    low = top - t
    vertices = [(web, 0), (web, low - r), (web + r, low),
                (outer, low), (outer, top), (0, top)]

    def moment(px: int, py: int) -> Scalar:
        total = mp.mpf(0)
        for index, (start, end) in enumerate(pairwise(vertices)):
            ax, ay = start
            bx, by = end
            if index == 1:
                # Clockwise concave arc, tangent to the web and flange.
                def integrand(u: Scalar) -> Scalar:
                    angle = mp.pi - u * mp.pi / 2
                    x = web + r + r * mp.cos(angle)
                    y = low - r + r * mp.sin(angle)
                    dy = -r * mp.cos(angle) * mp.pi / 2
                    return x ** (px + 1) * y**py * dy / (px + 1)
            else:
                def integrand(u: Scalar, ax: Scalar = ax, ay: Scalar = ay,
                              bx: Scalar = bx, by: Scalar = by) -> Scalar:
                    return (ax + u * (bx - ax)) ** (px + 1) * (
                        ay + u * (by - ay)
                    ) ** py * (by - ay) / (px + 1)
            total += mp.quad(integrand, [0, 1])
        # The omitted horizontal and y-axis closing edges contribute zero.
        # x,y >= 0 here: first moments give the absolute moments of all halves.
        return 4 * total

    return [moment(0, 0), moment(0, 2), moment(2, 0), moment(0, 1), moment(1, 0)]


def rows() -> list[str]:
    """Cover deep, shallow, thin, scaled and near-limit fillets in both types."""
    cases = [
        (10, 6, 1, 0.5, 0.4), (100, 6, 1, 0.5, 2),
        (3, 20, 1, 0.5, 0.49), (10, 6, 0.01, 0.001, 0.2),
        (10, 6, 1, 0.5, 2.749), (3, 20, 1, 0.5, 0.49999),
        (10, 6, 1, 0.5, 0.00001), (2, 2, 0.1, 0.1, 0.89),
        (1, 1, 0.1, 0.1, 0.3999), (7.3, 4.7, 0.13, 0.09, 0.21),
    ]
    result = []
    for kind in (np.float64, np.float32):
        for index, case in enumerate(cases):
            rounded = [kind(x) for x in case]
            p = [mp.mpf(float(x)) for x in rounded]
            reference = closed(p, mp.mpf)
            independent = boundary(p)
            assert all(abs(a - b) < mp.mpf("1e-40")
                       for a, b in zip(reference, independent, strict=True))
            evaluated = closed(rounded, kind)
            error = max(
                abs(mp.mpf(float(a)) - b) / (mp.mpf(float(np.finfo(kind).eps)) * abs(b))
                for a, b in zip(evaluated, reference, strict=True)
            )
            k = 2 ** math.ceil(math.log2(max(32, float(4 * error))))
            fields = [kind.__name__.replace("float", "f"), str(index)]
            fields += [format(float(x), ".17g") for x in rounded]
            fields += [mp.nstr(x, 50) for x in reference] + [str(k)]
            result.append("\t".join(fields))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = [
        "# generator: tools/oracle/gen_i_fillet.py version 1",
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}",
        f"# date: {args.date}; precision: 60 decimal digits; O/S absolute agreement <= 1e-40",
        "# k: power of two >= 32 and >= 4 * numpy error / (eps * scale)",
        "# bound: each field k*eps*abs(reference)",
        "# type case d bf tf tw r area ixx iyy zpx zpy k",
    ]
    output = Path(__file__).resolve().parents[2] / "tests/data/i_fillet.tsv"
    with mp.workdps(60):
        output.write_text("\n".join([*header, *rows()]) + "\n", encoding="utf-8")
