# pyrmathsections

Cross section properties in Python: area, centroid, moments of inertia, principal axes, section
and plastic moduli and torsion constants of shapes, polygons and composite sections.

The package calls the `ricemath-sections` Rust library through its C interface (ctypes). Each
platform wheel holds the compiled C library, so no compiler is needed to install it.

```sh
pip install pyrmathsections
```

```python
import pyrmathsections as sections
```

Documentation: [docs/python.md](https://github.com/ricemath/ricemath-sections-rust/blob/dev-002/docs/python.md).
Licence: MIT OR Apache-2.0.
