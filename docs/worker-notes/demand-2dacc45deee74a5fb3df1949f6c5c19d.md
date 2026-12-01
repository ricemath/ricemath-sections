Implement the batch benchmark harness, generated measurements, document checks and README section.
Read repository rules and the existing batch API before writing the focused failing test.
Keep dependencies and source modules unchanged; validate quick and full measurements, then the project gate.
The launcher owns commits; keep all work reviewable on disk.
The document test failed as expected before implementation; added the harness and README section before the existing C/JavaScript/Go heading (no C library heading exists).
Quick benchmark passed with bit comparisons for both types and batches; 361 Rust lines so far. Checking strict clippy before generating full measurements.
Full seven-run benchmark and report test passed. Recorded speed-ups (1000/100000 lanes): polygon f64 1.386/1.024, polygon f32 1.619/1.012, rectangle f64 1.554/0.947, rectangle f32 1.572/0.998; retain slower rows. Running the complete gate next.
Gate passed fixture/spec/doc checks, formatting, strict workspace clippy and lint checks; workspace tests are running. Compared README and Cargo.toml with the dependency head: only the intended additions, and Cargo.lock unchanged.
Workspace tests and doctests passed, including the new report check in 0.00 s; validation-report comparison passed. Gate is compiling and testing no_std mode next.
no_std tests, rustdoc, microcontroller build and forced-scalar batch tests passed. Gate reached aarch64 all-target clippy (including the harness).
aarch64 clippy and no_std build passed; QEMU tests are still running with no failure reported. Waiting for the gate to finish without changing implementation or measurements.
Gate passed aarch64 QEMU, C and WebAssembly checks, then staticcheck failed writing its cache outside the writable checkout. Rerunning with XDG_CACHE_HOME under /tmp; no repository fix is needed.
Cache-adjusted gate again passed host checks and reached QEMU tests; waiting for completion. The measured report and all implementation files remain unchanged.
Second QEMU NEON unit run passed in 69.60 s; batch replay passed as well. Continuing the gate through language bindings and Go checks with the writable cache.
Go static analysis passed with zero issues using the writable cache, and race tests passed; gate is cross-building Go targets. No changes to gate or protected source paths.
Finished: cache-adjusted tools/gate.sh exited 0 with last line GATE GREEN. Quick and full benchmarks, report test and all gate checks passed; 363 Rust lines. Launcher handles commits; retain the eight measured SIMD ratios above in its commit message.
