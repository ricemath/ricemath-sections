# Worker notes demand-ff9eedb5f6a44de0b3c575e3bfcbbe9b

Plan: the review says tools/gate.sh exits 1 with "check_examples: 3 failure(s)".
Run tools/check_examples.py to find the 3 failures, fix them (likely old name ricemath_sections
in docs or build artefacts committed under python/), then run the gate if allowed.
Also remove stray build output (egg-info, build/ copy) from the commit if present.

- start: reading the check_examples failures.
