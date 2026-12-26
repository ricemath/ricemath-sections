#!/usr/bin/env python3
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


def check(folder: Path) -> list[str]:
    errors = []
    snap = folder / "SNAPSHOT"
    if not snap.is_file():
        return [f"{folder}: SNAPSHOT is missing"]
    listed = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            sha, rel = parts[1].split(" ")[0], parts[2]
            listed[rel] = sha
    for rel, sha in sorted(listed.items()):
        p = folder / rel
        if p.is_symlink():
            errors.append(f"{rel}: is a link")
        elif not p.is_file():
            errors.append(f"{rel}: is missing")
        elif hashlib.sha256(p.read_bytes()).hexdigest() != sha:
            errors.append(f"{rel}: changed")
    for p in sorted(folder.rglob("*")):
        rel = p.relative_to(folder).as_posix()
        if p.is_symlink():
            if rel not in listed:
                errors.append(f"{rel}: is a link")
        elif p.is_file() and rel != "SNAPSHOT" and rel not in listed:
            errors.append(f"{rel}: is extra")
    return errors


def self_test() -> int:
    work = ROOT / "target" / "check_core_snapshot_selftest"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    ok = True

    def fresh() -> Path:
        d = work / "copy"
        if d.exists():
            shutil.rmtree(d)
        shutil.copytree(DEFAULT, d)
        return d

    d = fresh()
    ok &= check(d) == []
    d = fresh()
    f = d / "src" / "measured.rs"
    f.write_bytes(f.read_bytes() + b" ")
    ok &= any(e.startswith("src/measured.rs") for e in check(d))
    d = fresh()
    (d / "src" / "measured.rs").unlink()
    ok &= any("src/measured.rs: is missing" == e for e in check(d))
    d = fresh()
    (d / "extra.txt").write_text("x")
    ok &= "extra.txt: is extra" in check(d)
    d = fresh()
    (d / "link.rs").symlink_to("src/lib.rs")
    ok &= any(e.startswith("link.rs") for e in check(d))
    shutil.rmtree(work)
    print("self-test " + ("ok" if ok else "FAILED"))
    return 0 if ok else 1


def main() -> int:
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
