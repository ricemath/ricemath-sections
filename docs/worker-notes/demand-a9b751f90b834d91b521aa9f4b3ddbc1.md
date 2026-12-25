Plan: add principal_U to fortran, and the 5 XLL functions (angle_equal, composite, hollow_ellipse, regular_polygon, trapezoid); coverage tests; docs. Start: inspect state.
Found: fortran principal_u already present (no change); XLL: 4 of 5 done by 011a9add; composite open. Next: XLL composite via 11-col range.
Added composite to udf_list.h and xll.c (helper composite_call + macros). Next: compile with mingw -Werror.
CHANGELOG updated for composite. Next: commit; the mingw static lib link and replay test not run (no fixture rows for composite).
Last: committed ec4a4528. Open: replay/coverage tests for XLL, functions.md XLL availability for composite, gate not run. Stopping: PARTIAL.
