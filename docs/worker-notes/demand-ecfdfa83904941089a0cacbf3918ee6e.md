Plan: add src/simd (AVX2 kernels, dispatch), hooks in float.rs Sealed, call from batch.rs, R1 lint change, tests.
Why: SIMD part 2; scalar stays the bit-exact reference; no FMA, no min/max intrinsics.
Step 1: read code (done). Next: write simd module, then lint, then tests, then gate.
