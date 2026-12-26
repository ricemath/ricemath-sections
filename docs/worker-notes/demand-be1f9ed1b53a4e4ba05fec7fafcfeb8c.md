start: read AGENTS.md, inspect excel-xll for the five functions
read xll.c/replay.c; plan: add 5 UDFs (+f32) to udf_list.h/xll.c, replay rows, docs
harness arrays: insert 10 new entries before _U entries; new replay file excel-xll/tests/five.c
xll.c + udf_list.h edited for 5 fns; next harness arrays + five.c replay + docs
harness arrays done; adding replay_five inline in harness.c; then docs; then try windows build
built capi for windows; linking harness needs -lsynchronization; running wine
wine replay passes (differences=0); only docs/excel-xll.md rows missing; next docs + CHANGELOG + functions.md
harness failures=0, check_pages ok; running cargo doc tests then finish
