# demand-7daad6b7 notes
Fix gate lint (ANN001 in check_examples.py) and pyright arg type at line 441.
Cut check_examples.py to at most 12 functions (bloat budget) by merging runners into a table.
Then run checker and gate.
- Plan: rewrite check_examples.py to 12 functions: table-driven native runner, one scan pass with heading context, self test inside main.
- Rewrote checker to 12 functions; ruff and pyright clean. Next: run self test and checker.
- 2026-12-07T16:41:40Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-7daad6b7303244a1aa0c7db16866abae.md, tools/check_examples.py.
- 2026-12-07T16:42:40Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-7daad6b7303244a1aa0c7db16866abae.md, tools/check_examples.py.
- 2026-12-07T16:43:41Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-7daad6b7303244a1aa0c7db16866abae.md, tools/check_examples.py.
- 2026-12-07T16:44:41Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/worker-notes/demand-7daad6b7303244a1aa0c7db16866abae.md, tools/check_examples.py.
- Self test and checker PASS (25 blocks); gate.sh exits 0 with GATE GREEN. Done.
