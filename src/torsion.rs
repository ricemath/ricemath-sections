//! St. Venant torsion constants where a closed form or an exact series exists.
//!
//! Status: planned. Row `TORSION-CONSTANTS-CLOSED-FORMS-AND-SERIES` writes this module and its
//! test file `tests/torsion.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub fn torsion_circle<T: Float>(diameter: T) -> Result<T, Error>
//! pub fn torsion_hollow_circle<T: Float>(diameter: T, thickness: T) -> Result<T, Error>
//! pub fn torsion_ellipse<T: Float>(width: T, height: T) -> Result<T, Error>
//! pub fn torsion_equilateral_triangle<T: Float>(side: T) -> Result<T, Error>
//! pub fn torsion_rectangle<T: Float>(width: T, height: T) -> Result<T, Error>
//! pub fn torsion_thin_wall_closed<T: Float>(enclosed_area: T, segments: &[[T; 2]]) -> Result<T, Error>
//! pub fn torsion_thin_wall_open_approx<T: Float>(segments: &[[T; 2]]) -> Result<T, Error>
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `torsion_circle` | `spec/torsion_circle.yaml` | `torsion_circle` |
//! | `torsion_hollow_circle` | `spec/torsion_hollow_circle.yaml` | `torsion_hollow_circle` |
//! | `torsion_ellipse` | `spec/torsion_ellipse.yaml` | `torsion_ellipse` |
//! | `torsion_equilateral_triangle` | `spec/torsion_equilateral_triangle.yaml` | `torsion_equilateral_triangle` |
//! | `torsion_rectangle` | `spec/torsion_rectangle.yaml` | `torsion_rectangle` |
//! | `torsion_thin_wall_closed` | `spec/torsion_thin_wall_closed.yaml` | `torsion_thin_wall_closed` |
//! | `torsion_thin_wall_open_approx` | `spec/torsion_thin_wall_open_approx.yaml` | `torsion_thin_wall_open_approx` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`):
//! Each length with `check_length` in parameter order (the parameter name is the error name).
//! `torsion_hollow_circle`: then `check_wall("thickness", thickness, diameter)`. Thin-wall
//! functions: `check_length("enclosed_area", ..)`; a segment is `[length, thickness]`; an empty
//! slice, or a length or thickness that is not finite and greater than 0, gives `InvalidInput`
//! with the name `"segments"`. Each function returns `crate::input::positive("j", j)`: a result
//! that is not finite or is below the smallest normal value gives `Error::OutOfRange`.
//!
//! How: Compute each formula in the order of operations that its spec gives.
//! `torsion_thin_wall_closed` is the Bredt formula for a thin-walled closed tube.
//! `torsion_thin_wall_open_approx` is the approximation `sum(length * thickness^3) / 3` for a
//! thin-walled open section. No warping constant and no shear area in release 0.1.
//!
//! The same calculation in Python: `torsion_circle` to `torsion_thin_wall_open_approx` in
//! `tools/oracle/formulas.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
