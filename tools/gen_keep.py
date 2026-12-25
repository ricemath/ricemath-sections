# Copyright (c) 2026 Kevin J. Rice
"""Write python/pyo3/src/keep.rs from the C headers; with --check, fail when the file is stale."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "python" / "pyo3" / "src" / "keep.rs"
# (header, path of the function in the capi crate)
HEADERS = (
    ("ricemath_sections.h", "ricemath_sections_capi"),
    ("ricemath_sections_uncertain.h", "ricemath_sections_capi::uncertain"),
)
DECLARATION = re.compile(r"^[A-Za-z_][\w \*]*?\b(rm_sections_\w+)\(", re.MULTILINE)


def render() -> str:
    """Build the text of keep.rs: one pointer for each function declared in the headers."""
    entries: list[str] = []
    for header, path in HEADERS:
        text = (ROOT / "capi" / "include" / header).read_text(encoding="utf-8")
        entries += [f"{path}::{name}" for name in DECLARATION.findall(text)]
    lines = [
        "// Copyright (c) 2026 Kevin J. Rice",
        "// Made by tools/gen_keep.py from capi/include/*.h. Do not edit by hand.",
        "//! Keeps every exported C function in the module file, so the ctypes layer can load it.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer to each exported C function; the linker keeps the symbols it names.",
        "#[used]",
        "#[rustfmt::skip]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(entries)}] = [",
    ]
    lines += [f"    AtomicPtr::new({entry} as *mut ())," for entry in entries]
    lines += ["];", ""]
    return "\n".join(lines)


def main() -> int:
    """Write the file, or compare it when --check is given."""
    text = render()
    if "--check" in sys.argv[1:]:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            print(
                "gen_keep: python/pyo3/src/keep.rs is stale; run tools/gen_keep.py", file=sys.stderr
            )
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
