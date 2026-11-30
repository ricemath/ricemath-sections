//! The circular sector and the semicircle.
//!
//! Status: planned. Row `CIRCULAR-SECTOR-AND-SEMICIRCLE` writes this module and its test file
//! `tests/circular.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub struct CircularSector<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> CircularSector<T> {
//!     pub fn new(radius: T, half_angle: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for CircularSector<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! pub struct Semicircle<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> Semicircle<T> {
//!     pub fn new(diameter: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for Semicircle<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `CircularSector` | `spec/circular_sector.yaml` | `circular_sector` |
//! | `Semicircle` | `spec/semicircle.yaml` | `semicircle` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`):
//! `CircularSector`: `check_length("radius", ..)`; then `half_angle` must be finite, greater than
//! 0 and at most `T::PI`; else `Error::InvalidInput` with the name `"half_angle"`. `Semicircle`:
//! `check_length("diameter", ..)`.
//!
//! How: Compute the area, the centroid, the centroidal second moments, the bounding box and the
//! plastic moduli with the formulas of the spec, in the order of operations that the spec gives,
//! and return `crate::section::finish(Local { .. })` (design points S2, S3 and S5 of `PLAN.md`).
//! Copy the form of `src/basic.rs`. The sector needs `2 a - sin(2 a)` for its `iyy`: this
//! difference cancels for a small half angle, so write the private function of the spec (the
//! series below 1, design point S7 of `PLAN.md`).
//!
//! The same calculation in Python: `circular_sector` (with `x_minus_sin`) and `semicircle` in
//! `tools/oracle/formulas.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
