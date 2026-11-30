//! The hollow rectangle (box with sharp corners), the ellipse and the hollow ellipse.
//!
//! Status: planned. Row `HOLLOW-RECTANGLE-ELLIPSE-AND-HOLLOW-ELLIPSE` writes this module and its
//! test file `tests/hollow_box_ellipse.rs`, and sets `status: implemented` in the spec files
//! named below. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub struct HollowRectangle<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> HollowRectangle<T> {
//!     pub fn new(width: T, height: T, thickness: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for HollowRectangle<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! pub struct Ellipse<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> Ellipse<T> {
//!     pub fn new(width: T, height: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for Ellipse<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! pub struct HollowEllipse<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> HollowEllipse<T> {
//!     pub fn new(width: T, height: T, inner_width: T, inner_height: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for HollowEllipse<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `HollowRectangle` | `spec/hollow_rectangle.yaml` | `hollow_rectangle` |
//! | `Ellipse` | `spec/ellipse.yaml` | `ellipse` |
//! | `HollowEllipse` | `spec/hollow_ellipse.yaml` | `hollow_ellipse` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`):
//! Each `new` checks its lengths with `check_length` in parameter order, then the relation.
//! `HollowRectangle`: `check_wall("thickness", thickness, width)`, then the same with `height`.
//! `HollowEllipse`: `check_less("inner_width", inner_width, width)`, then
//! `check_less("inner_height", inner_height, height)`.
//!
//! How: `HollowRectangle`: Build the rectangles of the frame as `crate::rects::Rect { x, y, w, h
//! }`, in the order of the spec field `formulas`, and return
//! `crate::rects::section_of_rects(&rects)` (design point S8 of `PLAN.md`): it gives every field,
//! also `zpx` and `zpy`. `Ellipse` and `HollowEllipse`: Compute the area, the centroid, the
//! centroidal second moments, the bounding box and the plastic moduli with the formulas of the
//! spec, in the order of operations that the spec gives, and return `crate::section::finish(Local
//! { .. })` (design points S2, S3 and S5 of `PLAN.md`). Copy the form of `src/basic.rs`.
//!
//! The same calculation in Python: `hollow_rectangle`, `ellipse` and `hollow_ellipse` in
//! `tools/oracle/formulas.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
