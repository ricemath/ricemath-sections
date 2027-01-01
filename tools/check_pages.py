"""Check the user pages: functions.md and each page with the line <!-- user-page -->.

Usage: python3 -I tools/check_pages.py [--self-test]. Standard library only. Names are compared
without case, "_" or "::"; a "New" prefix is allowed (Go).
"""

import re
import sys
from collections.abc import Mapping
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-sections/blob/main/"
LANGUAGE_DATA = (  # name=path of the page
    "Rust=README.md;Go=go/README.md;Python=python/README.md;"
    "JavaScript and TypeScript=wasm/js/README.md;C=docs/c-api.md;R=r/README.md;Perl=docs/perl.md;"
    "Java=java/README.md;Ada=docs/ada.md;Kotlin=kotlin/README.md;Fortran=fortran/README.md;"
    "MATLAB and Octave=docs/matlab.md;"
    "C# and .NET=csharp/README.md;Excel=docs/excel.md;PHP=php/README.md;Swift=swift/README.md;"
    "Visual Basic=vb/README.md;COBOL=cobol/README.md"
)
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{n}]({BASE + t})"
    for n, t in (item.split("=") for item in LANGUAGE_DATA.split(";"))
)
IN_PREPARATION = "<!-- package: in preparation -->"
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
BANNED = [
    re.compile(w, re.IGNORECASE)
    for w in (
        "factory-progress",
        "dev-0",
        "PLAN.md",
        "mutants",
        "lint standard",
        "fixture",
        "route O",
        "route X",
        "not yet published",
        "names no overlap",
        r"not on (?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)",
        r"not yet on (?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)",
        r"not in (?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io|the Alire index)",
    )
]
TECH = "\n## Technical notes"
PLAIN = "**In plain words:**"
LABELS = [PLAIN, "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "cobol/README.md",
    "fortran/README.md",
    "java/README.md",
    "csharp/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "docs/guide/numbers-with-an-uncertainty.md",
]
EXEMPT = ("functions.md", "under-construction.md", "numbers-with-an-uncertainty.md")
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
    # The number forms are written by tools/gen_number_forms.py and follow their plain function.
    forms = (
        set(
            re.findall(
                r"^pub fn (\w+)",
                "\n".join(
                    p.read_text(encoding="utf-8")
                    for p in (root / "src/generated").glob("*.rs")
                ),
                FLAGS,
            )
        )
        if (root / "src/generated").is_dir()
        else set()
    )
    found = ["Shape::section"] + [n for n in names if n[0].islower() and n not in forms]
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
    errs += [f"{name}: banned text: {w.pattern}" for w in BANNED if w.search(main)]
    return errs


def check_page(
    name: str, text: str, funcs: list[str], plain: Mapping[str, str | None]
) -> list[str]:
    """Return the faults of one user page."""
    errs = check_frame(name, text)
    if name.endswith(EXEMPT) or IN_PREPARATION in text:
        return errs
    omitted: set[str] = set()
    for line in re.findall(r"^Not in this language: (.*)$", text, FLAGS):
        omitted |= {norm(n) for n in re.split(r",| and ", line)}
    secs = sections(text)
    for func in funcs:
        alts = alternatives(func)
        if alts & omitted:
            continue
        body = next((secs[a] for a in sorted(alts) if a in secs), None)
        if body is None:
            if not alts & omitted:
                errs.append(
                    f"{name}: function {func} is not documented and not omitted"
                )
        elif plain_of(body) != plain[func]:
            errs.append(f"{name}: In plain words of {func} differs from functions.md")
    return errs


def available_functions(
    name: str, funcs: list[str], secs: Mapping[str, str]
) -> list[str]:
    """Select functions whose declared availability includes this page's language."""
    if name == "README.md":
        return funcs
    language = {
        "docs/go.md": "Go",
        "docs/ada.md": "Ada",
        "docs/wasm.md": "JavaScript and TypeScript",
        "docs/excel.md": "Excel",
        "docs/excel-xll.md": "Excel",
        "docs/python.md": "Python",
    }.get(name)
    if language is None:
        for entry in LANGUAGE_DATA.split(";"):
            label, target = entry.split("=")
            if name == target or name in (
                target + "/README.md",
                "docs/" + target + ".md",
            ):
                language = label
                break
    selected = []
    for func in funcs:
        match = re.search(r"\*\*Availability:\*\* ([^\n]+)", secs.get(norm(func), ""))
        if match is None or language in match[1].rstrip(".").split(", "):
            selected.append(func)
    return selected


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
            name = path.relative_to(root).as_posix()
            errs += check_page(
                name, text, available_functions(name, funcs, secs), plain
            )
    for err in errs:
        print(f"check_pages: ERROR: {err}")
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


def self_test() -> int:
    """Run each fault case on small pages; fail on the first wrong result."""
    added = {norm("Channel::tapered"): "**Availability:** Rust."}
    funcs_for_test = ["Channel::new", "Channel::tapered"]
    mixed = {norm("Channel::tapered"): "**Availability:** Rust, C, Python."}
    assert available_functions("docs/c-api.md", funcs_for_test, mixed) == funcs_for_test
    assert (
        available_functions("python/README.md", funcs_for_test, mixed) == funcs_for_test
    )
    assert available_functions("java/README.md", funcs_for_test, mixed) == [
        "Channel::new"
    ]
    assert available_functions("README.md", funcs_for_test, added) == funcs_for_test
    assert available_functions("go/README.md", funcs_for_test, added) == [
        "Channel::new"
    ]
    ports = {
        norm(
            "Channel::tapered"
        ): "**Availability:** Rust, Go, Ada, JavaScript and TypeScript, Excel."
    }
    for page in ("go/README.md", "docs/ada.md", "wasm/js/README.md", "docs/excel.md"):
        assert available_functions(page, funcs_for_test, ports) == funcs_for_test
    assert available_functions("python/README.md", funcs_for_test, ports) == [
        "Channel::new"
    ]
    funcs = ["Rectangle::new", "polygon"]
    tail = (
        "\n\n**Inputs:** a\n\n**Result:** b\n\n**It fails when:** c\n\n**Method:** d\n"
    )
    ftext = "\n".join(f"### {f}\n\n{PLAIN} Says {f[:3]}.{tail}" for f in funcs)
    assert not check_functions(ftext, funcs)
    for bad in (ftext.replace("### polygon", "### x"), ftext.replace(PLAIN, "x")):
        assert check_functions(bad, funcs)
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
        (
            good.replace("Says pol.", "The package is not on NuGet yet."),
            "p.md: banned text: not on",
        ),
    ]
    for text, start in cases:
        errs = check_page("p.md", text, funcs, plain)
        assert any(e.startswith(start) for e in errs), (start, errs)
    omitted = (
        good.replace("### polygon", "### other") + "\nNot in this language: polygon\n"
    )
    assert not check_page("p.md", omitted, funcs, plain)
    collision = good + "\nNot in this language: Rectangle::new\n"
    assert not check_page("p.md", collision, funcs, plain)
    assert "fortran/README.md" in PAGES
    gone = good.replace("### polygon", "### other").replace("Says pol.", "Says other.")
    assert any(
        "function polygon" in e
        for e in check_page("fortran/README.md", gone, funcs, plain)
    )
    technical = (
        good.replace(FOOTER, "") + "## Technical notes\n\nSee PLAN.md\n" + FOOTER
    )
    assert not check_page("p.md", technical, funcs, plain)
    assert not check_page("functions.md", f"# F\n{LANGUAGES}\n{FOOTER}", funcs, plain)
    for page in (
        "kotlin/README.md",
        "php/README.md",
        "swift/README.md",
        "vb/README.md",
    ):
        assert page in PAGES
        assert not check_page(
            page, good.replace("# P", f"# P\n{IN_PREPARATION}"), funcs, {}
        )
        assert not check_page(
            page,
            f"# P\n{IN_PREPARATION}\n{LANGUAGES}\n\n## Release notes\n\n{FOOTER}\n",
            funcs,
            plain,
        )
        assert check_page(page, good.replace("### polygon", "### other"), funcs, plain)
        stub = f"# P\n{LANGUAGES}\n\n## Release notes\n\n{FOOTER}\n"
        assert any("function" in e for e in check_page(page, stub, funcs, plain))
        assert check_page(page, f"# P\n{IN_PREPARATION}\n", funcs, plain)
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    sys.exit(
        self_test()
        if "--self-test" in sys.argv
        else run(Path(__file__).resolve().parent.parent)
    )
