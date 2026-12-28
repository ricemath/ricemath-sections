Plan: add a complete Fortran example to fortran/README.md after install, plus a test that compiles and runs it against the built C library and compares output. Read fortran/ layout and gate first.
Found: no Install heading in fortran/README.md; fortran/example/rectangle.f90 exists; gate line ~437-449 compiles fortran tests. Plan: Example section before Functions, same file content, check script in tools/ run from gate.
Started capi release build in background (log /tmp). Next: write Example section + tools/check_fortran_example.sh, gate step.
Wrote Example section in fortran/README.md and tools/check_fortran_example.py (+ --self-test). Next: gate.sh step, CHANGELOG, run readme tests.
Added gate steps and CHANGELOG line. Committing. Remaining: none beyond final message (about 5 min left).
Last line: done; checks passed (example check + self-test, coverage, check_pages, readme_for_users test). Whole gate not run.
