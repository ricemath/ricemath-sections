# Copyright (c) 2026 Kevin J. Rice
"""The six pyo3 open shapes agree with tests/fixtures/sections.tsv within its tolerance."""

import math
from pathlib import Path

import pytest

from pyrmathsections import _native_pyo3 as py

FIXTURE = Path(__file__).resolve().parents[3] / "tests" / "fixtures" / "sections.tsv"
SHAPES = ("i_shape", "i_shape_symmetric", "channel", "tee", "angle_equal", "z_shape")
EPS = 2.0**-52


def first_value_rows() -> tuple[list[str], dict[str, list[str]]]:
    """Return the header and the first value row (no error) of each shape."""
    lines = [line for line in FIXTURE.read_text(encoding="utf-8").splitlines() if line]
    rows = [line.split("\t") for line in lines if not line.startswith("#")]
    header, found = rows[0], {}
    for row in rows[1:]:
        if row[0] in SHAPES and row[4] == "-" and row[0] not in found:
            found[row[0]] = row
    return header, found


HEADER, ROWS = first_value_rows()


def tolerance(o: dict[str, float], field: str, k: float) -> float:
    """Return the allowed difference of one field (the checks line of the header)."""
    if field == "cx":
        return k * EPS * (abs(o["cx"]) + o["c_left"] + o["c_right"])
    if field == "cy":
        return k * EPS * (abs(o["cy"]) + o["c_bottom"] + o["c_top"])
    if field == "ixy":
        return k * EPS * o["polar"]
    if field == "i2":
        return k * EPS * o["i1"]
    return k * EPS * abs(o[field])


def mismatches(row: list[str], section: object) -> list[str]:
    """Return the fields of the section that are outside the fixture tolerance."""
    cells = dict(zip(HEADER, row, strict=True))
    k = float(cells["k"])
    fields = HEADER[5:-1]
    o = {f: float(cells[f]) for f in fields if cells[f] not in ("-", "*")}
    bad = []
    for field in fields:
        y = getattr(section, field)
        if cells[field] == "-":
            if y is not None:
                bad.append(f"{field}: {y} is not None")
            continue
        if cells[field] == "*":
            continue
        diff, limit = difference(o, field, y, k)
        if not diff <= limit:
            bad.append(f"{field}: {y} vs {o[field]} (limit {limit})")
    return bad


def difference(
    o: dict[str, float], field: str, y: float, k: float
) -> tuple[float, float]:
    """Return the measured difference of one field and its limit."""
    if field == "r2":
        return abs(y * y - o["r2"] ** 2), k * EPS * o["r1"] ** 2
    if field == "theta":
        d = y - o["theta"]
        diff = abs(d - math.pi * round(d / math.pi))
        return diff, k * EPS * (1 + (o["i1"] + o["i2"]) / (o["i1"] - o["i2"]))
    return abs(y - o[field]), tolerance(o, field, k)


def test_each_shape_has_a_value_row() -> None:
    """Given the fixture, each of the six shapes has a value row."""
    missing = [s for s in SHAPES if s not in ROWS]
    if missing:
        pytest.fail(f"no value row for {missing}")


@pytest.mark.parametrize("name", SHAPES)
def test_shape_matches_fixture(name: str) -> None:
    """Given the first value row of a shape, the pyo3 call gives its values."""
    row = ROWS[name]
    args = [float(p) for p in row[2].split(",")]
    bad = mismatches(row, getattr(py, name)(*args))
    if bad:
        pytest.fail(f"{row[1]}: {bad}")
