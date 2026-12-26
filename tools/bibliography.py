#!/usr/bin/env python3
"""Bibliography register of the public functions (standard library only).

  python3 -I tools/bibliography.py --check       fail when the register is wrong or a file is stale
  python3 -I tools/bibliography.py --write       write works.bib, the bibliography page, the rustdoc
                                                  "# References" parts, the Sources lines and the
                                                  README line
  python3 -I tools/bibliography.py --self-test   prove each failure of --check on a small sample

Register: docs/bibliography/works.toml, docs/bibliography/functions.toml,
docs/missing-citations.txt, docs/bibliography/first-gaps.txt, docs/methods/<module>.md.
The form is in docs/bibliography/README.md.
A module is in scope when functions.toml has an entry with `module = "<module>"`.
"""
import re
import sys
import tempfile
import tomllib
from collections.abc import Callable
from contextlib import suppress
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
WORDS = {
    "direct": "read directly",
    "via": "taken from another work that was read",
    "none": "not read (no source text was read)",
}
RB, RE = "<!-- bibliography:begin -->", "<!-- bibliography:end -->"


def slug(heading: str) -> str:
    """Return the anchor of a markdown heading."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower()).replace(" ", "-")


def load(root: Path) -> tuple[dict, dict, dict, set]:
    """Read the register files: works, functions, gaps and first gaps."""
    d = root / "docs/bibliography"
    works = tomllib.loads((d / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((d / "functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    p = root / "docs/missing-citations.txt"
    for line in p.read_text(encoding="utf-8").splitlines() if p.exists() else []:
        if line.strip():
            n, _, why = line.partition("\t")
            gaps[n] = why
    p = d / "first-gaps.txt"
    first = set()
    if p.exists():
        first = {x.strip() for x in p.read_text(encoding="utf-8").splitlines() if x.strip()}
    return works, funcs, gaps, first


def scan_src(root: Path, modules: set | list) -> list:
    """Public functions: list of (module, type or None, name, line index, in_macro)."""
    out = []
    for mod in sorted(modules):
        f = root / "src" / f"{mod}.rs"
        if not f.exists():
            continue
        typ, mode = None, None
        for i, line in enumerate(f.read_text(encoding="utf-8").splitlines()):
            if line.startswith("}"):
                typ, mode = None, None
                continue
            if line.startswith("macro_rules!"):
                mode = "macro"
            elif re.match(r"(#\[[^\]]*\]\s*)?(pub )?mod \w+", line) or line.startswith("mod "):
                mode = "mod"
            elif line.startswith("impl"):
                m = re.match(r"impl(?:<.*?>)?\s+([A-Za-z_]\w*)", line)
                typ = m[1] if m and " for " not in line else None
                if " for " in line:
                    mode = "traitimpl"
            m = re.match(r"\s*pub (?:const )?fn ([A-Za-z_]\w*)", line)
            nested = mode is None and line.startswith("    ") and typ is None
            if m and mode in (None, "macro") and not nested:
                out.append((mod, typ, m[1], i, mode == "macro"))
    return out


def resolve(
    funcs: dict, mod: str | None, typ: str | None, name: str, *, macro: bool
) -> str | None:
    """Return the entry name that covers a public function, or None."""
    if typ is None and not macro:
        return name if name in funcs else None
    if typ and f"{typ}::{name}" in funcs:
        return f"{typ}::{name}"
    if typ and f"{typ}::*" in funcs:
        return f"{typ}::*"
    if macro:
        for k, v in funcs.items():
            if v.get("module") == mod and k.endswith((f"::{name}", "::*")):
                return k
    return None


def headings(root: Path, method: str) -> tuple[list | None, str]:
    """Return the heading anchors of a method file and the wanted fragment."""
    path, _, frag = method.partition("#")
    f = root / path
    if not f.exists():
        return None, frag
    hs = [slug(ln[3:]) for ln in f.read_text(encoding="utf-8").splitlines() if ln.startswith("## ")]
    return hs, frag


def complete(root: Path, funcs: dict, name: str, seen: tuple = ()) -> bool:
    """Tell whether the entry has a full source or a full derivation."""
    e = funcs[name]
    k = e.get("kind")
    if k == "same-as":
        of = e.get("of")
        if of not in funcs or of in seen or name in seen:
            return False
        return complete(root, funcs, of, (*seen, name))
    if k in ("definition", "derived"):
        hs, frag = headings(root, e.get("method", ""))
        return bool(hs) and frag in hs
    return any(r.get("read") in ("direct", "via") and r.get("locator", "") not in ("", "missing")
               for r in e.get("refs", []))


def entry_errors(root: Path, works: dict, funcs: dict, name: str, e: dict) -> list:
    """Return the errors of one register entry."""
    errs = []
    if e.get("kind") not in KINDS:
        return [f"{name}: kind must be one of {sorted(KINDS)}"]
    if not e.get("module"):
        errs.append(f'{name}: write module = "<module>"')
    if e["kind"] == "same-as":
        if e.get("of") not in funcs:
            errs.append(f"{name}: same-as needs `of` = the name of an entry")
        if e.get("refs"):
            errs.append(f"{name}: a same-as entry has no refs")
    elif e.get("method"):
        hs, frag = headings(root, e["method"])
        if hs is None:
            errs.append(f"{name}: method file of {e['method']} does not exist")
        elif frag not in hs:
            errs.append(f"{name}: no heading for {e['method']}: write a `## ` section for it")
    else:
        errs.append(f'{name}: write method = "docs/methods/<module>.md#<heading>"')
    for r in e.get("refs", []):
        errs.extend(ref_errors(name, works, r))
    return errs


def ref_errors(name: str, works: dict, r: dict) -> list:
    """Return the errors of one reference of an entry."""
    errs = []
    w = r.get("work")
    rd = r.get("read")
    if w not in works:
        errs.append(f"{name}: ref names no work {w!r}: add it to works.toml")
    if rd not in READS:
        errs.append(f"{name}: ref of {w}: read must be direct, via or none")
    if r.get("role") not in ROLES:
        errs.append(f"{name}: ref of {w}: role must be one of {sorted(ROLES)}")
    if rd == "via" and r.get("via") not in works:
        errs.append(
            f"{name}: ref of {w}: read is via, write `via` = the key of the work that was read"
        )
    if rd in ("direct", "via") and r.get("locator", "") in ("", "missing"):
        errs.append(f"{name}: ref of {w}: a direct or via ref needs a locator")
    return errs


def exists_in_src(pubs: list, name: str, mod: str | None) -> bool:
    """Tell whether the entry name is a public function of the module."""
    typ, _, fn = name.rpartition("::")
    for m, t, n, _i, mac in pubs:
        if m != mod:
            continue
        if t == typ and fn in ("*", n):
            return True
        if not typ and t is None and n == fn:
            return True
        if mac and fn in (n, "*"):
            return True
    return False


def gap_errors(root: Path, funcs: dict, pubs: list, gaps: dict, first: set) -> list:
    """Return the errors of the entries, the gaps and the first-gaps list."""
    errs = []
    for mod, typ, n, _i, mac in pubs:
        full = f"{typ}::{n}" if typ else n
        if resolve(funcs, mod, typ, n, macro=mac) is None and full not in gaps:
            errs.append(
                f"{full}: public function with no entry: add it to "
                "docs/bibliography/functions.toml "
                "(and a section to its method file), or list it in docs/missing-citations.txt"
            )
    for name, e in funcs.items():
        if e.get("kind") not in KINDS:
            continue
        done = complete(root, funcs, name)
        if name in gaps and done:
            errs.append(f"{name}: complete but in docs/missing-citations.txt: remove the line")
        if name not in gaps and not done:
            errs.append(f"{name}: not complete: add a locator with read direct or via, "
                        "a full derivation, or a "
                        "line `name<TAB>reason` to docs/missing-citations.txt")
    errs.extend(f"{g}: gap name is not in docs/bibliography/first-gaps.txt "
                "(the list only gets shorter)"
                for g in gaps if g not in first)
    return errs


def spec_errors(root: Path, works: dict, funcs: dict) -> list:
    """Return the errors of the work citations in the spec files."""
    errs = []
    sp = root / "spec"
    for f in sorted(sp.glob("*.yaml")) if sp.exists() else []:
        work = None
        for ln, line in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
            m = re.match(r"\s*-?\s*work:\s*(\S+)", line)
            if m:
                work = m[1].strip("\"'")
                if work not in works:
                    errs.append(f"{f.name}:{ln}: spec cites no work {work!r}: add it to works.toml")
                    work = None
            m = re.match(r"\s*read:\s*(\w+)", line)
            if m and work:
                top = max((RANK.get(r.get("read"), 0)
                           for e in funcs.values() for r in e.get("refs", [])
                           if r.get("work") == work), default=0)
                if RANK.get(m[1], 0) > top:
                    errs.append(
                        f"{f.name}:{ln}: read {m[1]} says more than the register for {work}"
                    )
                work = None
    return errs


def check(root: Path) -> list:
    """Return every error of the register and of the written files."""
    works, funcs, gaps, first = load(root)
    mods = {v.get("module") for v in funcs.values()}
    mods.discard(None)
    pubs = scan_src(root, mods)
    errs = []
    for name, e in funcs.items():
        errs.extend(entry_errors(root, works, funcs, name, e))
        if e.get("kind") in KINDS and not exists_in_src(pubs, name, e.get("module")):
            errs.append(f"{name}: the name does not exist in src/{e.get('module')}.rs")
    errs.extend(gap_errors(root, funcs, pubs, gaps, first))
    errs.extend(spec_errors(root, works, funcs))
    if not errs:
        for rel, text in render(root, works, funcs, gaps, pubs).items():
            p = root / rel
            if not p.exists() or p.read_text(encoding="utf-8") != text:
                errs.append(
                    f"{rel}: differs from what --write gives: run tools/bibliography.py --write"
                )
    return errs


def authors_of(w: dict) -> str:
    """Join the authors of a work."""
    return " and ".join(w.get("authors", []))


def render_bib(works: dict) -> str:
    """Render works.bib."""
    bib = []
    for k, w in works.items():
        bib.append(f"@misc{{{k},")
        bib.append(f"  author = {{{authors_of(w)}}},")
        bib.append(f"  title = {{{w.get('title', '')}}},")
        bib.append(f"  year = {{{w.get('year', '')}}},")
        bib.extend(f"  {f} = {{{w[f]}}}," for f in
                   ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url")
                   if w.get(f))
        bib.append(f"  note = {{kind: {w.get('kind', '')}; checked: {w.get('checked', 'no')}}}")
        bib.append("}\n")
    return "\n".join(bib)


def render_page(works: dict, funcs: dict) -> str:
    """Render the bibliography page."""
    page = ["# Bibliography", "",
            "Each work that a public function names, the functions that use it and what was read.",
            ("A work with `read: none` was not read; its functions stay in "
             "`docs/missing-citations.txt`."), ""]
    for k, w in works.items():
        page.append(f"## {k}")
        page.append("")
        page.append(f"{authors_of(w)}, *{w.get('title', '')}*, {w.get('year', '')}. "
                    f"Kind: {w.get('kind', '')}. "
                    f"Checked: {w.get('checked', 'no')}.")
        page.append("")
        page.extend(f"- `{n}`: {r.get('role')}, locator {r.get('locator', 'missing')}, "
                    f"{WORDS[r.get('read', 'none')]}"
                    for n, e in funcs.items() for r in e.get("refs", []) if r.get("work") == k)
        page.append("")
    return "\n".join(page)


def make_sources(works: dict, gaps: dict) -> Callable[[str, dict], str]:
    """Make the function that renders the Sources line of an entry."""
    def sources(n: str, e: dict) -> str:
        if e["kind"] == "same-as":
            return f"Same method as `{e['of']}`."
        parts = [str(e["kind"])]
        for r in e.get("refs", []):
            w = works.get(r["work"], {})
            parts.append(f"`{r['work']}` ({authors_of(w)}, {w.get('year', '')}), "
                         f"{r.get('role')}, locator "
                         f"{r.get('locator', 'missing')}, {WORDS[r.get('read', 'none')]}")
        s = "; ".join(parts) + f". Method: `{e['method']}`."
        if n in gaps:
            s += f" Open gap: {gaps[n]}."
        return s
    return sources


def rustdoc_text(
    root: Path, mod: str, funcs: dict, pubs: list, sources: Callable[[str, dict], str]
) -> str:
    """Return the module source with the "# References" parts written."""
    lines = (root / "src" / f"{mod}.rs").read_text(encoding="utf-8").splitlines()
    edits = []
    for (m, typ, n, i, mac) in pubs:
        key = None if (m != mod or mac) else resolve(funcs, m, typ, n, macro=mac)
        if key is not None:
            edits.append((i, key))
    for i, key in sorted(edits, reverse=True):
        j = i
        while j > 0 and lines[j - 1].lstrip().startswith("#["):
            j -= 1
        k = j
        while k > 0 and lines[k - 1].lstrip().startswith("///"):
            k -= 1
        ind = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
        block = lines[k:j]
        for x, ln in enumerate(block):
            if ln.strip() == "/// # References":
                block = block[:x]
                break
        while block and block[-1].strip() == "///":
            block.pop()
        ref = [f"{ind}///", f"{ind}/// # References", f"{ind}///",
               f"{ind}/// {sources(key, funcs[key])}"]
        lines[k:j] = block + ref
    return "\n".join(lines) + "\n"


def functions_page(fp: Path, funcs: dict, sources: Callable[[str, dict], str]) -> str:
    """Return the functions page with the Sources lines written."""
    out, cur = [], None
    for line in fp.read_text(encoding="utf-8").split("\n"):
        if line.startswith("**Sources:**"):
            if out and out[-1] == "":
                out.pop()
            continue
        out.append(line)
        if line.startswith("### "):
            cur = line[4:].strip()
        if line.startswith("**Method:**") and cur:
            typ, _, n = cur.rpartition("::")
            key = resolve(funcs, None, typ or None, n, macro=False)
            if key is None and typ == "":
                key = cur if cur in funcs else None
            if key:
                out += ["", f"**Sources:** {sources(key, funcs[key])}"]
    return "\n".join(out)


def readme_text(root: Path, funcs: dict, pubs: list) -> str | None:
    """Return the README text with the Sources line written, or None."""
    rp = root / "README.md"
    if not rp.exists():
        return None
    total = len(pubs)
    done = sum(1 for (mod, typ, n, _i, mac) in pubs
               if (key := resolve(funcs, mod, typ, n, macro=mac)) and complete(root, funcs, key))
    line = (f"{RB}\nSources: {done} of {total} public functions in the registered modules have a "
            f"complete source "
            f"and method; {total - done} are open gaps. See "
            f"[the bibliography](docs/pages/bibliography.md) and "
            f"`docs/missing-citations.txt`.\n{RE}")
    t = rp.read_text(encoding="utf-8")
    if RB in t and RE in t:
        a, b = t.index(RB), t.index(RE) + len(RE)
        return t[:a] + line + t[b:]
    k = t.rfind("\n---\n**[")
    return t[:k] + "\n" + line + "\n" + t[k:] if k >= 0 else t.rstrip("\n") + "\n\n" + line + "\n"


def render(root: Path, works: dict, funcs: dict, gaps: dict, pubs: list) -> dict:
    """Return {relative path: new text} for every written file."""
    files = {"docs/bibliography/works.bib": render_bib(works),
             "docs/pages/bibliography.md": render_page(works, funcs)}
    sources = make_sources(works, gaps)
    for mod in sorted({e["module"] for e in funcs.values()}):
        files[f"src/{mod}.rs"] = rustdoc_text(root, mod, funcs, pubs, sources)
    fp = root / "docs/pages/functions.md"
    if fp.exists():
        files["docs/pages/functions.md"] = functions_page(fp, funcs, sources)
    readme = readme_text(root, funcs, pubs)
    if readme is not None:
        files["README.md"] = readme
    return files


def write(root: Path) -> None:
    """Write every file of the register."""
    works, funcs, gaps, _first = load(root)
    mods = {v.get("module") for v in funcs.values()}
    pubs = scan_src(root, mods)
    for rel, text in render(root, works, funcs, gaps, pubs).items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding="utf-8")


FUNCS_TOML = "docs/bibliography/functions.toml"
SAMPLE_SRC = "pub fn alpha(x: f64) -> f64 {\n    x\n}\n\npub fn beta(x: f64) -> f64 {\n    x\n}\n"
SAMPLE_WORKS = '[w1]\nkind = "paper"\nauthors = ["A"]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
SAMPLE_FUNCS = ('["alpha"]\nmodule = "m"\nkind = "textbook"\nmethod = "docs/methods/m.md#alpha"\n'
                'refs = [{work = "w1", locator = "p. 1", read = "direct", role = "formula"}]\n'
                '["beta"]\nmodule = "m"\nkind = "definition"\nmethod = "docs/methods/m.md#beta"\n')
SAMPLE_METHOD = "# m\n\n## alpha\n\ntext\n\n## beta\n\ntext\n"


def sample(base: Path, **kw: str) -> Path:
    """Write a small sample register in a folder."""
    files = {"src/m.rs": SAMPLE_SRC, "docs/bibliography/works.toml": SAMPLE_WORKS,
             FUNCS_TOML: SAMPLE_FUNCS, "docs/methods/m.md": SAMPLE_METHOD,
             "docs/missing-citations.txt": "", "docs/bibliography/first-gaps.txt": ""}
    files.update(kw)
    for rel, text in files.items():
        p = base / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")
    return base


def self_test() -> None:
    """Prove each failure of --check on a small sample."""
    def run(**kw: str) -> list:
        with tempfile.TemporaryDirectory() as d:
            root = sample(Path(d), **kw)
            # a broken sample cannot be written; check reports it
            with suppress(OSError, KeyError, ValueError):
                write(root)
            return check(root)

    def has(errs: list, text: str) -> None:
        assert any(text in e for e in errs), (text, errs)

    assert run() == [], run()
    ft, mc, fg = FUNCS_TOML, "docs/missing-citations.txt", "docs/bibliography/first-gaps.txt"
    has(run(**{"src/m.rs": SAMPLE_SRC + "\npub fn gamma() {}\n"}),
        "gamma: public function with no entry")
    has(run(**{mc: "alpha\twhy\n", fg: "alpha\n"}),
        "alpha: complete but in docs/missing-citations.txt")
    has(run(**{mc: "beta\twhy\n"}), "gap name is not in docs/bibliography/first-gaps.txt")
    ghost = SAMPLE_FUNCS + '["ghost"]\nmodule = "m"\nkind = "definition"\n'
    has(run(**{ft: ghost + 'method = "docs/methods/m.md#beta"\n'}),
        "ghost: the name does not exist")
    has(run(**{ft: SAMPLE_FUNCS.replace('work = "w1"', 'work = "nope"')}), "names no work")
    has(run(**{ft: SAMPLE_FUNCS.replace('read = "direct"', 'read = "via"')}), "write `via`")
    has(run(**{"docs/methods/m.md": "# m\n\n## alpha\n"}),
        "no heading for docs/methods/m.md#beta")
    nolocator = SAMPLE_FUNCS.replace("p. 1", "missing")
    has(run(**{ft: nolocator}), "needs a locator")
    has(run(**{ft: nolocator}), "not complete")
    with tempfile.TemporaryDirectory() as d:
        root = sample(Path(d))
        write(root)
        (root / "docs/pages/bibliography.md").write_text("old\n", encoding="utf-8")
        has(check(root), "differs from what --write gives")
    print("bibliography self-test ok")


def main(argv: list[str]) -> int:
    """Run the command line."""
    root = Path(__file__).resolve().parent.parent
    if "--self-test" in argv:
        self_test()
    elif "--write" in argv:
        write(root)
    elif "--check" in argv:
        errs = check(root)
        for e in errs:
            print("bibliography: " + e, file=sys.stderr)
        if errs:
            return 1
        print("bibliography check ok")
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
