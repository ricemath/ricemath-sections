Plan: read java pkg + java gate, write tools/gen_kotlin.py, kotlin/ wrappers, tests, gate.sh, README.
t1: read Java pkg; plan generated wrapper object Sections delegating to Java; coverage via C names in KDoc
t2: findings: page needs ### sections w/ plain words + Not in this language line (gen both); C _u/f32_propagate/note_text -> tsv; next: port java tests, write gen
t3: gen_kotlin.py written, README skeleton; next fix ruff, compile, tests, gate.sh
t4: wrapper compiles, example runs, README output filled; next tsv, TestMain.kt, gate.sh
t5: TestMain.kt + tsv written; next gate.sh, run tests
