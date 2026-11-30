//! The section properties of a simple polygon, by Green's theorem.
//!
//! Status: planned. Row `POLYGON-SECTION-BY-GREENS-THEOREM` writes this module and its test file
//! `tests/polygon.rs`, and sets `status: implemented` in the spec files named below. Nothing else
//! is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub fn polygon<T: Float>(vertices: &[[T; 2]]) -> Result<Section<T>, Error>
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `polygon` | `spec/polygon.yaml` | `polygon` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`): In
//! this order: fewer than 3 vertices gives `Error::TooFewVertices { count }`; a coordinate that
//! is not finite gives `Error::InvalidInput` with the name `"vertices"`; a computed area of 0
//! gives `Error::ZeroArea`.
//!
//! How: Make the sums of the spec about the first vertex as the local origin (design point S5 of
//! `PLAN.md`), so that a polygon far from the origin keeps its accuracy. A negative signed area
//! (clockwise order) changes the sign of every sum: both vertex orders give the same result. The
//! polygon is not closed by a repeated vertex. Self-intersection is not checked. No allocation.
//! Return `crate::section::finish(Local { ox, oy, .. })` with `zpx: None, zpy: None`.
//!
//! The same calculation in Python: `polygon_sums` and `polygon` in `tools/oracle/formulas.py`
//! (read it, do not change it). Keep its order of operations: the tolerance factor `k` of each
//! fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
