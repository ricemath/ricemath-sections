# PLAN: ricemath-sections

Status 2026-11-30: all rows of release 0.1 are done (version 0.1.0); the owner publishes
(`docs/release-checklist-0.1.md`). The rows below were drafted for the SkyBuild project of this repository; a
row key is written here by its tail (the service adds the project prefix `SECTIONS-`). Nothing is published.
Plan source: the owner's `ricemathplan` directory (domains/struct-structural-architectural.md row STRUCT-1,
08-owner-decisions.md, 04-licensing-and-provenance.md, 14-citations-and-validation.md, 17-quick-wins.md).

## Scope of release 0.1

Geometric properties of plane cross sections for structural and mechanical work, for `f32` and `f64`
through a sealed `Float` trait:

- One result type `Section` for every shape: area, centroid, second moments of area about the centroidal
  axes, product of inertia, polar second moment, principal second moments and the angle of the first
  principal axis, radii of gyration, distances to the extreme fibres, elastic section moduli, and plastic
  section moduli where the shape has a closed form (design point S2).
- Standard shapes with sharp corners, each a small input type with checked dimensions: solid rectangle,
  solid circle, hollow circle (seed); hollow rectangle, ellipse, hollow ellipse; triangle, isosceles
  trapezoid, regular polygon; circular sector, circular segment, semicircle; I shape (equal and unequal
  flanges); channel; tee; angle (equal and unequal legs); Z shape.
- Polygon sections from a caller slice of vertices, by Green's theorem (`polygon`), and the plastic
  neutral axes and plastic moduli of a polygon (`polygon_plastic`).
- Composite sections with no allocation: the accumulator `Composite` (offset, turn, weight; a negative
  weight for a hole; a modular ratio as the weight of a transformed section of two materials).
- St. Venant torsion constants where a closed form or an exact series exists: circle, hollow circle,
  ellipse, equilateral triangle, rectangle (series), thin-walled closed tube (Bredt formula), thin-walled
  open section (the approximation `sum(b t^3)/3`).
- The transform rules that every shape uses (seed): `shift` (parallel-axis rule), `rotate`, `principal`.

The crate is unit-neutral. The caller gives all lengths in ONE length unit. The results are in that unit:
area in unit^2, moduli in unit^3, second moments and torsion constants in unit^4. Angles are in radians.

The crate gives geometry only. A result is not a design. The user is responsible for the use of a result.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate): `polygon_plastic` has its own bisection.

Adjustments to the plan row STRUCT-1, written here as the plan asks:

- STRUCT-1 names "tapered" shapes and HSS. Release 0.1 has sharp corners only: no fillet (root radius), no
  rounded corner of a hollow section, no tapered flange. Rust now adds rounded hollow rectangles,
  symmetric I fillets, channel/tee/angle root fillets and I/channel tapered flanges; see the expansion note.
- STRUCT-1 names the finite-element method of sectionproperties for warping. Release 0.1 has no
  finite-element method, no warping constant and no shear area. The source of sectionproperties was not read.
- The elastic section moduli have the names `zx_*` and `zy_*`, and the plastic section moduli `zpx` and
  `zpy`. Textbooks of different countries use S, Z and W for these with opposite meanings: an owner
  decision can change the names before the first publish.
- The circular segment is not computed from its closed forms for a half angle of at most pi/2: they cancel
  (the error in `f32` is some percent at a half angle of 0.3). It uses strips with a Gauss-Legendre rule
  (design point S7). The mpmath oracle uses the closed forms at 60 digits.

Later, not in 0.1: the finite-element method for the torsion constant, the warping constant and the shear
areas of any shape; combined taper and fillets, unequal tapered I flanges and tapered tees; shape databases (AISC, Eurocode profiles: the terms of those
tables are not checked, and no table is copied); design code checks (owner decision D13: later, separate
crates, STRUCT-7); beams (crate `ricemath-beams`, STRUCT-2); units; the Python package (its own
repository), calculator pages, other languages, the platform matrix of the owner decision of
2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| S1 | A sealed trait `Float`, implemented for `f32` and `f64` only: constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `EPSILON`, `MIN_POSITIVE`, `MAX`), conversions (`from_f64`, `from_u32`, `to_f64`), `abs`, `sqrt`, `sin`, `cos`, `atan2`, `hypot`, `exp`, `tanh`, `mul_add`, `is_nan`, `is_finite`. All except `abs` and the flags go through `libm`. |
| S2 | The result type `Section<T>` (`#[non_exhaustive]`, public fields): `area`; `cx`, `cy` (centroid, in the frame of the input); `ixx` (integral of `(y - cy)^2`), `iyy` (integral of `(x - cx)^2`), `ixy` (integral of `(x - cx)(y - cy)`); `polar = ixx + iyy`; `i1 >= i2` (principal second moments) and `theta`; `rx`, `ry`, `r1`, `r2` (radii of gyration, `sqrt(I / area)`); `c_left`, `c_right`, `c_bottom`, `c_top` (distances from the centroid to the edges of the bounding box); `zx_bottom = ixx / c_bottom`, `zx_top`, `zy_left = iyy / c_left`, `zy_right` (elastic section moduli); `zpx`, `zpy` (plastic section moduli about the horizontal and the vertical equal-area line) as `Option<T>`: `None` shows "no closed form in this crate". |
| S3 | Frame of a standard shape: the lower-left corner of its bounding box is the origin. The spec of each shape gives its frame (field `frame`). A polygon and a composite keep the frame of the caller. |
| S4 | `Error` (`#[non_exhaustive]`, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `TooFewVertices { count }`, `ZeroArea`, `OutOfRange { name }`. A shape type checks its dimensions in `new` (input rules below); the first bad parameter names the error. The crate-internal helpers of `src/input.rs` do the checks: `check_length`, `check_finite`, `check_less`, `check_wall`, `positive`, `finite`. |
| S5 | A shape gives the area, the centroid, the centroidal second moments, the bounding box and the plastic moduli to the crate-internal `section::finish(Local { .. })`, which fills every other field. The centroid and the bounding box in `Local` are relative to a local origin `(ox, oy)`. `polygon` uses its first vertex, `Composite` the centroid of its first part, so a section far from the origin keeps its accuracy. Range rule of `finish`: a result that is not finite, or a positive result (all fields but `cx`, `cy`, `ixy`, `theta`, `i2`, `r2`) below the smallest normal value of the type, gives `OutOfRange` with the name of the field. So a fourth power that overflows or underflows in `f32` is an error, not a wrong number. |
| S6 | Transform rules (`src/transform.rs`, complete in the seed): `shift(m, area, dx, dy)` is the parallel-axis rule; `rotate(m, angle)` gives the moments about axes turned by `angle` (for an area turned by `a` in a fixed frame use `-a`); `principal(m)` gives `i1`, `i2` and `theta = atan2(-2 ixy, ixx - iyy) / 2`, the angle from the x axis to the axis of `i1`, counterclockwise, in `(-pi/2, pi/2]`. When `ixy = 0`: `i1`, `i2` are `ixx`, `iyy` exactly (larger first) and `theta` is 0 (`ixx >= iyy`, also when the two are equal) or `pi/2`. |
| S7 | Stable forms and hard cases. Thin wall: a difference of two fourth powers cancels, so a hollow shape uses a factored form (`HollowCircle`: `pi/16 t (d - t)(d^2 + di^2)`) or sums of positive parts (S8). A polygon far from the origin: sums about a local origin (S5). Very small and very large dimensions: the range rule of S5. Nearly equal principal moments: the angle is ill-conditioned; the test compares `theta` within `k eps (1 + (i1 + i2)/(i1 - i2))`, and does not compare it when the exact `i1 = i2` (fixture value `*`). Circular sector: `2 a - sin 2a` cancels for a small half angle `a`, so `x - sin x` is a series below 1. Circular segment: every closed form cancels for a half angle below pi/2, so for `a <= pi/2` the area, the centroid and the second moments are integrals over vertical strips (the strip height `cos t - cos a` as the product `2 sin((a + t)/2) sin((a - t)/2)`) by the Gauss-Legendre rule with 16 points, which is exact to the last bits for these integrands; above pi/2 the closed forms are sums of positive parts. The plastic modulus of the segment is `4 R^3 sin^4(a/2) (2 + cos a)/3`. With these forms the tolerance factor of every sector and segment row is at most 128. |
| S8 | Shapes made of rectangles (hollow rectangle, I shape, channel, tee, angle, Z shape) give their rectangles to the crate-internal `rects::section_of_rects` (seed, at most 4 rectangles, no allocation). It sums positive parts about the centroid and finds the plastic moduli from the exact equal-area line (the area on one side of a line is piecewise linear in its position). |
| S9 | Plastic moduli. `Some` in `Section` for: rectangle, circle, hollow circle, hollow rectangle, ellipse, hollow ellipse, trapezoid, the shapes of S8 (both); triangle (`zpx` only); sector, segment, semicircle (`zpy` only, about the axis of symmetry). `None` for the regular polygon, `polygon` and `Composite`. `polygon_plastic(vertices)` returns `Plastic { zpx, zpy, x_pna, y_pna }` for any simple polygon: the area and the first moment of the part on one side of a line are boundary integrals over the parts of the edges on that side; the equal-area line is found by a bisection to the last bits (the upper end of the last bracket). |
| S10 | `Composite`: `add(&part, dx, dy, angle, weight)` turns the part by `angle` about the origin of its own frame, then moves it by `(dx, dy)`. One pass about the centroid of the first part: `S0 = sum w A`, `S1 = sum w A p`, `S2 = sum (w I_turned + w A p p^T)`, then the centroidal moments `S2 - S0 c c^T`. The bounding box is that of the turned bounding boxes of the parts with `weight > 0`: for a turned part that is not a rectangle the extreme fibre distances are an upper bound. `zpx`, `zpy` are `None`. A hole that is not inside the solid parts can give `OutOfRange` (a centroid outside the bounding box). |
| S11 | Torsion constants are functions that return `Result<T, Error>`: `torsion_circle`, `torsion_hollow_circle` (factored form), `torsion_ellipse`, `torsion_equilateral_triangle`, `torsion_rectangle` (the series, terms added until a term is at most `2^-60` times the limit sum), `torsion_thin_wall_closed` (Bredt formula, a thin-wall formula), `torsion_thin_wall_open_approx` (an approximation, as its name says). No warping constant and no shear area. |
| S12 | Fixtures (`tests/fixtures/`): `sections.tsv`, `torsion.tsv`, `plastic.tsv` (f64) and the `_f32` files (inputs rounded to f32). One row per case: `item case params mask error`, the value columns, `k`. An error row names the error the call must return. Routes. O: the closed form in mpmath at 60 digits. S: a second mpmath calculation that does not use the closed form (straight edges: triangle-fan polygon sums over the outline and the width function for the plastic moduli; curved edges: `mpmath.quad` of the boundary integrals; composite: the outlines of the turned parts; torsion: the Prandtl stress function by quadrature, boundary integrals, `mpmath.nsum` of the direct series, exact rationals; plastic file: edge integrals with a bisection against the width function with an exact solution); the generator fails when O and S differ by more than 1e-40. X: numpy float64 polygon sums of the outlines with straight edges, a coarse check (1e-9) inside the generator; there is no independent section package on the generator host. P: properties, checked by `tests/common/mod.rs` on every row (internal relations of the result, the scale check: all lengths times 2 give area times 4, second moments times 16) and by the property of each spec in the test file of its row (a shift of the origin, a turn, a shape cut into parts, a hollow shape as outer minus inner). |
| S13 | Tolerance factor `k` of a row: a power of two, at least 4 times the largest error of the float evaluation (numpy, same type) of the stable forms of `tools/oracle/formulas.py`, at least 32 (plastic file: at least 64 and 8 times the number of vertices). The checks of each field are in the fixture header (`|y - o| <= k eps scale`). For a sector and a segment, k also covers 16 half angles next to the angle of the row; for the plastic file, other start vertices and the other vertex order. The generator also evaluates the naive forms (a difference of powers for a hollow shape, `2 a - sin 2a` as written, the closed forms of a segment, polygon sums about the origin of the frame) and fails if a naive form reaches the tolerance of every row. A row may NOT change a fixture: see `AGENTS.md` section 2 item 3 for the line that the commit message holds when a tolerance cannot be reached. |
| S14 | One public module per row, declared in the seed. A stub holds only its doc (row, signatures, spec names, input checks). Only the seed items are re-exported at the crate root now; the report row adds the other re-exports, so no item row edits `src/lib.rs`. `src/rects.rs` and two helpers of `src/input.rs` allow dead code until their users exist; the report row removes those three attributes. No dev-dependency. `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Input rules

| # | Rule | Error |
|---|---|---|
| I1 | Each dimension is finite and greater than 0. | `InvalidInput` with the parameter name |
| I2 | An inner dimension is less than its outer dimension (`inner_width < width`; a thickness less than the leg or the depth it is cut from). | `InvalidInput` with the name of the inner dimension |
| I3 | A wall thickness that is in a dimension two times is less than half of that dimension (`2 t < d`). | `InvalidInput` with the name of the thickness |
| I4 | An offset (`apex_offset`, `dx`, `dy`), an angle of a turn and a vertex coordinate are finite. A half angle is greater than 0 and at most pi. A number of sides is at least 3. A weight is finite and not 0. | `InvalidInput` |
| I5 | A polygon has at least 3 vertices. Its area is not 0. Both vertex orders are accepted and give the same result. Self-intersection is not checked. | `TooFewVertices`, `ZeroArea` |
| I6 | A composite has at least one part, and its weighted area is greater than 0. | `ZeroArea` |

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, transform rules, `basic` (Rectangle, Circle, HollowCircle), `rects`, oracle, fixtures, stubs, specs, gate | - |
| HOLLOW-RECTANGLE-ELLIPSE-AND-HOLLOW-ELLIPSE | `hollow_box_ellipse`: HollowRectangle, Ellipse, HollowEllipse | - |
| TRIANGLE-TRAPEZOID-AND-REGULAR-POLYGON | `straight`: Triangle, Trapezoid, RegularPolygon | - |
| CIRCULAR-SECTOR-AND-SEMICIRCLE | `circular`: CircularSector, Semicircle | - |
| CIRCULAR-SEGMENT-BY-STRIP-QUADRATURE | `segment`: CircularSegment | - |
| I-SHAPES-EQUAL-AND-UNEQUAL-FLANGES | `i_shape`: IShape | - |
| CHANNEL-AND-TEE-SHAPES | `channel_tee`: Channel, Tee | - |
| ANGLE-AND-Z-SHAPES | `angle_z`: Angle, ZShape | - |
| POLYGON-SECTION-BY-GREENS-THEOREM | `polygon`: polygon | - |
| COMPOSITE-SECTION-ACCUMULATOR | `composite`: Composite | - |
| TORSION-CONSTANTS-CLOSED-FORMS-AND-SERIES | `torsion`: seven functions | - |
| POLYGON-PLASTIC-MODULUS-AND-NEUTRAL-AXES | `plastic`: polygon_plastic | polygon row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, the three dead-code attributes, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | the eleven rows above |
| RELEASE-0-1-DRY-RUN | README item table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 32 functions in f64 and f32, header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |

Each item row edits only its own module file and spec files and creates its own test file, so the ten
rows with no dependency run in parallel without conflicts.

## Measured, not measured and not done in the seed

- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint. The seed was built and tested
  one time with the 1.85.0 toolchain; the gate does not do this.
- No CI workflow file: adding one is an owner step.
- Route X is a coarse check inside the generator only (no independent section package is installed). The
  fixtures hold no route X column.
- The tolerance factors come from a numpy evaluation of the formulas of `tools/oracle/formulas.py`. The
  seed items (`Rectangle`, `Circle`, `HollowCircle`) reach their rows in Rust with f64 and f32. For each
  planned item a trial implementation (written from the spec and `formulas.py`, outside this repository)
  replayed every fixture row with f64 and f32; the largest error was 0.21 of the tolerance. The trial code
  is not in the repository: each row writes its own code and its own tests.
- No textbook was read for the seed: every citation is `read: none`, with no locator.
