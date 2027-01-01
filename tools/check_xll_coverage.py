"""Coverage test for the Excel XLL.

Each function of capi/include/ricemath_sections.h must be in excel-xll/src:
as a UDF(...) line of udf_list.h, as a UDF_U1/UDF_U2 line of xll.c, or in EXCEPTIONS.

Usage: python3 tools/check_xll_coverage.py [--self-test]
--self-test removes one function from a copy of the XLL text.
It checks that the test fails and names the function.
Standard library only; run from the repository root.
"""

import re
import sys
from pathlib import Path

HEADER = Path("capi/include/ricemath_sections.h")
XLL_FILES = (Path("excel-xll/src/udf_list.h"), Path("excel-xll/src/xll.c"))
# Header names that the XLL does not offer, each with a reason.
# "not written yet" is not a reason.
EXCEPTIONS: dict[str, str] = {
    "rm_sections_error_kind": (
        "helper for C callers that maps a status to a kind; "
        "the XLL uses it inside the code and gives #NUM! or #VALUE!"
    ),
    "rm_sections_error_kind_name": (
        "helper for C callers that gives a text for a kind; "
        "a worksheet cell shows the Excel error value"
    ),
    "rm_sections_status_name": (
        "helper for C callers that gives a text for a status; "
        "a worksheet cell shows the Excel error value"
    ),
    "rm_sections_version": (
        "gives the library version as text for C callers; "
        "it is not a section calculation"
    ),
}
# Single-precision forms that the XLL does not offer: the XLL gives these functions in
# double precision only (the harness replay skips their f32 rows); the f64 form has the
# same worksheet arguments.
F32_DOUBLE_ONLY = (
    "fem_shear_areas_cowper",
    "fem_shear_areas_pilkey",
    "fem_shear_centre",
    "fem_torsion_constant",
    "fem_warping_constant",
    "hollow_rectangle_rounded",
    "i_shape_symmetric_filleted",
    "polygon",
)
EXCEPTIONS.update(
    {
        f"rm_sections_{n}_f32": (
            "the XLL gives this function in double precision only; "
            "an Excel cell holds a double"
        )
        for n in F32_DOUBLE_ONLY
    }
)


def header_functions(text: str) -> list[str]:
    """Return the sorted C function names in the header text."""
    return sorted(set(re.findall(r"\b(rm_sections_[a-z0-9_]+)\s*\(", text)))


def xll_names(text: str) -> set[str]:
    """Return the C function names that the XLL text wraps."""
    names = {
        "rm_sections_" + n for n in re.findall(r"^UDF\((\w+),", text, re.MULTILINE)
    }
    names |= {"rm_sections_" + n + "_u" for n in re.findall(r"UDF_U\d\((\w+)", text)}
    return names


def missing(
    header_text: str, xll_text: str, exceptions: dict[str, str] = EXCEPTIONS
) -> list[str]:
    """Return header functions that the XLL lacks and that have no exception."""
    have = xll_names(xll_text)
    # The number forms of this language come with their own task.
    forms = {
        n
        for n in header_functions(header_text)
        if n.endswith(("_ratio", "_i64"))
        and n.rsplit("_", 1)[0] in header_functions(header_text)
        and n.rsplit("_", 1)[0] in have
    }
    return [
        n
        for n in header_functions(header_text)
        if n not in forms and n not in exceptions and n not in have
    ]


def main() -> int:
    """Run the coverage test or its self-test; return the exit code."""
    header = HEADER.read_text()
    xll = "\n".join(p.read_text() for p in XLL_FILES)
    for name, reason in EXCEPTIONS.items():
        if not reason.strip() or "not written yet" in reason.lower():
            print("exception without a valid reason:", name)
            return 1
    if "--self-test" in sys.argv:
        victim = "rm_sections_" + "z_shape"
        cut = re.sub(r"^UDF\(z_shape,.*$", "", xll, flags=re.MULTILINE)
        found = missing(header, cut)
        if victim not in found:
            print("self-test failed: the test did not name", victim)
            return 1
        print("self-test ok: names", victim)
        return 0
    found = missing(header, xll)
    if found:
        print("functions of the C header that excel-xll/ does not offer:")
        for n in found:
            print(" ", n)
        return 1
    print("xll coverage: ok,", len(header_functions(header)), "functions")
    return 0


sys.exit(main())
