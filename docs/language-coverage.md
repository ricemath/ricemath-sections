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
