"""Check generated f32 and ratio forms against their module lists.

The lists under docs/number-forms are authored inputs. A missing list is allowed
for --check; --complete requires one for every module with public functions.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = [
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
]
HEAD = "\t".join(COLUMNS) + "\n"
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)(<(?:[^()]|\([^()]*\))*?>)?\(", re.MULTILINE)
FORM = re.compile(r"_(u|propagate|budget|f32|ratio)$")


def modules() -> list[str]:
    """Return source modules containing a public function."""
    found = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        module = path.relative_to(ROOT / "src").with_suffix("").as_posix()
        if module in {"lib", "number"} or "generated/" in module:
            continue
        text = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        if FUNCTION.search(text):
            found.append(module)
    return found


def joined(listed: list[str]) -> str:
    """Build the combined list from module lists."""
    out = "module\t" + HEAD
    for module in listed:
        path = LISTS / f"{module}.tsv"
        if path.is_file():
            out += "".join(
                f"{module}\t{line}\n"
                for line in path.read_text(encoding="utf-8").splitlines()[1:]
                if not line.startswith("#")
            )
    return out


def check(*, complete: bool) -> None:
    """Check list and generated-file synchronization."""
    listed = (
        sorted(path.relative_to(LISTS).with_suffix("").as_posix() for path in LISTS.rglob("*.tsv"))
        if LISTS.is_dir()
        else []
    )
    missing = [module for module in modules() if module not in listed]
    bad = (
        [f"{module}: no docs/number-forms/{module}.tsv; run --write {module}" for module in missing]
        if complete
        else []
    )
    for module in listed:
        path = LISTS / f"{module}.tsv"
        lines = path.read_text(encoding="utf-8").splitlines()
        if not lines or lines[0] != HEAD.rstrip("\n"):
            bad.append(f"{path.relative_to(ROOT)}: invalid header")
        bad.extend(
            f"{path.relative_to(ROOT)}: replace the `?`"
            for line in lines[1:]
            if not line.startswith("#") and "?" in line.split("\t")
        )
    existing = JOINED.read_text(encoding="utf-8").splitlines() if JOINED.is_file() else []
    names = {line.split("\t", 1)[0] for line in existing[1:]}
    selected = [module for module in listed if complete or module in names]
    if (complete or existing) and existing != joined(selected).splitlines():
        bad.append("docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join")
    if bad:
        raise SystemExit("\n".join(bad))
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the command line interface."""
    args = sys.argv[1:]
    if args[:1] == ["--write"] and args[1:]:
        for module in args[1:]:
            LISTS.mkdir(parents=True, exist_ok=True)
            path = LISTS / f"{module}.tsv"
            if not path.exists():
                path.write_text(HEAD, encoding="utf-8")
    elif args == ["--join"]:
        JOINED.write_text(
            joined([m for m in modules() if (LISTS / f"{m}.tsv").is_file()]), encoding="utf-8"
        )
    elif args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
