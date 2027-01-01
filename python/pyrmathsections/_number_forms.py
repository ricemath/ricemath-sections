"""Select existing numeric forms without importing optional number packages."""

import functools
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from collections.abc import Iterable
    from typing import SupportsFloat

from ._number_forms_generated import PARAMETERS, ROWS

_INDEX = {row["function"]: row for row in ROWS}
_SEQUENCES = {"vertices", "nodes", "segments", "parts", "params"}
_RECORDS = {
    "moments": ("ixx", "iyy", "ixy"),
    "parts": ("params", "dx", "dy", "angle", "weight"),
}


def _leaves(value: object, parameter: str) -> list[object]:
    """Find real values, leaving integer topology and shape identifiers alone."""
    if parameter in {"sides", "triangles"}:
        if isinstance(value, bool):
            msg = "bool is not a number input"
            raise TypeError(msg)
        return []
    if isinstance(value, (list, tuple)) or (parameter in _SEQUENCES and hasattr(value, "__iter__")):
        items: Iterable[object] = cast("Iterable[object]", value)
        return [leaf for item in items for leaf in _leaves(item, parameter)]
    if parameter in _RECORDS:
        return [
            leaf for field in _RECORDS[parameter] for leaf in _leaves(getattr(value, field), field)
        ]
    return [value]


def _real(value: object, *, ratio: bool, single: bool) -> object:
    """Convert exact inputs once and refuse silent loss of integer bits."""
    if isinstance(value, bool):
        msg = "bool is not a number input"
        raise TypeError(msg)
    if isinstance(value, Fraction):
        if not ratio:
            msg = "this input has no ratio form; see Number types"
            raise TypeError(msg)
        if value.denominator == 1:
            return _real(value.numerator, ratio=ratio, single=single)
        return _real(float(value), ratio=ratio, single=single)
    if isinstance(value, int):
        try:
            converted = float(value)
        except OverflowError as error:
            msg = "integer is not representable as f64"
            raise ValueError(msg) from error
        if converted != value:
            msg = "integer is not representable as f64"
            raise ValueError(msg)
        return _real(converted, ratio=ratio, single=single)
    if single:
        number: SupportsFloat = cast("SupportsFloat", value)
        converted = float(number)
        if math.isfinite(converted) and abs(converted) > float.fromhex("0x1.fffffep127"):
            msg = "value is outside the range of f32"
            raise ValueError(msg)
        return converted
    return value


def _convert(value: object, parameter: str, *, ratio: bool, single: bool) -> object:
    """Rebuild caller records and sequences only when numeric conversion is needed."""
    if parameter in {"sides", "triangles"}:
        return value
    if isinstance(value, (list, tuple)) or (parameter in _SEQUENCES and hasattr(value, "__iter__")):
        items: Iterable[object] = cast("Iterable[object]", value)
        return [_convert(item, parameter, ratio=ratio, single=single) for item in items]
    if parameter in _RECORDS:
        fields = {
            field: _convert(getattr(value, field), field, ratio=ratio, single=single)
            for field in _RECORDS[parameter]
        }
        if parameter == "parts":
            fields = {"shape": value.shape, **fields}  # type: ignore[attr-defined]
        return type(value)(**fields)
    return _real(value, ratio=ratio, single=single)


def _wrap(
    name: str,
    plain: Callable[..., object],
    single_call: Callable[..., object],
    *,
    forced_single: bool = False,
) -> Callable[..., object]:
    """Add type selection while preserving the binding's public signature."""
    signature = inspect.signature(plain)
    row = _INDEX.get(name)
    ratio = row is not None and row["ratio"] != "-" and name != "torsion_thin_wall_closed"

    @functools.wraps(plain)
    def dispatch(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = [v for key, value in bound.arguments.items() for v in _leaves(value, key)]
        numpy = sys.modules.get("numpy")
        float32 = getattr(numpy, "float32", None)
        selection = [
            v
            for key, value in bound.arguments.items()
            if key != "moments"
            for v in _leaves(value, key)
        ] or values
        single = forced_single or (
            bool(selection) and float32 is not None and all(type(v) is float32 for v in selection)
        )
        needs_conversion = single or any(isinstance(v, (int, Fraction)) for v in values)
        if any(hasattr(v, "nominal") and hasattr(v, "std_dev") for v in values):
            return plain(*args, **kwargs)
        if needs_conversion:
            bound.arguments.update(
                {
                    key: _convert(value, key, ratio=ratio, single=single)
                    for key, value in bound.arguments.items()
                }
            )
            return (single_call if single else plain)(*bound.args, **bound.kwargs)
        return plain(*args, **kwargs)

    return dispatch


def _install(namespace: dict[str, object]) -> None:
    """Install generated signatures using each backend's existing computing functions."""
    for name in PARAMETERS:
        if name in namespace and name + "_f32" in namespace:
            namespace[name + "_f32"] = _wrap(
                name,
                cast("Callable[..., object]", namespace[name + "_f32"]),
                cast("Callable[..., object]", namespace[name + "_f32"]),
                forced_single=True,
            )
            namespace[name] = _wrap(
                name,
                cast("Callable[..., object]", namespace[name]),
                cast("Callable[..., object]", namespace[name + "_f32"]),
            )
