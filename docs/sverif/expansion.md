# SVERIF 3: expansion candidates after release 0.1

Scope of this document: convenience, sibling and adjacent functions of `ricemath-sections` (catalog shelf row
STRUCT-1) for after release 0.1. It is a plan only. It changes no code, no spec in `spec/` and no fixture. The
draft specs are in `docs/sverif/proposed/` with `status: proposed`. `tools/check_specs.py` does not read that
folder.

## Inputs read

- `AGENTS.md`, `PLAN.md` (section "Scope of release 0.1" and its list "Later, not in 0.1"), `PROVENANCE.md`.
- `spec/` (30 files), the `pub use` lines of `src/lib.rs`, and the module docstrings of the generators in
  `tools/oracle/`.
- Upstream sources: `PROVENANCE.md` names mpmath 1.3.0 and numpy 2.3.5 (BSD-3-Clause, oracle only) and textbook
  mechanics of materials (not code). The crate has no upstream code module. Its "upstream module" is the
  textbook topic list of STRUCT-1.
- SKIPPED: download of upstream sources. No download was tried: the sources of this crate are textbooks, which
  are not online, and the oracle libraries are not a source of section functions. Only the repository was used.
- No textbook was read for this document. Each citation in the drafts is `read: none` with locator `missing`.

## State of the "later" list of PLAN.md at the base

PLAN.md lists these items as not in 0.1. Some of them are now in the code (a spec method exists):

| Later item of PLAN.md | State at the base |
|---|---|
| Root fillet of rolled shapes | Done for the symmetric I shape only (`IShape::symmetric_filleted`, data `tests/data/i_fillet.tsv`) |
| Rounded corners of hollow sections | Done (`HollowRectangle::rounded`, data `tests/data/rounded_tube.tsv`) |
| Warping constant | Done for thin-wall I, channel and Z/angle (`warping_constant`, `shear_centre_*`; data `tests/data/*_warping.tsv`) |
| Annular sector (not in the list) | Done (`CircularSector::annular`, data `tests/data/annular_sector.tsv`) |
| Tapered flanges | Not done |
| FEM torsion, warping and shear areas of any shape | Not done |
| Shape databases (AISC, Eurocode) | Not done; excluded by `AGENTS.md` 1.3 |
| Design code checks | Not done; owner decision D13: separate crates (STRUCT-7) |
| Beams, units | Not done; beams belong to `ricemath-beams` (STRUCT-2); units are excluded by `AGENTS.md` 5.3 |

## Sizes

Size is in rows of size m. A Rust function with its spec, oracle and fixtures is 1 to 2 rows. A done-bar
binding adds the C (`capi/`), wasm (`wasm/`), Go pure (`go/`), Go cgo (`go/cgo/`), Python ctypes
(`python/pyrmathsections/`) and pyo3 (`python/pyo3/`) work: about 2 rows more for each candidate (written as "+2 b").
Oracle routes are as in `spec/`: O (mpmath closed form at 60 digits), X (numpy polygon sums, coarse), P
(properties with the crate's own functions). A route S (second mpmath calculation) is still required by
`AGENTS.md` 5.4 for each new item; it is named where it needs new work.

## Candidates

| # | Kind | Name and Rust signature sketch | Why a user wants it (source) | Source and licence | Oracle route | Size | Needs |
|---|---|---|---|---|---|---|---|
| C1 | Convenience | `HollowCircle::from_diameters(diameter: T, inner_diameter: T) -> Result<Self, Error>` | Pipe tables and drawings give outer and inner diameter, not the wall (frequent use) | Textbook (not code); no data | O: existing `hollow_circle` rows; P: equal to `new(d, (d - di)/2)` within k eps | 1 + 2 b | None |
| C2 | Convenience | `CircularSector::from_degrees(radius: T, half_angle_deg: T)` and `annular_from_degrees` | Drawings give angles in degrees (the other common unit) | Textbook; no data | P: equal to the radian form after `deg * pi/180` within k eps | 1 + 2 b | Owner check that one degree form does not break "no units" (`AGENTS.md` 5.3) |
| C3 | Convenience | `about::moments_about<T: Float>(s: &Section<T>, x: T, y: T) -> Moments<T>` | Second moments about a base line or a bolt point, not the centroid (textbook topic: parallel-axis rule) | Textbook; no data | P: equal to `shift` with `(cx - x, cy - y)`; O: rectangle about its base `b h^3/3` | 1 + 2 b | A new module in `src/lib.rs` (seed-type change) |
| C4 | Convenience | `about::moments_at_angle<T: Float>(s: &Section<T>, angle: T) -> Moments<T>` | Moment of inertia about an inclined axis (textbook topic: rotation of the tensor) | Textbook; no data | P: `rotate` of the centroidal moments; at `theta` gives `i1`, `i2`, 0 | with C3 | Same module as C3 |
| C5 | Convenience | `Composite::from_parts(parts: &[Part<T>]) -> Result<Section<T>, Error>` | Slice form of the accumulator for parts held in an array (frequent use; batch form) | Textbook; no data | P: equal to repeated `add` bit for bit | 1 + 2 b | A public `Part` type (owner check of the API) |
| C6 | Convenience | `Circle::from_second_moment(i: T)`, `Rectangle::height_for_zx(width: T, zx: T)` | Sizing: the inverse form from a required I or Z (frequent use) | Textbook; no data | P: round trip within k eps; O: mpmath roots at 60 digits | 1 to 2 + 2 b | List of which inverses; a new generator for route O |
| C7 | Convenience | `batch::circle_batch`, `batch::hollow_circle_batch` (as `rectangle_batch`) | Many pipes in one call, same arithmetic as scalar (batch form) | Textbook; no data | P: equal to the scalar result bit for bit | 1 + 2 b | `src/simd/` kernels optional |
| S1 | Sibling | `Channel::filleted(depth, flange_width, flange_thickness, web_thickness, root_radius)`, `Tee::filleted(..)` | Rolled channels and tees have root fillets; PLAN.md reason ("sharp corners only in 0.1") no longer holds since `IShape::symmetric_filleted` exists | Textbook; no data | O: rectangles plus square-minus-quarter-disc parts; S: Green integrals of the curved outline (as `gen_i_fillet.py`) | 2 + 2 b | A new generator in `tools/oracle/` (a tools row) |
| S2 | Sibling | `IShape::tapered(depth, flange_width, flange_thickness, web_thickness, slope)`, `Channel::tapered(..)` | Older rolled shapes have sloped inner flanges; PLAN.md reason (later work) still holds | Textbook; the slope convention of a standard may have its own terms (owner check) | O: trapezoid parts; S: polygon outline; X: numpy outline | 2 + 2 b | Research: where the flange thickness is measured; no shape table copied |
| S3 | Sibling | `fem::torsion(mesh: &Mesh<T>) -> Result<Fem<T>, Error>` (J, warping, shear areas of any shape) | Torsion and shear areas of any shape (STRUCT-1 names it); PLAN.md reason still holds: needs a mesh and allocation, the crate allocates nothing | A paper or textbook on the warping-function FEM; the source of sectionproperties may not be read | O: closed forms of the existing torsion functions as limits; S: mesh refinement | 6+ + 2 b | Another crate (mesh, allocation); owner decision |
| S4 | Sibling | none (shape database) | Users ask for named profiles; PLAN.md reason holds: the terms of AISC and Eurocode tables are not checked | Data with its own source terms: owner check needed | - | - | Owner decision; this crate has no shape database (`AGENTS.md` 1.3) |
| A1 | Adjacent (this crate) | `cut::polygon_cut<T: Float>(vertices: &[[T; 2]], y: T) -> Result<Cut<T>, Error>`: area above `y`, first moment Q about the centroidal axis, width at `y` | Shear stress `V Q/(I b)` needs Q and b at a cut (textbook topic) | Textbook; no data | O: rectangle and triangle closed forms; S: edge integrals as `polygon_plastic`; X: numpy clip sums | 1 to 2 + 2 b | None (reuses the method of S9) |
| A2 | Adjacent (STRUCT-2) | `shear_stress(s: &Section<T>, v: T, q: T, b: T) -> T` | Beam shear stress (textbook topic) | Textbook; no data | O: closed forms | 1 + 2 b | Belongs to `ricemath-beams` (STRUCT-2), not here |
| A3 | Adjacent (STRUCT-2) | `normal_stress(s: &Section<T>, n: T, mx: T, my: T, x: T, y: T) -> T` (biaxial bending) | Stress at a point under axial force and two moments (textbook topic) | Textbook; no data | O: closed form; P: equal on the neutral axis | 1 + 2 b | Belongs to `ricemath-beams` (STRUCT-2) |
| A4 | Adjacent (this crate) | `kern::polygon_kern<T: Float>(vertices: &[[T; 2]], out: &mut [[T; 2]]) -> Result<usize, Error>` | The kern (core) of a section: loads inside it give no tension (textbook topic) | Textbook; no data | O: rectangle (middle third) and circle (d/8); P: each kern vertex gives zero stress at a hull vertex | 2 + 2 b | A convex hull without allocation; output slice size rule |
| A5 | Adjacent (this crate) | `torsion_multi_cell<T: Float, const N: usize>(..) -> Result<T, Error>` | Box girders with more cells (textbook topic: Bredt for multi-cell sections) | Textbook; no data | O: one-cell limit equals `torsion_thin_wall_closed`; S: mpmath linear solve | 2 + 2 b | Research of the input form; a fixed-size linear solve |
| A6 | Adjacent (this crate) | `thin_wall::open_section(midline: &[[T; 2]], thickness: &[T]) -> Result<ThinWall<T>, Error>` (area, I, shear centre, Cw) | Shear centre and Cw of any thin-wall open shape, not only I, channel and Z (textbook topic) | Textbook; no data | O: equal to the existing I, channel, Z results; S: sectorial quadrature (as `gen_channel_warping.py`) | 2 + 2 b | Branched midlines need a tree input (research) |
| A7 | Adjacent (this crate) | `polygons_plastic(parts: &[(&[[T; 2]], T)]) -> Result<Plastic<T>, Error>` | Plastic modulus of a section with holes or two outlines (composite gives `None`) | Textbook; no data | O: hollow rectangle `zpx`; S: edge integrals with bisection | 2 + 2 b | Owner check of the weight rule for two materials |
| A8 | Adjacent (STRUCT-7) | none (design code checks) | Users want a check against a code | Codes have their own terms (owner check) | - | - | Owner decision D13: separate crates (STRUCT-7) |

## Ranked list (best ratio of use to size first)

1. C1 `HollowCircle::from_diameters` (draft `proposed/hollow_circle_from_diameters.yaml`). Decide: the name (`from_diameters` or `with_inner_diameter`) and the error name when `inner_diameter >= diameter`.
2. C3 `moments_about` (draft `proposed/moments_about.yaml`). Decide: the new module name `about` and its declaration in `src/lib.rs` by a seed-type row.
3. A1 `polygon_cut` (draft `proposed/polygon_cut.yaml`). Decide: horizontal cut only, or a second function for a vertical cut; the result type `Cut`.
4. C4 `moments_at_angle` (draft `proposed/moments_at_angle.yaml`). Decide: the sign of `angle` (axis turned, as `rotate`) and one row with C3.
5. C2 `CircularSector::from_degrees` (no draft: the file budget of the row keeps 4 drafts). Decide: whether a degree input breaks the "no units" rule.
6. S1 `Channel::filleted` and `Tee::filleted` (no draft: the file budget of the row keeps 4 drafts). Decide: the tools row for the generator first; the tee in the same row or not.
7. C7 batch forms of the circle and hollow circle. Decide: whether `src/simd/` kernels are part of the row.
8. C5 `Composite::from_parts`. Decide: the public `Part` type.
9. A7 `polygons_plastic`. Decide: the weight rule for a hole and a second material.
10. C6 inverse forms. Decide: the list of inverses that users need.
11. A4 `polygon_kern`. Decide: the output slice size and the hull rule.
12. A6 general thin-wall open section. Decide: the input form of branched midlines.
13. A5 multi-cell torsion. Decide: the input form of the cells and walls.
14. S2 tapered flanges. Decide: the slope convention, without a copied table.
15. A3 normal stress. Decide: the owner of STRUCT-2 takes it into `ricemath-beams`.
16. A2 shear stress. Decide: the owner of STRUCT-2 takes it into `ricemath-beams`.
17. S3 FEM torsion and warping. Decide: a new crate with allocation, and its source.
18. A8 design code checks. Decide: nothing here; owner decision D13 (STRUCT-7).
19. S4 shape database. Decide: nothing here unless the owner checks the terms of a table.
