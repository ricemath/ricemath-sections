Plan: Python wrapper layer python/pyrmathsections/_uncertain.py (plain call first; uncertain path only when an arg is not int/float and has nominal+std_dev), C _propagate through ctypes, lazily.
Then R: rm_r_propagate in r/src/ricemath.c and an S3 `uncertain` path in r/R/uncertain.R. Tests: python test with a small test class, R testthat. Docs: three READMEs + docs/python.md.
Scope functions: torsion_* (5) and shift, rotate (+ _f32 in Python).
