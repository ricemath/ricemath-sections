//! The plastic neutral axes (equal-area lines) and the plastic moduli of a simple polygon.
//!
//! Status: planned. Row `POLYGON-PLASTIC-MODULUS-AND-NEUTRAL-AXES` writes this module and its
//! test file `tests/plastic.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the frame, the formulas,
//! the plastic moduli and the routes):
//!
//! ```text
//! pub fn polygon_plastic<T: Float>(vertices: &[[T; 2]]) -> Result<Plastic<T>, Error>
//! ```
//!
//! | Item | Spec | Fixture rows |
//! |---|---|---|
//! | `polygon_plastic` | `spec/polygon_plastic.yaml` | `polygon_plastic` |
//!
//! Input checks (helpers of `crate::input`; design point S4 and the input rules of `PLAN.md`): As
//! `crate::polygon::polygon`, in the same order: `TooFewVertices`, `InvalidInput` with the name
//! `"vertices"`, `ZeroArea`. A result that is not finite gives `Error::OutOfRange` (use
//! `crate::input::positive` for `zpx` and `zpy`, `crate::input::finite` for the axes).
//!
//! How: Follow the algorithm of the spec field `formulas` (design point S9 of `PLAN.md`): the
//! local origin is the first vertex; the area and the first moment of the part of the polygon on
//! one side of a line are boundary integrals over the parts of the edges on that side; the
//! equal-area line is found by a bisection to the last bits, written in this module (no
//! dependency, no allocation). Build the result as `Plastic { zpx, zpy, x_pna, y_pna }` (the type
//! is in `crate::section`).
//!
//! The same calculation in Python: `polygon_plastic` (with `_below` and `_equal_area_line`) in
//! `tools/oracle/formulas.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See the spec files.
