# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | route O and route S, imported by `tools/oracle/formulas.py` and `tools/oracle/gen_fixtures.py`; the nodes and weights of the Gauss-Legendre rule with 16 points (the roots of the Legendre polynomial, computed at 60 digits; the spec of the circular segment holds them as the nearest f64 values) |
| numpy | 2.3.5 | BSD-3-Clause | documentation | float64 and float32 evaluation of the formulas (the tolerance factor k of each fixture row); route X: float64 polygon sums of the outlines, a coarse check inside the generator |
| Textbook mechanics of materials: the closed forms of the area, the centroid, the second moments, the plastic moduli and the torsion constants of plane shapes; Green's theorem for a polygon; the parallel-axis rule and the rotation of the second-moment tensor; the Prandtl stress function and the Bredt formula; the Gauss-Legendre rule (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices; Timoshenko and Goodier, Theory of Elasticity; Young and Budynas, Roark's Formulas for Stress and Strain) | as published | not code | text | the formulas; not read for the seed (`read: none`, no locator). The seed formulas were written from general knowledge and proved by route S: a second calculation that does not use the closed form |
| Pilkey, W. D. (2002), *Analysis and Design of Elastic Beams* (finite-element analysis of Saint-Venant torsion and warping) | as published | not code | text | the method named in `src/fem.rs`; not read (`read: none`, no locator): the code is written from the boundary-value problem |
| Cowper, G. R. (1966), The shear coefficient in Timoshenko's beam theory, *Journal of Applied Mechanics*; Pilkey (2002) as above (energy shear coefficient) | as published | not code | text | the two shear-area definitions of `src/fem.rs` and the closed forms in `tests/fem.rs`; not read (`read: none`, no locator): written from the flexure boundary-value problem and from general knowledge |
<!-- parts -->

No independent section-property package is installed on the generator host, so route X is the coarse numpy
polygon check only. No code of another section-property library (for example sectionproperties) was read,
run or copied. No table of commercial shapes (AISC, Eurocode, a producer's catalogue) was read or copied:
this crate has no shape database.

The Rust code is written new from the formula of each spec.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code, the source of Boost, the source of another section-property library. Their existence may
be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of Boost or of another section-property library while writing this repository.

## Citations

In the table, "none" in the "Read" column means that no source text was read.
The crate records no page or equation locator for such a source. The citations are in `spec/*.yaml`.

| Source | Used for | Read |
|---|---|---|
| Textbook mechanics of materials (for example Gere and Goodno, *Mechanics of Materials*; Pilkey, *Formulas for Stress, Strain, and Structural Matrices*; Young and Budynas, *Roark's Formulas for Stress and Strain*) | shapes, composite sections, transform rules | none |
| Timoshenko, S. P. and Goodier, J. N., *Theory of Elasticity* | torsion: Prandtl stress function, rectangle series, Bredt thin-wall formulas | none |
| Green's theorem in the plane (textbook calculus) | `polygon`, `polygon_plastic` | none |

Licence of the crate: MIT OR Apache-2.0. See `NOTICE` for the third-party material that checks the crate.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/release-ci.yml | 2026-12-20 | df8fada7bfd0d2a1db1da17ad87ca76667f0a3b75bec23892f6b36eb9f967a89 | docs/sources/ci-template/release-ci.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/wheels.yml | 2026-12-20 | 626d48c36c4c6a75f199252cea134537c4fbcc4270ebd422bc21bd75dbe2bc60 | docs/sources/ci-template/wheels.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/c-release.yml | 2026-12-20 | f35b66fda1878580f64a2296230483306b46e8f23689a9b72e1a2ab8f22b9a9d | docs/sources/ci-template/c-release.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-20 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
