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
Reviewed the complete change against the original base: only documentation and the required worker notes changed, with 16 summaries preserved and Usage limited to eight lines.
Workspace and no_std tests, warning-free rustdoc, microcontroller build, scalar SIMD tests, aarch64 checks, and C smoke tests passed; remaining gate checks are running.
The first gate run passed WebAssembly checks, then stopped because the sandbox cannot write the default Go build cache.
Rerun the unchanged gate with GOCACHE under /tmp; this is a process environment override, with no repository configuration change.
Go build and vet passed with GOCACHE redirected; staticcheck then hit its separate read-only default cache.
Rerun with writable XDG, staticcheck, and golangci-lint caches as well; no source changes are needed.
- 2026-12-01T18:22:20Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/worker-notes/demand-bcce2e01f1eb4d57b576f457bc3bbc17.md, src/hollow_box_ellipse.rs, src/i_shape.rs, src/plastic.rs, src/polygon.rs, src/segment.rs.
The final gate rerun has passed the Rust, C, WebAssembly, and aarch64 checks again and reached Go linting with writable caches.
Completed: all 16 requested functions have ordered documentation sections and passing crate-root doctests; signatures, behavior, test files, and fixtures are unchanged.
Final validation passed: 64 doctests, warning-free rustdoc, and the complete tools/gate.sh run ending in GATE GREEN with writable temporary tool caches.
