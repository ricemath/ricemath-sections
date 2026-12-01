Documentation-only task: add usage, errors, runnable examples, and related links for the 16 named public functions.
Read the project rules and specifications; preserve signatures, behavior, tests, and fixtures.
Validate with doctests, warning-free rustdoc, and the configured project gate.
Confirmed the scope is 16 explicit public functions; macro-generated accessors and trait implementations remain outside this row.
CodeGraph status matched this checkout, but its index returned no source; read the named modules and their specifications directly.
Added the requested sections for all 16 functions, preserving summaries and existing error descriptions; examples now use crate-root imports.
The documentation edit helper initially stopped before writing IShape; corrected its handling of existing examples and completed the remaining modules.
Started the focused crate doctests; next check documentation-only diffs, rustdoc links, and the full gate.
Focused doctests passed: 64 tests, zero failures; all 16 scoped functions have Usage, Examples, and See also sections.
The full gate passed fixture checks, specification checks, formatting, clippy, and lint checks; workspace tests are running.
