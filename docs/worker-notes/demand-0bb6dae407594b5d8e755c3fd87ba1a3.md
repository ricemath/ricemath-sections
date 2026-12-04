I will restore the release metadata and CI workflow within the requested paths.
I will add gate validation for blank owner fields and negative DOI tests.
I will preserve the existing citation text and reuse the gate setup script.
I will run focused prerequisite tests and the project gate before finishing.
The new tests failed as expected because the release metadata, CI workflow and validation step were missing; adding those now.
The 47 prerequisite tests pass, including both filled-DOI failures; the full gate has passed prerequisites and reached Rust checks. Added owner-field and malformed-metadata edge cases.
Rust clippy, fixture checks, specification checks and initial lint stages passed; the full gate continues with the existing language bindings.
All 64 focused tests pass. The base comparison shows only the requested files plus this required note, 189 added lines, no citation changes and no whitespace errors; waiting for the full gate build.
Workspace Rust tests and doctests passed, and the validation report matches; the gate is building and testing no_std mode next. No implementation issues found in final diff review.
- 2026-12-04T19:19:33Z launcher: no commit for 60 s; 276 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .zenodo.json, docs/worker-notes/demand-0bb6dae407594b5d8e755c3fd87ba1a3.md, tools/gate.sh.
The no_std tests, warning-free documentation and microcontroller build passed; the full gate is now checking SIMD configurations.
Full gate continues: == SIMD: batch tests with the scalar kernel forced | == SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)
Full gate continues: == SIMD: aarch64 batch tests under qemu-user
Full gate continues: Full gate still compiling the current configuration.
