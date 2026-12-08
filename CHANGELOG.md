# Changelog

## Unreleased

- SIMD batch kernels now require the opt-in `simd` feature; the default scalar build forbids unsafe code.
- Added after 0.1: the warping constant of the thin-wall midline model, `ZShape::warping_constant`, `Channel::warping_constant` and `IShape::warping_constant` (not part of 0.1; PLAN.md lists the warping constant as later work).

- C library `capi/` (static and shared library, header `capi/include/ricemath_sections.h`, every function in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/sections`, private, not published); every fixture row replays under Node with the bits of the native build.

## 0.1.0 (not yet published)

Shared API:

- The sealed `Float` trait (f32, f64, libm), `Error`, the input checks, the result types `Section` and
  `Plastic`, the trait `Shape`, the shared step that fills the derived fields with the range rule.
- Every item below is public in its module and re-exported at the crate root.

Items:

- Transform rules: `shift` (parallel-axis rule), `rotate`, `principal`.
- Shapes: `Rectangle`, `Circle`, `HollowCircle` (a factored form for a thin wall), `HollowRectangle`,
  `Ellipse`, `HollowEllipse`, `Triangle`, `Trapezoid`, `RegularPolygon`, `CircularSector`, `Semicircle`,
  `CircularSegment` (strip quadrature), `IShape`, `Channel`, `Tee`, `Angle`, `ZShape`.
- Polygon sections: `polygon` (Green's theorem) and `polygon_plastic` (plastic neutral axes and moduli).
- Composite sections: the accumulator `Composite`.
- Torsion constants: `torsion_circle`, `torsion_hollow_circle`, `torsion_ellipse`,
  `torsion_equilateral_triangle`, `torsion_rectangle`, `torsion_thin_wall_closed`,
  `torsion_thin_wall_open_approx`.

Checks:

- Fixtures with an mpmath oracle, a second mpmath route and a coarse numpy check; fixture and spec checks in
  the gate.
- A validation report: the example `validation_report` replays every fixture item with f64 and f32, and the
  gate compares its output with the committed `docs/validation-report.json`.
- Repository seeded from the ricemath-fluid-friction seed (gate, rules, licences).
