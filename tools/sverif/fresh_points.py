"""Fresh oracle points for the SVERIF check (route O of tools/oracle, new inputs).

For each item of tools/oracle/gen_fixtures.py ITEMS this draws new inputs from the value rows of
tests/fixtures/ (scaled by factors that are not powers of two, so no input equals a fixture
input after rounding), plus the regime points of docs/sverif/dod.md (small sector angles, the
segment branch at pi/2, a thin hollow circle). The values come from gen_fixtures.row_of (route O,
mpmath 60 digits, and the k of the fixture rule). No value is typed by hand. The oracle modules
are imported, not changed.

Usage: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD [--upstream-src PATH]
"""

from __future__ import annotations

import argparse
import csv
import importlib
import math
import pathlib
import sys
from typing import SupportsFloat, cast

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

G = importlib.import_module("gen_fixtures")
mpmath = importlib.import_module("mpmath")

PLA = ["p_zpx", "p_zpy", "x_pna", "y_pna", "x_scale", "y_scale"]
COLUMNS = ["item", "case", "kind", "params", "mask", "error", *G.FIELDS, "j", *PLA, "k", "upstream"]
FACTORS = (1.13, 0.77)
FAR = 1e6  # D2.11: distance from the origin in units of the shape size
SEED = 20261208  # D2.12: the random moment sets
K_MIN = 32  # the smallest k of the fixture rule (fixture header, "k" line)
ANGLES = {
    "circular_sector": [1e-3, 1e-2, 0.3],
    "circular_segment": [0.05, 0.3, 1.0, math.nextafter(math.pi / 2, 0.0), math.pi / 2,
                         math.nextafter(math.pi / 2, 4.0), math.pi - 0.3],
}


def fixture_rows(kind: str) -> dict[str, list[list[float]]]:
    """Value-row inputs of every fixture file of one type, by item."""
    out: dict[str, list[list[float]]] = {}
    suffix = "" if kind == "f64" else "_f32"
    for base in ("sections", "torsion", "plastic"):
        path = ROOT / "tests" / "fixtures" / f"{base}{suffix}.tsv"
        text = path.read_text(encoding="utf-8")
        lines = [ln for ln in text.splitlines() if not ln.startswith("#")]
        for r in csv.DictReader(lines, delimiter="\t"):
            p = [] if r["params"] == "-" else [float(v) for v in r["params"].split(",")]
            out.setdefault(r["item"], []).append(p if r["error"] == "-" else [])
    return out


def scaled(name: str, p: list[float], s: float) -> list[float]:
    """Scale the inputs by their mask letter (L: s, Q: s^2, others unchanged)."""
    mask = G.mask_of(name, p)
    pairs = zip(p, mask, strict=False)
    return [v * s if m == "L" else v * s * s if m == "Q" else v for v, m in pairs]


def candidates(name: str, rows: list[list[float]], kind: str = "f32") -> list[list[float]]:
    """3 to 6 new inputs per item: scaled fixture rows and the regime points."""
    good = [p for p in rows if p]
    picks = [good[0], good[len(good) // 2], good[-1]] if good else []
    out = [scaled(name, picks[0], FACTORS[1])] if picks else []
    out += [scaled(name, p, FACTORS[0]) for p in picks]
    if name in ANGLES and good:
        out += [[good[0][0] * FACTORS[0], a] for a in ANGLES[name]]
    if name == "hollow_circle":
        out.append([1.0, 1e-4])
    if name in ("polygon", "composite") and good and kind == "f64":  # f32 has no digits left at 1e6
        out += [far(name, scaled(name, p, FACTORS[0])) for p in (picks[0], picks[-1])]
    return out


def far(name: str, p: list[float]) -> list[float]:
    """D2.11: move a polygon or a composite by FAR times its size (x) and 0.7 FAR (y)."""
    if name == "polygon":
        size = max(max(p[0::2]) - min(p[0::2]), max(p[1::2]) - min(p[1::2]))
        return [v + FAR * size * (1.0 if i % 2 == 0 else 0.7) for i, v in enumerate(p)]
    size = max(max(abs(v) for v in p[i : i + 4]) for i in range(0, len(p), 6))
    q = p.copy()
    for i in range(0, len(p), 6):
        q[i + 2] += FAR * size
        q[i + 3] += 0.7 * FAR * size
    return q


class SplitMix64:
    """A seeded splitmix64 stream for the D2.12 test points (reproducible, not for secrets)."""

    MASK = (1 << 64) - 1

    def __init__(self, seed: int) -> None:
        """Start the stream at the seed."""
        self.state = seed & self.MASK

    def next_u64(self) -> int:
        """Return the next 64-bit value."""
        self.state = (self.state + 0x9E3779B97F4A7C15) & self.MASK
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & self.MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & self.MASK
        return z ^ (z >> 31)

    def uniform(self, lo: float, hi: float) -> float:
        """Return a value in [lo, hi) from the top 53 bits."""
        return lo + (hi - lo) * ((self.next_u64() >> 11) / float(1 << 53))


def moment_rows(kind: str) -> list[list[str]]:
    """D2.12: 20 random moment sets through the S6 formulas of shift, rotate, principal.

    Columns used: ixx, iyy, ixy, polar (shift, rotate: the result moments); i1, i2, theta
    (principal). Params: shift ixx,iyy,ixy,area,dx,dy; rotate ixx,iyy,ixy,angle; principal
    ixx,iyy,ixy. k: the smallest k of the fixture rule.
    """
    rng = SplitMix64(SEED)
    out = []
    mp = mpmath.mpf
    for n in range(1, 21):
        ixx, iyy = 10 ** rng.uniform(-2, 2), 10 ** rng.uniform(-2, 2)
        ixy = rng.uniform(-0.95, 0.95) * math.sqrt(ixx * iyy)
        area, dx, dy = 10 ** rng.uniform(-1, 1), rng.uniform(-3, 3), rng.uniform(-3, 3)
        angle = rng.uniform(-math.pi, math.pi)
        base = [G.rnd(v, kind) for v in (ixx, iyy, ixy)]
        a, b, c = (mp(v) for v in base)
        sp = base + [G.rnd(v, kind) for v in (area, dx, dy)]
        ar, xr, yr = (mp(v) for v in sp[3:])
        sh = (a + ar * yr**2, b + ar * xr**2, c + ar * xr * yr)
        rp = [*base, G.rnd(angle, kind)]
        t2 = 2 * mp(rp[3])
        mean, half = (a + b) / 2, (a - b) / 2
        ro = (mean + half * mpmath.cos(t2) - c * mpmath.sin(t2),
              mean - half * mpmath.cos(t2) + c * mpmath.sin(t2),
              half * mpmath.sin(t2) + c * mpmath.cos(t2))
        r = mpmath.hypot(half, c)
        pr = {"i1": mean + r, "i2": mean - r, "theta": mpmath.atan2(-2 * c, a - b) / 2}
        for item, p, vals in (
            ("shift", sp, {"ixx": sh[0], "iyy": sh[1], "ixy": sh[2], "polar": sh[0] + sh[1]}),
            ("rotate", rp, {"ixx": ro[0], "iyy": ro[1], "ixy": ro[2], "polar": ro[0] + ro[1]}),
            ("principal", base, pr),
        ):
            sec = [fmt(vals[f]) if f in vals else "-" for f in G.FIELDS]
            out.append([item, f"{item}-r{n:02d}", kind, G.params_text(p, kind), "-", "-",
                        *sec, "-", *["-"] * len(PLA), str(K_MIN), "-"])
    return out


def warping_rows(kind: str) -> list[list[str]]:
    """D2.14: shear centre and warping constant of Channel and IShape from their spec formulas.

    Three new points each (the scaled fixture rows of candidates). Columns used: cx (channel
    shear_centre_x), cy (IShape shear_centre_y), j (warping constant).
    """
    out = []
    for name in ("channel", "i_shape"):
        for n, p0 in enumerate(candidates(name, fixture_rows(kind).get(name, []))[:3], 1):
            p = [G.rnd(v, kind) for v in p0]
            m = [mpmath.mpf(v) for v in p]
            vals: dict[str, object] = {}
            if name == "channel":
                d, bf, tf, tw = m
                b, h = bf - tw / 2, d - tf
                vals["cx"] = tw / 2 - 3 * b**2 * tf / (6 * b * tf + h * tw)
                cw = tf * b**3 * h**2 * (3 * b * tf + 2 * h * tw) / (12 * (6 * b * tf + h * tw))
            else:
                d, bt, tt, bb, tb, _tw = m
                h = d - tt / 2 - tb / 2
                i1, i2 = tt * bt**3 / 12, tb * bb**3 / 12
                vals["cy"] = tb / 2 + h * i1 / (i1 + i2)
                cw = h**2 * i1 * i2 / (i1 + i2)
            sec = [fmt(cast("SupportsFloat", vals[f])) if f in vals else "-" for f in G.FIELDS]
            out.append([f"{name}_warping", f"{name}_warping-w{n:02d}", kind,
                        G.params_text(p, kind), G.mask_of(name, p), "-", *sec, fmt(cw),
                        *["-"] * len(PLA), str(K_MIN), "-"])
    return out


INNER = 0.37  # annular sector inner radius and fillet radius, in units of the outer length


def walls(t: object, u: object, v: object, w: object) -> object:
    """Second moment about the centre line at w of two walls 2u by t and two walls t by 2v."""
    tt, uu, vv, ww = (mpmath.mpf(x) for x in (t, u, v, w))
    flanges = 2 * (2 * uu * tt**3 / 12 + 2 * uu * tt * (ww - tt / 2) ** 2)
    return flanges + 2 * tt * (2 * vv) ** 3 / 12


def spec_rows(kind: str) -> list[list[str]]:
    """D2.14 (rest): annular sector, HollowRectangle::rounded, filleted I, Z and Angle shear centre.

    Three new points each (the first 3 scaled fixture rows of candidates of the base item), with
    values from the spec `formulas` in mpmath. Columns used: area, cx, cy, ixx, iyy, ixy (the
    three section items); cx, cy (the shear centre items).
    """
    out = []
    mp, pi = mpmath.mpf, mpmath.pi
    bases = (("annular_sector", "circular_sector"),
             ("hollow_rectangle_rounded", "hollow_rectangle"),
             ("i_shape_filleted", "i_shape_symmetric"), ("z_shape_shear_centre", "z_shape"),
             ("angle_shear_centre", "angle"))
    for item, base in bases:
        for n, q in enumerate(candidates(base, fixture_rows(kind).get(base, []))[:3], 1):
            vals: dict[str, object] = {}
            if item == "annular_sector":
                p = [G.rnd(v, kind) for v in (q[0], q[0] * INNER, q[1])]
                big, r, a = (mp(v) for v in p)
                dd, hh = (big - r) * (big + r), big**2 + big * r + r**2
                area = a * dd
                yb = 2 * mpmath.sin(a) * hh / (3 * a * (big + r))
                ixx = dd * (big**2 + r**2) * (2 * a + mpmath.sin(2 * a)) / 8 - area * yb**2
                iyy = dd * (big**2 + r**2) * (2 * a - mpmath.sin(2 * a)) / 8
                ymin = r * mpmath.cos(a) if a <= pi / 2 else big * mpmath.cos(a)
                cx = big if a >= pi / 2 else big * mpmath.sin(a)
                vals = {"area": area, "cx": cx, "cy": yb - ymin, "ixx": ixx, "iyy": iyy, "ixy": 0}
            elif item == "hollow_rectangle_rounded":
                p = [G.rnd(v, kind) for v in (*q[:3], 2 * q[2])]
                b, h, t, ro = (mp(v) for v in p)
                ri, dx, dy = ro - t, b / 2 - ro, h / 2 - ro
                ca = pi * t * (ro + ri) / 4
                s1 = t * (ro**2 + ro * ri + ri**2) / 3
                s2 = pi * t * (ro + ri) * (ro**2 + ri**2) / 16
                vals = {"area": 4 * t * (dx + dy) + 4 * ca, "cx": b / 2, "cy": h / 2,
                        "ixx": walls(t, dx, dy, h / 2) + 4 * (ca * dy**2 + 2 * dy * s1 + s2),
                        "iyy": walls(t, dy, dx, b / 2) + 4 * (ca * dx**2 + 2 * dx * s1 + s2),
                        "ixy": 0}
            elif item == "i_shape_filleted":
                p = [G.rnd(v, kind) for v in (*q[:4], q[3] * INNER)]
                d, bf, tf, tw, r = (mp(v) for v in p)
                ca, s1, s2 = (1 - pi / 4) * r**2, r**3 / 6, (mp(1) / 3 - pi / 16) * r**4
                dy, dx, hw = d / 2 - tf - r, tw / 2 + r, d - 2 * tf
                ixx = 2 * (bf * tf**3 / 12 + bf * tf * (d / 2 - tf / 2) ** 2) + tw * hw**3 / 12
                iyy = 2 * tf * bf**3 / 12 + hw * tw**3 / 12
                vals = {"area": 2 * bf * tf + tw * hw + 4 * ca, "cx": bf / 2, "cy": d / 2,
                        "ixx": ixx + 4 * (ca * dy**2 + 2 * dy * s1 + s2),
                        "iyy": iyy + 4 * (ca * dx**2 - 2 * dx * s1 + s2), "ixy": 0}
            elif item == "z_shape_shear_centre":
                p = [G.rnd(v, kind) for v in q]
                d, bf, _tf, tw = (mp(v) for v in p)
                vals = {"cx": bf - tw / 2, "cy": d / 2}
            else:
                p = [G.rnd(v, kind) for v in q]
                t = mp(p[2])
                vals = {"cx": t / 2, "cy": t / 2}
            sec = [fmt(cast("SupportsFloat", vals[f])) if f in vals else "-" for f in G.FIELDS]
            out.append([item, f"{item}-p{n:02d}", kind, G.params_text(p, kind),
                        "L" * len(p) if item != "annular_sector" else "LLA", "-", *sec, "-",
                        *["-"] * len(PLA), str(K_MIN), "-"])
    return out


def route_s_torsion_rectangle(p: list[float], o: object) -> None:
    """D2.7: route S (mpmath.nsum of the series) equals route O to the 17 tsv digits."""
    s, ref = G.s_torsion_rectangle([mpmath.mpf(v) for v in p]), cast("SupportsFloat", o)
    if fmt(s) != fmt(ref):
        msg = f"torsion_rectangle {p}: route S {fmt(s)} != route O {fmt(ref)}"
        raise SystemExit(msg)


def route_x_polygon(p: list[float], o: object) -> float:
    """D2.4: route X (numpy float64 sums about the first vertex) equals route O to 1e-9 relative."""
    x, y = (np.asarray(p, dtype=np.float64).reshape(-1, 2) - p[:2]).T
    xn, yn = np.roll(x, -1), np.roll(y, -1)
    c = x * yn - xn * y
    a, sx, sy = c.sum() / 2.0, ((y + yn) * c).sum() / 6.0, ((x + xn) * c).sum() / 6.0
    cx, cy, sg = sy / a, sx / a, 1.0 if a > 0 else -1.0
    got = {"area": abs(a), "cx": cx + p[0], "cy": cy + p[1],
           "ixx": abs(((y * y + y * yn + yn * yn) * c).sum() / 12.0 - a * cy * cy),
           "iyy": abs(((x * x + x * xn + xn * xn) * c).sum() / 12.0 - a * cx * cx),
           "ixy": sg * (((x * yn + 2 * x * y + 2 * xn * yn + xn * y) * c).sum() / 24 - a * cx * cy)}
    d = cast("dict[str, SupportsFloat]", o)
    rel = [abs(float(g) - float(d[f])) / (float(d["polar"]) if f == "ixy" else abs(float(d[f])))
           for f, g in got.items()]
    if max(rel) > 1e-9:
        msg = f"polygon {p}: route X {got} != route O {d}"
        raise SystemExit(msg)
    return max(rel)


def fmt(v: SupportsFloat | None) -> str:
    """17 significant digits, '-' for none."""
    return "-" if v is None else f"{float(v):.17g}"


def values(file: str, o: object) -> list[str]:
    """Return the value columns of one row."""
    sec, j, pla = ["-"] * len(G.FIELDS), "-", ["-"] * len(PLA)
    if o is not None and file == "sections":
        d = cast("dict[str, SupportsFloat | None]", o)
        sec = ["*" if (f == "theta" and d[f] is None) else fmt(d[f]) for f in G.FIELDS]
    elif o is not None and file == "torsion":
        j = fmt(cast("SupportsFloat", o))
    elif o is not None:
        p = cast("dict[str, list[SupportsFloat]]", o)
        pla = [fmt(p["y"][0]), fmt(p["x"][0]), fmt(p["x"][1]),
               fmt(p["y"][1]), fmt(p["x"][2]), fmt(p["y"][2])]
    return [*sec, j, *pla]


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--upstream-src", default=None)
    args = ap.parse_args()
    upstream = "none"
    if args.upstream_src:
        print("SKIPPED: route X upstream call "
              "(the upstream of PROVENANCE.md is a textbook and two oracle tools)")
    gen = "tools/sverif/fresh_points.py"
    note = ("# values: route O of tools/oracle/gen_fixtures.py row_of (mpmath 60 digits), "
            "17 significant digits; k: the fixture rule; upstream: '-' (no upstream module)")
    lines = [f"# generator: {gen} {args.date} mpmath {mpmath.__version__} upstream {upstream}",
             note,
             "\t".join(COLUMNS)]
    clashes = 0
    route_s = 0
    route_x: list[float] = []
    for kind in ("f64", "f32"):
        known = {name: {tuple(p) for p in ps} for name, ps in fixture_rows(kind).items()}
        stats = {"s_rows": 0, "x_rows": 0, "x_max": 0.0, "near": 0, "naive": {}}
        for name, it in G.ITEMS.items():
            seen: set[tuple[float, ...]] = set()
            n = 0
            for p0 in candidates(name, fixture_rows(kind).get(name, []), kind):
                p = [G.rnd(v, kind) for v in p0]
                key = tuple(p)
                if key in known.get(name, set()) or key in seen:
                    clashes += 1
                    continue
                seen.add(key)
                try:
                    row = G.row_of(it["file"], name, p, kind, stats)
                except G.NearLimitError:
                    continue
                err, o, k = row
                if name == "torsion_rectangle" and err == "-":
                    route_s_torsion_rectangle(p, o)
                    route_s += 1
                if name == "polygon" and err == "-" and kind == "f64":
                    rev = [c for i in range(len(p) - 2, -1, -2) for c in p[i:i + 2]]
                    route_x += [route_x_polygon(p, o), route_x_polygon(rev, o)]
                n += 1
                lines.append("\t".join([name, f"{name}-s{n:02d}", kind, G.params_text(p, kind),
                                        G.mask_of(name, p), err, *values(it["file"], o),
                                        "-" if k is None else str(k), "-"]))
        if kind == "f64":
            extra = moment_rows(kind) + warping_rows(kind) + spec_rows(kind)
            lines += ["\t".join(r) for r in extra]
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    rel = out.relative_to(ROOT)
    print(f"{rel}: {len(lines) - 3} rows; {clashes} candidates dropped (fixture or repeat)")
    print(f"route S (mpmath.nsum) equals route O to 17 digits at {route_s} torsion_rectangle rows")
    print(f"route X (numpy float64 polygon sums) equals route O to 1e-9 relative at "
          f"{len(route_x) // 2} f64 polygon rows (max {max(route_x, default=0.0):.2g})")


if __name__ == "__main__":
    main()
