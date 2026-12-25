#!/usr/bin/env python3
"""Bibliography register of the public functions (standard library only).

  python3 -I tools/bibliography.py --check       fail when the register is wrong or a written file is stale
  python3 -I tools/bibliography.py --write       write works.bib, the bibliography page, the rustdoc
                                                  "# References" parts, the Sources lines and the README line
  python3 -I tools/bibliography.py --self-test   prove each failure of --check on a small sample

Register: docs/bibliography/works.toml, docs/bibliography/functions.toml, docs/missing-citations.txt,
docs/bibliography/first-gaps.txt, docs/methods/<module>.md. The form is in docs/bibliography/README.md.
A module is in scope when functions.toml has an entry with `module = "<module>"`.
"""
import re
import sys
import tempfile
import tomllib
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


def slug(heading):
    s = re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower())
    return s.replace(" ", "-")


def load(root):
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
    first = set(x.strip() for x in p.read_text(encoding="utf-8").splitlines() if x.strip()) if p.exists() else set()
    return works, funcs, gaps, first


def scan_src(root, modules):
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
                typ = m.group(1) if m and " for " not in line else None
                if " for " in line:
                    mode = "traitimpl"
            m = re.match(r"\s*pub (?:const )?fn ([A-Za-z_]\w*)", line)
            if m and mode in (None, "macro") and not (mode is None and line.startswith("    ") and typ is None):
                out.append((mod, typ, m.group(1), i, mode == "macro"))
    return out


def resolve(funcs, mod, typ, name, macro):
    """The entry name that covers a public function, or None."""
    if typ is None and not macro:
        return name if name in funcs else None
    if typ and f"{typ}::{name}" in funcs:
        return f"{typ}::{name}"
    if typ and f"{typ}::*" in funcs:
        return f"{typ}::*"
    if macro:
        for k, v in funcs.items():
            if v.get("module") == mod and (k.endswith(f"::{name}") or k.endswith("::*")):
                return k
    return None


def headings(root, method):
    path, _, frag = method.partition("#")
    f = root / path
    if not f.exists():
        return None, frag
    hs = [slug(l[3:]) for l in f.read_text(encoding="utf-8").splitlines() if l.startswith("## ")]
    return hs, frag


def complete(root, funcs, name, seen=()):
    e = funcs[name]
    k = e.get("kind")
    if k == "same-as":
        of = e.get("of")
        if of not in funcs or of in seen or name in seen:
            return False
        return complete(root, funcs, of, seen + (name,))
    if k in ("definition", "derived"):
        hs, frag = headings(root, e.get("method", ""))
        return bool(hs) and frag in hs
    return any(r.get("read") in ("direct", "via") and r.get("locator", "") not in ("", "missing")
               for r in e.get("refs", []))


def check(root):
    errs = []
    works, funcs, gaps, first = load(root)
    mods = {v.get("module") for v in funcs.values()}
    mods.discard(None)
    pubs = scan_src(root, mods)
    for name, e in funcs.items():
        if e.get("kind") not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
            continue
        if not e.get("module"):
            errs.append(f"{name}: write module = \"<module>\"")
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
            errs.append(f"{name}: write method = \"docs/methods/<module>.md#<heading>\"")
        for r in e.get("refs", []):
            w = r.get("work")
            if w not in works:
                errs.append(f"{name}: ref names no work {w!r}: add it to works.toml")
            rd = r.get("read")
            if rd not in READS:
                errs.append(f"{name}: ref of {w}: read must be direct, via or none")
            if r.get("role") not in ROLES:
                errs.append(f"{name}: ref of {w}: role must be one of {sorted(ROLES)}")
            if rd == "via" and r.get("via") not in works:
                errs.append(f"{name}: ref of {w}: read is via, write `via` = the key of the work that was read")
            if rd in ("direct", "via") and r.get("locator", "") in ("", "missing"):
                errs.append(f"{name}: ref of {w}: a direct or via ref needs a locator")
        # the name exists in src
        mod = e.get("module")
        typ, _, fn = name.rpartition("::")
        ok = False
        for (m, t, n, _i, mac) in pubs:
            if m == mod and ((t == typ and (fn == "*" or fn == n)) or (not typ and t is None and n == fn)
                             or (mac and (fn == n or fn == "*"))):
                ok = True
        if not ok:
            errs.append(f"{name}: the name does not exist in src/{mod}.rs")
    for mod, typ, n, _i, mac in pubs:
        key = resolve(funcs, mod, typ, n, mac)
        full = f"{typ}::{n}" if typ else n
        if key is None:
            if full not in gaps:
                errs.append(f"{full}: public function with no entry: add it to docs/bibliography/functions.toml "
                            "(and a section to its method file), or list it in docs/missing-citations.txt")
    for name in funcs:
        if name in gaps and name in funcs and funcs[name].get("kind") in KINDS and complete(root, funcs, name):
            errs.append(f"{name}: complete but in docs/missing-citations.txt: remove the line")
        if name not in gaps and funcs[name].get("kind") in KINDS and not complete(root, funcs, name):
            errs.append(f"{name}: not complete: add a locator with read direct or via, a full derivation, or a "
                        "line `name<TAB>reason` to docs/missing-citations.txt")
    for g in gaps:
        if g not in first:
            errs.append(f"{g}: gap name is not in docs/bibliography/first-gaps.txt (the list only gets shorter)")
    sp = root / "spec"
    for f in sorted(sp.glob("*.yaml")) if sp.exists() else []:
        work = None
        for ln, line in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
            m = re.match(r"\s*-?\s*work:\s*(\S+)", line)
            if m:
                work = m.group(1).strip("\"'")
                if work not in works:
                    errs.append(f"{f.name}:{ln}: spec cites no work {work!r}: add it to works.toml")
                    work = None
            m = re.match(r"\s*read:\s*(\w+)", line)
            if m and work:
                top = max((RANK.get(r.get("read"), 0) for e in funcs.values() for r in e.get("refs", [])
                           if r.get("work") == work), default=0)
                if RANK.get(m.group(1), 0) > top:
                    errs.append(f"{f.name}:{ln}: read {m.group(1)} says more than the register for {work}")
                work = None
    if not errs:
        for rel, text in render(root, works, funcs, gaps, pubs).items():
            p = root / rel
            if not p.exists() or p.read_text(encoding="utf-8") != text:
                errs.append(f"{rel}: differs from what --write gives: run tools/bibliography.py --write")
    return errs


def authors_of(w):
    return " and ".join(w.get("authors", []))


def render(root, works, funcs, gaps, pubs):
    """Return {relative path: new text} for every written file."""
    files = {}
    bib = []
    for k, w in works.items():
        bib.append(f"@misc{{{k},")
        bib.append(f"  author = {{{authors_of(w)}}},")
        bib.append(f"  title = {{{w.get('title', '')}}},")
        bib.append(f"  year = {{{w.get('year', '')}}},")
        for f in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if w.get(f):
                bib.append(f"  {f} = {{{w[f]}}},")
        bib.append(f"  note = {{kind: {w.get('kind', '')}; checked: {w.get('checked', 'no')}}}")
        bib.append("}\n")
    files["docs/bibliography/works.bib"] = "\n".join(bib)
    page = ["# Bibliography", "",
            "Each work that a public function names, the functions that use it and what was read.",
            "A work with `read: none` was not read; its functions stay in `docs/missing-citations.txt`.", ""]
    for k, w in works.items():
        page.append(f"## {k}")
        page.append("")
        page.append(f"{authors_of(w)}, *{w.get('title', '')}*, {w.get('year', '')}. Kind: {w.get('kind', '')}. "
                    f"Checked: {w.get('checked', 'no')}.")
        page.append("")
        for n, e in funcs.items():
            for r in e.get("refs", []):
                if r.get("work") == k:
                    page.append(f"- `{n}`: {r.get('role')}, locator {r.get('locator', 'missing')}, "
                                f"{WORDS[r.get('read', 'none')]}")
        page.append("")
    files["docs/pages/bibliography.md"] = "\n".join(page)

    def sources(n, e):
        if e["kind"] == "same-as":
            return f"Same method as `{e['of']}`."
        parts = [f"{e['kind']}"]
        for r in e.get("refs", []):
            w = works.get(r["work"], {})
            parts.append(f"{r['work']} ({authors_of(w)}, {w.get('year', '')}), {r.get('role')}, locator "
                         f"{r.get('locator', 'missing')}, {WORDS[r.get('read', 'none')]}")
        s = "; ".join(parts) + f". Method: {e['method']}."
        if n in gaps:
            s += f" Open gap: {gaps[n]}."
        return s

    # rustdoc
    for mod in sorted({e["module"] for e in funcs.values()}):
        p = root / "src" / f"{mod}.rs"
        lines = p.read_text(encoding="utf-8").splitlines()
        edits = []
        for (m, typ, n, i, mac) in pubs:
            if m != mod or mac:
                continue
            key = resolve(funcs, m, typ, n, mac)
            if key is None:
                continue
            edits.append((i, key))
        for i, key in sorted(edits, reverse=True):
            j = i
            while j > 0 and lines[j - 1].lstrip().startswith("#["):
                j -= 1
            k = j
            while k > 0 and lines[k - 1].lstrip().startswith("///"):
                k -= 1
            ind = re.match(r"\s*", lines[i]).group(0)
            block = lines[k:j]
            for x, l in enumerate(block):
                if l.strip() == "/// # References":
                    block = block[:x]
                    break
            while block and block[-1].strip() == "///":
                block.pop()
            ref = [f"{ind}///", f"{ind}/// # References", f"{ind}///",
                   f"{ind}/// {sources(key, funcs[key])}"]
            lines[k:j] = block + ref
        files[f"src/{mod}.rs"] = "\n".join(lines) + "\n"
    # functions page
    fp = root / "docs/pages/functions.md"
    if fp.exists():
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
                key = resolve(funcs, None, typ or None, n, False) if cur else None
                if key is None and typ == "":
                    key = cur if cur in funcs else None
                if key:
                    out += ["", f"**Sources:** {sources(key, funcs[key])}"]
        files["docs/pages/functions.md"] = "\n".join(out)
    # README line
    total = done = 0
    for (mod, typ, n, _i, mac) in pubs:
        key = resolve(funcs, mod, typ, n, mac)
        total += 1
        if key and complete(root, funcs, key):
            done += 1
    line = (f"{RB}\nSources: {done} of {total} public functions in the registered modules have a complete source "
            f"and method; {total - done} are open gaps. See [the bibliography](docs/pages/bibliography.md) and "
            f"`docs/missing-citations.txt`.\n{RE}")
    rp = root / "README.md"
    if rp.exists():
        t = rp.read_text(encoding="utf-8")
        if RB in t and RE in t:
            a, b = t.index(RB), t.index(RE) + len(RE)
            t = t[:a] + line + t[b:]
        else:
            k = t.rfind("\nCopyright (c)")
            t = t[:k] + "\n" + line + "\n" + t[k:] if k >= 0 else t.rstrip("\n") + "\n\n" + line + "\n"
        files["README.md"] = t
    return files


def write(root):
    works, funcs, gaps, _first = load(root)
    mods = {v.get("module") for v in funcs.values()}
    pubs = scan_src(root, mods)
    for rel, text in render(root, works, funcs, gaps, pubs).items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding="utf-8")


SAMPLE_SRC = "pub fn alpha(x: f64) -> f64 {\n    x\n}\n\npub fn beta(x: f64) -> f64 {\n    x\n}\n"
SAMPLE_WORKS = '[w1]\nkind = "paper"\nauthors = ["A"]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
SAMPLE_FUNCS = ('["alpha"]\nmodule = "m"\nkind = "textbook"\nmethod = "docs/methods/m.md#alpha"\n'
                'refs = [{work = "w1", locator = "p. 1", read = "direct", role = "formula"}]\n'
                '["beta"]\nmodule = "m"\nkind = "definition"\nmethod = "docs/methods/m.md#beta"\n')
SAMPLE_METHOD = "# m\n\n## alpha\n\ntext\n\n## beta\n\ntext\n"


def sample(base, **kw):
    files = {"src/m.rs": SAMPLE_SRC, "docs/bibliography/works.toml": SAMPLE_WORKS,
             "docs/bibliography/functions.toml": SAMPLE_FUNCS, "docs/methods/m.md": SAMPLE_METHOD,
             "docs/missing-citations.txt": "", "docs/bibliography/first-gaps.txt": ""}
    files.update(kw)
    for rel, text in files.items():
        p = base / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")
    return base


def self_test():
    def run(**kw):
        with tempfile.TemporaryDirectory() as d:
            root = sample(Path(d), **kw)
            try:
                write(root)
            except Exception:  # a broken sample cannot be written; the check reports it
                pass
            return check(root)

    def has(errs, text):
        assert any(text in e for e in errs), (text, errs)

    assert run() == [], run()
    has(run(**{"src/m.rs": SAMPLE_SRC + "\npub fn gamma() {}\n"}), "gamma: public function with no entry")
    has(run(**{"docs/missing-citations.txt": "alpha\twhy\n", "docs/bibliography/first-gaps.txt": "alpha\n"}),
        "alpha: complete but in docs/missing-citations.txt")
    has(run(**{"docs/missing-citations.txt": "beta\twhy\n"}), "gap name is not in docs/bibliography/first-gaps.txt")
    has(run(**{"docs/bibliography/functions.toml": SAMPLE_FUNCS + '["ghost"]\nmodule = "m"\nkind = "definition"\n'
               'method = "docs/methods/m.md#beta"\n'}), "ghost: the name does not exist")
    has(run(**{"docs/bibliography/functions.toml": SAMPLE_FUNCS.replace('work = "w1"', 'work = "nope"')}),
        "names no work")
    has(run(**{"docs/bibliography/functions.toml": SAMPLE_FUNCS.replace('read = "direct"', 'read = "via"')}),
        "write `via`")
    has(run(**{"docs/methods/m.md": "# m\n\n## alpha\n"}), "no heading for docs/methods/m.md#beta")
    has(run(**{"docs/bibliography/functions.toml": SAMPLE_FUNCS.replace('p. 1', 'missing')}), "needs a locator")
    has(run(**{"docs/bibliography/functions.toml": SAMPLE_FUNCS.replace('p. 1', 'missing')}), "not complete")
    with tempfile.TemporaryDirectory() as d:
        root = sample(Path(d))
        write(root)
        (root / "docs/pages/bibliography.md").write_text("old\n", encoding="utf-8")
        has(check(root), "differs from what --write gives")
    print("bibliography self-test ok")


def main(argv):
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
