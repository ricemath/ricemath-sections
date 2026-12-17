# demand-f48e5f80 notes
- Plan: fix gate failure (clippy wildcard_imports in ricemath-sections-capi), then run tools/gate.sh.
- Why: review finding is gate exit 101. Go findings were reported already clear by the previous run.
- Removed wildcard import (cause of gate 101) and test-only expects in capi/wasm; split long tests; baseline lowered. Next: clippy, tests, gate.
