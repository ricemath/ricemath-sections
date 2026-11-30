Implement the authorized root exports and deterministic validation report without changing fixtures or dependencies.
Read the repository plan and existing replay helpers before editing.
Verify the new doctest fails before exports, then run focused checks and the full gate.
Exercise report drift detection once and restore the generated report; record evidence here for the launcher commit.
The new root doctest failed with E0432/E0423 before exports; replay helpers expose all required metrics and can be included directly. Added exports and report generation with the existing replay closures.
