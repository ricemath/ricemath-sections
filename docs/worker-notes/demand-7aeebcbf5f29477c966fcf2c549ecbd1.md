# Worker notes: SECTIONS-REFACTORY-23-BASELINE-HARNESS

- Goal: Remove the 2 `NOLINT(bugprone-suspicious-include)` exceptions in `excel-xll/tests/harness.c` (lines 70-71: `#include "replay.c"` and `#include "docs.c"`), update `tools/lint/baseline.txt`, and keep `tools/gate.sh` green with bit-identical behaviour.
- Constraints: Tests only (no product files), keep `tools/lint/check_lints.py` passing, keep `tools/gate.sh` green.
- Next: Inspect `tools/gate.sh`, `excel-xll/tests/replay.c`, and `excel-xll/tests/docs.c` to see how `harness.c` is compiled and linted, and determine whether `.h` headers or another clean C structure solves `bugprone-suspicious-include`.
- Inlined `replay.c` and `docs.c` into `excel-xll/tests/harness.c` and removed `excel-xll/tests/harness.c 2` from `tools/lint/baseline.txt`.
- `check_lints.py` passed (`1 baseline exceptions`). `clang-tidy` reported one `clang-analyzer-security.ArrayBound` in `docs_line` on `line[strcspn(line, "\r\n")] = '\0';`; added bounds check `if (end < capacity)` and re-running clang-tidy + cppcheck.
- `clang-tidy` and `cppcheck` both passed cleanly (`FOCUSED LINT OK`).
- Committing changes and running full `nice -n 10 tools/gate.sh`.
- 2026-12-18T15:12:46Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
- 2026-12-18T15:13:47Z launcher: no commit for 61 s; 303 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
- 2026-12-18T15:14:49Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
- 2026-12-18T15:15:50Z launcher: no commit for 60 s; 427 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
- 2026-12-18T15:16:51Z launcher: no commit for 60 s; 487 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
- 2026-12-18T15:17:51Z launcher: no commit for 60 s; 547 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
- 2026-12-18T15:18:52Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
- 2026-12-18T15:19:54Z launcher: no commit for 60 s; 670 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
- 2026-12-18T15:20:54Z launcher: no commit for 60 s; 730 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
- Full `tools/gate.sh` still running after 10 minutes; checking current step.
- 2026-12-18T15:22:57Z launcher: no commit for 61 s; 853 s elapsed. Files changed so far: docs/worker-notes/demand-7aeebcbf5f29477c966fcf2c549ecbd1.md, excel-xll/tests/harness.c, tools/lint/baseline.txt.
