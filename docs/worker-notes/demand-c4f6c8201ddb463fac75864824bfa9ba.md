Plan: add 9 plain shape constructors (+f32) as UDFs in excel-xll/src/xll.c and udf_list.h; extend harness replay (five_names list) and registration arrays; add coverage test reading C header; docs + CHANGELOG. No _U forms: header has none for these nine.
Built xll+harness with -Werror OK; running wine harness.
docs, changelog, harness, xll done; next: coverage test
Added tools/check_xll_coverage.py + gate step; wine harness failures=0; check_pages ok. Committing.
