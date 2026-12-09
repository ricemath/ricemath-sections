# Worker notes: SECTIONS-PYPI-PUBLISH-ACTION-REAL-PIN

- Plan: wheels.yml already pins pypa/gh-action-pypi-publish to 7245906f (v1.14.3); check_action_pins.py and its gate call already exist.
- Found the gate failing at lint: tools/check_action_pins.py had lines over 100 columns (E501), and ruff-baseline has no pair for it.
- Fix: wrap the long lines in tools/check_action_pins.py; no baseline change.
- Next: run the check and self-test, actionlint, then tools/gate.sh.
- 2026-12-09T02:26:06Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-dd6606f3e3ed4c4ba43ba2c5a8fdd834.md, tools/check_action_pins.py.
- 2026-12-09T02:27:06Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-dd6606f3e3ed4c4ba43ba2c5a8fdd834.md, tools/check_action_pins.py.
- 2026-12-09T02:28:06Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-dd6606f3e3ed4c4ba43ba2c5a8fdd834.md, tools/check_action_pins.py.
