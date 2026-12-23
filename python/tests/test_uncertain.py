#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given numbers with an uncertainty, the plain functions give the plain value and a std_dev."""

import itertools
import math
import sys
import warnings
from pathlib import Path

import pyrmathsections as sections
import pytest

REFERENCE = Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"
COUNTER = itertools.count()


class Lin:
    """A test number: a linear form of independent base variables with the number attributes."""

    def __init__(self, nominal, coef, sd):
        self.nominal, self.coef, self.sd = nominal, coef, sd

    @classmethod
    def make(cls, nominal, std_dev):
        name = next(COUNTER)
        return cls(nominal, {name: 1.0}, {name: std_dev})

    @property
    def std_dev(self):
        return math.sqrt(sum((c * self.sd[k]) ** 2 for k, c in self.coef.items()))

    def covariance(self, other):
        return sum(c * other.coef.get(k, 0.0) * self.sd[k] ** 2 for k, c in self.coef.items())

    def combine(self, other, nominal, ca, cb):
        other = other if isinstance(other, Lin) else Lin(other, {}, {})
        coef = {k: ca * c for k, c in self.coef.items()}
        for k, c in other.coef.items():
            coef[k] = coef.get(k, 0.0) + cb * c
        return Lin(nominal, coef, self.sd | other.sd)

    def value_of(self, other):
        return other.nominal if isinstance(other, Lin) else other

    def __add__(self, other):
        return self.combine(other, self.nominal + self.value_of(other), 1.0, 1.0)

    __radd__ = __add__

    def __sub__(self, other):
        return self.combine(other, self.nominal - self.value_of(other), 1.0, -1.0)

    def __rsub__(self, other):
        return self.combine(other, other - self.nominal, -1.0, 1.0)

    def __mul__(self, other):
        n = self.value_of(other)
        return self.combine(other, self.nominal * n, n, self.nominal)

    __rmul__ = __mul__


def reference(name):
    """Rows (inputs, gradient) of one function and its first output."""
    rows = []
    for line in REFERENCE.read_text().splitlines()[1:]:
        function, _output, inputs, gradient = line.split("\t")
        if function == name:
            rows.append(([float(v) for v in inputs.split(",")], [float(v) for v in gradient.split(",")]))
    return rows


def test_plain_call_has_no_uncertainty_dependency():
    result = sections.torsion_circle(10.0)
    assert type(result) is float
    assert "pyrmathuncertain" not in sys.modules
    assert type(sections.shift(sections.Moments(5.0, 2.0, 0.5), 3.0, 1.0, 2.0)) is sections.Moments


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    "name",
    [
        "torsion_circle",
        "torsion_hollow_circle",
        "torsion_ellipse",
        "torsion_equilateral_triangle",
        "torsion_rectangle",
    ],
)
def test_torsion_value_bits_and_std_dev_match_the_reference(name, suffix):
    function = getattr(sections, name + suffix)
    for inputs, gradient in reference(name):
        std = [1e-4 * abs(v) for v in inputs]
        result = function(*(Lin.make(v, s) for v, s in zip(inputs, std, strict=True)))
        assert result.nominal == function(*inputs)
        expected = math.sqrt(sum((g * s) ** 2 for g, s in zip(gradient, std, strict=True)))
        assert result.std_dev == pytest.approx(expected, rel=1e-4 if suffix else 1e-9)


def test_one_input_in_two_calls_keeps_its_correlation():
    a = Lin.make(10.0, 0.1)
    assert (sections.torsion_circle(a) - sections.torsion_circle(a)).std_dev == pytest.approx(0.0, abs=1e-9)
    independent = sections.torsion_circle(a) - sections.torsion_circle(Lin.make(10.0, 0.1))
    assert independent.std_dev == pytest.approx(math.sqrt(2) * 392.69908169872414 * 0.1)


def test_two_linked_inputs_of_one_call_use_their_correlation():
    a = Lin.make(10.0, 0.1)
    linked = sections.torsion_rectangle(a, a)
    gradient = sections.torsion_rectangle(Lin.make(10.0, 0.1), Lin.make(10.0, 0.1))
    assert linked.nominal == sections.torsion_rectangle(10.0, 10.0)
    assert linked.std_dev > gradient.std_dev


def test_moments_have_an_uncertain_value_in_each_field():
    moments = sections.Moments(Lin.make(5.0, 0.1), 2.0, 0.5)
    result = sections.shift(moments, 3.0, 1.0, 2.0)
    plain = sections.shift(sections.Moments(5.0, 2.0, 0.5), 3.0, 1.0, 2.0)
    assert result.ixx.nominal == plain.ixx
    assert result.ixx.std_dev == pytest.approx(0.1)
    assert result.unavailable == {}
    assert "unavailable" in repr(result)
    turned = sections.rotate(moments, Lin.make(0.3, 0.01))
    assert turned.ixx.std_dev > 0.0


def test_near_limit_warns_and_names_the_input():
    with pytest.warns(sections.NearLimitWarning, match="diameter") as seen:
        result = sections.torsion_circle(Lin.make(0.05, 0.03))
    assert issubclass(seen[0].category, UserWarning)
    assert result.nominal == sections.torsion_circle(0.05)


def test_errors_name_the_input():
    with pytest.raises(sections.InvalidInputError):
        sections.torsion_circle(Lin.make(-1.0, 0.1))
    bad = Lin.make(10.0, 1.0)
    bad.__class__ = type("Bad", (Lin,), {"std_dev": -1.0})
    with pytest.raises(sections.SectionsError, match="std_dev"):
        sections.torsion_circle(bad)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        sections.torsion_circle(Lin.make(10.0, 0.0))
