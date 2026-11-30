# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | route O and route S, imported by `tools/oracle/formulas.py` and `tools/oracle/gen_fixtures.py`; the nodes and weights of the Gauss-Legendre rule with 16 points (the roots of the Legendre polynomial, computed at 60 digits; the spec of the circular segment holds them as the nearest f64 values) |
| numpy | 2.3.5 | BSD-3-Clause | documentation | float64 and float32 evaluation of the formulas (the tolerance factor k of each fixture row); route X: float64 polygon sums of the outlines, a coarse check inside the generator |
| Textbook mechanics of materials: the closed forms of the area, the centroid, the second moments, the plastic moduli and the torsion constants of plane shapes; Green's theorem for a polygon; the parallel-axis rule and the rotation of the second-moment tensor; the Prandtl stress function and the Bredt formula; the Gauss-Legendre rule (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices; Timoshenko and Goodier, Theory of Elasticity; Young and Budynas, Roark's Formulas for Stress and Strain) | as published | not code | text | the formulas; not read for the seed (`read: none`, no locator). The seed formulas were written from general knowledge and proved by route S: a second calculation that does not use the closed form |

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
