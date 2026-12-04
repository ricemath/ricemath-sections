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
Full gate continues: == C library: release build | == C library: C99 smoke test | == C library: header is valid C11 | == C library: example of docs/c-api.md, static and shared library, output as in the document | == WebAssembly: module builds types check and fixture replay under Node, same bits as the native build (f64 and f32) | == WebAssembly: example of docs/wasm.md, output as in the document | == Go: build, vet, standard library only (go/)
The full gate passed emulated SIMD, C and WebAssembly checks, then staticcheck failed because its default cache is read-only. Rerunning with XDG_CACHE_HOME inside target; no checks or repository settings changed.
Gate rerun: == gate prerequisite regression tests | == workflow actions are pinned by full commit hash | == release files: CITATION.cff and .zenodo.json | == fixtures match tests/fixtures/MANIFEST (standard-library check) | == each public item has a spec, each spec names an item of a module (standard-library check) | == public functions have Usage, Examples, See also and Result Errors rustdoc sections | == cargo fmt --check | == cargo clippy -D warnings | == lint standard v1 | == C lint v1 | == JavaScript lint v1 | == Python lint v1 | == shell lint v1 | == cargo test | == cargo doc, warnings are errors | == no_std build for a microcontroller target (thumbv7em-none-eabihf) | == SIMD feature: clippy and tests with --features simd | == SIMD: batch tests with the scalar kernel forced | == SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu) | == SIMD: aarch64 batch tests under qemu-user
Gate rerun: Full gate still running the current checks.
Gate rerun: Full gate still running the current checks.
Gate rerun: == C library: release build | == C library: C99 smoke test | == C library: header is valid C11 | == C library: example of docs/c-api.md, static and shared library, output as in the document | == WebAssembly: module builds types check and fixture replay under Node, same bits as the native build (f64 and f32) | == WebAssembly: example of docs/wasm.md, output as in the document | == Go: build, vet, standard library only (go/) | == Go: gofumpt -l and goimports -l print nothing | == Go: staticcheck and golangci-lint | == Go: tests with the race detector, benchmarks once
Gate rerun: == Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x
Gate rerun: == Python: ruff check and ruff format --check (python/) | == Python: package tests under pytest (ctypes over the C library)
Gate rerun: == Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests
Gate rerun: Full gate still running the current checks.
Gate rerun: == Perl: perl -c and podchecker (perl/) | == Perl: perlcritic severity 3 with perl/.perlcriticrc | == Perl: perltidy -st shows no change | == Perl: tests under prove | == MATLAB: generated files match the C header | == MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/) | == MATLAB: MEX gateway C lint | == MATLAB: mkoctfile --mex build and Octave tests
Gate rerun: error: ignoring const execution_exception while preparing to exit | == Excel: functions.json matches the JSDoc | == Excel: tsc --strict --noEmit | == Excel: eslint (typescript-eslint strict) and prettier --check | == Excel: manifest check | == Excel: custom functions under Node over the wasm module | == Excel: add-in build
Gate rerun: == XLL: capi static library (windows-gnu) | == XLL: cross build with -Werror | == XLL: clang-tidy and cppcheck
The rerun passed every check through XLL lint; Wine could not create its runtime directory under read-only /run/user/1000. Testing the final harness with a checkout-local XDG_RUNTIME_DIR before the final full rerun.
