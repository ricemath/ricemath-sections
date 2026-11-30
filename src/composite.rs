//! An accumulator for composite and transformed sections, with no allocation.
//!
//! Status: planned. Row `COMPOSITE-SECTION-ACCUMULATOR` writes this module and its test file
//! `tests/composite.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub struct Composite<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> Composite<T> {
//!     pub fn new() -> Self
//!     pub fn add(&mut self, part: &Section<T>, dx: T, dy: T, angle: T, weight: T) -> Result<(), Error>
//!     pub fn section(&self) -> Result<Section<T>, Error>
//! }
//! impl<T: Float> Default for Composite<T>  (the same as new)
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `Composite` | `spec/composite.yaml` | `composite` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`):
//! `add`: `check_finite` of `dx`, `dy` and `angle` (names `"dx"`, `"dy"`, `"angle"`); `weight`
//! must be finite and not 0, else `InvalidInput` with the name `"weight"`. A refused part changes
//! nothing. `section`: no part, or a weighted area that is not greater than 0, gives
//! `Error::ZeroArea`.
//!
//! How: A part is turned by `angle` (counterclockwise) about the origin of its own frame, then
//! moved by `(dx, dy)`. The weight is 1 for a solid part, -1 for a hole, and the modular ratio n
//! for a part of another material (a transformed section). Follow the one-pass sums of the spec
//! field `formulas` about the centroid of the first part as the local origin (design point S10 of
//! `PLAN.md`); turn the moments of a part with `crate::transform::rotate(m, -angle)`. The
//! bounding box is that of the turned bounding boxes of the parts with a weight greater than 0:
//! the bounding box of a part in its own frame is `[cx - c_left, cx + c_right] x [cy - c_bottom,
//! cy + c_top]`; turn and move its four corners. Return `crate::section::finish(Local { .. })`
//! with `zpx: None, zpy: None`.
//!
//! The same calculation in Python: `composite` (with `rotate_moments`) in
//! `tools/oracle/formulas.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
