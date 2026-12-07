# demand-7daad6b7 notes
Goal: fix gate failure: check_lints says tools/check_examples.py lacks ruff baseline pair ANN001.
Plan: add type annotations to check_examples.py so ruff finds no ANN001, then run the gate.
- ruff findings fixed by annotations and refactor; next: run checker and gate
- checker and self test PASS; running full gate
