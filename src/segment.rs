//! The circular segment (between a chord and its arc).
//!
//! Status: planned. Row `CIRCULAR-SEGMENT-BY-STRIP-QUADRATURE` writes this module and its test
//! file `tests/segment.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub struct CircularSegment<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> CircularSegment<T> {
//!     pub fn new(radius: T, half_angle: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for CircularSegment<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `CircularSegment` | `spec/circular_segment.yaml` | `circular_segment` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`):
//! `check_length("radius", ..)`; then `half_angle` must be finite, greater than 0 and at most
//! `T::PI`; else `Error::InvalidInput` with the name `"half_angle"`.
//!
//! How: The closed forms of a segment cancel for a half angle below pi/2 (design point S7 of
//! `PLAN.md`): with them the error in `f32` is some percent at a half angle of 0.3. So, for a
//! half angle of at most `T::PI * T::HALF`, compute the area, the centroid above the chord and
//! the second moments from vertical strips with the Gauss-Legendre rule with 16 points (the 8
//! node and weight pairs are in the spec; write them as an array of `f64` pairs and convert with
//! `T::from_f64`). Above it, use the closed forms. Return `crate::section::finish(Local { .. })`
//! with `zpx: None`.
//!
//! The same calculation in Python: `circular_segment` (with `_segment_strips`, `_segment_closed`
//! and `_segment`) in `tools/oracle/formulas.py` (read it, do not change it). Keep its order of
//! operations: the tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
