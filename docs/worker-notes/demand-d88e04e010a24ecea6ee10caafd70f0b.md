# Worker notes for SECTIONS-WORKED-EXAMPLES-PAGE (demand-d88e04e010a24ecea6ee10caafd70f0b)

- Plan: Create `docs/pages/examples.md` with `# Worked examples` and 3-6 daily work examples (Rust, Python, printed result, meaning), update `README.md` with a link, wire it into the repo's doc example checker, add a CHANGELOG entry in `CHANGELOG.d/`, and run focused tests, fmt, and clippy.
- Turn 1: Inspect `tests/doc_examples.rs`, `README.md`, `docs/pages/`, `tools/check_user_pages.py` or `tools/document_examples.py`, and `CHANGELOG.d/`.
- Added `docs/pages/examples.md` (4 worked examples: I-beam, round pipe, L-bracket, cover plate), linked from `README.md`, added `CHANGELOG.d/examples-page.md`, and updated `tools/check_examples.py` to check `docs/pages/examples.md`.
- Verified `python3 -I tools/check_pages.py --self-test && python3 -I tools/check_pages.py` (ok), `check_examples` on `docs/pages/examples.md` (all 8 Rust+Python blocks PASS), `cargo fmt --check` (ok).
- Note: `cargo test --test doc_examples --offline --locked` passed 89/90; `readme_and_guide_links_resolve` failed on pre-existing missing `docs/pages/bibliography.md`.
- 2026-12-31T10:56:09Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: CHANGELOG.d/examples-page.md, README.md, docs/pages/examples.md, docs/worker-notes/demand-d88e04e010a24ecea6ee10caafd70f0b.md, tools/check_examples.py.
- 2026-12-31T10:57:11Z launcher: no commit for 61 s; 245 s elapsed. Files changed so far: CHANGELOG.d/examples-page.md, README.md, docs/pages/examples.md, docs/worker-notes/demand-d88e04e010a24ecea6ee10caafd70f0b.md, tools/check_examples.py.
