#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a triangle mesh, the FEM functions agree with the closed forms checked by the Rust tests."""

import pyrmathsections as sections
import pytest

TOLERANCE = 0.01
TORSION_TOLERANCE = 0.03


def rectangle(
    width: float,
    height: float,
    nx: int,
    ny: int,
) -> tuple[list[tuple[float, float]], list[tuple[int, int, int]]]:
    """Return nodes and triangles of a structured mesh of a rectangle."""
    nodes = [(width * i / nx, height * j / ny) for j in range(ny + 1) for i in range(nx + 1)]
    triangles = []
    for j in range(ny):
        for i in range(nx):
            a = j * (nx + 1) + i
            b, c, d = a + 1, a + nx + 1, a + nx + 2
            triangles += [(a, b, d), (a, d, c)]
    return nodes, triangles


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("nu", [0.0, 0.3])
def test_cowper_rectangle(suffix: str, nu: float) -> None:
    """Given a 1 by 2 rectangle, Cowper's shear coefficient is 10(1+nu)/(12+11nu)."""
    nodes, triangles = rectangle(1.0, 2.0, 8, 16)
    result = getattr(sections, "shear_areas_cowper" + suffix)(nodes, triangles, nu)
    expected = 10 * (1 + nu) / (12 + 11 * nu)
    assert result.ky == pytest.approx(expected, rel=TOLERANCE)
    assert result.kz == pytest.approx(expected, rel=TOLERANCE)
    assert result.asy == pytest.approx(result.ky * 2.0, rel=1e-4)


def test_pilkey_rectangle() -> None:
    """Given a rectangle and nu = 0, the energy shear coefficient is 5/6."""
    nodes, triangles = rectangle(1.0, 2.0, 8, 16)
    result = sections.shear_areas_pilkey(nodes, triangles, 0.0)
    assert result.ky == pytest.approx(5 / 6, rel=TOLERANCE)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_torsion_warping_centre(suffix: str) -> None:
    """Given a rectangle, J is near the closed form, Cw is small and the centre is the middle."""
    nodes, triangles = rectangle(1.0, 2.0, 8, 16)
    torsion = getattr(sections, "torsion_constant_fem" + suffix)(nodes, triangles)
    exact = getattr(sections, "torsion_rectangle" + suffix)(1.0, 2.0)
    assert torsion == pytest.approx(exact, rel=TORSION_TOLERANCE)
    warping = getattr(sections, "warping_constant_fem" + suffix)(nodes, triangles)
    assert 0.0 <= warping < 0.05 * exact
    x, y = getattr(sections, "shear_centre_trefftz" + suffix)(nodes, triangles)
    assert x == pytest.approx(0.5, abs=1e-3)
    assert y == pytest.approx(1.0, abs=1e-3)


def test_errors() -> None:
    """Given a bad triangle index or Poisson's ratio, a typed error is raised."""
    nodes, triangles = rectangle(1.0, 1.0, 2, 2)
    with pytest.raises(sections.InvalidInputError):
        sections.torsion_constant_fem(nodes, [(0, 1, 99)])
    with pytest.raises(sections.InvalidInputError):
        sections.shear_areas_cowper(nodes, triangles, 0.7)
