# Copyright (c) 2026 Kevin J. Rice
"""Exceptions decoded from stateless C error codes."""

from collections.abc import Sequence

from ._native import ERROR_DETAIL


class SectionsError(Exception):
    """A failed native calculation with its status and diagnostic fields."""

    def __init__(
        self,
        status: int,
        status_name: str,
        name: str,
        reason: str = "",
        count: int = 0,
    ) -> None:
        self.status: int = status
        self.status_name: str = status_name
        self.name: str = name
        self.reason: str = reason
        self.count: int = count
        super().__init__(f"{status_name}: {name} {reason}".strip())


class InvalidInputError(SectionsError, ValueError):
    """An input violates the geometry's constraints."""


class TooFewVerticesError(SectionsError, ValueError):
    """A polygon has fewer than three vertices."""


class ZeroAreaError(SectionsError, ValueError):
    """The resulting area is zero."""


class OutOfRangeError(SectionsError, ArithmeticError):
    """A result exceeds the floating point range."""


def check(
    code: int, argument_names: Sequence[str], detail: ERROR_DETAIL | None = None
) -> None:
    """Decode only the supplied code and C argument names, then raise."""
    if code:
        status = code & 255
        position = (code >> 8) - 1
        name = argument_names[position] if 0 <= position < len(argument_names) else ""
        names = (
            "ok",
            "invalid_input",
            "too_few_vertices",
            "zero_area",
            "out_of_range",
            "null_pointer",
            "panic",
            "unknown_error",
        )
        status_name = names[status] if status < len(names) else "unknown"
        error_type = {
            1: InvalidInputError,
            2: TooFewVerticesError,
            3: ZeroAreaError,
            4: OutOfRangeError,
        }.get(status, SectionsError)
        if detail is None:
            raise error_type(
                status, status_name, "" if error_type is OutOfRangeError else name
            )
        name = detail.field.decode() or name
        raise error_type(
            status,
            status_name,
            name,
            detail.reason.decode(),
            detail.found if detail.set & 2 else 0,
        )
