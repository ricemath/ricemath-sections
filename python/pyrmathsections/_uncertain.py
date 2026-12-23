# Copyright (c) 2026 Kevin J. Rice
"""Numbers with an uncertainty for the functions that docs/uncertainty-scope.md marks in scope.

The plain call is not changed. A call takes this path only when an argument is not a plain number
and has the attributes `nominal` and `std_dev` (for example pyrmathuncertain.Uncertain). This
module does not import an uncertainty package. The result is made with the operators of the
caller's objects: value + sum of g[i] * (x[i] - x[i].nominal), so that every correlation between
the inputs is kept. The C function with the ending _propagate gives value, gradient and notes.
"""

import ctypes as ct
import functools
import math
import warnings
from collections.abc import Callable, Sequence
from dataclasses import dataclass, field
from importlib import import_module
from typing import cast

# name: (inputs in the order of the plain function, output fields)
SPECS: dict[str, tuple[tuple[str, ...], tuple[str, ...]]] = {
    "torsion_circle": (("diameter",), ("j",)),
    "torsion_hollow_circle": (("diameter", "thickness"), ("j",)),
    "torsion_ellipse": (("width", "height"), ("j",)),
    "torsion_equilateral_triangle": (("side",), ("j",)),
    "torsion_rectangle": (("width", "height"), ("j",)),
    "shift": (("ixx", "iyy", "ixy", "area", "dx", "dy"), ("ixx", "iyy", "ixy")),
    "rotate": (("ixx", "iyy", "ixy", "angle"), ("ixx", "iyy", "ixy")),
}
# The plain parameters. A Moments argument stands for ixx, iyy and ixy.
PARAMETERS: dict[str, tuple[str, ...]] = {
    "shift": ("moments", "area", "dx", "dy"),
    "rotate": ("moments", "angle"),
}
NOTE_NEAR_LIMIT = 1
NOTE_UNAVAILABLE = 2
BAD_STD_DEV = 8
UNAVAILABLE = 10
FAST = (int, float)


class NearLimitWarning(UserWarning):
    """An input is within 2 standard deviations of its limit; the result is complete."""


@dataclass(frozen=True)
class UncertainMoments:
    """Second moments with uncertain values; `unavailable` maps a field name to the reason."""

    ixx: object
    iyy: object
    ixy: object
    unavailable: dict[str, str] = field(default_factory=dict, compare=False)


for _cls in (UncertainMoments, NearLimitWarning):
    type.__setattr__(_cls, "__module__", "pyrmathsections")


def has_uncertainty(x: object) -> bool:
    """Tell if x has the number attributes. This runs only after the plain path found no number."""
    return hasattr(x, "nominal") and hasattr(x, "std_dev")


def inputs_of(
    name: str, args: Sequence[object], kwargs: dict[str, object]
) -> list[object] | None:
    """Give the inputs in the order of the plain function, or None when they do not fit."""
    parameters = PARAMETERS.get(name, SPECS[name][0])
    if len(args) > len(parameters) or set(kwargs) - set(parameters):
        return None
    bound = dict(zip(parameters, args, strict=False)) | kwargs
    if set(bound) != set(parameters):
        return None
    flat: list[object] = []
    for parameter in parameters:
        value = bound[parameter]
        if parameter == "moments":
            try:
                flat += [value.ixx, value.iyy, value.ixy]  # type: ignore[attr-defined]
            except AttributeError:
                return None
        else:
            flat.append(value)
    return flat


def covariance(a: object, b: object) -> float:
    """Ask the type of the caller for a covariance; 0 when it has none."""
    method = getattr(a, "covariance", None)
    if not callable(method):
        return 0.0
    try:
        value = float(cast("float", method(b)))
    except (TypeError, ValueError, ArithmeticError):
        return 0.0
    return value if math.isfinite(value) else 0.0


def correlation(flat: Sequence[object], std: Sequence[float]) -> list[float] | None:
    """Return the n x n row-major matrix, or None when no two inputs are correlated."""
    n = len(flat)
    matrix = [1.0 if i == j else 0.0 for i in range(n) for j in range(n)]
    found = False
    for i in range(n):
        for j in range(i + 1, n):
            if not (has_uncertainty(flat[i]) and has_uncertainty(flat[j])):
                continue
            if not (0.0 < std[i] < math.inf and 0.0 < std[j] < math.inf):
                continue
            r = max(-1.0, min(1.0, covariance(flat[i], flat[j]) / (std[i] * std[j])))
            if r != 0.0:
                matrix[i * n + j] = matrix[j * n + i] = r
                found = True
    return matrix if found else None


def fail(status: int, name: str, reason: str, detail_count: int = 0) -> Exception:
    """Make the error class of the binding for one C status."""
    package = import_module("pyrmathsections")
    _errors = import_module("._errors", __package__)

    kind = status & 255
    status_name = {BAD_STD_DEV: "invalid_input", UNAVAILABLE: "unavailable"}.get(kind)
    if status_name is None:
        try:
            _errors.check(status, [name], None)
        except _errors.SectionsError as error:
            return error
        return _errors.SectionsError(status, "unknown", name, reason)
    cls = package.InvalidInputError if kind == BAD_STD_DEV else package.SectionsError
    try:
        return cls(status, status_name, name, reason, detail_count)
    except TypeError:  # a compiled class with another constructor
        return cls(f"{status_name}: {name} {reason}".strip())


def propagate(
    base: str,
    suffix: str,
    flat: Sequence[object],
) -> tuple[list[float], list[list[float]], list[int], list[float]]:
    """Call the C function; give values, gradient rows, notes and the nominal inputs."""
    native = import_module("._native", __package__)  # loads the C library only now
    ERROR_DETAIL, LIB = native.ERROR_DETAIL, native.LIB

    names, outputs = SPECS[base]
    n, m = len(names), len(outputs)
    scalar = ct.c_float if suffix else ct.c_double
    nominal = [float(x.nominal) if has_uncertainty(x) else float(x) for x in flat]  # type: ignore[attr-defined]
    std = [float(x.std_dev) if has_uncertainty(x) else 0.0 for x in flat]  # type: ignore[attr-defined]
    matrix = correlation(flat, std) if sum(map(has_uncertainty, flat)) > 1 else None
    out_value, out_std = (scalar * m)(), (scalar * m)()
    out_note, out_grad = (ct.c_int32 * m)(), (scalar * (m * n))()
    function = getattr(LIB, f"rm_sections_{base}{suffix}_propagate")
    detail = ERROR_DETAIL()
    status = function(
        (scalar * n)(*nominal),
        (scalar * n)(*std),
        (scalar * (n * n))(*matrix) if matrix else None,
        out_value,
        out_std,
        out_note,
        out_grad,
        ct.byref(detail),
    )
    if status:
        position = (status >> 8) - 1
        name = detail.field.decode() or (names[position] if 0 <= position < n else "")
        raise fail(status, name, detail.reason.decode())
    grad = [[float(out_grad[k * n + j]) for j in range(n)] for k in range(m)]
    return [float(v) for v in out_value], grad, list(out_note), nominal


def uncertain_call(base: str, suffix: str, flat: Sequence[object]) -> object:
    """Run one in-scope function on inputs of which some have an uncertainty."""
    names, outputs = SPECS[base]
    values, grad, notes, nominal = propagate(base, suffix, flat)
    results: list[object] = []
    unavailable: dict[str, str] = {}
    for k, output in enumerate(outputs):
        kind, where = notes[k] & 255, names[max(0, (notes[k] >> 8) - 1)]
        if kind == NOTE_UNAVAILABLE:
            unavailable[output] = (
                f"the output jumps across a formula change near {where}"
            )
            results.append(None)
            continue
        if kind == NOTE_NEAR_LIMIT:
            text = f"near_limit: {where} is within 2 standard deviations of its limit"
            warnings.warn(NearLimitWarning(text), stacklevel=4)
        total: object = values[k]
        for j, x in enumerate(flat):
            if has_uncertainty(x):
                total = total + grad[k][j] * (x - nominal[j])  # type: ignore[operator]
        results.append(total)
    if len(unavailable) == len(outputs):
        reason = next(iter(unavailable.values()))
        raise fail(UNAVAILABLE, outputs[0], reason)
    if len(outputs) == 1:
        return results[0]
    return UncertainMoments(*results, unavailable=unavailable)


def wrap(base: str, suffix: str, plain: Callable[..., object]) -> Callable[..., object]:
    """Return plain with an extra path for uncertain arguments; the plain path is kept."""

    @functools.wraps(plain)
    def wrapper(*args: object, **kwargs: object) -> object:
        if not kwargs and all(type(a) in FAST for a in args):
            return plain(*args)
        flat = inputs_of(base, args, kwargs)
        if flat is not None and any(
            type(x) not in FAST and has_uncertainty(x) for x in flat
        ):
            return uncertain_call(base, suffix, flat)
        return plain(*args, **kwargs)

    return wrapper


def install(namespace: dict[str, object]) -> list[str]:
    """Wrap every in-scope function found in the namespace; return the new public names."""
    for base in SPECS:
        for suffix in ("", "_f32"):
            if base + suffix in namespace:
                namespace[base + suffix] = wrap(
                    base,
                    suffix,
                    cast("Callable[..., object]", namespace[base + suffix]),
                )
    return ["NearLimitWarning", "UncertainMoments"]
