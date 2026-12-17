Go lint (golangci-lint, gate build tags): 0 issues. The 15 listed Go findings are already fixed; no change needed.
Baseline: 13 exceptions in capi/src/lib.rs (7), wasm/src/lib.rs (3), src/lib.rs (1), excel-xll/tests/harness.c (2).
Those Rust files are outside the allowed scope, so they were left. src/lib.rs and harness.c have real reasons. capi and wasm say "refactory clears it" and need a follow-up task with Rust scope.
tools/lint/check_lints.py passes.
