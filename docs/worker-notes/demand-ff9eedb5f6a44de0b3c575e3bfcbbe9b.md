# Worker notes: SECTIONS-PYTHON-WHEEL-PYRMSECTIONS (attempt after review fail)

Plan: run tools/check_examples.py to see the 3 failures the review found, fix them, then
fix the pyright findings in python/pyrmsections (__init__.py, _geometry.py, _shapes.py) with
type-only changes. gate.sh itself is refused in worker runs (see memory), so run the parts that run.

- start: reading check_examples output.
