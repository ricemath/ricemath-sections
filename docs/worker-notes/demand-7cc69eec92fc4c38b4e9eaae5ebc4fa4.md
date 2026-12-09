# Worker notes: SECTIONS-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE

Plan: set every current package version to 0.1.1 (Cargo.toml files, locks own entries only, pyproject,
CITATION.cff, language folders, gate wheel name, version tests). Keep 0.1.0 history text.
Add a gate check that pyproject version equals root Cargo.toml version. Update docs/python-release.md.

- Start: grep 0.1.0 over tree.
- Found: commit 1e85107b (earlier attempt, merged in head) already did all six steps. Every current
  version is 0.1.1; both Cargo.lock files have 0.1.1 only on own packages; the remaining 0.1.0 lines are
  history (CHANGELOG, PLAN.md, release-checklist-0.1.md). gate.sh step "python/pyproject.toml has the
  version of Cargo.toml" has a self-test with a mismatched version; docs/python-release.md names py-v0.1.1.
- Tried: `bash tools/gate.sh` and `cargo metadata --locked` -> refused by the permission sandbox
  (cargo is not on PATH; full path also refused). Not retried. No source change in this run.
- End: only this notes file is committed; the factory gate must confirm GATE GREEN.
