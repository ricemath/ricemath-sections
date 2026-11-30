//! The triangle, the isosceles trapezoid and the regular polygon.
//!
//! Status: planned. Row `TRIANGLE-TRAPEZOID-AND-REGULAR-POLYGON` writes this module and its test
//! file `tests/straight.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub struct Triangle<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> Triangle<T> {
//!     pub fn new(base: T, height: T, apex_offset: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for Triangle<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! pub struct Trapezoid<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> Trapezoid<T> {
//!     pub fn new(bottom_width: T, top_width: T, height: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for Trapezoid<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! pub struct RegularPolygon<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> RegularPolygon<T> {
//!     pub fn new(sides: u32, circumradius: T) -> Result<Self, Error>
//!     pub fn sides(&self) -> u32
//!     pub fn circumradius(&self) -> T
//! }
//! impl<T: Float> Shape<T> for RegularPolygon<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `Triangle` | `spec/triangle.yaml` | `triangle` |
//! | `Trapezoid` | `spec/trapezoid.yaml` | `trapezoid` |
//! | `RegularPolygon` | `spec/regular_polygon.yaml` | `regular_polygon` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`):
//! `Triangle`: `check_length` of `base` and `height`, then `check_finite("apex_offset", ..)`.
//! `Trapezoid`: `check_length` of the three inputs in parameter order. `RegularPolygon`: `sides <
//! 3` gives `Error::InvalidInput` with the name `"sides"`, then `check_length("circumradius",
//! ..)`.
//!
//! How: Compute the area, the centroid, the centroidal second moments, the bounding box and the
//! plastic moduli with the formulas of the spec, in the order of operations that the spec gives,
//! and return `crate::section::finish(Local { .. })` (design points S2, S3 and S5 of `PLAN.md`).
//! Copy the form of `src/basic.rs`. `RegularPolygon`: find the bounding box with a loop over the
//! vertices (no allocation); the number of sides becomes a float with `T::from_u32`.
//!
//! The same calculation in Python: `triangle`, `trapezoid` and `regular_polygon` in
//! `tools/oracle/formulas.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
