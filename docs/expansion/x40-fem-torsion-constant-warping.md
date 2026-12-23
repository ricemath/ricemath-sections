# X40: finite-element torsion constant, warping constant and shear areas

Status: built. Module `ricemath_sections::fem` (`src/fem.rs`), tests `tests/fem.rs`. No re-export at the crate root and no file in `spec/`. Later tasks for other languages port from this file.

Searched in the audit (row SECTIONS-X40-FEM-TORSION-CONSTANT-WARPING-RS-1): `src/`, `PLAN.md`, `PROVENANCE.md`, `AGENTS.md`, `README.md`, `CHANGELOG.md`. No ADR file exists. No licence or decision forbids these functions; `PLAN.md:54` deferred them from release 0.1.

## Functions

All are generic over `T: Float`. `nodes: &[[T; 2]]`, `triangles: &[[usize; 3]]` (3-node triangles, either orientation).

| Function of the task | Status | Signature |
|---|---|---|
| Torsion constant J | built | `pub fn torsion_constant_fem<T: Float>(nodes: &[[T; 2]], triangles: &[[usize; 3]], work: &mut [T]) -> Result<T, Error>` |
| Warping constant Cw | built | `pub fn warping_constant_fem<T: Float>(nodes: &[[T; 2]], triangles: &[[usize; 3]], work: &mut [T]) -> Result<T, Error>` |
| Shear centre | built | `pub fn shear_centre_trefftz<T: Float>(nodes: &[[T; 2]], triangles: &[[usize; 3]], work: &mut [T]) -> Result<[T; 2], Error>` |
| Asy, Asz, shear coefficients: energy method (Pilkey) | built | `pub fn shear_areas_pilkey<T: Float>(nodes: &[[T; 2]], triangles: &[[usize; 3]], poisson_ratio: T, work: &mut [T]) -> Result<ShearAreas<T>, Error>` |
| Asy, Asz, shear coefficients: Cowper 1966 | built | `pub fn shear_areas_cowper<T: Float>(nodes: &[[T; 2]], triangles: &[[usize; 3]], poisson_ratio: T, work: &mut [T]) -> Result<ShearAreas<T>, Error>` |
| Work sizes | built | `pub const fn fem_work_len(nodes: usize) -> usize` (J, Cw, shear centre); `pub const fn shear_work_len(nodes: usize) -> usize` (shear areas, 7 per node) |
| Result of the shear functions | built | `pub struct ShearAreas<T> { pub asy: T, pub asz: T, pub ky: T, pub kz: T }` |

## Shear areas: definitions for a port

- Axes: the beam axis is normal to the section. `asy` is for a force along the first coordinate of `nodes`, `asz` along the second. `ky = asy / area`, `kz = asz / area`. The area is that of the mesh.
- Valid Poisson's ratio: `-1 < nu <= 0.5`. Outside it (also NaN) the error is `InvalidInput { name: "poisson_ratio" }`. A short `work` gives `InvalidInput { name: "work" }`. Mesh errors are those of `torsion_constant_fem`; `OutOfRange` when the solver or the result fails.
- Centroidal coordinates `x, y`. For a unit force along one axis, the axial stress rate `a x + b y` solves `[Iyy Ixy; Ixy Ixx][a; b] = [Fx; Fy]`, with `Ixx` the integral of `y^2`, `Iyy` of `x^2`.
- `mu = nu / (1 + nu)`, `h = (a y^2 / 2, b x^2 / 2)`, `f = f0 + mu f1`, where for every test function `v`: integral of `grad v . grad f0` = integral of `v (a x + b y)`, and integral of `grad v . grad f1` = minus the integral of `grad v . h`.
- Stress `s = grad f + mu h`. Torsion field `t = grad w + (-y, x)`, `w` the warping function. `c = (integral s . t) / (integral t . t)` (no coupling with torsion: the force acts through the shear centre).
- Energy: `1 / As` = integral of `|s - c t|^2`.
- Cowper: `1 / As = 1/A` + integral of `(grad f0 - e / A) . g`, with `e` the unit force and `g = s + (mu/2) (a (x^2 - y^2)/2 + b x y, a x y - b (x^2 - y^2)/2) - c grad w` (shear modulus times the gradient of the axial warping). It is Cowper's mean shear angle: mean displacement plus the least-squares plane fit of the warping.
- Elements: linear triangles; conjugate gradients with a diagonal preconditioner; for `f0` and `f1` the mean of the residual is removed each step. Element integrals use the 3 by 3 point Gauss-Legendre rule on the collapsed square.

## Checks

`tests/fem.rs`, tolerance 1 per cent: Cowper rectangle `10(1+nu)/(12+11nu)`, circle `6(1+nu)/(7+6nu)`, thin tube `2(1+nu)/(4+3nu)`; energy circle `6(1+nu)^2/(7+14nu+8nu^2)`, rectangle `5/6` at `nu = 0`. The closed forms are written from general knowledge; the sources were not read (`PROVENANCE.md`). They are computed independently of the solver.

## Left out

- Shear areas by any other definition (for example the elementary `VQ/It` or thin-wall formulas): not in the task.
- Shear flexibility coupling `Asyz` of a section without symmetry: the task asks for Asy and Asz only.
- Shear centre that depends on Poisson's ratio: only Trefftz's centre is given.
- Sections of more than one material: the crate has no material data.
- Closed-form shear areas of the fixed shapes: the task asks for sections of any shape.
- Fixture rows: `AGENTS.md` section 2 does not let a row change `tests/fixtures/` or `tools/`. The earlier rows wrote no ignored shear tests and no FEM fixture; J is checked against `tests/fixtures/torsion.tsv`.
- Other ports: later tasks. The C, Go and Perl ports are built (see below).

## Notes on torsion and warping

- The thin-wall Cw of an I section leaves out `b^3 t^3 / 144` of each flange; the FEM value includes it.
- The J, Cw and shear-centre tests use their own discretisation tolerances (1 to 3 per cent).

## Go port

Built in `go/fem.go`, tests `go/fem_test.go`: `TorsionConstantFem`, `WarpingConstantFem`, `ShearCentreTrefftz`, `ShearAreasPilkey`, `ShearAreasCowper`, `FemWorkLen`, `ShearWorkLen`, `ShearAreas`. Same algorithm as Rust, generic over float32 and float64; the tests use the closed forms of `tests/fem.rs` with the same tolerances.

## MATLAB/Octave and Excel

Built: the five functions (not the work sizes) in MATLAB/Octave (`matlab/src/+ricemath/+sections/fem_*.m`, test `matlab/tests/test_fem.m`), Office.js (`excel/src/functions.ts`, `FEM_*`) and the XLL (`excel-xll/src/udf_list.h`, checked in `excel-xll/tests/harness.c`). Triangle node numbers count from 1.

## Perl port

Built: `torsion_constant_fem`, `warping_constant_fem`, `shear_centre_trefftz`, `shear_areas_pilkey` and `shear_areas_cowper`, each with an `_f32` twin, in `perl/lib/Math/RiceMath/Sections.pm`. Tests: `perl/t/04-fem.t`. Inputs, units, errors and checked examples: `docs/perl.md`. The C library allocates the workspace.
