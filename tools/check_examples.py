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
NO_ERROR_LINE = "This function has no error result."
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
# Formula name -> (argument widths: 0 = number, 2 = pairs, 3 = moments,
# Rust expression, output fields or None for a scalar). An empty field list is a section.
CELL_CALLS = {
    "POLYGON": ((2,), "polygon({0})", []),
    "CIRCULAR_SECTOR": ((0, 0), "CircularSector::new({0}, {1}).and_then(|s| s.section())", []),
    "CIRCULAR_SEGMENT": ((0, 0), "CircularSegment::new({0}, {1}).and_then(|s| s.section())", []),
    "HOLLOW_RECTANGLE": (
        (0, 0, 0), "HollowRectangle::new({0}, {1}, {2}).and_then(|s| s.section())", [],
    ),
    "I_SHAPE": (
        (0,) * 6, "IShape::new({0}, {1}, {2}, {3}, {4}, {5}).and_then(|s| s.section())", [],
    ),
    "SEMICIRCLE": ((0,), "Semicircle::new({0}).and_then(|s| s.section())", []),
    "TEE": ((0,) * 4, "Tee::new({0}, {1}, {2}, {3}).and_then(|s| s.section())", []),
    "POLYGON_PLASTIC": ((2,), "polygon_plastic({0})", ["zpx", "zpy", "x_pna", "y_pna"]),
    "PRINCIPAL": ((3,), "principal({0})", ["i1", "i2", "theta"]),
    "ROTATE": ((3, 0), "rotate({0}, {1})", ["ixx", "iyy", "ixy"]),
    "SHIFT": ((3, 0, 0, 0), "shift({0}, {1}, {2}, {3})", ["ixx", "iyy", "ixy"]),
    "TORSION_CIRCLE": ((0,), "torsion_circle({0})", None),
    "TORSION_ELLIPSE": ((0, 0), "torsion_ellipse({0}, {1})", None),
    "TORSION_EQUILATERAL_TRIANGLE": ((0,), "torsion_equilateral_triangle({0})", None),
    "TORSION_HOLLOW_CIRCLE": ((0, 0), "torsion_hollow_circle({0}, {1})", None),
    "TORSION_RECTANGLE": ((0, 0), "torsion_rectangle({0}, {1})", None),
    "TORSION_THIN_WALL_CLOSED": ((0, 2), "torsion_thin_wall_closed({0}, {1})", None),
    "TORSION_THIN_WALL_OPEN_APPROX": ((2,), "torsion_thin_wall_open_approx({0})", None),
}
CELL_CALLS.update({name + "_F32": form for name, form in list(CELL_CALLS.items())})


@dataclass
class Block:
    """One run block with its output block."""

    path: Path
    line: int
    lang: str
    language: str
    subsection: str
    code: str
    expected: str
    label: str  # the file, line, language tag and subsection of the block


# A fence: (first line, info string, body, number of headings before it, language, subsection).
Fence = tuple[int, str, str, int, str, str]
Heading = tuple[int, str]
Cache = dict[str, str | None]
Outcome = tuple[bool, str]


def scan(lines: list[str], name: str, errors: list[str]) -> tuple[list[Fence], list[Heading]]:
    """Return the fenced blocks with their heading context, and the headings of the lines."""
    fences: list[Fence] = []
    headings: list[Heading] = []
    lang = sub = ""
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
            fences.append((start, info, "\n".join(body), len(headings), lang, sub))
        elif lines[i].startswith("#"):
            headings.append((i + 1, lines[i]))
            if lines[i].startswith("## "):
                lang, sub = lines[i][3:], ""
            elif lines[i].startswith("### "):
                sub = lines[i][4:]
        i += 1
    return fences, headings


def section_rule(subs: list[str], *, no_error: bool) -> str:
    """Return the text of the broken rule for one language section, or ''."""
    if no_error:
        ok = subs in (["Get a result"], ["Get a result", "Use f32"])
        return "" if ok else "Get a result, [Use f32] and no Read an error"
    ok = subs[:2] == SUBSECTIONS[:2] and subs[2:] in ([], ["Use f32"])
    return "" if ok else "Get a result, Read an error, [Use f32]"


def heading_tree(
    headings: list[Heading], name: str, errors: list[str], *, no_error: bool = False
) -> dict[str, list[str]]:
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
        need = section_rule(subs, no_error=no_error)
        if need:
            errors.append(f"{name}: section {lname} needs {need}")
    return tree


def parse_worked_examples(path: Path) -> tuple[list[Block], list[str]]:
    """Return (blocks, format errors) of docs/pages/examples.md."""
    lines = path.read_text(encoding="utf-8").split("\n")
    name, errors, blocks = path.name, [], []
    fences, headings = scan(lines, name, errors)
    if not headings or headings[0][1] != "# Worked examples":
        errors.append(f"{name}:1: first heading must be '# Worked examples'")
    rel = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
    by_head: dict[int, list[Fence]] = {}
    for f in fences:
        by_head.setdefault(f[3], []).append(f)
    for nhead, group in by_head.items():
        outputs = [f for f in group if f[1] == "text output"]
        runs = [f for f in group if f[1].endswith(" run")]
        if not outputs:
            if runs:
                errors.append(f"{name}:{runs[0][0]}: FAIL: run block has no text output block")
            continue
        expected = outputs[-1][2]
        for start, info, body, _, _, _ in runs:
            tag = info.split()[0]
            lang = next((lname for lname, t in LANGUAGES if t == tag), tag)
            label = f"{rel}:{start} {tag} (section {nhead})"
            blocks.append(Block(path, start, tag, lang, "Get a result", body, expected, label))
    return blocks, errors


def parse(path: Path) -> tuple[list[Block], list[str]]:
    """Return (blocks, format errors) of one examples file."""
    if path == ROOT / "docs" / "pages" / "examples.md":
        return parse_worked_examples(path)
    lines = path.read_text(encoding="utf-8").split("\n")
    name, errors, blocks = path.name, [], []
    fences, headings = scan(lines, name, errors)
    if not headings or headings[0][1] != f"# {path.stem}":
        errors.append(f"{name}:1: first heading must be '# {path.stem}'")
    stop = headings[1][0] - 1 if len(headings) > 1 else 1
    if not 1 <= len([ln for ln in lines[1:stop] if ln.strip()]) <= 4:
        errors.append(f"{name}: write two to four sentences under the title")
    no_error = NO_ERROR_LINE in (ln.strip() for ln in lines[1:stop])
    tree = heading_tree(headings, name, errors, no_error=no_error)
    rel = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
    k = 0
    while k < len(fences):
        start, info, body, nhead, lang, sub = fences[k]
        parts = info.split()
        nxt = fences[k + 1] if k + 1 < len(fences) else None
        if len(parts) != 2 or parts[1] != "run":
            if info:
                errors.append(f"{name}:{start}: block '{info}' is not after a run block")
        elif parts[0] != TAG_OF.get(lang):
            errors.append(f"{name}:{start}: block tag '{parts[0]}' is not the tag of {lang}")
        elif nxt is None or nxt[1] != "text output" or nxt[3] != nhead:
            errors.append(f"{name}:{start}: FAIL: {parts[0]} run block has no text output block")
        else:
            label = f"{rel}:{start} {parts[0]} ({sub})"
            blocks.append(Block(path, start, parts[0], lang, sub, body, nxt[2], label))
            k += 1
        k += 1
    errors.extend(
        f"{name}: {lname} / {sub} has no run block with output"
        for lname, subs in tree.items()
        for sub in subs
        if not any(b.subsection == sub and b.language == lname for b in blocks)
    )
    return blocks, errors


def run(
    cmd: list[str], cwd: Path | None = None, env: dict[str, str] | None = None
) -> tuple[bool, str, str]:
    """Run a command; return (ok, standard output, standard error)."""
    full = os.environ.copy()
    home = Path(full.get("HOME", ""))
    extra = [".local/bin", ".cargo/bin", ".local/go/bin", "go/bin", "perl5/bin"]
    full["PATH"] = os.pathsep.join([full.get("PATH", ""), *(str(home / e) for e in extra)])
    perl5 = str(home / "perl5" / "lib" / "perl5")
    full["PERL5LIB"] = perl5 + (os.pathsep + full["PERL5LIB"] if full.get("PERL5LIB") else "")
    full["CARGO_NET_OFFLINE"] = "true"
    full.update(env or {})
    loop = asyncio.new_event_loop()
    try:
        process = loop.run_until_complete(asyncio.create_subprocess_exec(
            *cmd, cwd=cwd, env=full,
            stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE,
        ))
        stdout, stderr = loop.run_until_complete(process.communicate())
    except OSError as error:
        return False, "", f"cannot run {cmd[0]}: {error}"
    finally:
        loop.close()
    return process.returncode == 0, stdout.decode(), stderr.decode()


WASM_BUILT = ROOT / "target" / "wasm32-unknown-unknown" / "release" / WASM.name
# The build commands of each prerequisite; each runs once in the root of the repository.
BUILDS = {
    "capi": [[*CARGO, "--release", "-p", "ricemath-sections-capi"]],
    "wasm": [
        [*CARGO, "--release", "--target", "wasm32-unknown-unknown", "-p", "ricemath-sections-wasm"],
        ["mkdir", "-p", str(WASM.parent)],
        ["cp", str(WASM_BUILT), str(WASM)],
    ],
    "mex": [
        ["mkdir", "-p", str(MEX.parent)],
        [
            "mkoctfile", "--mex", "-Icapi/include", "-Imatlab/src", "-Imatlab/generated",
            "matlab/src/mex_core.c", str(LIB_A), "-ldl", "-lpthread", "-lm", "-o", str(MEX),
        ],
    ],
}
LIB_ENV = {"RICEMATH_SECTIONS_LIB": str(LIB_SO)}
MATLAB_PATH = ", ".join(
    f"'{p}'" for p in (ROOT / "matlab" / "src", ROOT / "matlab" / "generated", MEX.parent)
)
# Language tag -> (prerequisites, program file, commands, environment). The commands run in
# the block folder; "{src}" is the program file and "{tmp}" is the block folder.
NATIVE: dict[str, tuple[list[str], str, list[list[str]], dict[str, str]]] = {
    "c": (["capi"], "main.c", [
        [
            "cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic",
            "-I", str(ROOT / "capi" / "include"),
            "{src}", str(LIB_A), "-ldl", "-lpthread", "-lm", "-o", "{tmp}/main",
        ],
        ["{tmp}/main"],
    ], {}),
    "python": (["capi"], "main.py", [[sys.executable, "{src}"]], {
        "PYTHONPATH": str(ROOT / "python"), "PYTHONDONTWRITEBYTECODE": "1",
    } | LIB_ENV),
    "js": (["wasm"], "main.mjs", [["node", "{src}"]], {}),
    "go": ([], "main.go", [["go", "run", "."]], {
        "GOTOOLCHAIN": "local", "GOPROXY": "off", "GOWORK": "off", "GOFLAGS": "-mod=mod",
    }),
    "perl": (["capi"], "main.pl", [["perl", "-I", str(ROOT / "perl" / "lib"), "{src}"]], LIB_ENV),
    "matlab": (["capi", "mex"], "example_main.m", [[
        "octave", "--no-gui", "--no-window-system", "--norc", "--quiet",
        "--eval", f"addpath({MATLAB_PATH}, '{{tmp}}'); example_main",
    ]], {}),
}


def build(cache: Cache, keys: list[str]) -> str | None:
    """Build each prerequisite once; return the first build error or None."""
    for key in keys:
        if key not in cache:
            cache[key] = None
            for cmd in BUILDS[key]:
                ok, _, err = run(cmd, cwd=ROOT)
                if not ok:
                    cache[key] = f"build failed: {' '.join(cmd)}: {err.strip()[-400:]}"
                    break
        if cache[key]:
            return cache[key]
    return None


def run_native(block: Block, tmp: Path, cache: Cache) -> Outcome:
    """Build and run a program of a language that the gate has, with the built library."""
    keys, file_name, cmds, env = NATIVE[block.lang]
    err = build(cache, keys)
    if err:
        return False, err
    src = tmp / file_name
    src.write_text(block.code + "\n", encoding="utf-8")
    if block.lang == "js":
        shutil.copy(ROOT / "wasm" / "js" / "sections.js", tmp / "sections.js")
        shutil.copy(WASM, tmp / WASM.name)
    if block.lang == "go":
        mod = (ROOT / "go" / "go.mod").read_text(encoding="utf-8").split("\n")[0].split()[1]
        (tmp / "go.mod").write_text(
            f"module examplescheck\n\ngo 1.22\n\nrequire {mod} v0.0.0\n\n"
            f"replace {mod} => {ROOT / 'go'}\n",
            encoding="utf-8",
        )
    so = ""
    for cmd in cmds:
        args = [a.replace("{src}", str(src)).replace("{tmp}", str(tmp)) for a in cmd]
        ok, so, se = run(args, cwd=tmp, env=env)
        if not ok:
            return False, so + se.strip()[-800:]
    return True, so


def run_rust_programs(programs: list[str], tmp: Path) -> list[Outcome]:
    """Build each Rust main program as one bin of one package; return list of (ok, output)."""
    pkg = tmp / "rust"
    (pkg / "src" / "bin").mkdir(parents=True, exist_ok=True)
    root = os.path.relpath(ROOT, pkg)
    core = ROOT / "vendor" / "generated" / "num-core"
    (pkg / "Cargo.toml").write_text(
        '[package]\nname = "examples-check"\nversion = "0.0.0"\n'
        'edition = "2021"\npublish = false\n\n'
        f'[dependencies]\nricemath-sections = {{ path = "{root}" }}\n\n'
        f'[patch.crates-io]\nricemath-core = {{ path = "{core}" }}\n\n'
        '[workspace]\n',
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


CELL = re.compile(r"^([A-Z]+\d+): =(?:SECTIONS\.)?([A-Z_0-9]+)\((.*)\)$")
NUMBER = re.compile(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?")


def split_cell_args(text: str) -> list[str]:
    """Split only commas outside a nonnested array constant."""
    args, start, depth = [], 0, 0
    for n, char in enumerate(text):
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
        elif char == "," and depth == 0:
            args.append(text[start:n].strip())
            start = n + 1
        if depth not in (0, 1):
            message = "array braces must balance and cannot be nested"
            raise ValueError(message)
    if depth:
        message = "array braces must balance"
        raise ValueError(message)
    if text.strip():
        args.append(text[start:].strip())
    return args


def cell_number(value: str, kind: str) -> str:
    """Return a finite numeric Rust literal, rounded to the requested input type."""
    value = value.strip()
    if not NUMBER.fullmatch(value):
        message = "each value must be a number"
        raise ValueError(message)
    parsed = float(value)
    if not -float("inf") < parsed < float("inf"):
        message = "each number must be finite in f64"
        raise ValueError(message)
    return f"({parsed!r}_f64 as {kind})"


def cell_array(arg: str, width: int, kind: str) -> str:
    """Return a Rust slice of pairs or a single moments record."""
    if not (arg.startswith("{") and arg.endswith("}")):
        message = "expected an array constant"
        raise ValueError(message)
    rows = [row.split(",") for row in arg[1:-1].split(";")]
    if any(len(row) != width for row in rows):
        message = f"each array row must hold {width} numbers"
        raise ValueError(message)
    if width == 3:
        if len(rows) != 1:
            message = "moments need one row of three numbers"
            raise ValueError(message)
        values = [cell_number(value, kind) for value in rows[0]]
        return "Moments { " + ", ".join(
            f"{field}: {value}"
            for field, value in zip(("ixx", "iyy", "ixy"), values, strict=True)
        ) + " }"
    return "&[" + ", ".join(
        "[" + ", ".join(cell_number(value, kind) for value in row) + "]" for row in rows
    ) + "]"


def cell_arguments(text: str, widths: tuple[int, ...], kind: str) -> list[str]:
    """Parse numbers and rectangular constants, without evaluating formula text."""
    args = split_cell_args(text)
    if len(args) != len(widths):
        message = f"expected {len(widths)} argument(s), got {len(args)}"
        raise ValueError(message)
    return [
        cell_number(arg, kind) if width == 0 else cell_array(arg, width, kind)
        for arg, width in zip(args, widths, strict=True)
    ]


def cell_program(block: Block) -> tuple[str, str | None]:
    """Return (Rust program, None) for an Excel or XLL formula block, or ("", error text)."""
    lines = [ln for ln in block.code.split("\n") if ln.strip()]
    cell = CELL.fullmatch(lines[0]) if len(lines) == 1 else None
    if cell is None:
        return "", "the block must hold one line 'A1: =NAME(args)'"
    _, name, args = cell.groups()
    if name not in CELL_CALLS:
        return "", f"the checker has no Rust form of {name}"
    widths, expression, fields = CELL_CALLS[name]
    kind = "f32" if name.endswith("_F32") else "f64"
    try:
        values = cell_arguments(args, widths, kind)
    except ValueError as error:
        return "", f"{name}: {error}"
    call = expression.format(*values)
    base = name.removesuffix("_F32")
    if base in ("SHIFT", "ROTATE", "PRINCIPAL"):
        result = f"    let s = {call};\n"
    else:
        other = "#NUM!" if block.lang == "xll" else "#VALUE!"
        result = (
            f"    let s = match {call} {{\n"
            "        Ok(s) => s,\n"
            "        Err(ricemath_sections::Error::InvalidInput { .. }) => "
            '{ println!("ERR #NUM!"); return; }\n'
            f'        Err(_) => {{ println!("ERR {other}"); return; }}\n'
            "    };\n"
        )
    if fields is None:
        output = '    println!("{:?}", s as f64);\n'
    else:
        # Cast f32 to f64 before Debug prints it; Excel then displays 15 significant digits.
        output = "".join(
            f'    println!("{{:?}}", s.{field}'
            + (".map(|v| v as f64)" if field in ("zpx", "zpy") and not fields else " as f64")
            + ");\n"
            for field in (fields or SECTION_FIELDS)
        )
    return "use ricemath_sections::*;\nfn main() {\n" + result + output + "}\n", None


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


def actual_outputs(blocks: list[Block]) -> dict[int, Outcome]:
    """Return {id(block): (ok, output)} for every block."""
    WORK.mkdir(parents=True, exist_ok=True)
    tmp = Path(tempfile.mkdtemp(dir=WORK))
    result: dict[int, Outcome] = {}
    cache: Cache = {}
    rust: list[tuple[Block, str, bool]] = []
    for b in blocks:
        if b.lang == "rust":
            rust.append((b, b.code, False))
        elif b.lang in ("excel", "xll"):
            code, err = cell_program(b)
            if err is None:
                rust.append((b, code, True))
            else:
                result[id(b)] = (False, err)
        elif b.lang in NATIVE:
            d = tmp / f"b{len(result)}-{b.lang}"
            d.mkdir()
            result[id(b)] = run_native(b, d, cache)
        else:
            result[id(b)] = (False, f"the checker has no runner for language tag '{b.lang}'")
    if rust:
        outs = run_rust_programs([c for _, c, _ in rust], tmp)
        for (b, _, cells), (ok, out) in zip(rust, outs, strict=True):
            result[id(b)] = (ok, cell_text(out) if ok and cells else out)
    return result


def check(files: list[Path], *, show: bool = False, update: bool = False) -> int:
    """Check the files; return the number of failures."""
    failures, blocks = 0, []
    for path in files:
        found, errors = parse(path)
        for e in errors:
            print(e if "FAIL" in e else f"{e}: FAIL: format")
        failures += len(errors)
        blocks += found
    outputs = actual_outputs(blocks) if blocks else {}
    # The lines of each text without line-end spaces, as {text: lines}.
    lines_of = {
        t: [ln.rstrip() for ln in t.strip("\n").split("\n")]
        for b in blocks
        for t in (b.expected, outputs[id(b)][1])
    }
    for b in reversed(blocks if update else []):
        ok, out = outputs[id(b)]
        if ok:
            lines = b.path.read_text(encoding="utf-8").split("\n")
            start = lines.index("```text output", b.line) + 1
            lines[start:lines.index("```", start)] = lines_of[out]
            b.path.write_text("\n".join(lines), encoding="utf-8")
    for b in blocks:
        ok, out = outputs[id(b)]
        want, got = lines_of[b.expected], lines_of[out]
        if show:
            print(f"--- {b.label}\n{out}", end="" if out.endswith("\n") else "\n")
        elif not ok:
            first = out.strip().split("\n")[-1] if out.strip() else "program failed"
            print(f"{b.label}: FAIL: program failed: {first}")
        elif want != got:
            pairs = enumerate(zip(want, got, strict=False))
            n = next((i for i, (w, g) in pairs if w != g), min(len(want), len(got)))
            w = want[n] if n < len(want) else "<no line>"
            g = got[n] if n < len(got) else "<no line>"
            print(f"{b.label}: FAIL: line {n + 1}: expected {w!r}, got {g!r}")
        else:
            print(f"{b.label}: PASS")
        failures += 0 if show or (ok and want == got) else 1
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


def cell_self_test() -> None:
    """Given formula blocks, execute Rust and check the add-ins' displayed cells."""
    cases = [
        ("TORSION_CIRCLE(2)", "A1: 1.5707963267949\n"),
        ("SECTIONS.TORSION_THIN_WALL_CLOSED(6,{2,1;4,1})", "A1: 24\n"),
        ("TORSION_CIRCLE_F32(2)", "A1: 1.57079637050629\n"),
        ("TORSION_CIRCLE(-2)", "A1: #NUM!\n"),
        ("SHIFT({4,1,0},2,3,4)", "A1: 36\nB1: 19\nC1: 24\n"),
        ("ROTATE({4,1,0},0)", "A1: 4\nB1: 1\nC1: 0\n"),
        ("PRINCIPAL({4,1,0})", "A1: 4\nB1: 1\nC1: 0\n"),
        ("POLYGON_PLASTIC({0,0;4,0;4,2;0,2})", "A1: 4\nB1: 8\nC1: 2\nD1: 1\n"),
    ]
    blocks = [
        Block(ROOT / "Selftest.md", 1, lang, "Excel", "Get a result",
              "A1: =" + formula, expected, formula)
        for formula, expected in cases
        for lang in ("excel", "xll")
    ]
    # Given core faults, each add-in must show its own error mapping.
    for formula in ("POLYGON({0,0;1,1})", "TORSION_CIRCLE(1e100)"):
        for lang, error in (("excel", "#VALUE!"), ("xll", "#NUM!")):
            blocks.append(Block(ROOT / "Selftest.md", 1, lang, "Excel", "Read an error",
                                "A1: =" + formula, f"A1: {error}\n", formula))
    outputs = actual_outputs(blocks)
    for block in blocks:
        assert outputs[id(block)] == (True, block.expected), (block.code, outputs[id(block)])
    cell_calls_self_test()
    print("self test: scalar, number and array, f32, bad input, unknown name: PASS")


def cell_calls_self_test() -> None:
    """Given every supported name, check both precisions and reject malformed arguments."""
    inputs = {
        "POLYGON": "{0,0;4,0;4,2;0,2}",
        "CIRCULAR_SECTOR": "2,1",
        "CIRCULAR_SEGMENT": "2,1",
        "HOLLOW_RECTANGLE": "4,6,0.5",
        "I_SHAPE": "10,6,1,4,0.5,0.5",
        "SEMICIRCLE": "2",
        "TEE": "10,4,1,2",
        "POLYGON_PLASTIC": "{0,0;4,0;4,2;0,2}",
        "PRINCIPAL": "{4,1,0}",
        "ROTATE": "{4,1,0},0.3",
        "SHIFT": "{4,1,0},2,3,4",
        "TORSION_CIRCLE": "2",
        "TORSION_ELLIPSE": "4,2",
        "TORSION_EQUILATERAL_TRIANGLE": "2",
        "TORSION_HOLLOW_CIRCLE": "4,0.5",
        "TORSION_RECTANGLE": "4,2",
        "TORSION_THIN_WALL_CLOSED": "6,{2,1;4,1}",
        "TORSION_THIN_WALL_OPEN_APPROX": "{2,1;4,1}",
    }
    blocks = [
        Block(ROOT / "Selftest.md", 1, "excel", "Excel", "Get a result",
              f"A1: =SECTIONS.{name}({inputs[name.removesuffix('_F32')]})", "", name)
        for name in CELL_CALLS
    ]
    outputs = actual_outputs(blocks)
    for block in blocks:
        ok, output = outputs[id(block)]
        fields = CELL_CALLS[block.label][2]
        count = 1 if fields is None else len(fields or SECTION_FIELDS)
        assert ok, (block.label, output)
        assert "#" not in output, (block.label, output)
        assert len(output.splitlines()) == count, (block.label, output)
    for formula, message in (
        ("UNKNOWN(2)", "no Rust form"),
        ("TORSION_CIRCLE()", "expected 1 argument(s), got 0"),
        ("TORSION_CIRCLE(2,3)", "expected 1 argument(s), got 2"),
        ("POLYGON({0,0,0;1,1,1})", "each array row must hold 2"),
        ("SHIFT({1,2},2,3,4)", "each array row must hold 3"),
        ("PRINCIPAL({1,2,3;4,5,6})", "moments need one row"),
        ("TORSION_CIRCLE({2})", "must be a number"),
        ("POLYGON(2)", "expected an array"),
        ("POLYGON({0,0;1,1)", "braces must balance"),
        ("POLYGON({{0,0}})", "cannot be nested"),
        ("TORSION_CIRCLE(1e999)", "finite in f64"),
        ("TORSION_CIRCLE(nope)", "must be a number"),
    ):
        block = Block(ROOT / "Selftest.md", 1, "excel", "Excel", "Get a result",
                      "A1: =" + formula, "", formula)
        _, error = cell_program(block)
        assert error, formula
        assert message in error, (formula, error)


def main(argv: list[str]) -> int:
    """Check every examples file, or run the self test."""
    if "--self-test" in argv:
        cell_self_test()
        # Show that a wrong output block fails and a missing output block fails.
        WORK.mkdir(parents=True, exist_ok=True)
        path = Path(tempfile.mkdtemp(dir=WORK)) / "Selftest.md"
        path.write_text(SELF_TEST, encoding="utf-8")
        blocks, errors = parse(path)
        assert len(blocks) == 1, blocks
        assert any("Selftest.md:23" in e and "no text output block" in e for e in errors), errors
        assert check([path]) == len(errors) + 1, "a wrong output block must fail"
        for line, subs, bad in (
            (True, ["Get a result"], False),
            (False, ["Get a result"], True),
            (True, ["Get a result", "Read an error"], True),
        ):
            hs = [(1, "# T"), (3, "## Rust")] + [(5, "### " + x) for x in subs]
            errs: list[str] = []
            heading_tree(hs, "T.md", errs, no_error=line)
            assert bool(errs) == bad, (line, subs, errs)
        print("self test: a wrong output block fails and a missing output block fails: PASS")
        return 0
    files = sorted((ROOT / "docs" / "examples").glob("*.md"))
    files = [f for f in files if f.name != "README.md"]
    worked = ROOT / "docs" / "pages" / "examples.md"
    if worked.exists():
        files.append(worked)
    if not files:
        print("docs/examples has no examples file: FAIL")
        return 1
    failures = check(files, show="--show" in argv, update="--update" in argv)
    print(f"check_examples: {failures} failure(s)")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
