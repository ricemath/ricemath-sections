# SVERIF-2 report: ricemath-sections 0.1 checked against docs/sverif/dod.md

Base: 33e1a5537424. Date: 2026-12-07. Fresh points: `tests/sverif/generated/fresh_points.tsv`, written by
`python3 tools/sverif/fresh_points.py --date 2026-12-07` (route O of `tools/oracle/gen_fixtures.py`, mpmath
1.3.0, 251 rows over 32 items, f64 and f32; 3 candidates dropped because they equal a fixture input or repeat
after rounding). A second run gives the same bytes. Tests: `tests/sverif.rs` (39 run, 2 ignored; the D3 and D4 rows were added by SVERIF-FIX-3).

Recheck 1 (SVERIF-4-RECHECK-1, base c4ea6be4a489, date 2026-12-07): after the merge of SVERIF-FIX-1, FIX-2 and
FIX-3. `cargo test --offline --test sverif` gives `41 passed; 0 failed; 1 ignored`; the one ignored test is
`symmetric_shapes_have_exact_zero_ixy` (F4). The fresh points were not drawn again (the fix rows changed no
formula of route O; the tsv replays unchanged). Rows changed by this recheck are marked "(recheck 1)".

## Statements

"yes" means checked here with the named evidence. "SKIPPED" means not checked in this row; all SKIPPED
statements form finding F3.

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `src/lib.rs:85-108` re-exports Float, Error, Plastic, Section, Shape, Moments, Principal, principal, rotate, shift; `pub const VERSION` |
| D1.2 | yes | `src/lib.rs:90-100`: the 17 shape types |
| D1.3 | yes | `tests/sverif.rs` `section()` calls every constructor of the spec methods (IShape::new 6, ::symmetric 4, Angle::equal, RegularPolygon::new(u32, T)) and compiles |
| D1.4 | yes | `tests/sverif.rs` calls `polygon` and `polygon_plastic` with `&[[T; 2]]` for f32 and f64 |
| D1.5 | yes | `tests/sverif.rs` `section()` arm "composite": `Composite::new`, `add(.., dx, dy, angle, weight)?`, `section()` |
| D1.6 | yes | `tests/sverif.rs` `torsion()` calls the seven functions |
| D1.7 | yes | `src/lib.rs:105`; `principal` called in `principal_with_zero_product` |
| D1.8 | SKIPPED | f32/f64 use: yes (fresh-point tests); the `compile_fail` impl of `Float` was not written |
| D1.9 | yes | `grep -cE` of the 8 constants and 14 methods in `src/float.rs`: 44 lines (trait and two impls) |
| D1.10 | yes | `tests/common` `fields()` reads the 24 fields; `zpx`/`zpy` used as `Option` in `plastic_presence_follows_s9` |
| D1.11 | yes | `zpx`, `zpy`, `x_pna`, `y_pna` read in `replay_fresh` |
| D1.12 | yes | `src/input.rs:12` `#[non_exhaustive]`, variants at 17, 24, 30, 34; `Display` at 40; `core::error::Error` at 55 |
| D1.13 | yes | `grep -L 'status: implemented' spec/*.yaml` prints nothing; 30 files |
| D1.14 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!\|not implemented' src/ capi/src wasm/src python/pyo3/src`: only test code (`capi/src/lib.rs:1094`, `wasm/src/lib.rs:1024`); none in `src/` |
| D1.15 | yes | (recheck 1) `spec/batch.md` (added by SVERIF-FIX-2) names `polygon_batch`, `rectangle_batch` and `batch_kernel` (`grep -c batch_kernel spec/batch.md` gives 4) with `status: implemented`: F2 part closed |
| D1.16 | SKIPPED | PLAN.md "Adjustments" and CHANGELOG not read in this row |
| D1.17 | SKIPPED | as D1.16 |
| D1.18 | yes | the `pub use` lines of `src/lib.rs` name geometry items only |
| D1.19 | yes | `src/lib.rs:52-54`: `forbid(unsafe_code)` without `simd`, `deny` with it, `no_std` without `std`; `cargo tree` not run |
| D1.20 | yes | `Vec` only in `src/simd/x86_64.rs:219` and `src/simd/aarch64.rs:202` modules under `#[cfg(all(test, feature = "std"))]` |
| D2.1 | yes | `fresh_points_f64_agree_with_route_o`, `fresh_points_f32_agree_with_route_o`: 19 constructors at new points, `k eps scale` of `tests/common` |
| D2.2 | yes | same tests, every derived field with the fixture-header checks |
| D2.3 | yes | `plastic_presence_follows_s9` (presence); `zpx`/`zpy` values compared at fresh points |
| D2.4 | SKIPPED | route O at new polygons: yes (fresh points); route X (numpy) not run |
| D2.5 | yes | fresh points of `polygon_plastic`, both types |
| D2.6 | yes | fresh points of `composite` (scaled fixture compositions) |
| D2.7 | SKIPPED | route O for the seven functions: yes (fresh points); route S (`mpmath.nsum`) not run |
| D2.8 | yes | fresh sector rows at half angles 1e-3, 1e-2, 0.3 |
| D2.9 | yes | fresh segment rows at 0.05, 0.3, 1.0, pi/2, pi - 0.3, f32 and f64 |
| D2.10 | yes | fresh row `hollow_circle` (1, 1e-4) |
| D2.11 | SKIPPED | no far-from-origin point drawn |
| D2.12 | SKIPPED | no random moment sets drawn for shift/rotate/principal |
| D2.13 | yes | the f32 fresh points use the f32 fixture checks |
| D2.14 | SKIPPED | beyond-0.1 methods not drawn |
| D3.1 | yes | `every_constructor_rejects_bad_lengths`: 19 constructors, every length at 0, -1, NaN, +inf, -inf, f32 and f64, `InvalidInput` with the input name |
| D3.2 | yes | `every_constructor_answers_subnormal_and_max`: finite fields, `OutOfRange` or a relation error (I2, I3), f32 and f64 |
| D3.3 | yes | `inner_not_less_than_outer_is_invalid`: HollowEllipse inner_width, inner_height; Angle thickness; Channel web_thickness |
| D3.4 | yes | `wall_of_half_the_depth_is_invalid`: `2t = d` and `2t = d(1+eps)`; HollowCircle, HollowRectangle, IShape::symmetric, Channel, ZShape |
| D3.5 | yes | `first_bad_input_names_the_error`: each pair of adjacent lengths of the 19 constructors |
| D3.6 | yes | `half_angle_pi_gives_the_full_circle` |
| D3.7 | yes | fresh segment rows at pi/2 - ulp, pi/2, pi/2 + ulp |
| D3.8 | no | sides 0, 1, 2, 3: yes (`regular_polygon_side_counts`); `u32::MAX` gives no answer in 5 s: F1 |
| D3.9 | yes | `triangle_apex_offset_range` |
| D3.10 | yes | `polygon_input_errors` (`polygon` and `polygon_plastic`) |
| D3.11 | yes | `composite_input_errors` (accumulator compared before and after) |
| D3.12 | yes | `composite_hole_outside_the_solid` |
| D3.13 | yes | `f32_range_is_an_error` |
| D3.14 | yes | `torsion_input_errors`: 7 functions, every input at 0, -1, NaN, +inf, -inf; f32 results above MAX and below MIN_POSITIVE are `OutOfRange` |
| D3.15 | yes | `thin_wall_empty_slice_is_an_error` |
| D3.16 | yes | `torsion_rectangle_ends_at_any_aspect` (5 s limit) |
| D3.17 | yes | `principal_with_zero_product` (bit compare, 3 cases); the 1000-set theta range not run |
| D3.18 | yes | InvalidInput and OutOfRange in `tests/sverif.rs`; TooFewVertices and ZeroArea through the error rows of the fresh points (`error` column) |
| D3.19 | yes | `special_values_never_panic`: constructors, polygon, polygon_plastic, torsion, shift, rotate, principal, Composite, warping constants and shear centres at NaN, +-inf, subnormal, MAX, -0.0, f32 and f64 (RegularPolygon sides = `u32::MAX`: F1) |
| D4.1 | yes | `scale_by_two_for_every_item` (19 constructors, 7 torsion functions) |
| D4.2 | yes | `internal_relations_of_every_section` (box sizes for the shapes with a simple box) |
| D4.3 | yes | `plastic_modulus_at_least_elastic` |
| D4.4 | yes | `rotation_invariants` |
| D4.5 | yes | `parallel_axis_law` |
| D4.6 | yes | `circle_relations` |
| D4.7 | yes | `hollow_is_outer_minus_inner` |
| D4.8 | yes | `symmetric_i_equals_general_i` (exact); `degenerate_equalities` (Trapezoid, RegularPolygon(4), CircularSector(pi/2)) |
| D4.9 | yes | `complement_segments_and_semicircles` |
| D4.10 | yes | `monotonic_and_bounded` |
| D4.11 | no | `symmetry_relations` (torsion symmetry, RegularPolygon ixx = iyy): yes; exact ixy = 0: `symmetric_shapes_have_exact_zero_ixy` (ignored): F4 |
| D4.12 | yes | `triangle_mirror` |
| D4.13 | yes | `polygon_invariants` |
| D4.14 | yes | `composite_properties` |
| D4.15 | yes | `thin_wall_properties` |
| D4.16 | yes | `channel_and_tee_are_rectangle_sums` |
| D4.17 | yes | `box_corner_at_origin` |
| D4.18 | yes | `warping_constants_scale_by_64` (IShape, Channel, ZShape; Angle has no warping constant) |
| D5.1 | yes | `grep -o 'rm_sections_[a-z0-9_]*(' capi/include/ricemath_sections.h \| sort -u \| wc -l` gives 68 |
| D5.2 | yes | the C tests name all four variants (name scan of `capi/tests`) |
| D5.3 to D5.6 | SKIPPED | C, Node replays not run here |
| D5.7 | yes | name scan of `go/*_test.go`: all 32 functions and four errors appear |
| D5.8 | SKIPPED | Go not run |
| D5.9 | no | `go/cgo/sectionscgo_test.go` names all 32 functions but no ZeroArea or OutOfRange error (`go/cgo/convert.go:39,41` map them untested): F2 |
| D5.10 | yes | name scan of `python/tests`: 32 functions, four errors |
| D5.11 | no | `python/pyo3/src/lib.rs:175-192` exposes the shapes; `python/pyo3/tests` names no i_shape, i_shape_symmetric, channel, tee, angle_equal, z_shape: F2 |
| D5.12, D5.13 | SKIPPED | bindings not run |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py` prints nothing and exits 0; the gate runs `tests/fn_docs.rs` |
| D6.2 to D6.9 | SKIPPED | per-item doc read not done in this row |
| D7.1 | SKIPPED | `tools/check_fixtures.py` runs in the gate only |
| D7.2 | yes | the fresh-point script imports only `tools/oracle` and mpmath; no crate call |
| D7.3 | SKIPPED | test tolerances not scanned |
| D7.4 | yes | `grep -rn '#\[ignore\]\|t.Skip\|pytest.mark.skip' tests go python` prints nothing; the one `#[ignore]` of `tests/sverif.rs` has a reason |
| D7.5 to D7.7 | SKIPPED | not checked; `cargo mutants` not run |
| D7.8 | yes | `tools/gate.sh` ends with `GATE GREEN` at the head of this row |

Other checks. Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` prints nothing. Unsafe under `src/simd/`:
allowed by `AGENTS.md:50` ("only the opt-in feature `simd` compiles `src/simd/`, each unsafe block with
`// SAFETY:`") and `src/lib.rs:53`; not a finding. API list: `cargo public-api` is not installed; the
`pub use` lines of `src/lib.rs` were used (D1.1, D1.2). Coverage: `cargo llvm-cov` is installed but was not
run (it is not correctness evidence). Upstream (route X): SKIPPED: the PROVENANCE.md upstream is a textbook
and two oracle tools; no upstream module to call (`upstream none` in the tsv header).

## Findings

- F1 (D3.8, grade C). Input `RegularPolygon::new(u32::MAX, 1.0_f64)` then `.section()`. Expected: an answer
  (finite values or an error) with no hang; source: PLAN.md I4 as quoted in dod.md D3.8. Actual: no answer in
  5 s, because `src/straight.rs:328` loops `for k in 0..self.sides` (about 4.3e9 iterations). Test:
  `regular_polygon_max_sides_answers_in_5_s` (ignored).
- F2 (D1.15, D5.9, D5.11, grade B). The batch functions have no spec file; the cgo tests reach no
  ZeroArea or OutOfRange; the pyo3 tests name six shapes nowhere. Proof: the commands in the table rows.
- F3 (grade B). The SKIPPED statements of the table: D1.8, D1.16, D1.17, D2.4 (route X), D2.7 (route S),
  D2.11, D2.12, D2.14, D5.3-D5.6, D5.8, D5.12, D5.13, D6.2-D6.9, D7.1, D7.3, D7.5-D7.7. Reason: no upstream module
  (route X); the time limit of this row for the rest. SVERIF-FIX-3 closed the D3 and D4 parts of F3.
- F4 (D4.11, grade C). Input `HollowRectangle::new(2.0, 3.0, 0.2)`, `IShape::new(0.3, 0.2, 0.02, 0.15,
  0.015, 0.01)`, `IShape::symmetric(0.3, 0.2, 0.02, 0.01)` in f64. Expected: ixy = 0 exactly (shape
  symmetric about an axis; source: dod.md D4.11). Actual: ixy = -6.2e-32, -2.3e-36, -1.5e-36. Test:
  `symmetric_shapes_have_exact_zero_ixy` (ignored).

Ignored-test run (`cargo test --offline --test sverif -- --ignored`):

```
---- regular_polygon_max_sides_answers_in_5_s stdout ----
thread 'regular_polygon_max_sides_answers_in_5_s' panicked at tests/sverif.rs:268:5:
Err(Timeout)
---- symmetric_shapes_have_exact_zero_ixy stdout ----
hollow_rectangle: ixy -6.162975822039155e-32 is not exactly 0
i_shape: ixy -2.256949153578792e-36 is not exactly 0
i_shape_symmetric: ixy -1.504632769052528e-36 is not exactly 0
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 39 filtered out; finished in 5.00s
```

Missing tools: `cargo public-api` (not installed); upstream source for route X (none exists).

SVERIF: C 2026-12-07 33e1a5537424
