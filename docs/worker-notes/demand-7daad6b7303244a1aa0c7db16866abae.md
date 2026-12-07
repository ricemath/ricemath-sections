# demand-7daad6b7 notes
Goal: fix gate failure "missing ruff pair tools/check_examples.py ANN001" and FURB173 at line 227.
Plan: make check_examples.py ruff-clean (annotations), use dict union, cut function count, run gate.
- refurb FURB123/173/183 fixed; ruff clean; running gate next
