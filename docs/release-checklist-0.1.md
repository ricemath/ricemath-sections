# Release checklist 0.1.0 (owner steps)

Nothing is published, tagged or pushed by the factory. The owner does these steps for the first publish, in
this order, from the root of the repository.

1. Decide the names of the section moduli (`PLAN.md`, "Adjustments to the plan row STRUCT-1"): the elastic
   moduli are `zx_*` and `zy_*`, the plastic moduli `zpx` and `zpy`. A change of names must be made before
   the first publish.
2. Remove `publish = false` (and its comment) from `Cargo.toml`. Commit the change.
3. Run `tools/gate.sh`. The last line must be `GATE GREEN`.
4. Run `cargo package --offline --locked --list`. Compare the output with the list below.
5. Run `cargo publish --dry-run`.
6. Run `cargo publish`.
7. Tag the published commit `v0.1.0`.

## Package file list

**This list is NOT the output of cargo.** The command
`cargo package --offline --locked --list --allow-dirty` was not run: the session that wrote this file was
not permitted to run it. The list is worked out from the tracked files of the repository and the default
rules of Cargo (`Cargo.toml` has no `include` and no `exclude`). Replace it with the real output of the
command before you rely on it.

By this expected list, `tests/fixtures/` and `tools/` **are** in the package.

Files that Cargo makes itself: `.cargo_vcs_info.json`, `Cargo.toml.orig`.

Files of the repository:

```text
.gitignore
AGENTS.md
CHANGELOG.md
CITATION.cff
CLAUDE.md
Cargo.lock
Cargo.toml
LICENSE-APACHE
LICENSE-MIT
NOTICE
PLAN.md
PROVENANCE.md
README.md
deny.toml
docs/release-checklist-0.1.md
docs/validation-report.json
examples/validation_report.rs
rust-toolchain.toml
spec/angle.yaml
spec/channel.yaml
spec/circle.yaml
spec/circular_sector.yaml
spec/circular_segment.yaml
spec/composite.yaml
spec/ellipse.yaml
spec/hollow_circle.yaml
spec/hollow_ellipse.yaml
spec/hollow_rectangle.yaml
spec/i_shape.yaml
spec/polygon.yaml
spec/polygon_plastic.yaml
spec/principal.yaml
spec/rectangle.yaml
spec/regular_polygon.yaml
spec/rotate.yaml
spec/semicircle.yaml
spec/shift.yaml
spec/tee.yaml
spec/torsion_circle.yaml
spec/torsion_ellipse.yaml
spec/torsion_equilateral_triangle.yaml
spec/torsion_hollow_circle.yaml
spec/torsion_rectangle.yaml
spec/torsion_thin_wall_closed.yaml
spec/torsion_thin_wall_open_approx.yaml
spec/trapezoid.yaml
spec/triangle.yaml
spec/z_shape.yaml
src/angle_z.rs
src/basic.rs
src/channel_tee.rs
src/circular.rs
src/composite.rs
src/float.rs
src/hollow_box_ellipse.rs
src/i_shape.rs
src/input.rs
src/lib.rs
src/plastic.rs
src/polygon.rs
src/rects.rs
src/section.rs
src/segment.rs
src/straight.rs
src/torsion.rs
src/transform.rs
tests/angle_z.rs
tests/basic.rs
tests/channel_tee.rs
tests/circular.rs
tests/common/mod.rs
tests/composite.rs
tests/fixtures.rs
tests/fixtures/MANIFEST
tests/fixtures/plastic.tsv
tests/fixtures/plastic_f32.tsv
tests/fixtures/sections.tsv
tests/fixtures/sections_f32.tsv
tests/fixtures/torsion.tsv
tests/fixtures/torsion_f32.tsv
tests/hollow_box_ellipse.rs
tests/i_shape.rs
tests/plastic.rs
tests/polygon.rs
tests/replay_guard.rs
tests/segment.rs
tests/straight.rs
tests/torsion.rs
tools/check_fixtures.py
tools/check_specs.py
tools/gate.sh
tools/oracle/README.md
tools/oracle/formulas.py
tools/oracle/gen_fixtures.py
```

Any file under `docs/worker-notes/` that is in the tree when you run the command is also packaged. Check
that the real output holds no file that you do not want to publish.
