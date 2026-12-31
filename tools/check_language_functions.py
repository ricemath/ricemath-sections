"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt has the functions that LANGUAGE does not have yet: a comment line,
then one function name on each line. A language with no gap has no file.
These lists only become shorter: --write takes lines away, changes only the file of a language
whose list changes, removes an empty file, and makes the folder when there is none.
--exports compares the header with the names in the compiled C library.
"""

import os
import re
import shlex
import shutil
import struct
import subprocess
import sys
import tempfile
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
OLD_GAPS = "tools/language_gaps.txt"
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def gap_errors(folder: Path) -> list[str]:
    """Return the errors of the gap folder: an old file, or a file of an unknown language."""
    out = []
    if (folder.parent / Path(OLD_GAPS).name).is_file():
        out.append(
            f"{OLD_GAPS} must not exist: after a merge, take the base version of it (or git rm it),"
            " then run `python3 -I tools/check_language_functions.py --write`"
        )
    if folder.is_dir():
        fix = "python3 -I tools/check_language_functions.py --write"
        out.extend(
            f"{GAPS}/{path.name}: the file name is not a language; take the base version"
            f" of the folder, then run `{fix}`"
            for path in sorted(folder.iterdir())
            if path.suffix != ".txt" or path.stem not in LANGUAGES
        )
    return out


def read_gaps(folder: Path) -> set[tuple[str, str]]:
    """Return the functions that are not written yet; the language is the file name."""
    out: set[tuple[str, str]] = set()
    for path in sorted(folder.glob("*.txt")) if folder.is_dir() else []:
        if path.stem in LANGUAGES:
            text = path.read_text(encoding="utf-8")
            lines = (x.strip() for x in text.splitlines())
            out |= {(path.stem, x) for x in lines if x[:1] not in ("", "#")}
    return out


GAP_HEAD = (
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n"
)


def write_gaps(folder: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Write the files of the languages whose list changes; a list only becomes shorter."""
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    before = read_gaps(folder)
    if folder.is_dir():
        now &= before
    folder.mkdir(parents=True, exist_ok=True)
    for language in LANGUAGES:
        old = {n for x, n in before if x == language}
        new = {n for x, n in now if x == language}
        path = folder / f"{language}.txt"
        if new == old and (path.is_file() or not new):
            continue
        if new:
            path.write_text(GAP_HEAD + "".join(f"{n}\n" for n in sorted(new)), encoding="utf-8")
        else:
            path.unlink(missing_ok=True)


def gap_self_test() -> list[str]:
    """Test the gap folder in a temporary tree, also a git merge of two branches."""
    out: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / "tools" / "language_gaps"
        folder.mkdir(parents=True)
        for language in ("ada", "go", "r"):
            (folder / f"{language}.txt").write_text(GAP_HEAD + "f\ng\n", encoding="utf-8")
        if read_gaps(folder) != {(x, n) for x in ("ada", "go", "r") for n in "fg"}:
            out.append("self-test: gaps: two languages with one function must give two files")
        lost = {("ada", "g"), ("go", "f"), ("go", "g"), ("r", "f"), ("r", "g"), ("r", "new")}
        write_gaps(folder, lost, [])
        if read_gaps(folder) != lost - {("r", "new")}:
            out.append("self-test: gaps: --write must take lines away and add none")
        if (folder / "ada.txt").read_text() != GAP_HEAD + "g\n":
            out.append("self-test: gaps: the file of ada was not shortened")
        if (folder / "r.txt").read_text() != GAP_HEAD + "f\ng\n":
            out.append("self-test: gaps: a file that does not change must keep its bytes")
        write_gaps(folder, set(), [])
        if list(folder.iterdir()):
            out.append("self-test: gaps: an empty list must remove its file")
        (folder / "cobol.txt").write_text(GAP_HEAD + "f\n", encoding="utf-8")
        write_gaps(folder, {("cobol", "f")}, [])
        (folder / "klingon.txt").write_text(GAP_HEAD, encoding="utf-8")
        (folder.parent / "language_gaps.txt").write_text("f: go\n", encoding="utf-8")
        found = " ".join(gap_errors(folder))
        if "klingon.txt" not in found or OLD_GAPS not in found or "--write" not in found:
            out.append("self-test: gaps: a wrong file name and an old file must be errors")
        if shutil.which("git"):
            out += merge_test(Path(tmp) / "repo")
    return out


def merge_test(repo: Path) -> list[str]:
    """Two branches take one function out of two languages; the merge must not conflict."""

    def git(*args: str) -> "subprocess.CompletedProcess[str]":
        env = {
            "GIT_CONFIG_GLOBAL": "/dev/null",
            "GIT_CONFIG_SYSTEM": "/dev/null",
            "PATH": os.environ["PATH"],
        }
        ident = ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]
        script = shlex.join(["git", *ident, *args])  # the shell reads it from stdin
        return subprocess.run(
            ["/usr/bin/env", "sh"],
            input=script,
            cwd=repo,
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )

    folder = repo / "tools" / "language_gaps"
    folder.mkdir(parents=True)
    for language in ("ada", "go"):
        (folder / f"{language}.txt").write_text(GAP_HEAD + "f\ng\n", encoding="utf-8")
    git("init", "-q")
    git("add", "-A")
    git("commit", "-q", "-m", "base")
    base = git("rev-parse", "HEAD").stdout.strip()
    for language in ("ada", "go"):
        git("checkout", "-q", "-b", language, base)
        other = "go" if language == "ada" else "ada"
        write_gaps(folder, {(language, "g"), (other, "f"), (other, "g")}, [])
        git("commit", "-q", "-am", language)
    git("checkout", "-q", "ada")
    done = git("merge", "-q", "--no-edit", "go")
    if done.returncode:
        return ["self-test: gaps: two branches that each finish f in another language conflict"]
    if read_gaps(folder) != {("ada", "g"), ("go", "g")}:
        return ["self-test: gaps: the merge of two languages has a wrong set"]
    return []


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out + gap_self_test()


def dynamic_symbols(path: Path) -> set[str]:
    """Return the defined names in the dynamic symbol table of a 64-bit little-endian ELF file."""
    data = path.read_bytes()
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        sys.exit(f"{path}: not a 64-bit little-endian ELF library")
    (shoff,) = struct.unpack_from("<Q", data, 0x28)
    shentsize, shnum = struct.unpack_from("<HH", data, 0x3A)
    sections = [
        struct.unpack_from("<IIQQQQIIQQ", data, shoff + i * shentsize) for i in range(shnum)
    ]
    out: set[str] = set()
    for _, kind, _, _, offset, size, link, _, _, _ in sections:
        if kind != 11:  # SHT_DYNSYM
            continue
        strings = sections[link][4]
        for pos in range(offset, offset + size, 24):
            name, _, _, shndx = struct.unpack_from("<IBBH", data, pos)
            if shndx:
                end = data.index(b"\0", strings + name)
                out.add(data[strings + name : end].decode("ascii", "replace"))
    return out


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    there = {x for x in dynamic_symbols(Path(library)) if x.startswith("rm_")}
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = gap_errors(gap_file) + check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    main()
