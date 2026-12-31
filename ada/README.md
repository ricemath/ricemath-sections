# Ada sections

This Ada 2022 library is generic over `type Real is digits <>` and returns
errors as values. See [the Ada user page](../docs/ada.md) for calls and units.

Build with `gprbuild -j2 -P ada/ricemath_sections.gpr`. From the repository root,
build the replay tests with `gprbuild -j2 -P ada/tests.gpr` and run
`ada/obj/bin/test_main` (AUnit must be installed).

`Ricemath_Sections.Assembly.Composite` accepts an array of weighted sections,
with translation and rotation for each part. Instantiate Assembly for your
real type and obtain compatible sections through its `Shapes` instance.
Negative weights remove material. The result has no plastic moduli.

The C mesh operations have these names in `Ricemath_Sections.Fem`:

| C operation | Ada function |
| --- | --- |
| fem_torsion_constant | Torsion_Constant_Fem |
| fem_warping_constant | Warping_Constant_Fem |
| fem_shear_centre | Shear_Centre_Trefftz |
| fem_shear_areas_pilkey | Shear_Areas_Pilkey |
| fem_shear_areas_cowper | Shear_Areas_Cowper |

The FEM functions take caller-owned workspace; use `Fem_Work_Len` for torsion,
warping and shear centre, and `Shear_Work_Len` for shear areas.

The composite calculation uses the same weighted moment sums and finalization
as [the core composite method](../docs/methods/composite.md). The existing
bibliography entries `Composite::add` and `Composite::section` describe it.
