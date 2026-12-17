# SECTIONS-X41-TAPERED-FLANGES-AND-REMAININ-C

Intent: export the already-built public functions from docs/expansion/x41 (IShape::symmetric_filleted and HollowRectangle::rounded) through the C ABI and wasm/JS/TS, matching existing layout and Rust results. Gate currently fails because docs/c-api.md plain words for those two differ from docs/pages/functions.md.

Plan: compare the two page texts, align them to the page-check rule, confirm C and wasm exports exist and agree with Rust, then run tools/gate.sh until the last line is GATE GREEN.

Tapered flanges and channel/tee/angle fillets stay later work; do not add them.
- 2026-12-17T15:24:45Z launcher: no commit for 61 s; 93 s elapsed. Files changed so far: docs/worker-notes/demand-5b901038dbea4b13b32fcb0ade743e86.md, fortran/example/rectangle.f90, fortran/fpm.toml, fortran/src/ricemath_sections.f90, fortran/test/replay.f90.
- 2026-12-17T15:25:47Z launcher: no commit for 60 s; 155 s elapsed. Files changed so far: docs/worker-notes/demand-5b901038dbea4b13b32fcb0ade743e86.md, fortran/example/rectangle.f90, fortran/fpm.toml, fortran/src/ricemath_sections.f90, fortran/test/replay.f90.
- 2026-12-17T15:26:50Z launcher: no commit for 60 s; 218 s elapsed. Files changed so far: docs/worker-notes/demand-5b901038dbea4b13b32fcb0ade743e86.md, fortran/example/rectangle.f90, fortran/fpm.toml, fortran/src/ricemath_sections.f90, fortran/test/replay.f90.
