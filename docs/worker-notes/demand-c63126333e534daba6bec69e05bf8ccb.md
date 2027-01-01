This attempt addresses the reported pyright argument-type finding in the C number-form generator.
Read PLAN.md and AGENTS.md before editing; preserve the existing generated API and task scope.
Inspect the optional declaration lookup, add an explicit type-safe check, and verify generated output.
Run focused generator, lint, and relevant tests; leave the whole gate to factory merge checks.
Reproduced pyright's line 343 failure; added an explicit None guard before parsing a declaration, preserving availability and generated output.
Pyright now reports zero errors; generator --check, ruff check and ruff format --check pass. mw-test cannot collect Rust tests (--collect-only is rejected by cargo), so run the same focused C integration targets directly with cargo.
Focused C tests pass: 2 coverage/overflow tests, 75 generated example/error tests, and 3 unchanged plain-function fixture replays. Lint-standard check passes; finishing its self-test, formatting, clippy, and C API documentation checks.
Final: explicit declaration guard fixes the reproduced pyright finding without generated-output changes. All 80 focused C tests, pyright, generator --check, Ruff check/format, cargo fmt, lint standard/self-test, C API clippy and rustdoc pass. Whole gate intentionally deferred to factory per session instructions; no other source changes needed.
