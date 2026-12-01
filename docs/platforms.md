# Platforms

## Release CI: how to run

The `release-ci` workflow runs only when a version tag matching `v*` is pushed,
or when started by hand. Start it from the Actions page or run
`gh workflow run release-ci.yml --ref <branch>`. It does not run for branch
pushes or pull requests. The local `tools/gate.sh` remains the check for every
change.

The workflow has these jobs:

- `gate` runs `tools/gate.sh` on `ubuntu-latest`, with stable Rust, clippy,
  rustfmt, the microcontroller and WebAssembly targets, and Node.js 22. It
  fetches locked dependencies first and checks that the gate ends with
  `GATE GREEN`. Optional tools retain the gate's own `SKIPPED` behavior.
- `native` runs release workspace tests on `macos-latest` (Apple arm64),
  `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm` (Linux aarch64).
  When `capi/tests/smoke.c` exists, it also builds the C library and compiles
  and runs the C smoke test with the platform compiler. These steps skip
  until that file is present.
- `emulated` runs the root crate's release tests, including fixture replay,
  on `ubuntu-latest` through cross-rs with QEMU user emulation in its Docker
  images, for `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu`.

Runner minutes for macOS, Windows, and arm runners count against the account
in a private repository. No job publishes a package or creates a release.

The result table of each run is added to this page by hand after the run.
This change records no measured platform results.
