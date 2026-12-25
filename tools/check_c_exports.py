"""Check that the C header declarations and the exported rm_ functions are the same list.

Usage: python3 -I tools/check_c_exports.py <static library> <header> [<header> ...]

Exports come from `nm -g --defined-only`: symbols of type T whose name starts with rm_
(on macOS one leading underscore is removed first). Declarations come from the headers:
comments, preprocessor lines and typedef statements are removed, and a name is a declaration
when it starts with rm_ and is directly before ( at file level (not inside a parameter list,
a struct body or a function body). Prints each name that is in one list only and exits 1.
Also exits 1 when a list is empty, when nm is missing, or when a file cannot be read.
"""

import asyncio
import re
import shutil
import sys
from pathlib import Path

PREFIX = "rm_"


async def _run_nm(nm: str, library: str) -> tuple[int, str, str]:
    """Run nm and return its exit code, standard output and standard error."""
    process = await asyncio.create_subprocess_exec(
        nm,
        "-g",
        "--defined-only",
        library,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    out, err = await process.communicate()
    return process.returncode or 0, out.decode("utf-8", "replace"), err.decode("utf-8", "replace")


def export_names(library: str, *, darwin: bool) -> set[str]:
    """Return the rm_ names of the T symbols in a static library."""
    nm = shutil.which("nm")
    if nm is None:
        msg = "check_c_exports: nm is not installed"
        raise SystemExit(msg)
    code, stdout, stderr = asyncio.run(_run_nm(nm, library))
    if code != 0:
        msg = f"check_c_exports: nm failed on {library}: {stderr.strip()}"
        raise SystemExit(msg)
    names: set[str] = set()
    for line in stdout.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if darwin and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def strip_comments(text: str) -> str:
    """Replace each comment with one space (strings are kept as they are)."""
    out: list[str] = []
    i = 0
    n = len(text)
    while i < n:
        c = text[i]
        if text.startswith("/*", i):
            end = text.find("*/", i + 2)
            end = n if end < 0 else end + 2
            out.append(" ")
            i = end
        elif text.startswith("//", i):
            end = text.find("\n", i)
            end = n if end < 0 else end
            out.append(" ")
            i = end
        elif c in {'"', "'"}:
            j = i + 1
            while j < n and text[j] != c:
                j += 2 if text[j] == "\\" else 1
            out.append(text[i : j + 1])
            i = j + 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def strip_preprocessor(text: str) -> str:
    """Remove preprocessor lines, including lines continued with a backslash."""
    kept: list[str] = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            kept.append("")
        else:
            kept.append(line)
    return "\n".join(kept)


def mask_nested(segment: str) -> str:
    """Blank every character inside () or {} and the braces themselves.

    The outer parenthesis of a call is kept, so that `name(` stays visible.
    """
    out: list[str] = []
    paren = 0
    brace = 0
    for c in segment:
        if c == "{":
            out.append(" ")
            brace += 1
        elif c == "}":
            brace -= 1
            out.append(" ")
        elif c == "(":
            out.append("(" if paren == 0 and brace == 0 else " ")
            paren += 1
        elif c == ")":
            paren -= 1
            out.append(")" if paren == 0 and brace == 0 else " ")
        else:
            out.append(c if paren == 0 and brace == 0 else " ")
    return "".join(out)


def segments(text: str) -> list[str]:
    """Split the file-level statements, each ended by ; or by a } that closes a body."""
    found: list[str] = []
    depth_paren = 0
    depth_brace = 0
    start = 0
    for i, c in enumerate(text):
        if c == "(":
            depth_paren += 1
        elif c == ")":
            depth_paren -= 1
        elif c == "{":
            depth_brace += 1
        elif c == "}":
            if depth_brace > 0:
                depth_brace -= 1
            if depth_brace == 0 and depth_paren == 0:
                found.append(text[start : i + 1])
                start = i + 1
        elif c == ";" and depth_paren == 0 and depth_brace == 0:
            found.append(text[start : i + 1])
            start = i + 1
    return found


def header_names(text: str) -> list[str]:
    """Return the names of the rm_ functions declared at file level in one header text."""
    names: list[str] = []
    cleaned = strip_preprocessor(strip_comments(text))
    # The C++ linkage block is not a body: its braces do not hide the declarations in it.
    cleaned = re.sub(r'extern\s+"C"\s*\{', " ", cleaned)
    for segment in segments(cleaned):
        tokens = re.findall(r"[A-Za-z_]\w*", segment)
        if not tokens or "typedef" in tokens or "static" in tokens:
            continue
        masked = mask_nested(segment)
        match = re.search(r"\b(" + PREFIX + r"\w+)\s*\(", masked)
        if match is not None:
            names.append(match.group(1))
    return names


def read_header_names(paths: list[str]) -> set[str]:
    """Return the declared rm_ names of all the header files."""
    names: set[str] = set()
    for path in paths:
        try:
            text = Path(path).read_text(encoding="utf-8")
        except OSError as error:
            msg = f"check_c_exports: cannot read {path}: {error}"
            raise SystemExit(msg) from error
        names.update(header_names(text))
    return names


def main(argv: list[str]) -> int:
    """Compare the exports of the library with the declarations of the headers."""
    min_args = 2
    if len(argv) < min_args:
        print("usage: check_c_exports.py <library> <header> [<header> ...]", file=sys.stderr)
        return 1
    library = argv[0]
    headers = argv[1:]
    exported = export_names(library, darwin=sys.platform == "darwin")
    declared = read_header_names(headers)
    if not exported:
        print(f"check_c_exports: no exported {PREFIX} functions in {library}")
        return 1
    if not declared:
        print(f"check_c_exports: no {PREFIX} declarations in the headers")
        return 1
    failed = False
    for name in sorted(exported - declared):
        print(f"{name}: exported, not in the header")
        failed = True
    for name in sorted(declared - exported):
        print(f"{name}: in the header, not exported")
        failed = True
    if failed:
        return 1
    print(f"check_c_exports: {len(declared)} declarations match {len(exported)} exports")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
