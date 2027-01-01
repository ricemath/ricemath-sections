# Language coverage

Each language folder of this library offers the same functions as the C header. A language can name a function in its own style, so the check reads the names with some freedom. When a function cannot exist in a language, the table below lists it with the technical reason. An empty table means that no language has such an exception.

Functions that a language does not have yet are in tools/language_gaps/LANGUAGE.txt, one file for each language; they are not exceptions. Change only your own file, with `python3 -I tools/check_language_functions.py --write`.

| language | function | reason |
| --- | --- | --- |
| ada | fem_shear_areas_cowper | the name is Ricemath_Sections.Fem.Shear_Areas_Cowper |
| ada | fem_shear_areas_pilkey | the name is Ricemath_Sections.Fem.Shear_Areas_Pilkey |
| ada | fem_shear_centre | the name is Ricemath_Sections.Fem.Shear_Centre_Trefftz |
| ada | fem_torsion_constant | the name is Ricemath_Sections.Fem.Torsion_Constant_Fem |
| ada | fem_warping_constant | the name is Ricemath_Sections.Fem.Warping_Constant_Fem |
| go | angle_filleted | the name is NewAngleFilleted |
| go | channel_filleted | the name is NewChannelFilleted |
| go | channel_tapered | the name is NewChannelTapered |
| go | fem_shear_areas_cowper | the name is ShearAreasCowper |
| go | fem_shear_areas_pilkey | the name is ShearAreasPilkey |
| go | fem_shear_centre | the name is ShearCentreTrefftz |
| go | fem_torsion_constant | the name is TorsionConstantFem |
| go | fem_warping_constant | the name is WarpingConstantFem |
| go | hollow_rectangle_rounded | the name is NewHollowRectangleRounded |
| go | i_shape_symmetric_filleted | the name is NewIShapeSymmetricFilleted |
| go | i_shape_symmetric_tapered | the name is NewIShapeSymmetricTapered |
| go | tee_filleted | the name is NewTeeFilleted |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| python | *_ratio | the forms of this language come with its own task |
| python | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
