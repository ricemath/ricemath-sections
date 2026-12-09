# Worker notes: SECTIONS-PYPI-PUBLISH-ACTION-REAL-PIN

- Plan: wheels.yml already pins pypa/gh-action-pypi-publish to 7245906f (v1.14.3); check_action_pins.py and its gate call already exist.
- Found the gate failing at lint: tools/check_action_pins.py had lines over 100 columns (E501), and ruff-baseline has no pair for it.
- Fix: wrap the long lines in tools/check_action_pins.py; no baseline change.
- Next: run the check and self-test, actionlint, then tools/gate.sh.
