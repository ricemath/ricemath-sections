# X40: finite-element torsion constant, warping constant and shear areas (audit)

Status: audit only. Written for row SECTIONS-X40-FEM-TORSION-CONSTANT-WARPING-RS-1.
Searched: `src/` (all modules), `PLAN.md`, `PROVENANCE.md`, `AGENTS.md`, `README.md`, `CHANGELOG.md`. No ADR file exists in this repository.

## Decisions and licences found

- `PLAN.md:45-46`: release 0.1 has no finite-element method, no warping constant and no shear area.
- `PLAN.md:54`: "Later, not in 0.1: the finite-element method for the torsion constant, the warping constant and the shear areas of any shape". This is a deferral, not a prohibition.
- `PLAN.md:75` (S11): torsion constants are closed forms and series only; "No warping constant and no shear area".
- `AGENTS.md` section 1.2: do not read the source of another section library (for example sectionproperties) or GPL/LGPL code. A finite-element build must be written from textbook formulas.
- `AGENTS.md` section 1.5: the only dependency is `libm`. A FEM solver must be `no_std`, with no linear-algebra crate.
- `PROVENANCE.md`: Timoshenko and Goodier, mpmath (BSD-3-Clause) and textbook mechanics are listed. Pilkey 2002 *Analysis and Design of Elastic Beams*, Cowper 1966 and Roark are not listed as sources for FEM (Pilkey, *Formulas for Stress, Strain, and Structural Matrices* is listed at line 32). A row must be added to `PROVENANCE.md` before they are used.
- No licence or decision forbids these functions.

## Rows

| Function | Status | Evidence |
|---|---|---|
| Torsion constant J, any shape (FEM, Prandtl stress function) | to-build | Not present: `src/torsion.rs` has only `torsion_circle` (l.38), `torsion_hollow_circle` (l.76), `torsion_ellipse` (l.119), `torsion_equilateral_triangle` (l.157), `torsion_rectangle` (l.196), `torsion_thin_wall_closed` (l.260), `torsion_thin_wall_open_approx` (l.306). All are closed forms for fixed shapes; none takes a polygon. Deferred at `PLAN.md:54`. |
| Warping constant Cw, any shape (FEM) | to-build for general shapes | Present only as thin-wall closed forms for three shapes: `IShape::warping_constant` (`src/i_shape.rs:95`), `Channel::warping_constant` (`src/channel_tee.rs:210`), `ZShape::warping_constant` (`src/angle_z.rs:438`). Not present for `Angle`, `Tee`, polygons, composites. The existing functions stay unchanged. |
| Shear centre, any shape (needed by Cw) | to-build for general shapes | Present as closed forms: `IShape::shear_centre_y` (`src/i_shape.rs:64`), `Channel::shear_centre_x` (`src/channel_tee.rs:183`), `Tee::shear_centre_y` (`src/channel_tee.rs:343`), `Angle::shear_centre` (`src/angle_z.rs:198`), `ZShape::shear_centre` (`src/angle_z.rs:409`). Not present for polygons or composites. |
| Shear area Asy | to-build | No function of this meaning in `src/` (no `shear_area`, no `Asy`). `PLAN.md:46,75`: none in 0.1. |
| Shear area Asz | to-build | Same as Asy. |

## Consequences for the follow-on rows

Every row is to-build, so the audit does not end the task at step 2. Steps 4 and 5 (fixture and failing tests) are blocked by repository rules:

1. `AGENTS.md` section 2: fixtures come only from `tools/oracle/gen_fixtures.py` and its formulas. A row may not change `tests/fixtures/`, `tools/` or `tests/common/`. The task asks for a recorded fixture, and its scope lists neither `tests/` nor `tools/`.
2. A test needs an API. No signature for the new functions is stubbed, and an item row may not change `src/lib.rs`.
3. `AGENTS.md` section 1.1: Pilkey 2002 and Cowper 1966 need a `PROVENANCE.md` row first.

Owner decision: the audit doc is the whole deliverable for this row. The fixture and the ignored tests are planned in later rows.
