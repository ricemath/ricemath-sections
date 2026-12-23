# Benchmarks of the batch API

Rerun SIMD measurements with:

```sh
cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

Run scalar-only measurements without the opt-in feature:

```sh
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

Regular 16-gons have vertices r_k * (cos, sin)(2 * pi * i / 16), r_k = 1 + k / lanes, in vertex-major layout. Rectangles have width = 1 + k / lanes and height = 2 + k / lanes. Inputs are computed once before timing. Both batches use f64 and f32 at 1 000 and 100 000 lanes (100 and 1 000 with --quick).

Each way reports the median of 7 runs in nanoseconds per lane: scalar loop (polygon or Rectangle::new(..)?.section() per lane), batch, scalar kernel, and batch, SIMD kernel. Separate child processes force the scalar kernel or select SIMD automatically because dispatch is cached per process. Allocation and correctness checks are outside timing; scalar and batch ways write preallocated outputs. SIMD speed-up is batch scalar time divided by batch SIMD time.

Machine: x86_64, 2 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.1 (20ddd0171 2026-11-25)

| batch | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---|---|---|---|---|
| polygon | f64 | 1000 | 532.468 | 804.668 | 580.573 | 1.386 |
| rectangle | f64 | 1000 | 133.777 | 159.335 | 102.500 | 1.554 |
| polygon | f32 | 1000 | 417.390 | 678.665 | 419.136 | 1.619 |
| rectangle | f32 | 1000 | 105.256 | 117.230 | 74.551 | 1.572 |
| polygon | f64 | 100000 | 346.806 | 512.092 | 500.334 | 1.024 |
| rectangle | f64 | 100000 | 78.670 | 94.350 | 99.617 | 0.947 |
| polygon | f32 | 100000 | 239.215 | 377.215 | 372.640 | 1.012 |
| rectangle | f32 | 100000 | 62.745 | 70.707 | 70.839 | 0.998 |

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target.

The SIMD kernel was slower than the scalar kernel for: rectangle f64, 100000 lanes; rectangle f32, 100000 lanes. The scalar finish step per lane bounds the gain.

## Plain scalar calls

Time per call of the three most used scalar functions at the head of the uncertainty-pilot row, before any change for uncertain numbers. Method: `cargo bench --offline --locked --bench plain_calls`. Each function runs 200000 calls with `black_box` inputs, 7 times; the table shows the median run in nanoseconds per call. Release profile, f64, one thread. x86_64, 2 logical CPUs, rustc 1.100.1 (20ddd0171 2026-11-25).

| function | median ns/call |
|---|---|
| Rectangle::new + section (f64) | 114.1 |
| IShape::symmetric + section (f64) | 268.1 |
| polygon, 5 vertices (f64) | 199.6 |
