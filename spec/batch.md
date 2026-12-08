# Spec of the batch module (`src/batch.rs`)

This file is Markdown on purpose: `tools/check_specs.py` and `tests/validation_pages.rs` read only
`spec/*.yaml`, one file per item of an item module, and `batch` is not an item module. The batch
functions add no new formula; they give the values of the scalar items of `spec/polygon.yaml` and
`spec/rectangle.yaml`.

```yaml
module: batch
status: implemented
items:
  - name: polygon_batch
    kind: fn
    signature: "pub fn polygon_batch<T: Float>(x: &[T], y: &[T], polygons: usize, out: &mut [Result<Section<T>, Error>]) -> Result<(), BatchError>"
    summary: "Many polygons with the same vertex count in vertex-major layout: vertex i, lane k is at i * polygons + k. Each lane equals crate::polygon::polygon bit for bit, including its error."
    errors: "BatchError::LengthMismatch (y or out has the wrong length), BatchError::VertexLayout (x.len() not a multiple of polygons, or polygons 0 and x not empty); nothing is written then. A lane holds Error::TooFewVertices, Error::InvalidInput (name vertices), Error::ZeroArea or Error::OutOfRange."
    plastic: "zpx = zpy = None"
  - name: rectangle_batch
    kind: fn
    signature: "pub fn rectangle_batch<T: Float>(width: &[T], height: &[T], out: &mut [Result<Section<T>, Error>]) -> Result<(), BatchError>"
    summary: "Many solid rectangles from width (along x) and height (along y) slices. Each lane equals Rectangle::new(width, height)?.section() bit for bit, including its error; zpx and zpy are given."
    errors: "BatchError::LengthMismatch when height or out differs in length from width; nothing is written then. A lane holds Error::InvalidInput (name width or height) or Error::OutOfRange."
  - name: batch_kernel
    kind: fn
    signature: "pub fn batch_kernel() -> &'static str"
    summary: "The name of the lane kernel of this build: \"scalar\", \"x86-64-v3 avx2\" or \"aarch64 neon\". Without the opt-in feature simd it is always \"scalar\". The gate also runs the batch tests with RICEMATH_SECTIONS_BATCH_KERNEL=scalar."
citations:
  - source: "the scalar specs spec/polygon.yaml and spec/rectangle.yaml"
    locator: "missing"
    read: none
validation:
  - route: O
    what: "the fixture inputs of the polygon and rectangle rows, each lane compared with the scalar call (polygon_fixtures, rectangle_fixtures)"
    test: tests/batch.rs
  - route: S
    what: "each lane equals the scalar call bit for bit for the selected kernel and the forced scalar kernel (dispatch_matches_scalar_functions, odd_lane_counts, special_values, simd_and_forced_scalar_bits_match)"
    test: tests/batch_kernels.rs
  - route: P
    what: "chunk edges, edge lanes, layout errors that write nothing, and the kernel name (chunk_edges, edge_lanes, layout_errors, kernel_name, default_kernel_is_scalar)"
    test: tests/batch.rs
bindings:
  - python/pyo3/src/batch.rs (rectangle_batch, polygon_batch, batch_kernel and the _f32 forms)
types: [f32, f64]
```
