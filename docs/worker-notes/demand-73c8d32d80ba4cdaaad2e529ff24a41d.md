Implement deterministic Rust section-law property tests in tests/properties.rs.
Read the project plan and APIs; preserve library code and fixtures.
Verify focused tests, mutation sensitivity, runtime, and the declared gate.
Read plan, fixture tolerance rules, and shape/transform/torsion APIs; CodeGraph has no indexed symbols.
Requested clarification for the non-invertible positive-area shift and unrepresentable f32 limit; implementing independent laws now.
- 2026-12-01T05:17:52Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-73c8d32d80ba4cdaaad2e529ff24a41d.md.
Added all eight property functions and both float instantiations; first focused run is compiling.
Focused run: 14/16 pass in 0.35 s. Composite fails strict 64-epsilon tolerance for slender rectangles; investigating zero-angle rotation cancellation without changing library code.
Clippy passes. Preserved literal requested shift inverse and f32 thickness checks as explicit reproductions; no unauthorized correction or tolerance relaxation.
Literal requirements reproduce five failures: both shift inverses, f32 hollow-circle limit, and both slender composites; 11/16 pass in 0.47 s. Preparing the owner question and running the gate.
Stopped for owner decision in NEEDS_OWNER.json: gate passes fixture/spec/fmt/clippy checks then fails five properties (11 pass, 0.29 s); the isolated Rectangle iyy mutation is detected in both types. Library and fixtures remain unchanged.
