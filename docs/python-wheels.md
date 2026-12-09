# pyrmathsections wheels

## Platforms

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
It uses `maturin build --release --locked` on each build machine.

| Operating system | CPU | Build machine | Wheel tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `cp311-abi3`, Linux platform tag for x86_64 |
| Linux | aarch64 | `ubuntu-24.04-arm` | `cp311-abi3`, Linux platform tag for aarch64 |
| macOS | x86_64 | `macos-15-intel` | `cp311-abi3`, `macosx` tag for x86_64 |
| macOS | arm64 | `macos-15` | `cp311-abi3`, `macosx` tag for arm64 |
| Windows | x64 | `windows-2022` | `cp311-abi3-win_amd64` |

The `abi3` tag means that one wheel works with Python 3.11 and all later versions.
The workflow does not set a minimum glibc version or a minimum macOS version.
maturin sets the platform part of the tag on each build machine.

## Contents of a wheel

- The compiled pyo3 module `pyrmathsections._native_pyo3`. The package uses it by default.
- The ctypes layer `pyrmathsections/_ctypes.py`. The package uses it only when the pyo3 module is not available.
- The file `py.typed` and the type stubs `__init__.pyi` and `_native_pyo3.pyi`.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`.

The wheel does not need a C library, because the pyo3 module holds the Rust code.

## Runtime dependencies

The wheel has no runtime dependency (`dependencies = []` in `pyproject.toml`).

## Tests of each wheel

The workflow installs each wheel into a new virtual environment.
It checks that `import pyrmathsections` uses the pyo3 module.
Then it runs `python/tests/test_replay.py` against the results of the Rust core.

## Source distribution

The workflows of this repository do not build a source distribution.
To build from source, read the [install guide](python-install.md#build-from-source).

## How the wheels are made for a release

1. A tag `v<version>` starts the workflow `wheels.yml`. A manual start is also possible.
2. The workflow builds and tests the wheels.
3. The workflow keeps the wheels as workflow artifacts. It has no step that uploads to PyPI.
