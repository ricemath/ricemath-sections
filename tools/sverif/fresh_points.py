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
from typing import TYPE_CHECKING, SupportsFloat, cast

if TYPE_CHECKING:
    from collections.abc import Mapping, Sequence

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

G = importlib.import_module("gen_fixtures")
mpmath = importlib.import_module("mpmath")

PLA = ["p_zpx", "p_zpy", "x_pna", "y_pna", "x_scale", "y_scale"]
COLUMNS = ["item", "case", "kind", "params", "mask", "error", *G.FIELDS, "j", *PLA, "k", "upstream"]
FACTORS = (1.13, 0.77)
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


def candidates(name: str, rows: list[list[float]]) -> list[list[float]]:
    """3 to 6 new inputs per item: scaled fixture rows and the regime points."""
    good = [p for p in rows if p]
    picks = [good[0], good[len(good) // 2], good[-1]] if good else []
    out = [scaled(name, picks[0], FACTORS[1])] if picks else []
    out += [scaled(name, p, FACTORS[0]) for p in picks]
    if name in ANGLES and good:
        out += [[good[0][0] * FACTORS[0], a] for a in ANGLES[name]]
    if name == "hollow_circle":
        out.append([1.0, 1e-4])
    return out


def fmt(v: SupportsFloat | None) -> str:
    """17 significant digits, '-' for none."""
    return "-" if v is None else f"{float(v):.17g}"


def values(file: str, o: object) -> list[str]:
    """Return the value columns of one row."""
    sec, j, pla = ["-"] * len(G.FIELDS), "-", ["-"] * len(PLA)
    if o is not None and file == "sections":
        d = cast("Mapping[str, SupportsFloat | None]", o)
        sec = ["*" if (f == "theta" and d[f] is None) else fmt(d[f]) for f in G.FIELDS]
    elif o is not None and file == "torsion":
        j = fmt(cast("SupportsFloat", o))
    elif o is not None:
        p = cast("Mapping[str, Sequence[SupportsFloat]]", o)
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
    for kind in ("f64", "f32"):
        known = {name: {tuple(p) for p in ps} for name, ps in fixture_rows(kind).items()}
        stats = {"s_rows": 0, "x_rows": 0, "x_max": 0.0, "near": 0, "naive": {}}
        for name, it in G.ITEMS.items():
            seen: set[tuple[float, ...]] = set()
            n = 0
            for p0 in candidates(name, fixture_rows(kind).get(name, [])):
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
                n += 1
                lines.append("\t".join([name, f"{name}-s{n:02d}", kind, G.params_text(p, kind),
                                        G.mask_of(name, p), err, *values(it["file"], o),
                                        "-" if k is None else str(k), "-"]))
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    rel = out.relative_to(ROOT)
    print(f"{rel}: {len(lines) - 3} rows; {clashes} candidates dropped (fixture or repeat)")


if __name__ == "__main__":
    main()
