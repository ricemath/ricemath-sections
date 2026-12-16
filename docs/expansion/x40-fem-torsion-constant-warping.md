# X40: finite-element torsion constant, warping constant and shear areas (audit)

Status: J, shear centre and Cw are built (row SECTIONS-X40-FEM-TORSION-CONSTANT-WARPING-RS-2); shear areas are not. The audit below the table header was written for row ...-RS-1 and describes the state before the build.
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
| Torsion constant J, any shape (FEM, warping function) | built | `src/fem.rs`: `pub fn torsion_constant_fem<T: Float>(nodes: &[[T; 2]], triangles: &[[usize; 3]], work: &mut [T]) -> Result<T, Error>` |
| Warping constant Cw, any shape (FEM) | built | `src/fem.rs`: `pub fn warping_constant_fem<T: Float>(nodes: &[[T; 2]], triangles: &[[usize; 3]], work: &mut [T]) -> Result<T, Error>`. The thin-wall closed forms of `IShape`, `Channel` and `ZShape` are unchanged. |
| Shear centre, any shape (needed by Cw) | built | `src/fem.rs`: `pub fn shear_centre_trefftz<T: Float>(nodes: &[[T; 2]], triangles: &[[usize; 3]], work: &mut [T]) -> Result<[T; 2], Error>`. The closed forms of the fixed shapes are unchanged. |
| Shear area Asy | to-build | No function of this meaning in `src/` (no `shear_area`, no `Asy`). `PLAN.md:46,75`: none in 0.1. |
| Shear area Asz | to-build | Same as Asy. |

## Consequences for the follow-on rows

Every row is to-build, so the audit does not end the task at step 2. Steps 4 and 5 (fixture and failing tests) are blocked by repository rules:

1. `AGENTS.md` section 2: fixtures come only from `tools/oracle/gen_fixtures.py` and its formulas. A row may not change `tests/fixtures/`, `tools/` or `tests/common/`. The task asks for a recorded fixture, and its scope lists neither `tests/` nor `tools/`.
2. A test needs an API. No signature for the new functions is stubbed, and an item row may not change `src/lib.rs`.
3. `AGENTS.md` section 1.1: Pilkey 2002 and Cowper 1966 need a `PROVENANCE.md` row first.

Owner decision: the audit doc is the whole deliverable for this row. The fixture and the ignored tests are planned in later rows.

## Build notes (row RS-2)

- The work size is `pub const fn fem_work_len(nodes: usize) -> usize`. The module is `ricemath_sections::fem`; it has no re-export at the crate root and no file in `spec/`.
- Only Trefftz's shear centre is given. It does not depend on Poisson's ratio.
- The earlier row wrote no ignored tests and no FEM fixture. The tests (`tests/fem.rs`) use the J rows of `tests/fixtures/torsion.tsv` and the thin-wall references of `tests/data/`, with their own discretisation tolerances (1 to 3 per cent), not the rounding tolerance of those files.
- The thin-wall Cw of an I section leaves out `b^3 t^3 / 144` of each flange; the FEM value includes it.
