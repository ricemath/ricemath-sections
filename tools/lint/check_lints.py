"""Lint standard v1 checks. python3 -I tools/lint/check_lints.py [--self-test].

The repository root is two folders above this directory. The script reads the
tree, never a log. A fault prints `check_lints: <path>: <fault>` and exits 1.
"""

import asyncio
import json
import locale
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

SKIP_DIRS = {".git", "target", "node_modules"}
MARKER_EXTS = {".c", ".cc", ".cpp", ".cxx", ".h", ".hh", ".hpp", ".hxx", ".rs"}
IDENT = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*$")
NOQA = "#" + " noqa"

# Exact workspace lint tables (lint standard v1).
EXPECTED_TABLES = """\
[workspace.lints.rust]
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""

EXPECTED_FILES = {
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\n"
        "too-many-lines-threshold = 80\n"
        "too-many-arguments-threshold = 8\n"
        "allow-unwrap-in-tests = true\n"
        "allow-expect-in-tests = true\n"
        "allow-panic-in-tests = true\n"
        "allow-indexing-slicing-in-tests = true\n"
        "allow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2'
        '004", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,"
        "readability-*,-bugprone-easily-swappable-parameters,-readability-identifier"
        "-length,-readability-magic-numbers,-readability-math-missing-parentheses,-r"
        "eadability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security."
        "insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
    ".cargo/config.toml": ('[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n'),
}

EXPECTED_COMPILER_OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}

NOLINT_NEXT = "NO" + "LINTNEXTLINE"
NOLINT = "NO" + "LINT"
CPPCHECK = "cppcheck-" + "suppress"
NOLINT_JS = "//" + "nolint:"


def repo_root() -> Path:
    """Return the repository root (two folders above tools/lint)."""
    return Path(__file__).resolve().parents[2]


def rel_path(root: Path, path: Path) -> str:
    """Return the resolved path relative to the repository root."""
    return path.resolve().relative_to(root.resolve()).as_posix()


def add(faults: list[str], path: str, message: str) -> None:
    """Append a formatted fault to the diagnostic list."""
    faults.append(f"check_lints: {path}: {message}")


def significant_lines(text: str) -> list[str]:
    """Drop blank lines and lines whose text starts with `#`."""
    kept = []
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        kept.append(line.rstrip())
    return kept


def read_text(path: Path) -> str | None:
    """Read UTF-8 text, returning None for an unreadable file."""
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeError):
        return None


def skip_line_comment(text: str, index: int) -> int | None:
    """Return the end of a line comment starting at index, if any."""
    if text.startswith("//", index):
        end = text.find("\n", index)
        return len(text) if end < 0 else end
    return None


def skip_block_comment(text: str, index: int) -> int | None:
    """Return the end of a block comment starting at index, if any."""
    if text.startswith("/*", index):
        end = text.find("*/", index + 2)
        return len(text) if end < 0 else end + 2
    return None


def skip_char(text: str, index: int) -> int | None:
    """Skip a character literal. Leave lifetimes such as `'static` in place."""
    if index >= len(text) or text[index] != "'":
        return None
    if index + 1 < len(text) and text[index + 1] == "\\":
        end = text.find("'", index + 2)
        if end < 0 or end - index > 12:
            return None
        return end + 1
    if index + 2 < len(text) and text[index + 2] == "'":
        return index + 3
    return None


def skip_quoted(text: str, index: int) -> int | None:
    """Skip a normal double-quoted string that starts at index."""
    if index >= len(text) or text[index] != '"':
        return None
    j = index + 1
    limit = len(text)
    while j < limit:
        if text[j] == "\\":
            j += 2
            continue
        if text[j] == '"':
            return j + 1
        if text[j] == "\n":
            return None
        j += 1
    return limit


def skip_raw_string(text: str, index: int) -> int | None:
    r"""Skip a raw string (`r#\"...\"#`, with an optional byte prefix)."""
    j = index
    if j < len(text) and text[j] in "bB":
        j += 1
    if j >= len(text) or text[j] not in "rR":
        return None
    j += 1
    hashes = 0
    while j < len(text) and text[j] == "#":
        hashes += 1
        j += 1
    if j >= len(text) or text[j] != '"':
        return None
    closer = '"' + ("#" * hashes)
    end = text.find(closer, j + 1)
    return len(text) if end < 0 else end + len(closer)


def skip_string(text: str, index: int) -> int | None:
    """Return the end of a string or character literal, if any."""
    if index >= len(text):
        return None
    char = text[index]
    if char in "bBrR":
        raw = skip_raw_string(text, index)
        if raw is not None:
            return raw
    if char in "bB" and index + 1 < len(text) and text[index + 1] == '"':
        return skip_quoted(text, index + 1)
    if char == '"':
        return skip_quoted(text, index)
    if char == "'":
        return skip_char(text, index)
    return None


def advance_noise(text: str, index: int) -> int | None:
    """Skip a comment or literal at index, if any."""
    for skip in (skip_line_comment, skip_block_comment, skip_string):
        nxt = skip(text, index)
        if nxt is not None and nxt > index:
            return nxt
    return None


def match_closer(text: str, index: int, open_ch: str, close_ch: str) -> int | None:
    """Return the index after the closer that matches text[index]."""
    if index >= len(text) or text[index] != open_ch:
        return None
    depth = 0
    j = index
    limit = len(text)
    while j < limit:
        nxt = advance_noise(text, j)
        if nxt is not None:
            j = nxt
            continue
        if text[j] == open_ch:
            depth += 1
        elif text[j] == close_ch:
            depth -= 1
            if depth == 0:
                return j + 1
        j += 1
    return None


def iter_attribute_bodies(text: str) -> list[str]:
    """Return the inner text of each `#[...]` and `#![...]` attribute."""
    bodies = []
    i = 0
    limit = len(text)
    while i < limit:
        nxt = advance_noise(text, i)
        if nxt is not None:
            i = nxt
            continue
        if text[i] == "#":
            j = i + 1
            if j < limit and text[j] == "!":
                j += 1
            k = j
            while k < limit and text[k] in " \t\r\n":
                k += 1
            if k < limit and text[k] == "[":
                end = match_closer(text, k, "[", "]")
                if end is not None:
                    bodies.append(text[k + 1 : end - 1])
                    i = end
                    continue
        i += 1
    return bodies


def expect_argument_lists(body: str) -> list[str]:
    """Return the argument text of each `expect(...)` in one attribute."""
    stripped = body.lstrip()
    found: list[int] = []
    if re.match(r"expect\s*\(", stripped):
        found.append(stripped.find("("))
        source = stripped
    elif re.match(r"cfg_attr\s*\(", stripped):
        source = stripped
        found.extend(match.end() - 1 for match in re.finditer(r"\bexpect\s*\(", source))
    else:
        return []
    args = []
    for paren in found:
        end = match_closer(source, paren, "(", ")")
        if end is None:
            continue
        args.append(source[paren + 1 : end - 1])
    return args


def lint_names(args: str) -> list[str]:
    """Return valid lint names preceding an attribute reason."""
    reason = re.search(r"\breason\b", args)
    head = args[: reason.start()] if reason else args
    names = []
    for part in head.split(","):
        token = part.strip()
        if IDENT.fullmatch(token):
            names.append(token)
    return names


def has_reason(args: str) -> bool:
    """Return whether an attribute supplies a quoted reason."""
    return re.search(r'reason\s*=\s*"', args) is not None


def attribute_is_allow(body: str) -> bool:
    """Return whether an attribute contains an allow directive."""
    stripped = body.lstrip()
    if re.match(r"allow\s*\(", stripped):
        return True
    return bool(re.match(r"cfg_attr\s*\(", stripped) and re.search(r"\ballow\s*\(", stripped))


def marker_count(text: str) -> int:
    """Count suppression markers. `NOLINTNEXTLINE` is one marker, not two."""
    total = len(re.findall(re.escape(NOLINT_NEXT), text))
    total += len(re.findall(re.escape(NOLINT) + r"(?!" + "NEXTLINE)", text))
    total += text.count(CPPCHECK)
    total += text.count(NOLINT_JS)
    return total


def workspace_cargo_files(root: Path, cargo_text: str) -> list[Path]:
    """List the root package and declared workspace member manifests."""
    files: list[Path] = []
    if re.search(r"(?m)^\[package\]", cargo_text):
        files.append(root / "Cargo.toml")
    match = re.search(r"(?ms)^\[workspace\]\n(.*?)(?=^\[|\Z)", cargo_text)
    body = match.group(1) if match else ""
    members = re.search(r"members\s*=\s*\[(.*?)\]", body, re.DOTALL)
    if members:
        files.extend(
            root / name / "Cargo.toml" for name in re.findall(r'"([^"]+)"', members.group(1))
        )
    return files


def walk_files(root: Path) -> list[Path]:
    """List files in sorted walk order, excluding build and metadata folders."""
    found = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(name for name in dirnames if name not in SKIP_DIRS)
        found.extend(Path(dirpath) / name for name in sorted(filenames))
    return found


SIMD_FORBID = '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]'
SIMD_DENY = '#![cfg_attr(feature = "simd", deny(unsafe_code))]'
SIMD_MODULE = """#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;"""


def unsafe_policy_ok(root: Path, lib: str) -> bool:
    """Require default forbid and exactly one feature-gated SIMD exception."""
    if any(lib.count(form) != 1 for form in (SIMD_FORBID, SIMD_DENY, SIMD_MODULE)):
        return False
    total = 0
    for path in walk_files(root / "src"):
        text = read_text(path) if path.suffix == ".rs" else None
        total += len(re.findall(r"expect\(\s*unsafe_code", text or ""))
    return total == 1


def check_workspace_lints(root: Path, faults: list[str]) -> None:
    """Check workspace lint tables and the core unsafe policy."""
    cargo_path = root / "Cargo.toml"
    text = read_text(cargo_path)
    if text is None:
        add(faults, "Cargo.toml", "unreadable")
        return
    if EXPECTED_TABLES not in text:
        add(faults, "Cargo.toml", "workspace lint tables differ from lint standard v1")
    lib = read_text(root / "src" / "lib.rs")
    if lib is None or not unsafe_policy_ok(root, lib):
        add(
            faults,
            "src/lib.rs",
            "missing conditional unsafe policy or the one feature-gated simd exception",
        )
    for path in workspace_cargo_files(root, text):
        shown = rel_path(root, path) if path.is_file() else path.relative_to(root).as_posix()
        member = read_text(path)
        if member is None:
            add(faults, shown, "unreadable workspace Cargo.toml")
            continue
        if re.search(r"(?m)^\[lints\.", member):
            add(faults, shown, "has a [lints.*] table")
        if not re.search(r"(?m)^\[lints\]\nworkspace = true\s*$", member):
            add(faults, shown, "missing [lints] workspace = true")


def check_config_texts(root: Path, faults: list[str]) -> None:
    """Check the required lint configuration contents."""
    for rel, expected in EXPECTED_FILES.items():
        text = read_text(root / rel)
        if text is None:
            add(faults, rel, "missing lint standard v1 text")
            continue
        if significant_lines(text) != significant_lines(expected):
            add(faults, rel, "differs from lint standard v1 text")
    ts_path = root / "tools" / "lint" / "tsconfig.lint.json"
    ts_text = read_text(ts_path)
    shown = "tools/lint/tsconfig.lint.json"
    if ts_text is None:
        add(faults, shown, "missing")
        return
    try:
        parsed = json.loads(ts_text)
    except json.JSONDecodeError:
        add(faults, shown, "compilerOptions are not JSON")
        return
    if parsed.get("compilerOptions") != EXPECTED_COMPILER_OPTIONS:
        add(faults, shown, "compilerOptions differ from lint standard v1")


def rust_expect_count(text: str, shown: str, faults: list[str]) -> int:
    """Count expected Rust lints and check attribute policy."""
    count = 0
    for body in iter_attribute_bodies(text):
        if attribute_is_allow(body):
            add(faults, shown, "allow attribute")
        for args in expect_argument_lists(body):
            if not has_reason(args):
                add(faults, shown, 'expect attribute has no reason = "')
            count += len(lint_names(args))
    return count


def check_sources(root: Path, faults: list[str]) -> dict[str, int]:
    """Count suppression markers and report prohibited source directives."""
    counts: dict[str, int] = {}
    for path in walk_files(root):
        if path.suffix not in MARKER_EXTS and path.suffix != ".py":
            continue
        text = read_text(path)
        if text is None:
            continue
        shown = rel_path(root, path)
        if path.suffix == ".py" and NOQA in text:
            add(faults, shown, "noqa directive")
        if path.suffix not in MARKER_EXTS:
            continue
        count = rust_expect_count(text, shown, faults) if path.suffix == ".rs" else 0
        count += marker_count(text)
        if count:
            counts[shown] = count
    return counts


def baseline_rows(text: str, shown: str, faults: list[str]) -> dict[str, int]:
    """Parse baseline rows and check their header and format."""
    header = False
    rows: dict[str, int] = {}
    for line in text.splitlines():
        if not line.strip():
            continue
        if line.lstrip().startswith("#"):
            if "only shrinks" in line:
                header = True
            continue
        parts = line.split()
        if len(parts) != 2 or not parts[1].isdigit() or int(parts[1]) < 1:
            add(faults, shown, f"bad baseline line {line!r}")
            continue
        name, number = parts[0], int(parts[1])
        if name in rows:
            add(faults, shown, f"duplicate path {name}")
        rows[name] = number
    if not header:
        add(faults, shown, "header comment must say that the list only shrinks")
    return rows


def check_baseline(root: Path, counts: dict[str, int], faults: list[str]) -> int:
    """Compare suppression counts with the recorded baseline."""
    path = root / "tools" / "lint" / "baseline.txt"
    text = read_text(path)
    shown = "tools/lint/baseline.txt"
    if text is None:
        add(faults, shown, "missing")
        return 0
    rows = baseline_rows(text, shown, faults)
    for name in sorted(set(rows) | set(counts)):
        baseline = rows.get(name)
        found = counts.get(name, 0)
        if baseline != found:
            add(faults, name, f"baseline count {baseline} but found {found}")
    return sum(counts.values())


def ruff_files(root: Path) -> list[str]:
    """Collect Python files in the tools and tests trees."""
    files: list[str] = []
    for base in ("tools", "tests"):
        base_path = root / base
        if not base_path.is_dir():
            continue
        for dirpath, dirnames, filenames in os.walk(base_path):
            dirnames[:] = [name for name in dirnames if name not in SKIP_DIRS]
            files.extend(str(Path(dirpath) / name) for name in filenames if name.endswith(".py"))
    return files


def ruff_pairs(root: Path, output: str) -> set[tuple[str, str]]:
    """Decode Ruff output into repository-relative file and code pairs."""
    payload = output.strip()
    items = json.loads(payload) if payload else []
    if isinstance(items, dict):
        items = items.get("diagnostics", [])
    pairs: set[tuple[str, str]] = set()
    for item in items:
        filename = item.get("filename") or item.get("path") or ""
        code = item.get("code")
        if isinstance(code, dict):
            code = code.get("value") or code.get("code")
        if not filename or not code:
            continue
        file_path = Path(filename)
        if file_path.is_absolute():
            file_path = file_path.resolve().relative_to(root.resolve())
        pairs.add((file_path.as_posix(), str(code)))
    return pairs


async def run_process(args: list[str], root: Path) -> subprocess.CompletedProcess[str]:
    """Execute an argument vector without a shell and capture decoded output."""
    process = await asyncio.create_subprocess_exec(
        *args, cwd=root, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE
    )
    stdout, stderr = await process.communicate()
    encoding = "utf-8" if sys.flags.utf8_mode else locale.getencoding()
    return subprocess.CompletedProcess(
        args,
        await process.wait(),
        stdout.decode(encoding).replace("\r\n", "\n").replace("\r", "\n"),
        stderr.decode(encoding).replace("\r\n", "\n").replace("\r", "\n"),
    )


def ruff_finding_pairs(root: Path, faults: list[str]) -> set[tuple[str, str]] | None:
    """Run Ruff and return the distinct file and diagnostic code pairs."""
    ruff = shutil.which("ruff")
    if ruff is None:
        return None
    files = ruff_files(root)
    if not files:
        return set()
    config = root / "tools" / "lint" / "ruff.toml"
    proc = asyncio.run(
        run_process(
            [ruff, "check", "--config", str(config), "--output-format", "json", *sorted(files)],
            root,
        )
    )
    if proc.returncode not in (0, 1):
        detail = (proc.stderr or proc.stdout or "ruff failed").strip().splitlines()
        add(faults, "tools/lint/ruff.toml", detail[0] if detail else "ruff failed")
        return set()
    return ruff_pairs(root, proc.stdout)


def ruff_baseline_pairs(data: dict, shown: str, faults: list[str]) -> set[tuple[str, str]] | None:
    """Validate and normalize the Ruff baseline ignore table."""
    if set(data) - {"extend", "lint"}:
        add(faults, shown, "holds keys other than extend and lint")
    if data.get("extend") != "ruff.toml":
        add(faults, shown, 'missing extend = "ruff.toml"')
    lint = data.get("lint", {})
    if not isinstance(lint, dict) or set(lint) - {"extend-per-file-ignores"}:
        add(faults, shown, "holds tables other than lint.extend-per-file-ignores")
        return None
    ignores = lint.get("extend-per-file-ignores", {})
    if not isinstance(ignores, dict):
        add(faults, shown, "extend-per-file-ignores is not a table")
        return None
    baseline_pairs: set[tuple[str, str]] = set()
    for path, value in ignores.items():
        codes = [value] if isinstance(value, str) else value
        for code in codes:
            baseline_pairs.add((str(path), str(code)))
    return baseline_pairs


def check_ruff_baseline(root: Path, faults: list[str]) -> None:
    """Compare the Ruff ignore table with the current findings."""
    shown = "tools/lint/ruff-baseline.toml"
    text = read_text(root / shown)
    if text is None:
        add(faults, shown, "missing")
        return
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as exc:
        add(faults, shown, f"invalid TOML ({exc})")
        return
    baseline_pairs = ruff_baseline_pairs(data, shown, faults)
    if baseline_pairs is None:
        return
    findings = ruff_finding_pairs(root, faults)
    if findings is None or findings == baseline_pairs:
        return
    missing = sorted(findings - baseline_pairs)
    extra = sorted(baseline_pairs - findings)
    if missing:
        add(faults, shown, f"missing ruff pair {missing[0][0]} {missing[0][1]}")
    if extra:
        add(faults, shown, f"extra ruff pair {extra[0][0]} {extra[0][1]}")


def check(root: Path) -> tuple[list[str], int]:
    """Run all lint standard checks and return faults and suppression count."""
    faults: list[str] = []
    check_workspace_lints(root, faults)
    check_config_texts(root, faults)
    counts = check_sources(root, faults)
    total = check_baseline(root, counts, faults)
    check_ruff_baseline(root, faults)
    return faults, total


def run_checker(root: Path) -> subprocess.CompletedProcess[str]:
    """Run the isolated checker in the supplied repository copy."""
    script = root / "tools" / "lint" / "check_lints.py"
    return asyncio.run(run_process([sys.executable, "-I", str(script)], root))


def copy_tree(src: Path, dst: Path) -> None:
    """Copy a repository tree without build and metadata folders."""

    def ignore(_directory: str, names: list[str]) -> set[str]:
        return {name for name in names if name in SKIP_DIRS}

    shutil.copytree(src, dst, ignore=ignore, symlinks=True)


def self_test(root: Path) -> int:
    """Verify that a clean copy passes and each required mutation fails."""
    mutations = {
        "old_unsafe_policy": lambda r: _mutate_unsafe_policy(r, "old"),
        "missing_simd_gate": lambda r: _mutate_unsafe_policy(r, "gate"),
        "missing_simd_deny": lambda r: _mutate_unsafe_policy(r, "deny"),
        "missing_default_forbid": lambda r: _mutate_unsafe_policy(r, "forbid"),
        "allow": _mutate_allow,
        "pedantic": _mutate_pedantic,
        "expect": _mutate_expect,
        "second_unsafe_expect": lambda r: _append_to(
            r, "src/batch.rs", '\n#[expect(unsafe_code, reason = "x")]\nfn second() {}\n'
        ),
    }
    with tempfile.TemporaryDirectory(prefix="lint-standard-") as tmp:
        clean = Path(tmp) / "clean"
        copy_tree(root, clean)
        result = run_checker(clean)
        if result.returncode != 0:
            sys.stdout.write(result.stdout)
            sys.stderr.write(result.stderr)
            print("check_lints: tools/lint/check_lints.py: self-test clean copy failed")
            return 1
        sys.stdout.write(result.stdout)
        for name, mutate in mutations.items():
            dest = Path(tmp) / name
            copy_tree(root, dest)
            mutate(dest)
            result = run_checker(dest)
            if result.returncode == 0:
                print(
                    "check_lints: tools/lint/check_lints.py: "
                    f"self-test mutation {name} did not fail"
                )
                return 1
    return 0


def _mutate_unsafe_policy(root: Path, part: str) -> None:
    path = root / "src" / "lib.rs"
    text = path.read_text(encoding="utf-8")
    if part == "old":
        text = text.replace(SIMD_FORBID, "#![deny(unsafe_code)]").replace(SIMD_DENY, "")
    elif part == "gate":
        text = text.replace('#[cfg(feature = "simd")]\n', "")
    else:
        text = text.replace(SIMD_DENY if part == "deny" else SIMD_FORBID, "")
    path.write_text(text, encoding="utf-8")


def _mutate_allow(root: Path) -> None:
    path = root / "src" / "lib.rs"
    path.write_text(path.read_text(encoding="utf-8") + "\n#[allow(dead_code)]\n", encoding="utf-8")


def _mutate_pedantic(root: Path) -> None:
    path = root / "Cargo.toml"
    text = path.read_text(encoding="utf-8")
    old = 'pedantic = { level = "deny", priority = -1 }'
    if old not in text:
        message = "pedantic deny line missing"
        raise RuntimeError(message)
    path.write_text(text.replace(old, 'pedantic = "warn"', 1), encoding="utf-8")


def _append_to(root: Path, rel: str, extra: str) -> None:
    path = root / rel
    path.write_text(path.read_text(encoding="utf-8") + extra, encoding="utf-8")


def _mutate_expect(root: Path) -> None:
    _append_to(root, "src/lib.rs", '\n#[expect(clippy::unwrap_used, reason = "x")]\n')


def main(argv: list[str]) -> int:
    """Run the checker or its mutation self-test and return the exit status."""
    root = repo_root()
    if "--self-test" in argv:
        return self_test(root)
    faults, total = check(root)
    if faults:
        for line in faults:
            print(line)
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
