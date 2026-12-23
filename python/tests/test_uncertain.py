# Copyright (c) 2026 Kevin J. Rice
"""Given numbers with an uncertainty, the plain functions give the plain value and a std_dev."""

# pyright: reportOperatorIssue=false, reportAttributeAccessIssue=false

import itertools
import math
import sys
import warnings
from pathlib import Path

import pytest

import pyrmathsections as sections

REFERENCE = (
    Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"
)
COUNTER = itertools.count()


class Lin:
    """A test number: a linear form of independent base variables with the number attributes."""

    def __init__(
        self, nominal: float, coef: dict[int, float], sd: dict[int, float]
    ) -> None:
        """Keep the nominal value, the coefficient and the deviation of each base variable."""
        self.nominal, self.coef, self.sd = nominal, coef, sd

    @classmethod
    def make(cls, nominal: float, std_dev: float) -> "Lin":
        """Make one new independent number."""
        name = next(COUNTER)
        return cls(nominal, {name: 1.0}, {name: std_dev})

    @property
    def std_dev(self) -> float:
        """Return the standard deviation of the linear form."""
        return math.sqrt(sum((c * self.sd[k]) ** 2 for k, c in self.coef.items()))

    def covariance(self, other: "Lin") -> float:
        """Return the covariance with another linear form."""
        return sum(
            c * other.coef.get(k, 0.0) * self.sd[k] ** 2 for k, c in self.coef.items()
        )

    def combine(
        self, other: "Lin | float", nominal: float, ca: float, cb: float
    ) -> "Lin":
        """Return ca * self + cb * other with the given nominal value."""
        other = other if isinstance(other, Lin) else Lin(other, {}, {})
        coef = {k: ca * c for k, c in self.coef.items()}
        for k, c in other.coef.items():
            coef[k] = coef.get(k, 0.0) + cb * c
        return Lin(nominal, coef, self.sd | other.sd)

    @staticmethod
    def value_of(other: "Lin | float") -> float:
        """Return the nominal value of a number of either kind."""
        return other.nominal if isinstance(other, Lin) else other

    def __add__(self, other: "Lin | float") -> "Lin":
        """Add."""
        return self.combine(other, self.nominal + self.value_of(other), 1.0, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Lin | float") -> "Lin":
        """Subtract."""
        return self.combine(other, self.nominal - self.value_of(other), 1.0, -1.0)

    def __rsub__(self, other: float) -> "Lin":
        """Subtract from a plain number."""
        return self.combine(other, other - self.nominal, -1.0, 1.0)

    def __mul__(self, other: "Lin | float") -> "Lin":
        """Multiply."""
        n = self.value_of(other)
        return self.combine(other, self.nominal * n, n, self.nominal)

    __rmul__ = __mul__


class NegativeStd(Lin):
    """A test number whose std_dev is negative."""

    @property
    def std_dev(self) -> float:
        """Return a bad value."""
        return -1.0


def reference(name: str) -> list[tuple[list[float], list[float]]]:
    """Rows (inputs, gradient) of one function and its first output."""
    rows = []
    for line in REFERENCE.read_text().splitlines()[1:]:
        function, _output, inputs, gradient = line.split("\t")
        if function == name:
            rows.append(
                (
                    [float(v) for v in inputs.split(",")],
                    [float(v) for v in gradient.split(",")],
                ),
            )
    return rows


def test_plain_call_has_no_uncertainty_dependency() -> None:
    """Given plain numbers, when called, then the types are the plain ones."""
    result = sections.torsion_circle(10.0)
    assert type(result) is float
    assert "pyrmathuncertain" not in sys.modules
    assert (
        type(sections.shift(sections.Moments(5.0, 2.0, 0.5), 3.0, 1.0, 2.0))
        is sections.Moments
    )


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
def test_torsion_value_bits_and_std_dev_match_the_reference(
    name: str, suffix: str
) -> None:
    """Given each reference row, when uncertain, then value bits and std_dev agree."""
    function = getattr(sections, name + suffix)
    for inputs, gradient in reference(name):
        std = [1e-4 * abs(v) for v in inputs]
        result = function(*(Lin.make(v, s) for v, s in zip(inputs, std, strict=True)))
        assert result.nominal == function(*inputs)
        expected = math.sqrt(
            sum((g * s) ** 2 for g, s in zip(gradient, std, strict=True))
        )
        assert result.std_dev == pytest.approx(expected, rel=1e-4 if suffix else 1e-9)


def test_one_input_in_two_calls_keeps_its_correlation() -> None:
    """Given one input in two calls, when subtracted, then the std_dev is the combined one."""
    a = Lin.make(10.0, 0.1)
    same = sections.torsion_circle(a) - sections.torsion_circle(a)
    assert same.std_dev == pytest.approx(0.0, abs=1e-9)
    other = sections.torsion_circle(a) - sections.torsion_circle(Lin.make(10.0, 0.1))
    assert other.std_dev == pytest.approx(math.sqrt(2) * 392.69908169872414 * 0.1)


def test_two_linked_inputs_of_one_call_use_their_correlation() -> None:
    """Given one number in two arguments, when called, then the correlation is used."""
    a = Lin.make(10.0, 0.1)
    # A square is at the seam of the formula, so the independent call gives the near_limit warning.
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        linked = sections.torsion_rectangle(a, a)
    with pytest.warns(sections.NearLimitWarning):
        independent = sections.torsion_rectangle(
            Lin.make(10.0, 0.1), Lin.make(10.0, 0.1)
        )
    assert linked.nominal == sections.torsion_rectangle(10.0, 10.0)
    assert linked.std_dev > independent.std_dev


def test_moments_have_an_uncertain_value_in_each_field() -> None:
    """Given an uncertain moment, when shifted, then each field is an uncertain number."""
    moments = sections.Moments(Lin.make(5.0, 0.1), 2.0, 0.5)  # type: ignore[arg-type]
    result = sections.shift(moments, 3.0, 1.0, 2.0)
    plain = sections.shift(sections.Moments(5.0, 2.0, 0.5), 3.0, 1.0, 2.0)
    assert result.ixx.nominal == plain.ixx
    assert result.ixx.std_dev == pytest.approx(0.1)
    assert result.unavailable == {}
    assert "unavailable" in repr(result)
    turned = sections.rotate(moments, Lin.make(0.3, 0.01))
    assert turned.ixx.std_dev > 0.0


def test_near_limit_warns_and_names_the_input() -> None:
    """Given an input near its limit, when called, then the result comes with a warning."""
    with pytest.warns(sections.NearLimitWarning, match="diameter") as seen:
        result = sections.torsion_circle(Lin.make(0.05, 0.03))
    assert issubclass(seen[0].category, UserWarning)
    assert result.nominal == sections.torsion_circle(0.05)


def test_errors_name_the_input() -> None:
    """Given a bad nominal value or std_dev, when called, then the binding raises an error."""
    with pytest.raises(sections.InvalidInputError):
        sections.torsion_circle(Lin.make(-1.0, 0.1))
    bad = NegativeStd(10.0, {0: 1.0}, {0: 1.0})
    with pytest.raises(sections.SectionsError, match="std_dev"):
        sections.torsion_circle(bad)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        sections.torsion_circle(Lin.make(10.0, 0.0))
