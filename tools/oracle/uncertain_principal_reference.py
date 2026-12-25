"""Write tests/data/uncertain_principal_reference.tsv (partials of `principal`, mpmath, 50 digits).

The formulas are the principal moments of the second-moment tensor (the eigenvalues of
[[ixx, -ixy], [-ixy, iyy]] and the axis angle theta = atan2(-2 ixy, ixx - iyy) / 2). They do not
call the crate. Each derivative is the mpmath numerical derivative of the exact function.

Run from the repository root:  python3 tools/oracle/uncertain_principal_reference.py
Columns: function, output, inputs (ixx, iyy, ixy), partial derivatives (comma separated).
The points are away from the seams (table 3 of docs/uncertainty-scope.md); the seams are tested in
tests/uncertain_principal.rs.
"""

from pathlib import Path
from typing import Any

import mpmath
from mpmath import mp, mpf

Num = Any
ROOT = Path(__file__).resolve().parents[1].parent


def principal(ixx: Num, iyy: Num, ixy: Num) -> tuple[Num, Num, Num]:
    """Return the outputs i1, i2 and theta."""
    mean, r = (ixx + iyy) / 2, mp.sqrt(((ixx - iyy) / 2) ** 2 + ixy**2)
    return (mean + r, mean - r, mp.atan2(-2 * ixy, ixx - iyy) / 2)


POINTS = [[5.0, 2.0, 0.5], [1.2, 3.4, -0.7], [4.0, 1.0, 2.5], [2.0, 2.0, -1.0], [3.0, 3.5, 0.8]]


def main() -> None:
    """Write the table."""
    head = "# function\toutput\tinputs\tgradient (mpmath, 50 digits; made by "
    lines = [head + "tools/oracle/uncertain_principal_reference.py)"]
    for p in POINTS:
        pt = tuple(mpf(x) for x in p)
        ins = ",".join(str(mpmath.nstr(x, 17)) for x in pt)
        for k, out in enumerate(["i1", "i2", "theta"]):
            g = [
                mp.diff(
                    lambda *a, k=k: principal(*a)[k],
                    pt,
                    tuple(1 if j == i else 0 for j in range(3)),
                )
                for i in range(3)
            ]
            grad = ",".join(str(mpmath.nstr(x, 40)) for x in g)
            lines.append(f"principal\t{out}\t{ins}\t{grad}")
    target = ROOT / "tests" / "data" / "uncertain_principal_reference.tsv"
    target.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    with mp.workdps(50):
        main()
