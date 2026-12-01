"""Exceptions preserving the calling thread's C error record."""

import ctypes as ct

from ._native import ERROR, LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError


class SectionsError(Exception):
    """A failed native calculation with its status and diagnostic fields."""

    def __init__(self, status: int, record: ct.Structure) -> None:
        self.status = status
        self.status_name = LIB.rm_sections_status_name(status).decode()
        self.name = record.name.decode()
        self.reason = record.reason.decode()
        self.count = record.count
        super().__init__(f"{self.status_name}: {self.name} {self.reason}".strip())


class InvalidInputError(SectionsError, ValueError):
    """An input violates the geometry's constraints."""


class TooFewVerticesError(SectionsError, ValueError):
    """A polygon has fewer than three vertices."""


class ZeroAreaError(SectionsError, ValueError):
    """The resulting area is zero."""


class OutOfRangeError(SectionsError, ArithmeticError):
    """A result exceeds the floating point range."""


def check(status: int) -> None:
    """Copy the native error immediately, then raise its Python counterpart."""
    if status:
        record = ERROR()
        LIB.rm_sections_last_error(ct.byref(record))
        error_type = {
            1: InvalidInputError,
            2: TooFewVerticesError,
            3: ZeroAreaError,
            4: OutOfRangeError,
        }.get(status, SectionsError)
        raise error_type(status, record)
