"""Check the examples files docs/examples/*.md (standard library only).

Each fenced block with the info string "<lang> run" is a complete program. The block that
follows it must be a "text output" block. The checker builds and runs each program with the
crate's own built library and compares its standard output with the output block.
Excel and Excel XLL blocks are cell formulas: the checker runs the same call in Rust and
compares the cell values.

Usage:
  python3 -I tools/check_examples.py              check every file
  python3 -I tools/check_examples.py --show       print the actual output of each block
  python3 -I tools/check_examples.py --update     paste the actual output into each output block
  python3 -I tools/check_examples.py --self-test  show that a bad file fails
"""

import asyncio
import os
import re
import shutil
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "examples-check"
LANGUAGES = [
    ("Rust", "rust"),
    ("C", "c"),
    ("Python", "python"),
    ("JavaScript", "js"),
    ("Go", "go"),
    ("Perl", "perl"),
    ("MATLAB", "matlab"),
    ("Excel", "excel"),
    ("Excel XLL", "xll"),
    ("Ada", "ada"),
]
TAG_OF = dict(LANGUAGES)
SUBSECTIONS = ["Get a result", "Read an error", "Use f32"]
FENCE = re.compile(r"^```(.*)$")
CARGO = ["cargo", "build", "--offline", "--locked", "-j", "2"]
LIB_SO = ROOT / "target" / "release" / "libricemath_sections_capi.so"
LIB_A = ROOT / "target" / "release" / "libricemath_sections_capi.a"
WASM = ROOT / "target" / "wasm" / "ricemath_sections_wasm.wasm"
MEX = ROOT / "target" / "matlab" / "ricemath_sections_mex.mex"
SECTION_FIELDS = [
    "area", "cx", "cy", "ixx", "iyy", "ixy", "polar", "i1", "i2", "theta", "rx", "ry", "r1", "r2",
    "c_left", "c_right", "c_bottom", "c_top", "zx_bottom", "zx_top", "zy_left", "zy_right",
    "zpx", "zpy",
]
# Rust calls that a cell formula can make: Excel name -> Rust expression of the argument.
CELL_CALLS = {"POLYGON": "ricemath_sections::polygon(&{args})"}


@dataclass
class Block:
    """One run block with its output block."""

    path: Path
    line: int
    lang: str
    subsection: str
    code: str
    expected: str

    def label(self) -> str:
        """Return the file, line, language and subsection of the block."""
        rel = self.path.relative_to(ROOT) if self.path.is_relative_to(ROOT) else self.path
        return f"{rel}:{self.line} {self.lang} ({self.subsection})"


Fence = tuple[int, str, str, int]
Heading = tuple[int, str]


def scan(lines: list[str], name: str, errors: list[str]) -> tuple[list[Fence], list[Heading]]:
    """Return the fenced blocks and the headings of the lines."""
    fences: list[Fence] = []
    headings: list[Heading] = []
    i = 0
    while i < len(lines):
        m = FENCE.match(lines[i])
        if m:
            start, info, body = i + 1, m.group(1).strip(), []
            i += 1
            while i < len(lines) and lines[i] != "```":
                body.append(lines[i])
                i += 1
            if i == len(lines):
                errors.append(f"{name}:{start}: fence is not closed")
            fences.append((start, info, "\n".join(body), len(headings)))
        elif lines[i].startswith("#"):
            headings.append((i + 1, lines[i]))
        i += 1
    return fences, headings


def heading_tree(headings: list[Heading], name: str, errors: list[str]) -> dict[str, list[str]]:
    """Return {language: [subsections]} and check the heading names."""
    lang = None
    tree: dict[str, list[str]] = {}
    for line_no, text in headings[1:]:
        if text.startswith("## "):
            lang = text[3:]
            if lang not in TAG_OF:
                errors.append(f"{name}:{line_no}: unknown language section '{lang}'")
            tree[lang] = []
        elif text.startswith("### ") and lang:
            sub = text[4:]
            if sub not in SUBSECTIONS:
                errors.append(f"{name}:{line_no}: unknown subsection '{sub}'")
            tree[lang].append(sub)
        else:
            errors.append(f"{name}:{line_no}: unexpected heading '{text}'")
    order = [lname for lname, _ in LANGUAGES]
    seen = list(tree)
    if [lname for lname in order if lname in seen] != seen:
        errors.append(f"{name}: language sections are not in the order {', '.join(order)}")
    for lname, subs in tree.items():
        if subs[:2] != SUBSECTIONS[:2] or subs[2:] not in ([], ["Use f32"]):
            errors.append(f"{name}: section {lname} needs Get a result, Read an error, [Use f32]")
    return tree


def collect_blocks(
    path: Path, fences: list[Fence], headings: list[Heading], errors: list[str]
) -> list[Block]:
    """Pair each run block with the text output block after it."""
    name, blocks, k = path.name, [], 0
    while k < len(fences):
        start, info, body, nhead = fences[k]
        parts = info.split()
        if len(parts) == 2 and parts[1] == "run":
            here = _context(headings, nhead)
            if parts[0] != TAG_OF.get(here[0]):
                errors.append(f"{name}:{start}: block tag '{parts[0]}' is not the tag of {here[0]}")
            nxt = fences[k + 1] if k + 1 < len(fences) else None
            if nxt is None or nxt[1] != "text output" or nxt[3] != nhead:
                errors.append(
                    f"{name}:{start}: FAIL: {parts[0]} run block has no text output block"
                )
            else:
                blocks.append(Block(path, start, parts[0], here[1], body, nxt[2]))
                k += 1
        elif info:
            errors.append(f"{name}:{start}: block '{info}' is not after a run block")
        k += 1
    return blocks


def parse(path: Path) -> tuple[list[Block], list[str]]:
    """Return (blocks, format errors) of one examples file."""
    lines = path.read_text(encoding="utf-8").split("\n")
    name, errors = path.name, []
    fences, headings = scan(lines, name, errors)
    if not headings or headings[0][1] != f"# {path.stem}":
        errors.append(f"{name}:1: first heading must be '# {path.stem}'")
    stop = headings[1][0] - 1 if len(headings) > 1 else 1
    intro = [ln for ln in lines[1:stop] if ln.strip()]
    if not 1 <= len(intro) <= 4:
        errors.append(f"{name}: write two to four sentences under the title")
    tree = heading_tree(headings, name, errors)
    blocks = collect_blocks(path, fences, headings, errors)
    errors.extend(
        f"{name}: {lname} / {sub} has no run block with output"
        for lname, subs in tree.items()
        for sub in subs
        if not any(b.subsection == sub and _lang_of(b) == lname for b in blocks)
    )
    return blocks, errors


def _context(headings: list[Heading], nhead: int) -> tuple[str, str]:
    lang = sub = ""
    for _, text in headings[:nhead]:
        if text.startswith("## "):
            lang, sub = text[3:], ""
        elif text.startswith("### "):
            sub = text[4:]
    return lang, sub


def _lang_of(block: Block) -> str:
    return next(name for name, tag in LANGUAGES if tag == block.lang)


async def _exec(cmd: list[str], cwd: Path | None, env: dict[str, str]) -> tuple[int, str, str]:
    process = await asyncio.create_subprocess_exec(
        *cmd, cwd=cwd, env=env, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE
    )
    stdout, stderr = await process.communicate()
    return await process.wait(), stdout.decode(), stderr.decode()


Cache = dict[str, str | None]
Outcome = tuple[bool, str]


def run(
    cmd: list[str], cwd: Path | None = None, env: dict[str, str] | None = None
) -> tuple[bool, str, str]:
    """Run a command; return (ok, standard output, standard error)."""
    full = dict(os.environ)
    home = Path(full.get("HOME", ""))
    extra = [".local/bin", ".cargo/bin", ".local/go/bin", "go/bin", "perl5/bin"]
    full["PATH"] = os.pathsep.join([full.get("PATH", ""), *(str(home / e) for e in extra)])
    perl5 = str(home / "perl5" / "lib" / "perl5")
    full["PERL5LIB"] = perl5 + (os.pathsep + full["PERL5LIB"] if full.get("PERL5LIB") else "")
    full["CARGO_NET_OFFLINE"] = "true"
    full.update(env or {})
    try:
        code, out, err = asyncio.run(_exec(cmd, cwd, full))
    except OSError as error:
        return False, "", f"cannot run {cmd[0]}: {error}"
    return code == 0, out, err


def build_once(cache: Cache, key: str, cmds: list[list[str]]) -> str | None:
    """Run the build commands of key once; return the build error or None."""
    if key not in cache:
        cache[key] = None
        for cmd in cmds:
            ok, _, err = run(cmd, cwd=ROOT)
            if not ok:
                cache[key] = f"build failed: {' '.join(map(str, cmd))}: {err.strip()[-400:]}"
                break
    return cache[key]


def capi(cache: Cache) -> str | None:
    """Build the C library once; return the build error or None."""
    return build_once(cache, "capi", [[*CARGO, "--release", "-p", "ricemath-sections-capi"]])


def run_rust_programs(programs: list[str], tmp: Path) -> list[Outcome]:
    """Build each Rust main program as one bin of one package; return list of (ok, output)."""
    pkg = tmp / "rust"
    (pkg / "src" / "bin").mkdir(parents=True, exist_ok=True)
    root = os.path.relpath(ROOT, pkg)
    (pkg / "Cargo.toml").write_text(
        '[package]\nname = "examples-check"\nversion = "0.0.0"\n'
        'edition = "2021"\npublish = false\n\n'
        f'[dependencies]\nricemath-sections = {{ path = "{root}" }}\n\n[workspace]\n',
        encoding="utf-8",
    )
    lock = ROOT / "Cargo.lock"
    if lock.exists():
        shutil.copy(lock, pkg / "Cargo.lock")
    for n, code in enumerate(programs):
        (pkg / "src" / "bin" / f"b{n}.rs").write_text(code + "\n", encoding="utf-8")
    env = {"CARGO_TARGET_DIR": str(WORK / "cargo-target")}
    cmd = [
        "cargo", "build", "--offline", "-j", "2", "--quiet", "--bins",
        "--manifest-path", str(pkg / "Cargo.toml"),
    ]
    ok, _, err = run(cmd, env=env)
    if not ok:
        return [(False, "build failed: " + err.strip()[-800:])] * len(programs)
    out = []
    for n in range(len(programs)):
        ok, so, se = run([str(WORK / "cargo-target" / "debug" / f"b{n}")])
        out.append((ok, so if ok else so + se))
    return out


def run_c(block: Block, tmp: Path, cache: Cache) -> Outcome:
    """Build and run a C program with the public header and the static library."""
    err = capi(cache)
    if err:
        return False, err
    src, exe = tmp / "main.c", tmp / "main"
    src.write_text(block.code + "\n", encoding="utf-8")
    cmd = [
        "cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic",
        "-I", str(ROOT / "capi" / "include"),
        str(src), str(LIB_A), "-ldl", "-lpthread", "-lm", "-o", str(exe),
    ]
    ok, so, se = run(cmd)
    if not ok:
        return False, "compile failed: " + se.strip()[-800:]
    ok, so, se = run([str(exe)])
    return ok, so if ok else so + se


def run_python(block: Block, tmp: Path, cache: Cache) -> Outcome:
    """Run a Python program with the in-repository package."""
    err = capi(cache)
    if err:
        return False, err
    src = tmp / "main.py"
    src.write_text(block.code + "\n", encoding="utf-8")
    env = {
        "PYTHONPATH": str(ROOT / "python"),
        "PYTHONDONTWRITEBYTECODE": "1",
        "RICEMATH_SECTIONS_LIB": str(LIB_SO),
    }
    ok, so, se = run([sys.executable, str(src)], cwd=tmp, env=env)
    return ok, so if ok else so + se


def run_js(block: Block, tmp: Path, cache: Cache) -> Outcome:
    """Run a JavaScript module with node and the built wasm module."""
    built = ROOT / "target" / "wasm32-unknown-unknown" / "release" / WASM.name
    err = build_once(cache, "wasm", [
        [*CARGO, "--release", "--target", "wasm32-unknown-unknown", "-p", "ricemath-sections-wasm"],
        ["mkdir", "-p", str(WASM.parent)],
        ["cp", str(built), str(WASM)],
    ])
    if err:
        return False, err
    shutil.copy(ROOT / "wasm" / "js" / "sections.js", tmp / "sections.js")
    shutil.copy(WASM, tmp / WASM.name)
    src = tmp / "main.mjs"
    src.write_text(block.code + "\n", encoding="utf-8")
    ok, so, se = run(["node", str(src)], cwd=tmp)
    return ok, so if ok else so + se


def run_go(block: Block, tmp: Path, _cache: Cache) -> Outcome:
    """Run a Go program with the in-repository module."""
    mod = (ROOT / "go" / "go.mod").read_text(encoding="utf-8").split("\n")[0].split()[1]
    (tmp / "go.mod").write_text(
        f"module examplescheck\n\ngo 1.22\n\nrequire {mod} v0.0.0\n\n"
        f"replace {mod} => {ROOT / 'go'}\n",
        encoding="utf-8",
    )
    (tmp / "main.go").write_text(block.code + "\n", encoding="utf-8")
    env = {"GOTOOLCHAIN": "local", "GOPROXY": "off", "GOWORK": "off", "GOFLAGS": "-mod=mod"}
    ok, so, se = run(["go", "run", "."], cwd=tmp, env=env)
    return ok, so if ok else so + se


def run_perl(block: Block, tmp: Path, cache: Cache) -> Outcome:
    """Run a Perl program with the in-repository module."""
    err = capi(cache)
    if err:
        return False, err
    src = tmp / "main.pl"
    src.write_text(block.code + "\n", encoding="utf-8")
    cmd = ["perl", "-I", str(ROOT / "perl" / "lib"), str(src)]
    ok, so, se = run(cmd, env={"RICEMATH_SECTIONS_LIB": str(LIB_SO)})
    return ok, so if ok else so + se


def run_matlab(block: Block, tmp: Path, cache: Cache) -> Outcome:
    """Run a MATLAB script with Octave and the built MEX file."""
    err = capi(cache) or build_once(cache, "mex", [
        ["mkdir", "-p", str(MEX.parent)],
        [
            "mkoctfile", "--mex", "-Icapi/include", "-Imatlab/src", "-Imatlab/generated",
            "matlab/src/mex_core.c", str(LIB_A), "-ldl", "-lpthread", "-lm", "-o", str(MEX),
        ],
    ])
    if err:
        return False, err
    src = tmp / "example_main.m"
    src.write_text(block.code + "\n", encoding="utf-8")
    folders = (ROOT / "matlab" / "src", ROOT / "matlab" / "generated", MEX.parent, tmp)
    paths = ", ".join(f"'{p}'" for p in folders)
    cmd = [
        "octave", "--no-gui", "--no-window-system", "--norc", "--quiet",
        "--eval", f"addpath({paths}); example_main",
    ]
    ok, so, se = run(cmd, cwd=tmp)
    return ok, so if ok else so + se


CELL = re.compile(r"^([A-Z]+\d+): =([A-Z_]+)\((.*)\)$")


def cell_program(block: Block) -> tuple[str | None, str | None]:
    """Rust program for an Excel or XLL formula block, or an error text."""
    lines = [ln for ln in block.code.split("\n") if ln.strip()]
    if len(lines) != 1 or not CELL.match(lines[0]):
        return None, "the block must hold one line 'A1: =NAME(args)'"
    _, name, args = CELL.fullmatch(lines[0]).groups()
    if name not in CELL_CALLS:
        return None, f"the checker has no Rust form of {name}"
    m = re.fullmatch(r"\{(.*)\}", args.strip())
    if not m:
        return None, "the argument must be an array constant {x,y;x,y;...}"
    rows = [r.split(",") for r in m.group(1).split(";")]
    if any(len(r) != 2 for r in rows):
        return None, "each array row must hold x,y"
    pts = ", ".join(f"[{float(x)}_f64, {float(y)}_f64]" for x, y in rows)
    excel_num = "#NUM!" if block.lang == "xll" else None
    call = CELL_CALLS[name].format(args=f"[{pts}]")
    fields = "".join(f'    println!("{{:?}}", s.{f});\n' for f in SECTION_FIELDS)
    code = (
        "fn main() {\n"
        f"    let s = match {call} {{\n"
        "        Ok(s) => s,\n"
        "        Err(ricemath_sections::Error::InvalidInput { .. }) => "
        '{ println!("ERR #NUM!"); return; }\n'
        f'        Err(_) => {{ println!("ERR {excel_num or "#VALUE!"}"); return; }}\n'
        "    };\n" + fields + "}\n"
    )
    return code, None


def cell_text(raw: str) -> str:
    """Turn the Rust lines into the cell values as Excel shows them."""
    lines = raw.split("\n")
    if lines and lines[0].startswith("ERR "):
        return f"A1: {lines[0][4:]}\n"
    out = []
    for n, value in enumerate(ln for ln in lines if ln):
        col = chr(ord("A") + n)
        number = value.removeprefix("Some(").removesuffix(")")
        text = "" if value == "None" else f"{float(number):.15g}"
        out.append(f"{col}1: {text}".rstrip())
    return "\n".join(out) + "\n"


RUNNERS = {
    "c": run_c, "python": run_python, "js": run_js,
    "go": run_go, "perl": run_perl, "matlab": run_matlab,
}


def actual_outputs(blocks: list[Block]) -> dict[int, Outcome]:
    """Return {id(block): (ok, output)} for every block."""
    WORK.mkdir(parents=True, exist_ok=True)
    tmp = Path(tempfile.mkdtemp(dir=WORK))
    result: dict[int, Outcome] = {}
    cache: Cache = {}
    rust: list[tuple[Block, str, Callable[[str], str] | None]] = []
    for b in blocks:
        if b.lang == "rust":
            rust.append((b, b.code, None))
        elif b.lang in ("excel", "xll"):
            code, err = cell_program(b)
            if err:
                result[id(b)] = (False, err)
            else:
                rust.append((b, code, cell_text))
        elif b.lang in RUNNERS:
            d = tmp / f"b{len(result)}-{b.lang}"
            d.mkdir()
            result[id(b)] = RUNNERS[b.lang](b, d, cache)
        else:
            result[id(b)] = (False, f"the checker has no runner for language tag '{b.lang}'")
    if rust:
        outs = run_rust_programs([c for _, c, _ in rust], tmp)
        for (b, _, post), (ok, out) in zip(rust, outs, strict=True):
            result[id(b)] = (ok, post(out) if ok and post else out)
    return result


def norm(text: str) -> list[str]:
    """Split text into lines without line-end spaces."""
    return [ln.rstrip() for ln in text.strip("\n").split("\n")]


def check(files: list[Path], *, show: bool = False, update: bool = False) -> int:
    """Check the files; return the number of failures."""
    failures, blocks = 0, []
    for path in files:
        found, errors = parse(path)
        for e in errors:
            print(f"{e}" if "FAIL" in e else f"{e}: FAIL: format")
        failures += len(errors)
        blocks += found
    outputs = actual_outputs(blocks) if blocks else {}
    if update:
        for b in reversed(blocks):
            ok, out = outputs[id(b)]
            if not ok:
                continue
            lines = b.path.read_text(encoding="utf-8").split("\n")
            start = lines.index("```text output", b.line) + 1
            end = lines.index("```", start)
            lines[start:end] = norm(out)
            b.path.write_text("\n".join(lines), encoding="utf-8")
    for b in blocks:
        ok, out = outputs[id(b)]
        if show:
            print(f"--- {b.label()}\n{out}", end="" if out.endswith("\n") else "\n")
            continue
        want, got = norm(b.expected), norm(out)
        if ok and want == got:
            print(f"{b.label()}: PASS")
            continue
        failures += 1
        if not ok:
            first = out.strip().split("\n")[-1] if out.strip() else "program failed"
            print(f"{b.label()}: FAIL: program failed: {first}")
            continue
        pairs = enumerate(zip(want, got, strict=False))
        n = next((i for i, (w, g) in pairs if w != g), min(len(want), len(got)))
        w = want[n] if n < len(want) else "<no line>"
        g = got[n] if n < len(got) else "<no line>"
        print(f"{b.label()}: FAIL: line {n + 1}: expected {w!r}, got {g!r}")
    return failures


SELF_TEST = """# Selftest

The selftest function is a test. It has no inputs.

## Rust

### Get a result

Print a word.

```rust run
fn main() { println!("one"); }
```

```text output
two
```

### Read an error

Print a word.

```rust run
fn main() { println!("three"); }
```
"""


def self_test() -> int:
    """Show that a wrong output block fails and a missing output block fails."""
    WORK.mkdir(parents=True, exist_ok=True)
    d = Path(tempfile.mkdtemp(dir=WORK))
    path = d / "Selftest.md"
    path.write_text(SELF_TEST, encoding="utf-8")
    blocks, errors = parse(path)
    assert len(blocks) == 1, blocks
    assert any("Selftest.md:23" in e and "no text output block" in e for e in errors), errors
    assert check([path]) == len(errors) + 1, "a wrong output block must fail"
    print("self test: a wrong output block fails and a missing output block fails: PASS")
    return 0


def main(argv: list[str]) -> int:
    """Check every examples file, or run the self test."""
    if "--self-test" in argv:
        return self_test()
    files = sorted((ROOT / "docs" / "examples").glob("*.md"))
    files = [f for f in files if f.name != "README.md"]
    if not files:
        print("docs/examples has no examples file: FAIL")
        return 1
    failures = check(files, show="--show" in argv, update="--update" in argv)
    print(f"check_examples: {failures} failure(s)")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
