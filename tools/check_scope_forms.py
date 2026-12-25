"""Check that each in-scope free function of docs/uncertainty-scope.md has uncertain forms in the C header.

Usage: python3 -I tools/check_scope_forms.py <scope page> <uncertain header>

For each row of table 1 that says "in scope", whose name has no "::" and does not end in
`_u` or `_propagate`, the header must declare rm_sections_<name>_u, rm_sections_<name>_f32_u,
rm_sections_<name>_propagate and rm_sections_<name>_f32_propagate. Prints each missing name and
exits 1 (also when the page has no such row, or a file cannot be read).
"""

import re
import sys
from pathlib import Path

ROW = re.compile(r"^\| `([^`]+)` \| [^|]+ \| in scope \|")
SUFFIXES = ("_u", "_propagate")


def scope_names(page: str) -> list[str]:
    """Return the in-scope free functions named in table 1."""
    names = []
    for line in page.splitlines():
        m = ROW.match(line)
        if m and "::" not in m.group(1) and not m.group(1).endswith(SUFFIXES):
            names.append(m.group(1))
    return names


def missing_forms(page: str, header: str) -> list[str]:
    """Return the form names that the header does not declare."""
    out = []
    for name in scope_names(page):
        for form in ("u", "f32_u", "propagate", "f32_propagate"):
            c = f"rm_sections_{name}_{form}"
            if not re.search(rf"\b{c}\s*\(", header):
                out.append(c)
    return out


def main(argv: list[str]) -> int:
    """Run the check."""
    if len(argv) != 3:
        sys.stderr.write(__doc__ or "usage: check_scope_forms.py <page> <header>\n")
        return 2
    try:
        page = Path(argv[1]).read_text()
        header = Path(argv[2]).read_text()
    except OSError as e:
        sys.stderr.write(f"check_scope_forms: {e}\n")
        return 1
    if not scope_names(page):
        sys.stderr.write("check_scope_forms: no in-scope function in the page\n")
        return 1
    bad = missing_forms(page, header)
    for name in bad:
        sys.stderr.write(f"missing in the C header: {name}\n")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
