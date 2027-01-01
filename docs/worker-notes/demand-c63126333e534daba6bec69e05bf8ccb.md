Review the existing C number-form implementation and its generated coverage.
Preserve the current API and fixture values; repair only missing task requirements.
Run focused generation, C/Rust tests and lint checks; the factory runs the full gate.
- 2027-01-01T16:21:11Z launcher: no commit for 68 s; 101 s elapsed. Files changed so far: docs/worker-notes/demand-c63126333e534daba6bec69e05bf8ccb.md.
The shared index exists. Added the generator and a coverage test first; checking its expected initial failure before generating exports.
Generated fourteen scalar ratio/integer exports. Initial coverage failed as intended; fixed generation idempotence. Adding documentation and adapting strict header readers.
Focused tests caught tuple-to-f64 silently rounding integral ratios; added an explicit exact-integer representability check. Adjusted generated integer examples to a common scale.
