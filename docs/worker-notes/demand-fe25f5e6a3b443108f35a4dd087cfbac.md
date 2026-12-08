# demand-fe25f5e6 notes
- Plan: run tools/gate.sh, fix remaining failures (clippy in tests/sverif.rs, ruff S311 pair for fresh_points.py).
- Why: review findings say gate exits 101 then 1.
- Gate: clippy now passes; only fault is ruff S311 (random module). Replaced with in-file SplitMix64; regenerating tsv.
