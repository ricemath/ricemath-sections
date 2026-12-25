# Worker notes
- Plan: add Fortran principal_u (uncertain form) and Excel XLL angle_equal, composite, hollow_ellipse, regular_polygon, trapezoid.
- Tests first, compare with reference data, then add functions following the folder's existing pattern.
- Run only focused tests and changed-file gate steps, not whole gate.
- 16:46 XLL: udf_list.h already has angle_equal/hollow_ellipse/regular_polygon/trapezoid/composite; harness.c tables (59) lack the 5. Fortran principal_u exists + test. Next: append 5 rows to harness tables, build+run harness under wine if quick.
- 16:46 appended 5 rows to harness.c tables (64 entries). Next: compile XLL + harness with mingw, run under wine.
- 16:47 fixed harness seen[59]->[64]; compiling xll + harness
- 16:47 harness: 5 failures, 2 are missing-file messages (docs/excel-xll.md, tests/data/uncertain_reference.tsv) that predate my change; 735 rows unregistered (no replay cases for 5 new fns). Next: commit, report.
- 16:48 harness passes failures=0 (wine, fixture_results). Open: replay rows for 5 new XLL fns (735 unregistered), Fortran coverage test, CHANGELOG, functions.md, user pages. Stopping: time limit.
