"""Check number selection at the public Python boundary."""

from fractions import Fraction

import pyrmathsections as sections
import pytest


def test_large_integer_refused() -> None:
    """Given an inexact integer, when a rounded form runs, then conversion fails."""
    with pytest.raises(ValueError, match="representable"):
        sections.torsion_circle(2**53 + 1)


def test_fraction_and_boolean() -> None:
    """Given exact inputs or bool, when called, then dispatch converts or refuses."""
    assert sections.torsion_circle(Fraction(2)) == sections.torsion_circle(2.0)
    with pytest.raises(TypeError, match="bool"):
        sections.torsion_circle(diameter=True)
