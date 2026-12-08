# SVERIF-2 report: ricemath-sections 0.1 checked against docs/sverif/dod.md

Base: 33e1a5537424. Date: 2026-12-07. Fresh points: `tests/sverif/generated/fresh_points.tsv`, written by
`python3 tools/sverif/fresh_points.py --date 2026-12-07` (route O of `tools/oracle/gen_fixtures.py`, mpmath
1.3.0, 251 rows over 32 items, f64 and f32; 3 candidates dropped because they equal a fixture input or repeat
after rounding). A second run gives the same bytes. Tests: `tests/sverif.rs` (39 run, 2 ignored; the D3 and D4 rows were added by SVERIF-FIX-3).

Recheck 1 (SVERIF-4-RECHECK-1, base c4ea6be4a489, date 2026-12-07): after the merge of SVERIF-FIX-1, FIX-2 and
FIX-3. `cargo test --offline --test sverif` gives `41 passed; 0 failed; 1 ignored`; the one ignored test is
`symmetric_shapes_have_exact_zero_ixy` (F4). The fresh points were not drawn again (the fix rows changed no
formula of route O; the tsv replays unchanged). Rows changed by this recheck are marked "(recheck 1)".

FIX-R2-2 (date 2026-12-08): fresh points drawn again with `python3 -I tools/sverif/fresh_points.py --date
2026-12-08` (321 rows: the 251 earlier rows, 4 far-from-origin rows, 60 moment-set rows, 6 warping rows).
`cargo test --offline --test sverif` gives `45 passed; 0 failed; 1 ignored`. Rows changed: "(FIX-R2-2)".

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
| D1.8 | yes | (FIX-R2-2) f32/f64 use: yes (fresh-point tests); sealed: `float_cannot_be_implemented_outside_the_crate` compiles scratch crates with rustc against the crate rlib: `impl Float for u8` fails (E0117), `impl Float for Local` fails (`Sealed` not satisfied), a control crate using `Float` compiles. A compile-fail test in `tests/sverif.rs`, not a rustdoc `compile_fail` (the row may not edit `src/`) |
| D1.9 | yes | `grep -cE` of the 8 constants and 14 methods in `src/float.rs`: 44 lines (trait and two impls) |
| D1.10 | yes | `tests/common` `fields()` reads the 24 fields; `zpx`/`zpy` used as `Option` in `plastic_presence_follows_s9` |
| D1.11 | yes | `zpx`, `zpy`, `x_pna`, `y_pna` read in `replay_fresh` |
| D1.12 | yes | `src/input.rs:12` `#[non_exhaustive]`, variants at 17, 24, 30, 34; `Display` at 40; `core::error::Error` at 55 |
| D1.13 | yes | `grep -L 'status: implemented' spec/*.yaml` prints nothing; 30 files |
| D1.14 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!\|not implemented' src/ capi/src wasm/src python/pyo3/src`: only test code (`capi/src/lib.rs:1094`, `wasm/src/lib.rs:1024`); none in `src/` |
| D1.15 | yes | (recheck 1) `spec/batch.md` (added by SVERIF-FIX-2) names `polygon_batch`, `rectangle_batch` and `batch_kernel` (`grep -c batch_kernel spec/batch.md` gives 4) with `status: implemented`: F2 part closed |
| D1.16 | no | (recheck 1) `pub fn warping_constant` at `src/angle_z.rs:410`, `src/channel_tee.rs:196`, `src/i_shape.rs:90`; PLAN.md:45-46 and :54 say 0.1 has no warping constant; `grep -c warping CHANGELOG.md` prints 0. Batch is named (CHANGELOG.md:5); no fillet, rounded corner or annular sector in `src/`. Finding F5 |
| D1.17 | yes | (recheck 1) PLAN.md:41-46 "Adjustments": no tapered flange and no HSS rounded corner (sharp corners only, later work); no FEM, no warping constant, no shear area (no FEM in 0.1); sectionproperties source not read |
| D1.18 | yes | the `pub use` lines of `src/lib.rs` name geometry items only |
| D1.19 | yes | `src/lib.rs:52-54`: `forbid(unsafe_code)` without `simd`, `deny` with it, `no_std` without `std`; `cargo tree` not run |
| D1.20 | yes | `Vec` only in `src/simd/x86_64.rs:219` and `src/simd/aarch64.rs:202` modules under `#[cfg(all(test, feature = "std"))]` |
| D2.1 | yes | `fresh_points_f64_agree_with_route_o`, `fresh_points_f32_agree_with_route_o`: 19 constructors at new points, `k eps scale` of `tests/common` |
| D2.2 | yes | same tests, every derived field with the fixture-header checks |
| D2.3 | yes | `plastic_presence_follows_s9` (presence); `zpx`/`zpy` values compared at fresh points |
| D2.4 | SKIPPED | route O at new polygons: yes (fresh points); route X (numpy) not run |
| D2.5 | yes | fresh points of `polygon_plastic`, both types |
| D2.6 | yes | fresh points of `composite` (scaled fixture compositions) |
| D2.7 | yes | (FIX-R2-2) route O for the seven functions: yes (fresh points); route S: `python3 -I tools/sverif/fresh_points.py --date 2026-12-08` evaluates `s_torsion_rectangle` (`mpmath.nsum` of the series) at each torsion_rectangle row and stops unless it equals route O to the 17 tsv digits; it prints `route S (mpmath.nsum) equals route O to 17 digits at 8 torsion_rectangle rows` |
| D2.8 | yes | fresh sector rows at half angles 1e-3, 1e-2, 0.3 |
| D2.9 | yes | fresh segment rows at 0.05, 0.3, 1.0, pi/2, pi - 0.3, f32 and f64 |
| D2.10 | yes | fresh row `hollow_circle` (1, 1e-4) |
| D2.11 | yes | (FIX-R2-2) 2 polygon and 2 composite f64 rows moved by 1e6 times their size (`far` in the generator); `fresh_points_f64_agree_with_route_o` checks them with the fixture checks; `far_from_origin_points_are_present` checks they exist. f32 not drawn (1e6 leaves no f32 digits: the generator's k exceeds the fixture limit) |
| D2.12 | yes | (FIX-R2-2) `random_moment_sets_agree_with_s6`: 20 random moment sets (seed 20261208) each for `shift`, `rotate`, `principal` against the S6 formulas in mpmath, k = 32; shift ixx, iyy relative, ixy k eps polar; rotate k eps polar; principal i1 relative, i2 k eps i1, theta the fixture check |
| D2.13 | yes | the f32 fresh points use the f32 fixture checks |
| D2.14 | no | (FIX-R2-2) part: `warping_and_shear_centre_agree_with_spec_formulas`: Channel `shear_centre_x`, `warping_constant` and IShape `shear_centre_y`, `warping_constant` at 3 new points each against the spec `formulas`: yes. Not drawn: annular sector (not in `src/`), `HollowRectangle::rounded`, filleted I and the ZShape/Angle shear centre (ZShape and Angle are covered by `tests/z_warping.rs` at its own points, not new ones) |
| D3.1 | yes | `every_constructor_rejects_bad_lengths`: 19 constructors, every length at 0, -1, NaN, +inf, -inf, f32 and f64, `InvalidInput` with the input name |
| D3.2 | yes | `every_constructor_answers_subnormal_and_max`: finite fields, `OutOfRange` or a relation error (I2, I3), f32 and f64 |
| D3.3 | yes | `inner_not_less_than_outer_is_invalid`: HollowEllipse inner_width, inner_height; Angle thickness; Channel web_thickness |
| D3.4 | yes | `wall_of_half_the_depth_is_invalid`: `2t = d` and `2t = d(1+eps)`; HollowCircle, HollowRectangle, IShape::symmetric, Channel, ZShape |
| D3.5 | yes | `first_bad_input_names_the_error`: each pair of adjacent lengths of the 19 constructors |
| D3.6 | yes | `half_angle_pi_gives_the_full_circle` |
| D3.7 | yes | fresh segment rows at pi/2 - ulp, pi/2, pi/2 + ulp |
| D3.8 | yes | (recheck 1) sides 0, 1, 2, 3: `regular_polygon_side_counts`; `u32::MAX`: `regular_polygon_max_sides_answers_in_5_s` is no longer ignored and passes (SVERIF-FIX-1, `src/straight.rs` closed-form box above 4096 sides): F1 closed |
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
| D3.19 | yes | `special_values_never_panic`: constructors, polygon, polygon_plastic, torsion, shift, rotate, principal, Composite, warping constants and shear centres at NaN, +-inf, subnormal, MAX, -0.0, f32 and f64 (RegularPolygon sides = `u32::MAX`: answers, F1 closed in recheck 1) |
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
| D5.9 | yes | (recheck 1) `go/cgo/sectionscgo_test.go:270` `TestZeroAreaAndOutOfRange` checks `errors.Is` for `ErrZeroArea` (lines 272-279) and `ErrOutOfRange` (lines 281-284) (SVERIF-FIX-2): F2 part closed |
| D5.10 | yes | name scan of `python/tests`: 32 functions, four errors |
| D5.11 | yes | (recheck 1) `python/pyo3/tests/test_open_shapes.py:11` names i_shape, i_shape_symmetric, channel, tee, angle_equal, z_shape; `test_shape_matches_fixture` (line 82) compares each with the fixture (SVERIF-FIX-2): F2 part closed |
| D5.12, D5.13 | SKIPPED | bindings not run |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py` prints nothing and exits 0; the gate runs `tests/fn_docs.rs` |
| D6.2 to D6.9 | SKIPPED | per-item doc read not done in this row |
| D7.1 | yes | (recheck 1) `python3 -I tools/check_fixtures.py` prints `check_fixtures: 8 files match tests/fixtures/MANIFEST`, exit 0; each header line 1 names `tools/oracle/gen_fixtures.py 1.0`, python, mpmath, numpy, date and `precision 60 digits` |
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

- F1 (D3.8, grade C): closed in recheck 1. Input `RegularPolygon::new(u32::MAX, 1.0_f64)` then `.section()`.
  Expected: an answer with no hang (PLAN.md I4 as quoted in dod.md D3.8). Evidence: SVERIF-FIX-1 uses the
  closed-form box above 4096 sides (`src/straight.rs`, `closed_box`); the test
  `regular_polygon_max_sides_answers_in_5_s` has no `#[ignore]` and passes in `cargo test --offline --test sverif`.
- F2 (D1.15, D5.9, D5.11, grade B): closed in recheck 1. Evidence: `spec/batch.md` names the three batch
  functions; `go/cgo/sectionscgo_test.go:270` `TestZeroAreaAndOutOfRange`; `python/pyo3/tests/test_open_shapes.py`
  calls the six shapes and compares them with the fixture. The gate runs the Go and pyo3 tests.
- F3 (grade B): open. The SKIPPED statements of the table: D1.8, D2.4 (route X), D2.7 (route S),
  D2.11, D2.12, D2.14, D5.3-D5.6, D5.8, D5.12, D5.13, D6.2-D6.9, D7.3, D7.5-D7.7. SVERIF-FIX-3 closed
  the D3 and D4 parts. Recheck 1: mpmath 1.3.0 imports with `python3 -I`. D1.16 (now no, F5), D1.17 and D7.1 (now yes) were
  checked again by reading and by command; the rest was not: route X has no upstream module (`upstream none`); the other statements need new tests
  (compile_fail, far-from-origin and random moment sets, binding replays, per-item doc reads, tolerance scan,
  `cargo mutants`), which this row may not write beyond `tests/sverif.rs` in its time limit. They go to the
  follow-up rows.
- F4 (D4.11, grade C): open. Input `HollowRectangle::new(2.0, 3.0, 0.2)`, `IShape::new(0.3, 0.2, 0.02, 0.15,
  0.015, 0.01)`, `IShape::symmetric(0.3, 0.2, 0.02, 0.01)` in f64. Expected: ixy = 0 exactly (shape
  symmetric about an axis; source: dod.md D4.11). Actual (recheck 1, unchanged): ixy = -6.2e-32, -2.3e-36,
  -1.5e-36. Test: `symmetric_shapes_have_exact_zero_ixy` (still ignored, still fails).
- F5 (D1.16, grade B): open, found in recheck 1. Doc finding: `warping_constant` is public on `ZShape`
  (`src/angle_z.rs:410`), the channel (`src/channel_tee.rs:196`) and `IShape` (`src/i_shape.rs:90`), but
  PLAN.md:45-46 and :54 say 0.1 has no warping constant, and CHANGELOG.md does not name it. The code is not
  changed in this row.

Ignored-test run of recheck 1 (`cargo test --offline --test sverif -- --ignored`):

```
---- symmetric_shapes_have_exact_zero_ixy stdout ----
hollow_rectangle: ixy -6.162975822039155e-32 is not exactly 0
i_shape: ixy -2.256949153578792e-36 is not exactly 0
i_shape_symmetric: ixy -1.504632769052528e-36 is not exactly 0
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 41 filtered out; finished in 0.00s
```

Missing tools: `cargo public-api` (not installed); upstream source for route X (none exists).

SVERIF: C 2026-12-07 c4ea6be4a489
