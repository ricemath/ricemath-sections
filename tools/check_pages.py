#!/usr/bin/env python3
"""Check the user pages: docs/pages/functions.md and every page with the line <!-- user-page -->.

Usage: python3 -I tools/check_pages.py [--self-test]
Standard library only. Names are compared without case and without "_" or "::"; a "New"
prefix is allowed (Go).
"""
import re
import sys
from pathlib import Path

LANGUAGES = (
    "**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb)"
)
FOOTER = """---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->"""
MARKER = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
TECH = "\n## Technical notes"
PLAIN = "**In plain words:**"
LABELS = ["**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
EXEMPT = ("functions.md", "under-construction.md")


def norm(s):
    return re.sub(r"[^a-z0-9]", "", s.lower())


def public_functions(root):
    """Names `name` or `Type::name` of the crate root, plus the batch functions."""
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    names = []
    for block in re.findall(r"^pub use [a-z_]+::(\{[^}]*\}|\w+);", lib, re.M):
        names += re.findall(r"\w+", block)
    found = ["Shape::section"]
    for n in names:
        if n[0].islower():
            found.append(n)
    sources = {p: p.read_text(encoding="utf-8") for p in sorted((root / "src").glob("*.rs"))}
    for n in names:
        if not n[0].isupper():
            continue
        for text in sources.values():
            for body in re.findall(r"^impl<T: Float> %s<T> \{\n(.*?)^\}" % n, text, re.M | re.S):
                for m in re.findall(r"^    pub fn (\w+)", body, re.M):
                    if n + "::" + m not in found:
                        found.append(n + "::" + m)
    batch = (root / "src/batch.rs").read_text(encoding="utf-8")
    return found + re.findall(r"^pub fn (\w+)", batch, re.M)


def alternatives(name):
    t, _, m = name.rpartition("::")
    if not t:
        return {norm(m)}
    alts = {norm(t + m), norm(m + t), norm("new" + t + m)}
    if m == "new":
        alts |= {norm(t), norm("new" + t)}
    return alts


def sections(text):
    """Map the normalized first word of each header to (level, body up to the next header)."""
    out = {}
    parts = re.split(r"^(#{1,6}) +(.*)$", text, flags=re.M)
    for i in range(1, len(parts) - 2, 3):
        word = parts[i + 1].replace("`", "").split("(")[0].split()
        out.setdefault(norm(word[0]) if word else "", (len(parts[i]), parts[i + 2]))
        out.setdefault(norm(parts[i + 1].replace("`", "")), (len(parts[i]), parts[i + 2]))
    return out


def plain_of(body):
    if PLAIN not in body:
        return None
    return body.split(PLAIN, 1)[1].split("\n\n", 1)[0].strip()


def check_functions(text, funcs):
    errs, secs = [], sections(text)
    for f in funcs:
        key = norm(f)
        if key not in secs:
            errs.append("functions.md: no ### section for " + f)
            continue
        body = secs[key][1]
        if not (plain_of(body) or "").strip():
            errs.append("functions.md: no In plain words paragraph for " + f)
        for label in LABELS:
            if label not in body:
                errs.append("functions.md: %s has no %s" % (f, label))
    return errs


def check_page(name, text, funcs, plain):
    errs = []
    if LANGUAGES not in text:
        errs.append(name + ": the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(name + ": the footer text is missing or changed")
    exempt = name.endswith(EXEMPT)
    if not exempt and "\n## Release notes" not in "\n" + text:
        errs.append(name + ": ## Release notes is missing")
    main = text
    if TECH in "\n" + text:
        main, tail = ("\n" + text).split(TECH, 1)
        if "\n## " in tail:
            errs.append(name + ": ## Technical notes is not the last section")
    for word in BANNED:
        if word in main:
            errs.append(name + ": banned text: " + word)
    if exempt:
        return errs
    omitted = set()
    for line in re.findall(r"^Not in this language: (.*)$", text, re.M):
        omitted |= {norm(n) for n in re.split(r",| and ", line)}
    secs = sections(text)
    for f in funcs:
        alts = alternatives(f)
        hit = next((secs[a] for a in alts if a in secs), None)
        if hit is None:
            if not alts & omitted:
                errs.append("%s: function %s is not documented and not in a Not in this language line" % (name, f))
        elif plain_of(hit[1]) != plain[f]:
            errs.append("%s: In plain words of %s differs from functions.md" % (name, f))
    return errs


def main(root):
    funcs = public_functions(root)
    ftext = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    errs = check_functions(ftext, funcs)
    secs = sections(ftext)
    plain = {f: plain_of(secs[norm(f)][1]) if norm(f) in secs else None for f in funcs}
    files = [root / p for p in PAGES] + sorted(root.glob("docs/*.md")) + sorted(root.glob("docs/pages/*.md"))
    for path in files:
        if path.is_file():
            text = path.read_text(encoding="utf-8")
            if MARKER in text:
                errs += check_page(str(path.relative_to(root)), text, funcs, plain)
    for e in errs:
        print("check_pages: ERROR: " + e)
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


def self_test():
    funcs = ["Rectangle::new", "polygon"]
    ftext = "\n".join("### %s\n\n%s Says %s.\n\n**Inputs:** a\n\n**Result:** b\n\n**It fails when:** c\n\n**Method:** d\n" % (f, PLAIN, f[:3]) for f in funcs)
    assert check_functions(ftext, funcs) == []
    assert any("polygon" in e for e in check_functions(ftext.replace("### polygon", "### other"), funcs))
    assert any("In plain" in e for e in check_functions(ftext.replace(PLAIN, "x"), funcs))
    plain = {f: "Says %s." % f[:3] for f in funcs}
    good = ("# P\n" + LANGUAGES + "\n\n## Release notes\n\n### NewRectangle\n\n" + PLAIN + " Says Rec.\n\n"
            "### polygon\n\n" + PLAIN + " Says pol.\n\n" + FOOTER + "\n")
    assert check_page("p.md", good, funcs, plain) == []
    def bad(text, word):
        errs = check_page("p.md", text, funcs, plain)
        assert errs and all(e.startswith("p.md") for e in errs) and any(word in e for e in errs), (word, errs)
    bad(good.replace("### polygon", "### other"), "polygon")
    bad(good.replace("Says pol.", "Says other."), "differs")
    bad(good.replace(FOOTER, ""), "footer")
    bad(good.replace(LANGUAGES, ""), "Languages")
    bad(good.replace("## Release notes", "## Notes"), "Release notes")
    bad(good.replace("# P", "# P\nSee PLAN.md"), "banned")
    assert check_page("p.md", good.replace("### polygon", "### other") + "\nNot in this language: polygon\n", funcs, plain) == []
    tech = good.replace(FOOTER, "") + "## Technical notes\n\nSee PLAN.md\n" + FOOTER
    assert check_page("p.md", tech, funcs, plain) == []
    assert check_page("functions.md", "# F\n" + LANGUAGES + "\n" + FOOTER, funcs, plain) == []
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    sys.exit(main(Path(__file__).resolve().parent.parent))
