"""Check the user pages: docs/pages/functions.md and each page with the line <!-- user-page -->.

Usage: python3 -I tools/check_pages.py [--self-test]
Standard library only. Names are compared without case and without "_" or "::"; a "New"
prefix is allowed (Go).
"""

import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-sections/blob/main/"
UNDER = BASE + "docs/pages/under-construction.md#"
LANGUAGE_LINKS = [
    (n, (UNDER if n.endswith("n)") else BASE) + p)
    for n, p in (
        ("Rust", "README.md"),
        ("Go", "go/README.md"),
        ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"),
        ("C", "docs/c-api.md"),
        ("R (under construction)", "r"),
        ("Perl", "docs/perl.md"),
        ("Java (under construction)", "java"),
        ("Ada (under construction)", "ada"),
        ("Kotlin (under construction)", "kotlin"),
        ("Fortran (under construction)", "fortran"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET (under construction)", "csharp"),
        ("Excel", "docs/excel.md"),
        ("PHP (under construction)", "php"),
        ("Swift (under construction)", "swift"),
        ("Visual Basic (under construction)", "vb"),
    )
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in LANGUAGE_LINKS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARKER = "<!-- user-page -->"
BANNED = "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X|not yet published|names no overlap".split(
    "|"
)
TECH = "\n## Technical notes"
PLAIN = "**In plain words:**"
LABELS = [PLAIN, "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
EXEMPT = ("functions.md", "under-construction.md")
FLAGS = re.MULTILINE


def norm(name: str) -> str:
    """Return a name in lower case, with only letters and digits."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def public_functions(root: Path) -> list[str]:
    """Return `name` or `Type::name` for the crate root and the batch functions."""
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    names: list[str] = []
    for block in re.findall(r"^pub use [a-z_]+::(\{[^}]*\}|\w+);", lib, FLAGS):
        names += re.findall(r"\w+", block)
    found = ["Shape::section"] + [n for n in names if n[0].islower()]
    texts = [p.read_text(encoding="utf-8") for p in sorted((root / "src").glob("*.rs"))]
    for name in [n for n in names if n[0].isupper()]:
        pattern = rf"^impl<T: Float> {name}<T> \{{\n(.*?)^\}}"
        for text in texts:
            for body in re.findall(pattern, text, FLAGS | re.DOTALL):
                found += [
                    f"{name}::{m}"
                    for m in re.findall(r"^    pub fn (\w+)", body, FLAGS)
                    if f"{name}::{m}" not in found
                ]
    batch = (root / "src/batch.rs").read_text(encoding="utf-8")
    return found + re.findall(r"^pub fn (\w+)", batch, FLAGS)


def alternatives(name: str) -> set[str]:
    """Return the normalized spellings that a page may use for a function."""
    owner, _, method = name.rpartition("::")
    if not owner:
        return {norm(method)}
    alts = {norm(owner + method), norm(method + owner), norm("new" + owner + method)}
    if method == "new":
        alts |= {norm(owner), norm("new" + owner)}
    return alts


def sections(text: str) -> dict[str, str]:
    """Map the normalized header text, and its first word, to the body below the header."""
    out: dict[str, str] = {}
    parts = re.split(r"^#{1,6} +(.*)$", text, flags=FLAGS)
    for i in range(1, len(parts) - 1, 2):
        title = parts[i].replace("`", "")
        words = title.split("(")[0].split()
        out.setdefault(norm(words[0]) if words else "", parts[i + 1])
        out.setdefault(norm(title), parts[i + 1])
    return out


def plain_of(body: str) -> str | None:
    """Return the In plain words paragraph of a section body, or None."""
    if PLAIN not in body:
        return None
    return body.split(PLAIN, 1)[1].split("\n\n", 1)[0].strip()


def check_functions(text: str, funcs: list[str]) -> list[str]:
    """Check that each function has a section with the five labels."""
    errs: list[str] = []
    secs = sections(text)
    for func in funcs:
        body = secs.get(norm(func))
        if body is None:
            errs.append(f"functions.md: no ### section for {func}")
            continue
        if not plain_of(body):
            errs.append(f"functions.md: no In plain words paragraph for {func}")
        errs += [f"functions.md: {func} has no {x}" for x in LABELS if x not in body]
    return errs


def check_frame(name: str, text: str) -> list[str]:
    """Check the Languages line, the footer, the release notes and the banned text."""
    errs: list[str] = []
    if LANGUAGES not in text:
        errs.append(f"{name}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{name}: the footer text is missing or changed")
    if not name.endswith(EXEMPT) and "\n## Release notes" not in "\n" + text:
        errs.append(f"{name}: ## Release notes is missing")
    main = text
    if TECH in "\n" + text:
        main, tail = ("\n" + text).split(TECH, 1)
        if "\n## " in tail:
            errs.append(f"{name}: ## Technical notes is not the last section")
    errs += [f"{name}: banned text: {w}" for w in BANNED if w in main]
    return errs


def check_page(name: str, text: str, funcs: list[str], plain: dict[str, str | None]) -> list[str]:
    """Return the faults of one user page."""
    errs = check_frame(name, text)
    if name.endswith(EXEMPT):
        return errs
    omitted: set[str] = set()
    for line in re.findall(r"^Not in this language: (.*)$", text, FLAGS):
        omitted |= {norm(n) for n in re.split(r",| and ", line)}
    secs = sections(text)
    for func in funcs:
        alts = alternatives(func)
        body = next((secs[a] for a in sorted(alts) if a in secs), None)
        if body is None:
            if not alts & omitted:
                errs.append(f"{name}: function {func} is not documented and not omitted")
        elif plain_of(body) != plain[func]:
            errs.append(f"{name}: In plain words of {func} differs from functions.md")
    return errs


def run(root: Path) -> int:
    """Check functions.md and every marked page under root."""
    funcs = public_functions(root)
    ftext = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    errs = check_functions(ftext, funcs)
    secs = sections(ftext)
    plain = {f: plain_of(secs.get(norm(f), "")) for f in funcs}
    files = [root / p for p in PAGES]
    files += sorted(root.glob("docs/*.md")) + sorted(root.glob("docs/pages/*.md"))
    for path in files:
        text = path.read_text(encoding="utf-8") if path.is_file() else ""
        if MARKER in text:
            errs += check_page(path.relative_to(root).as_posix(), text, funcs, plain)
    for err in errs:
        print(f"check_pages: ERROR: {err}")
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


def self_test() -> int:
    """Run each fault case on small pages; fail on the first wrong result."""
    funcs = ["Rectangle::new", "polygon"]
    tail = "\n\n**Inputs:** a\n\n**Result:** b\n\n**It fails when:** c\n\n**Method:** d\n"
    ftext = "\n".join(f"### {f}\n\n{PLAIN} Says {f[:3]}.{tail}" for f in funcs)
    assert not check_functions(ftext, funcs)
    assert any(
        "polygon" in e for e in check_functions(ftext.replace("### polygon", "### x"), funcs)
    )
    assert any("In plain" in e for e in check_functions(ftext.replace(PLAIN, "x"), funcs))
    plain = {f: f"Says {f[:3]}." for f in funcs}
    good = (
        f"# P\n{LANGUAGES}\n\n## Release notes\n\n### NewRectangle\n\n{PLAIN} Says Rec.\n\n"
        f"### polygon\n\n{PLAIN} Says pol.\n\n{FOOTER}\n"
    )
    assert not check_page("p.md", good, funcs, plain)
    cases = [
        (good.replace("### polygon", "### other"), "p.md: function polygon"),
        (good.replace("Says pol.", "Says other."), "p.md: In plain words of polygon"),
        (good.replace(FOOTER, ""), "p.md: the footer"),
        (good.replace(LANGUAGES, ""), "p.md: the Languages line"),
        (good.replace("## Release notes", "## Notes"), "p.md: ## Release notes"),
        (good.replace("# P", "# P\nSee PLAN.md"), "p.md: banned text: PLAN.md"),
    ]
    for text, start in cases:
        errs = check_page("p.md", text, funcs, plain)
        assert any(e.startswith(start) for e in errs), (start, errs)
    omitted = good.replace("### polygon", "### other") + "\nNot in this language: polygon\n"
    assert not check_page("p.md", omitted, funcs, plain)
    technical = good.replace(FOOTER, "") + "## Technical notes\n\nSee PLAN.md\n" + FOOTER
    assert not check_page("p.md", technical, funcs, plain)
    assert not check_page("functions.md", f"# F\n{LANGUAGES}\n{FOOTER}", funcs, plain)
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    sys.exit(
        self_test() if "--self-test" in sys.argv else run(Path(__file__).resolve().parent.parent)
    )
