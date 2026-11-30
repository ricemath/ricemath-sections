//! The channel (C) and the tee (T), with sharp corners.
//!
//! Status: planned. Row `CHANNEL-AND-TEE-SHAPES` writes this module and its test file
//! `tests/channel_tee.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub struct Channel<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> Channel<T> {
//!     pub fn new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for Channel<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! pub struct Tee<T>  (private fields; derive Clone, Copy, Debug, PartialEq)
//! impl<T: Float> Tee<T> {
//!     pub fn new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) -> Result<Self, Error>
//!     (one accessor for each dimension, named as the parameter: pub fn <name>(&self) -> T)
//! }
//! impl<T: Float> Shape<T> for Tee<T>  (fn section(&self) -> Result<Section<T>, Error>)
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `Channel` | `spec/channel.yaml` | `channel` |
//! | `Tee` | `spec/tee.yaml` | `tee` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`):
//! Both: `check_length` of the four inputs in parameter order. `Channel`: then
//! `check_wall("flange_thickness", flange_thickness, depth)`, then `check_less("web_thickness",
//! web_thickness, flange_width)`. `Tee`: then `check_less("flange_thickness", flange_thickness,
//! depth)`, then `check_less("web_thickness", web_thickness, flange_width)`.
//!
//! How: Build the rectangles of the frame as `crate::rects::Rect { x, y, w, h }`, in the order of
//! the spec field `formulas`, and return `crate::rects::section_of_rects(&rects)` (design point
//! S8 of `PLAN.md`): it gives every field, also `zpx` and `zpy`.
//!
//! The same calculation in Python: `channel_rects` and `tee_rects` in `tools/oracle/formulas.py`
//! (read it, do not change it). Keep its order of operations: the tolerance factor `k` of each
//! fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
