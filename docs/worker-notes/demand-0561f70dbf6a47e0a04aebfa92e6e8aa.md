# Worker notes: SECTIONS-GITHUB-GATE-RUNS-ONLY-FOR-SHARED-BRANCHES

- Plan: replace `on: [push, pull_request]` in .github/workflows/ci.yml with the owner text; add one CHANGELOG line.
- Found: no test or tool reads the old trigger line (grep found only ci.yml).
- CHANGELOG has no "Unreleased" heading; the bare bullets at the top are unreleased. Add the line there under a new heading.
- Next: edit ci.yml, CHANGELOG, then verify with grep and YAML parse.
- Done: edits made, YAML parses, committed e23ca6e. Gate not run (time limit); no test reads ci.yml.
