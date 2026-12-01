Plan: add src/simd (AVX2 kernels, dispatch), hooks in float.rs Sealed, call from batch.rs, R1 lint change, tests.
Why: SIMD part 2; scalar stays the bit-exact reference; no FMA, no min/max intrinsics.
Step 1: read code (done). Next: write simd module, then lint, then tests, then gate.
End: all code, tests, lint rule and baseline written. cargo is blocked in this session (needs approval), so nothing was built or run; lint self-test passed. Next: run cargo test, clippy and tools/gate.sh.
