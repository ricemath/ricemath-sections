Implement the I-shape row using the existing rectangle composition helper and exact stub API.
Read the repository plan, provenance, specs, and oracle formulas before implementation.
Write replay and geometry property tests first and verify they fail against the stub.
Keep the row file set unchanged apart from this required progress note; run focused tests and the gate.
Replay and property tests now fail with unresolved IShape import, proving the stub lacks the required API; implement validated dimensions and the specified three rectangles next.
Implemented both constructors, six accessors, documented examples and rectangle composition; all six focused tests pass, including both float fixture replays and geometry properties. Running the full gate next.
Completed: full gate exited 0 with GATE GREEN; fixture integrity, spec consistency, formatting, clippy, standard/no_std host tests and doctests all passed. Microcontroller target check was skipped because the target is not installed. No fixture tolerance failures or protected-file edits.
