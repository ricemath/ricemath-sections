Check the merged I-shape shear-centre and warping work against the packet.
Verify the independent oracle, typed fixtures, and property tests.
Mirror the spec in the allowed validation document; keep edits scoped.
Run focused Rust tests and the unchanged project gate.
Merged code already contains both methods, oracle generator and typed replay tests; validation document is stale.
Focused typed replay and property tests pass (2 tests, 30 oracle rows). Updated only the allowed validation page to mirror the spec. Oracle regeneration and Ruff verification started.
Ruff passes for the new generator. The unchanged gate passes fixture integrity, spec coverage, rustdoc sections and formatting; remaining gate checks are running.
Oracle regeneration completed successfully: all 30 rows satisfy independent O/S agreement at 60 digits, and generated data is unchanged.
Workspace tests and generated validation-report comparison pass. No implementation changes were needed after the supplied merge; no fixtures changed. The gate continues through no_std and language bindings.
No_std host tests, microcontroller build, aarch64 compilation and qemu tests pass. C smoke tests and examples pass. Binding checks continue without changes to gate or protected files.
Gate stopped at unrelated Go staticcheck: its default cache under the home directory is read-only. Re-running the unchanged gate with XDG_CACHE_HOME in target/; no repository configuration changes.
Unchanged gate retry with a writable cache passes Rust, fixture, spec and lint checks again. Waiting for downstream checks to complete.
