This attempt addresses the reported pyright argument-type finding in the C number-form generator.
Read PLAN.md and AGENTS.md before editing; preserve the existing generated API and task scope.
Inspect the optional declaration lookup, add an explicit type-safe check, and verify generated output.
Run focused generator, lint, and relevant tests; leave the whole gate to factory merge checks.
Reproduced pyright's line 343 failure; added an explicit None guard before parsing a declaration, preserving availability and generated output.
Pyright now reports zero errors; generator --check, ruff check and ruff format --check pass. mw-test cannot collect Rust tests (--collect-only is rejected by cargo), so run the same focused C integration targets directly with cargo.
