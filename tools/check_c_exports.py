"""Compare the rm_ functions exported by a static C library with the rm_ declarations of C headers.

Usage: python3 -I tools/check_c_exports.py LIBRARY.a HEADER.h [HEADER.h ...]

Exit 0 when both lists are non-empty and equal. Exit 1 when a name is in one list only,
when a list is empty, or when nm is missing or fails. Standard library only.
"""

import asyncio
import re
import shutil
import sys
from pathlib import Path

COMMENT = re.compile(r"/\*.*?\*/|//[^\n]*", re.DOTALL)
EXTERN_C = re.compile(r'\bextern\s*"C"\s*$')
TYPEDEF_OR_STATIC = re.compile(r"\b(typedef|static)\b")
DECLARED_NAME = re.compile(r"\b(rm_\w+)$")


def strip_comments(text: str) -> str:
    """Replace each comment by one space, so the tokens on both sides stay apart."""
    return COMMENT.sub(" ", text)


def strip_preprocessor(text: str) -> str:
    """Blank every preprocessor line, including the lines continued with a backslash."""
    kept: list[str] = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            kept.append("")
        else:
            kept.append(line)
    return "\n".join(kept)


def file_level_statements(code: str) -> list[str]:
    """Split code into file-level statements.

    All parentheses are hidden except one "(" marker at the first level. Braces hide their
    contents, except the body of extern "C" { ... }, which is transparent.
    """
    statements: list[str] = []
    stack: list[str] = []  # "body" hides its contents; "transparent" is extern "C"
    paren = 0
    buf: list[str] = []
    for ch in code:
        hidden = paren > 0 or "body" in stack
        if ch == "{":
            is_extern = not hidden and EXTERN_C.search("".join(buf).rstrip()) is not None
            stack.append("transparent" if is_extern else "body")
            buf.clear()
        elif ch == "}":
            if stack:
                stack.pop()
            buf.clear()
        elif ch == "(":
            if paren == 0 and not hidden:
                buf.append("(")
            paren += 1
        elif ch == ")":
            paren = max(0, paren - 1)
        elif ch == ";":
            if not hidden:
                statements.append("".join(buf))
                buf.clear()
        elif not hidden:
            buf.append(ch)
    return statements


def declared_name(statement: str) -> str | None:
    """Return the rm_ name directly before the first "(" of a declaration, or None."""
    if "(" not in statement or TYPEDEF_OR_STATIC.search(statement):
        return None
    head = statement.split("(", 1)[0].rstrip()
    match = DECLARED_NAME.search(head)
    return match.group(1) if match else None


def read_declarations(text: str) -> set[str]:
    """Return the set of rm_ names declared at file level in a C header text."""
    code = strip_preprocessor(strip_comments(text))
    names = {declared_name(statement) for statement in file_level_statements(code)}
    return {name for name in names if name is not None}


async def run_nm(nm: str, library: str) -> tuple[int, str]:
    """Run nm -g --defined-only on the library and return its exit code and output."""
    process = await asyncio.create_subprocess_exec(
        nm, "-g", "--defined-only", library,
        stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.DEVNULL,
    )
    stdout, _ = await process.communicate()
    return process.returncode or 0, stdout.decode("utf-8", errors="replace")


def read_exports(library: str) -> set[str] | None:
    """Return the rm_ names with a global text (T) symbol, or None when nm is missing or fails."""
    nm = shutil.which("nm")
    if nm is None:
        return None
    code, output = asyncio.run(run_nm(nm, library))
    if code != 0:
        return None
    names: set[str] = set()
    for line in output.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if sys.platform == "darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith("rm_"):
            names.add(name)
    return names


def main(argv: list[str]) -> int:
    """Compare the library exports with the header declarations and return the exit code."""
    if len(argv) < 2:
        print("usage: check_c_exports.py LIBRARY.a HEADER.h [HEADER.h ...]", file=sys.stderr)
        return 1
    library, headers = argv[0], argv[1:]
    exported = read_exports(library)
    if exported is None:
        print("nm is missing or failed on " + library, file=sys.stderr)
        return 1
    declared: set[str] = set()
    for header in headers:
        declared |= read_declarations(Path(header).read_text(encoding="utf-8"))
    failed = False
    if not exported:
        print("no rm_ function is exported by " + library)
        failed = True
    if not declared:
        print("no rm_ declaration is found in the headers")
        failed = True
    for name in sorted(exported - declared):
        print("exported, not in the header: " + name)
        failed = True
    for name in sorted(declared - exported):
        print("in the header, not exported: " + name)
        failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
