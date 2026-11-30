//! The I shape with parallel flanges and sharp corners, with equal or unequal flanges.
//!
//! Status: planned. Row `I-SHAPES-EQUAL-AND-UNEQUAL-FLANGES` writes this module and its test file
//! `tests/i_shape.rs`, and sets `status: implemented` in the spec files named below. Nothing else
//! is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub struct IShape<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> IShape<T> {
//!     pub fn new(depth: T, top_width: T, top_thickness: T, bottom_width: T, bottom_thickness: T, web_thickness: T) -> Result<Self, Error>
//!     pub fn symmetric(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for IShape<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `IShape` | `spec/i_shape.yaml` | `i_shape`, `i_shape_symmetric` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`):
//! `new`: `check_length` of the six inputs in parameter order; then `top_thickness +
//! bottom_thickness < depth`, else `InvalidInput` with the name `"top_thickness"`; then
//! `check_less("web_thickness", web_thickness, top_width)` and the same with `bottom_width`.
//! `symmetric`: `check_length` of the four inputs in parameter order; then
//! `check_wall("flange_thickness", flange_thickness, depth)`; then `check_less("web_thickness",
//! web_thickness, flange_width)`; it stores the same fields as `new(depth, flange_width,
//! flange_thickness, flange_width, flange_thickness, web_thickness)`. The accessors are those of
//! `new`.
//!
//! How: Build the rectangles of the frame as `crate::rects::Rect { x, y, w, h }`, in the order of
//! the spec field `formulas`, and return `crate::rects::section_of_rects(&rects)` (design point
//! S8 of `PLAN.md`): it gives every field, also `zpx` and `zpy`.
//!
//! The same calculation in Python: `i_shape_rects` and `i_shape_symmetric` in
//! `tools/oracle/formulas.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
