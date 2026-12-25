#!/usr/bin/env python3
"""Compare the rm_ functions exported by a static C library with the rm_ declarations of C headers.

Usage: python3 -I tools/check_c_exports.py LIBRARY.a HEADER.h [HEADER.h ...]

Exit 0 when both lists are non-empty and equal. Exit 1 when a name is in one list only,
when a list is empty, or when nm is missing. Uses the Python standard library only.
"""
import re
import shutil
import subprocess
import sys

PREFIX = "rm_"


def strip_comments(text):
    # Each comment becomes one space, so the tokens on both sides stay apart.
    return re.sub(r"/\*.*?\*/|//[^\n]*", " ", text, flags=re.S)


def strip_preprocessor(text):
    # Drop every preprocessor line, including the lines continued with a backslash.
    kept = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            kept.append("")
        else:
            kept.append(line)
    return "\n".join(kept)


def read_declarations(text):
    """Return the set of rm_ names declared at file level in a C header text.

    Parameters, function pointer fields, typedefs, static functions and macros are not
    declarations. Text inside parentheses and inside braces is hidden, except the body of
    extern "C" { ... }, which is transparent.
    """
    code = strip_preprocessor(strip_comments(text))
    names = set()
    stack = []  # "body" hides its contents; "transparent" is extern "C"
    paren = 0
    buf = []

    def hidden():
        return paren > 0 or "body" in stack

    def finish(statement):
        if re.search(r"\b(typedef|static)\b", statement) or "(" not in statement:
            return
        head = statement.split("(", 1)[0].rstrip()
        match = re.search(r"\b(" + PREFIX + r"\w+)$", head)
        if match:
            names.add(match.group(1))

    for ch in code:
        if ch == "{":
            if not hidden() and not re.search(r'\bextern\s*"C"\s*$', "".join(buf).rstrip()):
                stack.append("body")
            elif not hidden():
                stack.append("transparent")
            else:
                stack.append("body")
            buf.clear()
        elif ch == "}":
            if stack:
                stack.pop()
            buf.clear()
        elif ch == "(":
            if paren == 0 and not hidden():
                buf.append("(")
            paren += 1
        elif ch == ")":
            paren = max(0, paren - 1)
        elif ch == ";":
            if not hidden():
                finish("".join(buf))
                buf.clear()
        elif not hidden():
            buf.append(ch)
    return names


def read_exports(library):
    """Return the set of rm_ names with a T (text, global) symbol in the library, or None."""
    nm = shutil.which("nm")
    if nm is None:
        return None
    result = subprocess.run([nm, "-g", "--defined-only", library],
                            capture_output=True, text=True, check=False)
    if result.returncode != 0:
        return None
    names = set()
    for line in result.stdout.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if sys.platform == "darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def main(argv):
    if len(argv) < 2:
        print("usage: check_c_exports.py LIBRARY.a HEADER.h [HEADER.h ...]", file=sys.stderr)
        return 1
    library, headers = argv[0], argv[1:]
    exported = read_exports(library)
    if exported is None:
        print("nm is missing or failed on " + library, file=sys.stderr)
        return 1
    declared = set()
    for header in headers:
        with open(header, encoding="utf-8") as handle:
            declared |= read_declarations(handle.read())
    failed = False
    if not exported:
        print("no " + PREFIX + " function is exported by " + library)
        failed = True
    if not declared:
        print("no " + PREFIX + " declaration is found in the headers")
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
