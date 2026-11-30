//! The angle (L, with equal or unequal legs) and the Z shape, with sharp corners.
//!
//! Status: planned. Row `ANGLE-AND-Z-SHAPES` writes this module and its test file
//! `tests/angle_z.rs`, and sets `status: implemented` in the spec files named below. Nothing else
//! is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub struct Angle<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> Angle<T> {
//!     pub fn new(leg_x: T, leg_y: T, thickness: T) -> Result<Self, Error>
//!     pub fn equal(leg: T, thickness: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for Angle<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! pub struct ZShape<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> ZShape<T> {
//!     pub fn new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for ZShape<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `Angle` | `spec/angle.yaml` | `angle`, `angle_equal` |
//! | `ZShape` | `spec/z_shape.yaml` | `z_shape` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`):
//! `Angle::new`: `check_length` of the three inputs in parameter order, then
//! `check_less("thickness", thickness, leg_x)` and the same with `leg_y`. `Angle::equal`:
//! `check_length("leg", ..)`, `check_length("thickness", ..)`, then `check_less("thickness",
//! thickness, leg)`; it stores the fields of `new(leg, leg, thickness)`. The accessors of `Angle`
//! are `leg_x`, `leg_y` and `thickness`. `ZShape`: `check_length` of the four inputs in parameter
//! order, then `check_wall("flange_thickness", flange_thickness, depth)`, then
//! `check_less("web_thickness", web_thickness, flange_width)`.
//!
//! How: Build the rectangles of the frame as `crate::rects::Rect { x, y, w, h }`, in the order of
//! the spec field `formulas`, and return `crate::rects::section_of_rects(&rects)` (design point
//! S8 of `PLAN.md`): it gives every field, also `zpx` and `zpy`. The product of inertia of both
//! shapes is not 0, so the principal axes are turned: `section_of_rects` gives `i1`, `i2` and
//! `theta` through `crate::transform::principal`.
//!
//! The same calculation in Python: `angle_rects` and `z_shape_rects` in
//! `tools/oracle/formulas.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
