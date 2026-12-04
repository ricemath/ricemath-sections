Implement MATLAB slice and buffer wrappers within the named files and preserve the existing gateway design.
Read the repository plan, provenance, C API contract, and existing generated code before changes.
Write or verify shape tests first, run focused MATLAB checks, then run the configured gate.
Keep generated wrappers consistent with the generator and record any unavailable validation tools.
The four requested wrappers already exist, but --list-skipped still reports composite; add its slice form within the named files to satisfy the empty-list criterion under the packet's narrow-scope extension allowance.
Added failing composite tests before implementation, then generated packed-part adapters and validated slice widths and shape conversions in the gateway; now rebuilding and checking Octave and lint.
Focused tests exposed the composite test's incorrect plastic-modulus expectation; corrected it to require NaNs while comparing all 22 elastic fields bit for bit. Generator consistency and MATLAB style/lint/metrics pass.
All 28 shape tests pass in 0.15 seconds; gcc, clang-tidy, cppcheck, and MISS_HIT checks pass. Full gate stopped at a read-only staticcheck cache; rerun with writable temporary cache environment variables.
- 2026-12-04T06:33:09Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-e1298cba580042c6b23ac62ffb71a3fb.md, matlab/generated/+ricemath/+sections/composite.m, matlab/generated/ricemath_sections_mex_table.h, matlab/src/mex_core.c, matlab/tests/test_shapes.m, tools/matlab/gen_mex.py.
Full gate rerun continues with writable caches; Rust tests passed so far. Scope review confirms changes stay in the named MATLAB/generator paths plus these required worker notes, below 400 nongenerated added lines.
Writable temporary caches resolved staticcheck; Go lint reports zero issues. Gate is running Go race tests and benchmarks before the remaining language checks; no further implementation changes needed.
Gate monitoring continues after successful Go race tests and benchmarks; waiting for cross-build and remaining binding checks to finish.
Completed: full tools/gate.sh exits 0 with last line GATE GREEN using writable temporary caches; Octave passes test_part1 8/8 and test_shapes 28/28. Generator --check passes and --list-skipped is empty; no publication or git writes performed.
