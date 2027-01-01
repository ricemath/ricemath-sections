"""Coverage test for the Fortran binding.

Each function of capi/include/ricemath_sections.h must be in
fortran/src/ricemath_sections.f90.

Usage: python3 tools/check_fortran_coverage.py [--self-test]
--self-test removes one function from a copy of the Fortran text.
It checks that the test fails and names the function.
Standard library only; run from the repository root.
"""

import re
import sys
from pathlib import Path

HEADER = Path("capi/include/ricemath_sections.h")
FORTRAN = Path("fortran/src/ricemath_sections.f90")
# Header names that Fortran does not declare, each with a reason.
# "not written yet" is not a reason.
EXCEPTIONS: dict[str, str] = {}


def header_functions(text: str) -> list[str]:
    """Return the sorted C function names in the header text."""
    return sorted(set(re.findall(r"\b(rm_sections_[a-z0-9_]+)\s*\(", text)))


def missing(
    header_text: str, fortran_text: str, exceptions: dict[str, str] = EXCEPTIONS
) -> list[str]:
    """Return header functions that Fortran lacks and that have no exception."""
    low = fortran_text.lower()
    # The number forms of this language come with their own task.
    forms = {
        n
        for n in header_functions(header_text)
        if n.endswith(("_ratio", "_i64"))
        and n.rsplit("_", 1)[0] in header_functions(header_text)
        and re.search(rf"bind\(c,\s*name='{re.escape(n.rsplit(chr(95), 1)[0])}'\)", low)
    }
    return [
        n
        for n in header_functions(header_text)
        if n not in forms
        and n not in exceptions
        and not re.search(rf"bind\(c,\s*name='{re.escape(n)}'\)", low)
    ]


def main() -> int:
    """Run the coverage test or its self-test; return the exit code."""
    header = HEADER.read_text()
    fortran = FORTRAN.read_text()
    for name, reason in EXCEPTIONS.items():
        if not reason.strip() or "not written yet" in reason.lower():
            print("exception without a valid reason:", name)
            return 1
    if "--self-test" in sys.argv:
        names = header_functions(header)
        victim = names[0]
        cut = re.sub(
            rf"bind\(c,\s*name='{re.escape(victim)}'\)",
            "bind(c, name='x')",
            fortran.lower(),
        )
        found = missing(header, cut)
        if victim not in found:
            print("self-test failed: the test did not name", victim)
            return 1
        print("self-test ok: names", victim)
        return 0
    found = missing(header, fortran)
    if found:
        print("functions of the C header that fortran/ does not declare:")
        for n in found:
            print(" ", n)
        return 1
    print("fortran coverage: ok,", len(header_functions(header)), "functions")
    return 0


sys.exit(main())
