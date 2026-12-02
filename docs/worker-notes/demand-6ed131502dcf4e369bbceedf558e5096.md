Inspect the merged I-shape work and the function-budget finding.
Reduce added functions to eight while preserving independent oracle routes and test coverage.
Run focused Rust tests, oracle checks where available, and the unchanged project gate.
Reduced oracle wrappers: route O now lives at its only call site; CLI setup stays in the main guard. Independent sectorial route and Rust tests are unchanged.
Focused i_warping tests pass (f32 and f64); Ruff lint and format pass. Oracle regeneration passes O/S agreement at 60 digits; full unchanged gate is running.
Gate passed Rust, no_std, ARM emulation, C, and WebAssembly; Go staticcheck failed because its default cache is read-only. Rerun the unchanged gate with XDG and Go lint caches under /tmp.
