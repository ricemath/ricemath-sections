"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names one public item (`kind: fn` or `kind: struct`) of a module declared in
src/lib.rs, has the keys below, a `read:` value for each citation (and a `via:` line for each
`read: via`), the routes O, S and P, each with a test file, and fixture names that have rows
in tests/fixtures/ (or `all`). Each top-level `pub fn` and `pub struct` of an item module has a
spec (the data types of DATA_TYPES need none). A spec has status `implemented` exactly when
its item exists; then its test files exist and, for a struct, each method of `methods` exists.
A planned spec names the row that the stub doc of its module names.
"""

import pathlib
import re
import sys
from dataclasses import dataclass

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "transform",
    "basic",
    "hollow_box_ellipse",
    "straight",
    "circular",
    "segment",
    "i_shape",
    "channel_tee",
    "angle_z",
    "polygon",
    "plastic",
    "composite",
    "torsion",
]
KEYS = [
    "name",
    "kind",
    "module",
    "status",
    "row",
    "signature",
    "summary",
    "fixture",
    "frame",
    "formulas",
    "plastic",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}
DATA_TYPES = {"Moments", "Principal"}
FIXTURES = ["sections.tsv", "torsion.tsv", "plastic.tsv"]


@dataclass
class SpecChecks:
    """Hold a spec's declarations and ordered method and test references."""

    top: dict[str, str]
    where: pathlib.Path
    methods: list[str]
    tests: list[str]


def snake(name: str) -> str:
    """Return the snake-case file stem for an item name."""
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def check_validation(
    top: dict[str, str], text: str, where: pathlib.Path, fixture_names: set[str], errors: list[str]
) -> list[str]:
    """Check fixture references, citations, and validation routes."""
    names = [n.strip() for n in top["fixture"].strip('"').split(",")]
    errors.extend(
        f"{where}: fixture {n} has no rows in tests/fixtures/"
        for n in names
        if n != "all" and n not in fixture_names
    )
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != len(
        re.findall(r"^\s+via:", text, re.MULTILINE)
    ):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "S"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, S and P, each with a test")
    return tests


def check_status(
    spec: SpecChecks,
    items: dict[str, tuple[str, str]],
    sources: dict[str, str],
    errors: list[str],
) -> None:
    """Check implementation status and the files and methods it requires."""
    top, where, methods, tests = spec.top, spec.where, spec.methods, spec.tests
    name, kind, mod, status = top["name"], top["kind"], top["module"], top["status"]
    exists = items.get(name) == (kind, mod)
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif exists != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but pub {kind} {name} in src/{mod}.rs exists: {exists}"
        )
    elif status == "implemented":
        errors += [f"{where}: test file {t} missing" for t in tests if not (ROOT / t).is_file()]
        errors += [
            f"{where}: method pub fn {m} is not in src/{mod}.rs"
            for m in methods
            if not re.search(rf"^\s+pub fn {m}[<(]", sources[mod], re.MULTILINE)
        ]
    elif f"Row `{top['row']}`" not in sources[mod]:
        errors.append(f"{where}: the stub doc of src/{mod}.rs does not name the row {top['row']}")


def check_extensions(
    text: str, where: pathlib.Path, mod: str, source: str, errors: list[str]
) -> None:
    """Check constructor extensions without changing the original item contract."""
    methods = re.findall(r'^    signature: "pub fn (\w+)[<(]', text, re.MULTILINE)
    errors.extend(
        f"{where}: extension method {method} missing in src/{mod}.rs"
        for method in methods
        if not re.search(rf"^\s+pub fn {method}[<(]", source, re.MULTILINE)
    )
    tests = re.findall(r"^      O:.*?(tests/[a-z_]+\.rs)", text, re.MULTILINE)
    errors.extend(
        f"{where}: extension test file {test} missing"
        for test in tests
        if not (ROOT / test).is_file()
    )


def check_spec(
    spec: pathlib.Path,
    items: dict[str, tuple[str, str]],
    sources: dict[str, str],
    fixture_names: set[str],
    *,
    errors: list[str],
) -> str | None:
    """Check one spec, preserving the order of its diagnostics."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [k for k in KEYS if k not in top]
    if missing:
        errors.append(f"{where}: missing keys {missing}")
        return None
    name, mod = top["name"], top["module"]
    if spec.stem != snake(name):
        errors.append(f"{where}: file name differs from the name {name} in snake case")
    if mod not in sources:
        errors.append(f"{where}: module {mod} is not an item module")
        return name
    name, kind = top["name"], top["kind"]
    methods = re.findall(r'^  - "pub fn (\w+)[<(]', text, re.MULTILINE)
    if kind == "fn":
        if f"pub fn {name}<" not in top["signature"]:
            errors.append(f"{where}: signature does not name pub fn {name}")
    elif kind == "struct":
        if top["signature"] != f'"pub struct {name}<T>"':
            errors.append(f"{where}: signature is not pub struct {name}<T>")
        if "methods" not in top or not methods:
            errors.append(f"{where}: a struct spec needs methods")
    else:
        errors.append(f"{where}: kind must be fn or struct")
    check_extensions(text, where, mod, sources[mod], errors)
    tests = check_validation(top, text, where, fixture_names, errors)
    check_status(SpecChecks(top, where, methods, tests), items, sources, errors)

    return name


def derived_of_plain(name: str, kind: str, sources: dict, mod: str) -> bool:
    """True for `<n>_u`, `<n>_u_f32`, `<n>_propagate` of a plain `<n>` that has a spec."""
    if kind == "struct":
        for pre, suf in (("Uncertain", ""), ("", "Propagated")):
            if name.startswith(pre) and name.endswith(suf) and name[len(pre) : len(name) - len(suf)] in DATA_TYPES:
                return True
        return False
    for suffix in ("_u_f32", "_u", "_propagate"):
        if name.endswith(suffix):
            base = name[: -len(suffix)]
            return (ROOT / "spec" / f"{base}.yaml").is_file()
    return False


def main() -> None:
    """Check all specs and report inconsistencies."""
    errors: list[str] = []
    fixture_names = set()
    for fx in FIXTURES:
        text = (ROOT / "tests" / "fixtures" / fx).read_text(encoding="utf-8")
        fixture_names |= {
            line.split("\t", 1)[0] for line in text.splitlines() if not line.startswith("#")
        }
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    items, sources = {}, {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        sources[mod] = path.read_text(encoding="utf-8")
        for kind, name in re.findall(r"^pub (fn|struct) (\w+)", sources[mod], re.MULTILINE):
            if name not in DATA_TYPES and not derived_of_plain(name, kind, sources, mod):
                items[name] = (kind, mod)
    seen: set[str] = set()
    for spec in sorted((ROOT / "spec").glob("*.yaml")):
        name = check_spec(spec, items, sources, fixture_names, errors=errors)
        if name is not None:
            seen.add(name)
    errors += [
        f"src/{mod}.rs: pub {kind} {n} has no spec/{snake(n)}.yaml"
        for n, (kind, mod) in items.items()
        if n not in seen
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_specs: {len(seen)} specs, {len(items)} public items implemented, all consistent")


if __name__ == "__main__":
    main()
