#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native results, Python returns the same geometry and input errors."""

import pytest
import ricemath_sections as sections


def test_pipe() -> None:
    """Given the documented pipe, its formatted fields match the C example."""
    pipe = sections.hollow_circle(100.0, 5.0)
    actual = " ".join(
        format(getattr(pipe, name), ".17g") for name in ("area", "ixx", "zx_top", "zpx")
    )
    if actual != "1492.2565104551518 1688115.1774523905 33762.303549047814 45166.666666666664":
        pytest.fail(actual)


@pytest.mark.parametrize("value", [0.0, -1.0, float("nan"), float("inf")])
def test_invalid(value: float) -> None:
    """Given bad dimensions, the first parameter and C reason survive."""
    with pytest.raises(sections.InvalidInputError) as caught:
        sections.rectangle(value, -6.0)
    error = caught.value
    if (error.status, error.status_name, error.name, error.reason) != (
        1,
        "invalid_input",
        "width",
        "must be finite and greater than 0",
    ):
        pytest.fail(str(error))
