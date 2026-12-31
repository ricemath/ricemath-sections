"""Write the uncertainty scope table and seam calculations.

List each public function and its scope, with steps and slopes for seams.

Run from the repository root:  python3 tools/oracle/uncertainty_scope.py
Needs mpmath (50 digits). Formulas below are the exact mathematical functions written new from the
spec; they do not call the crate. Seams are read from src/ (file and line named in each row).
"""

import re
from collections.abc import Callable
from pathlib import Path

import mpmath
from mpmath import mp, mpf

# mpf is created dynamically; its base class is valid in type annotations.
from mpmath.ctx_mp_python import _mpf

mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]
TYPICAL_REL = mpf("0.01")  # a typical std_dev: 1 % of the value (an input measured to 1 %)


def squash(text: str) -> str:
    """Normalize whitespace in a signature."""
    return " ".join(text.split()).replace("( ", "(").replace(", )", ")").replace(",)", ")")


def owner_name(impl_line: str) -> str:
    """Read the owner type of a declaration."""
    line = impl_line.split("{", 1)[0]
    if " for " in line:
        line = line.split(" for ")[1]
    m = re.search(r"([A-Za-z_]\w*)\s*(<[^>]*>)?\s*(where.*)?$", line.strip())
    return m.group(1) if m else ""


def public_functions() -> list[tuple[str, str, str]]:
    """Return (key, file, signature) for each public source function."""
    out = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms follow their plain functions, which have their own scope rows.
        if "generated" in path.relative_to(ROOT / "src").parts:
            continue
        rel = path.relative_to(ROOT / "src").as_posix()
        lines = path.read_text().splitlines()
        owner, i = "", 0
        while i < len(lines):
            line = lines[i]
            if line.startswith(("impl", "pub trait")):
                owner = owner_name(line.rstrip("{ "))
            elif line.startswith(("pub struct", "pub enum")):
                owner = ""
            t = line.lstrip()
            if t.startswith(("pub fn ", "pub const fn ")):
                sig = ""
                while i < len(lines):
                    part = lines[i].strip()
                    sig += " " + part
                    if part.endswith(("{", ";")):
                        break
                    i += 1
                sig = squash(sig.rstrip("{; "))
                name = re.split(r"[(<]", sig.split("fn ", 1)[1])[0]
                key = f"{owner}::{name}" if owner else name
                out.append((key, rel, sig))
            i += 1
    return out


def classify(rel: str, sig: str) -> tuple[bool, str]:
    """Return (True, note) in scope, or (False, reason)."""
    params = sig.split("(", 1)[1].rsplit(")", 1)[0] if "(" in sig else ""
    ret = sig.split("->", 1)[1].strip() if "->" in sig else ""
    if rel.startswith(("batch", "simd")):
        return False, "batch and SIMD function"
    if "&[" in params or "Fn" in params or "fn(" in params or "&mut" in params or "Vec" in params:
        return False, "takes an array, a slice or a callback"
    if ret in ("u32", "usize", "bool", "Self") and "Result" not in ret and params.strip() == "":
        return False, "exact or integer function: no real input"
    if "&self" in params:
        reason = (
            "helper: reads back a stored input or result"
            if params.strip() == "&self"
            else "helper: method on a stored shape"
        )
        return False, reason
    if (
        "Result<" not in ret
        and "Moments" not in ret
        and "Principal" not in ret
        and "Plastic" not in ret
        and "Section" not in ret
    ):
        return False, "helper: returns no number or record of numbers"
    return True, "takes real numbers, returns a number or a record of numbers"


def num(x: _mpf) -> str:
    """Format a calculated value."""
    return str(mpmath.nstr(x, 12))


def slopes(f: Callable[[_mpf], _mpf], x0: _mpf) -> tuple[_mpf, _mpf]:
    """Calculate the one-sided slopes."""
    h = mpf("1e-20")  # one-sided differences; the error is of order h
    return (f(x0) - f(x0 - h)) / h, (f(x0 + h) - f(x0)) / h


def row(
    description: tuple[str, str, str],
    *,
    f: Callable[[_mpf], _mpf],
    x0: _mpf,
    step_scale: str,
    typical: _mpf,
) -> str:
    """Render a seam and its classification."""
    function, where, seam = description
    left, right = slopes(f, x0)
    step = f(x0 + mpf("1e-40")) - f(x0 - mpf("1e-40"))
    kind = "corner" if abs(step) <= mpf("0.01") * typical else "jump"
    return (
        f"| `{function}` | "
        f"{where} | "
        f"{seam} | "
        f"{num(step)} | "
        f"{num(left)} | "
        f"{num(right)} | "
        f"{kind} ({typical_note(step_scale, typical)}) |"
    )


def typical_note(scale: str, typical: _mpf) -> str:
    """Describe the assumed standard deviation."""
    return f"typical std_dev {num(typical)} of {scale}"


def seam_rows() -> list[str]:
    """Calculate the seam rows from the formulas."""
    pi = +mpmath.pi
    rows = []

    # torsion_rectangle: width == height swaps the roles (src/torsion.rs, `if width >= height`).
    def j_rect(w: _mpf) -> _mpf:
        width = mpf(w)
        h = mpf(3)
        big, small = (width, h) if width >= h else (h, width)
        tail = mpmath.nsum(
            lambda k: (
                2 / (mpmath.exp(2 * ((2 * k + 1) * pi * big / (2 * small))) + 1) / (2 * k + 1) ** 5
            ),
            [0, mpmath.inf],
        )
        s = mpmath.nsum(lambda k: 1 / (2 * k + 1) ** 5, [0, mpmath.inf])
        return big * small**3 * (mpf(1) / 3 - 64 / pi**5 * (small / big) * (s - tail))

    rows.append(
        row(
            (
                "torsion_rectangle",
                "src/torsion.rs:199, width = height",
                "big and small swap",
            ),
            f=j_rect,
            x0=mpf(3),
            step_scale="J",
            typical=mpf("0.01") * j_rect(mpf(3)),
        )
    )

    # principal: ixy = 0 (src/transform.rs:166) with ixx < iyy, and ixx = iyy.
    def theta_pos(e: _mpf) -> _mpf:
        return mpmath.atan2(mpf(-2) * e, mpf(-1)) / 2

    def th(e: _mpf) -> _mpf:
        t = theta_pos(e)
        return pi / 2 if t <= -pi / 2 else t

    left_t, right_t = th(mpf("-1e-40")), th(mpf("1e-40"))
    step_t = abs(right_t - left_t)
    kind = "corner" if step_t <= mpf("0.01") * mpf("0.001") else "jump"
    rows.append(
        "| `principal` (theta) | "
        "src/transform.rs:166, ixy = 0 and ixx < iyy | "
        "stored angle of the same axis is pi/2 at ixy = 0 and -pi/2 + small for ixy > 0 | "
        f"{num(step_t)} | "
        "0 | "
        "0 | "
        f"{kind} (typical std_dev 0.001 rad of theta) |"
    )

    def i1(e: _mpf) -> _mpf:
        d = mpf(0)
        return (mpf(10) + mpf(10)) / 2 + mpmath.hypot(d / 2, e)

    rows.append(
        row(
            (
                "principal (i1, i2)",
                "src/transform.rs:166, ixx = iyy and ixy = 0",
                "r = hypot((ixx - iyy) / 2, ixy) has a cone at the origin",
            ),
            f=i1,
            x0=mpf(0),
            step_scale="i1",
            typical=mpf("0.01") * 10,
        )
    )
    # Triangle: x0 = min(apex_offset, 0) (src/straight.rs:115); cx = (b + a) / 3 - x0.
    b = mpf(4)
    rows.append(
        row(
            (
                "Triangle::section (cx)",
                "src/straight.rs:115, apex_offset = 0",
                "left edge x0 = min(a, 0) moves the frame origin",
            ),
            f=lambda a: (b + a) / 3 - min(a, mpf(0)),
            x0=mpf(0),
            step_scale="cx",
            typical=mpf("0.01") * b / 3,
        )
    )
    # Trapezoid: x_max = max(b1, b2) (src/straight.rs:227, 228).
    b1 = mpf(4)
    rows.append(
        row(
            (
                "Trapezoid::section (x_max)",
                "src/straight.rs:227, bottom_width = top_width",
                "x0 = (b1 - b2) / 2 only when b2 > b1",
            ),
            f=lambda b2: max(b1, b2),
            x0=b1,
            step_scale="x_max",
            typical=mpf("0.01") * b1,
        )
    )
    # CircularSector: y_min = min(0, r cos a) (src/circular.rs:251); cy = yb - y_min.
    rr = mpf(2)

    def yb(a: _mpf) -> _mpf:
        return 2 * rr * mpmath.sin(a) / (mpf(3) * a)

    rows.extend(
        (
            row(
                (
                    "CircularSector::section (cy)",
                    "src/circular.rs:251, half_angle = pi/2",
                    "y_min = min(0, r cos a) enters cy",
                ),
                f=lambda a: yb(a) - min(mpf(0), rr * mpmath.cos(a)),
                x0=pi / 2,
                step_scale="cy",
                typical=mpf("0.01") * yb(pi / 2),
            ),
            # CircularSector and CircularSegment change xw at pi/2:
            # src/circular.rs:249 and src/segment.rs:183.
            row(
                (
                    "CircularSector::section, CircularSegment::section (cx)",
                    "src/circular.rs:249, src/segment.rs:183, half_angle = pi/2",
                    "xw = r sin a below pi/2, r from pi/2",
                ),
                f=lambda a: rr * mpmath.sin(a) if a < pi / 2 else rr,
                x0=pi / 2,
                step_scale="cx",
                typical=mpf("0.01") * rr,
            ),
        )
    )
    return rows


def main() -> None:
    """Write the generated scope page."""
    funcs = public_functions()
    lines = [
        "# Scope of uncertain numbers",
        "",
        (
            "Generated by `python3 tools/oracle/uncertainty_scope.py` "
            "(mpmath, 50 digits). Do not edit by hand."
        ),
        (
            "`tests/uncertainty_scope.rs` checks that each public function of "
            "`src/` has a row in table 1."
        ),
        "",
        (
            "In scope: a function that takes real numbers (f64 or f32) and "
            "returns a number or a small record of numbers."
        ),
        (
            "Not in scope: exact and integer functions, functions that take "
            "arrays or callbacks, batch and SIMD functions, and helpers."
        ),
        "",
        "## 1. Every public function",
        "",
        "| function | file | scope | reason |",
        "|---|---|---|---|",
    ]
    scope_keys = []
    for key, rel, sig in funcs:
        ok, why = classify(rel, sig)
        if ok:
            scope_keys.append(key)
        lines.append(f"| `{key}` | {rel} | {'in scope' if ok else 'not in scope'} | {why} |")
    lines += [
        "",
        "## 2. Input limits of the functions in scope",
        "",
        (
            "Read from the `check_*` calls of `src/` (finite and greater than "
            "zero for each length; relations such as"
        ),
        (
            "thickness below half of the width named in each function doc). A "
            "length of 0, a negative length, NaN and"
        ),
        (
            "infinity give `Error::InvalidInput`; a result that is not finite "
            "or not normal gives `Error::OutOfRange`."
        ),
        (
            "`CircularSector`, `CircularSegment`: half_angle in (0, pi]. "
            "`RegularPolygon`: sides >= 3 (exact integer)."
        ),
        "",
        "## 3. Seams",
        "",
        (
            "A seam is a place where the formula, a table row, a clamp or a "
            "regime changes. Step and slopes are the"
        ),
        (
            "mpmath values of the exact function at the seam. Rule: corner "
            "when the step is at most 1 % of the std_dev"
        ),
        "that the caller can expect (stated per row), else jump. Slopes are one-sided derivatives.",
        "",
        "| function | place | what changes | step | slope left | slope right | result |",
        "|---|---|---|---|---|---|---|",
    ]
    lines += seam_rows()
    lines += [
        "",
        (
            "Seams not listed as a row: `segment.rs:178` (`strips` or "
            "`closed` at half_angle = pi/2) and"
        ),
        (
            "`straight.rs:338` (loop or closed form by number of sides) "
            "switch the algorithm for the same exact"
        ),
        (
            "function: the exact step is 0 and both slopes are equal. "
            "`i_shape.rs:479`, `hollow_box_ellipse.rs:161`"
        ),
        (
            "(radius 0 against radius > 0) are domain edges: the fillet area "
            "has a zero slope at radius 0."
        ),
        "",
    ]
    page = ROOT / "docs" / "uncertainty-scope.md"
    # Sections 4 and later describe the language bindings; they are kept as they stand.
    old = page.read_text() if page.exists() else ""
    tail = old[old.index("\n## 4.") :] if "\n## 4." in old else ""
    page.write_text("\n".join(lines) + tail)
    print(f"{len(funcs)} functions, {len(scope_keys)} in scope")


if __name__ == "__main__":
    main()
