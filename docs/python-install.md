# Install pyrmathsections

## Install the wheel

Install the package from PyPI with pip:

```sh
pip install pyrmathsections
```

- The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
- Each wheel has the tag `cp311-abi3`. One wheel works with Python 3.11 and all later versions.
- The package has no runtime dependency.
- The [wheel notes](python-wheels.md) list the platforms that have a wheel.

## Use a virtual environment

On Linux and macOS, use these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathsections
```

On Windows, use these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathsections
```

## Check the installation

This program imports the package and calculates a rectangle that is 100 wide and 200 high.

```python
import pyrmathsections as sections

beam = sections.rectangle(100.0, 200.0)
print(f"area: {beam.area:.1f}")
```

The program prints `area: 20000.0`.

## Build from source

Do this step only when no wheel matches your platform.

1. Install Rust from the stable channel. The file `rust-toolchain.toml` sets this channel.
2. Install maturin: `python -m pip install "maturin>=1.16,<2"`.
3. Get the source of the repository.
4. Build the wheel in the `python` folder of the repository:

```sh
cd python
maturin build --release --locked -o ../target/wheels
```

5. Install the wheel from `target/wheels`:

```sh
python -m pip install --no-deps --no-index target/wheels/pyrmathsections-*.whl
```

This wheel holds the compiled pyo3 module. It does not need a C library.

## Use a self-built C library

The package also has a ctypes layer over the C library of this repository.
The package uses this layer only when the compiled pyo3 module is not available.
An example is a checkout with `PYTHONPATH=python`.

1. Build the C library in the repository root: `cargo build --release -p ricemath-sections-capi`.
2. Set `PYTHONPATH=python`, so that Python finds the package.
3. Optional: set `RICEMATH_SECTIONS_LIB` to the full path of the library file.

Without `RICEMATH_SECTIONS_LIB`, the ctypes layer loads the library from `target/release/` of the checkout.
The file name is `libricemath_sections_capi.so` on Linux and `libricemath_sections_capi.dylib` on macOS.
On Windows, the file name is `ricemath_sections_capi.dll`.

When the library does not load, the import raises `LibraryNotFoundError`, a subclass of `OSError`.
The message starts with `Cannot load RICEMATH_SECTIONS_LIB=` and gives each path that the package tried.

## Uninstall

Remove the package with pip:

```sh
python -m pip uninstall pyrmathsections
```
