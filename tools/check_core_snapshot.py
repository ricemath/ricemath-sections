"""Check vendor/generated/num-core against its SNAPSHOT list (standard library only).

Each `file <sha256> <path>` line of SNAPSHOT names one file. The check fails for a missing,
extra, changed or linked file, and names the file. `--self-test` works on copies below target/.
"""
import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_list(snap: Path) -> dict[str, str]:
    """Read the `file <sha256> <path>` lines of SNAPSHOT."""
    listed = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            listed[parts[2]] = parts[1]
    return listed


def listed_fault(folder: Path, rel: str, sha: str) -> str | None:
    """Return the fault of one listed file, or None."""
    p = folder / rel
    if p.is_symlink():
        return f"{rel}: is a link"
    if not p.is_file():
        return f"{rel}: is missing"
    if hashlib.sha256(p.read_bytes()).hexdigest() != sha:
        return f"{rel}: changed"
    return None


def extra_fault(p: Path, rel: str, listed: dict[str, str]) -> str | None:
    """Return the fault of one file found in the folder, or None."""
    if rel in listed or rel == "SNAPSHOT":
        return None
    if p.is_symlink():
        return f"{rel}: is a link"
    return f"{rel}: is extra" if p.is_file() else None


def check(folder: Path) -> list[str]:
    """Return all faults of a folder, each naming its file."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file():
        return [f"{folder}: SNAPSHOT is missing"]
    listed = read_list(snap)
    found = [listed_fault(folder, rel, sha) for rel, sha in sorted(listed.items())]
    rels = {p: p.relative_to(folder).as_posix() for p in sorted(folder.rglob("*"))}
    found.extend(extra_fault(p, rel, listed) for p, rel in rels.items())
    return [e for e in found if e]


def fresh(work: Path) -> Path:
    """Make a new copy of the default folder."""
    d = work / "copy"
    if d.exists():
        shutil.rmtree(d)
    shutil.copytree(DEFAULT, d)
    return d


def self_test() -> int:
    """Find each fault kind in a copy; a clean copy must pass."""
    work = ROOT / "target" / "check_core_snapshot_selftest"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    f = fresh(work)
    ok = check(f) == []
    f = fresh(work)
    (f / "src" / "measured.rs").write_bytes((f / "src" / "measured.rs").read_bytes() + b" ")
    ok = ok and "src/measured.rs: changed" in check(f)
    f = fresh(work)
    (f / "src" / "measured.rs").unlink()
    ok = ok and "src/measured.rs: is missing" in check(f)
    f = fresh(work)
    (f / "extra.txt").write_text("x")
    ok = ok and "extra.txt: is extra" in check(f)
    f = fresh(work)
    (f / "link.rs").symlink_to("src/lib.rs")
    ok = ok and "link.rs: is a link" in check(f)
    shutil.rmtree(work)
    print("self-test " + ("ok" if ok else "FAILED"))
    return 0 if ok else 1


def main() -> int:
    """Run the check or the self-test."""
    args = sys.argv[1:]
    if args == ["--self-test"]:
        return self_test()
    folder = Path(args[0]) if args else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}")
    if not errors:
        print("check_core_snapshot ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
