#!/usr/bin/env python3
"""Check that the C header declarations and the exported rm_ functions are the same list.

Usage: python3 -I tools/check_c_exports.py <static library> <header> [<header> ...]

Exports come from `nm -g --defined-only`: symbols of type T whose name starts with rm_
(on macOS one leading underscore is removed first). Declarations come from the headers:
comments, preprocessor lines and typedef statements are removed, and a name is a declaration
when it starts with rm_ and is directly before ( at file level (not inside a parameter list,
a struct body or a function body). Prints each name that is in one list only and exits 1.
Also exits 1 when a list is empty, when nm is missing, or when a file cannot be read.
"""
import re
import shutil
import subprocess
import sys

PREFIX = "rm_"


def export_names(library, darwin=False):
    nm = shutil.which("nm")
    if nm is None:
        raise SystemExit("check_c_exports: nm is not installed")
    result = subprocess.run(
        [nm, "-g", "--defined-only", library],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        raise SystemExit(f"check_c_exports: nm failed on {library}: {result.stderr.strip()}")
    names = set()
    for line in result.stdout.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if darwin and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def strip_comments(text):
    """Replace each comment with one space (strings are kept as they are)."""
    out = []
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
        elif c == '"' or c == "'":
            j = i + 1
            while j < n and text[j] != c:
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1])
            i = j + 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def strip_preprocessor(text):
    """Remove preprocessor lines, including lines continued with a backslash."""
    kept = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            kept.append("")
        else:
            kept.append(line)
    return "\n".join(kept)


def mask_nested(segment):
    """Replace every character inside () or {} (and the brackets themselves) with a space,
    keeping the outer parenthesis of a call so that `name(` stays visible."""
    out = []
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


def segments(text):
    """Yield the file-level statements: ended by ; at depth 0, or by } that closes a
    file-level body."""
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
                yield text[start:i + 1]
                start = i + 1
        elif c == ";" and depth_paren == 0 and depth_brace == 0:
            yield text[start:i + 1]
            start = i + 1


def header_names(text):
    """Names of the rm_ functions declared at file level in one header text."""
    names = []
    cleaned = strip_preprocessor(strip_comments(text))
    # The C++ linkage block is not a body: its braces do not hide the declarations in it.
    cleaned = re.sub(r'extern\s+"C"\s*\{', " ", cleaned)
    for segment in segments(cleaned):
        tokens = re.findall(r"[A-Za-z_]\w*", segment)
        if not tokens or "typedef" in tokens:
            continue
        if "static" in tokens and "inline" in tokens:
            continue
        if "static" in tokens:
            continue
        masked = mask_nested(segment)
        for match in re.finditer(r"\b(" + PREFIX + r"\w+)\s*\(", masked):
            names.append(match.group(1))
            break
    return names


def read_header_names(paths):
    names = set()
    for path in paths:
        try:
            with open(path, encoding="utf-8") as handle:
                text = handle.read()
        except OSError as error:
            raise SystemExit(f"check_c_exports: cannot read {path}: {error}")
        names.update(header_names(text))
    return names


def main(argv):
    if len(argv) < 2:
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
