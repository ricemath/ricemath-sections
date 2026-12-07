# Worker notes demand-ff9eedb5f6a44de0b3c575e3bfcbbe9b

Plan: the review says tools/gate.sh exits 1 with "check_examples: 3 failure(s)".
Run tools/check_examples.py to find the 3 failures, fix them (likely old name ricemath_sections
in docs or build artefacts committed under python/), then run the gate if allowed.
Also remove stray build output (egg-info, build/ copy) from the commit if present.

- start: reading the check_examples failures.
- cause: docs/examples/Angle.md lines 151/168/187 imported ricemath_sections; changed to pyrmsections. check_examples: 0 failure(s).
- python/build/ and python/pyrmsections.egg-info/ (build output with a .so) were committed; untracked them, moved to target/.
- setup.py: build_base and egg_base now under target/python-build, so a gate run leaves python/ clean (verified: pip wheel writes there, git status clean).
- tools/gate.sh and pip wheel with cargo on PATH were refused as needing approval; not retried. Gate must be run by the launcher/review.
- end: committed.
