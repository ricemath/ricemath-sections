# pyrmathsections

This package calculates cross section properties of beams and shafts.
It is for Python users who do structural and mechanical engineering and science calculations.
It gives area, centroid, moments of inertia, principal axes, section and plastic moduli, and torsion constants.
The formulas are closed forms for standard shapes, plus exact sums for polygons and composite sections.
Results describe geometry only, with no material data and no design code checks.

## Install

```sh
pip install pyrmathsections
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-sections/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-sections/blob/main/docs/python-notes.md).

## Example

This example calculates a rectangle that is 100 wide and 200 high.
Use one length unit throughout. Areas are in L squared, moduli in L cubed, and moments in L to the fourth.

```python
import pyrmathsections as sections

beam = sections.rectangle(100.0, 200.0)
print(f"area: {beam.area:.1f}")
print(f"ixx: {beam.ixx:.1f}")
print(f"zx_top: {beam.zx_top:.1f}")
print(f"zpx: {beam.zpx:.1f}")
```

The program prints these lines:

```text
area: 20000.0
ixx: 66666666.7
zx_top: 666666.7
zpx: 1000000.0
```

## What you can calculate

Each function has an `_f32` form that rounds its inputs to f32.

- Basic shapes: `rectangle`, `circle`, `hollow_circle`, `hollow_rectangle`, `ellipse`, `hollow_ellipse`, `triangle`, `trapezoid`, `regular_polygon`.
- Circular parts: `circular_sector`, `circular_segment`, `semicircle`.
- Rolled shapes: `i_shape`, `i_shape_symmetric`, `channel`, `tee`, `angle`, `angle_equal`, `z_shape`.
- Polygons and composites: `polygon`, `polygon_plastic`, `composite` (with `Part` and `ShapeKind`).
- Torsion constants: `torsion_circle`, `torsion_hollow_circle`, `torsion_ellipse`, `torsion_equilateral_triangle`, `torsion_rectangle`, `torsion_thin_wall_closed`, `torsion_thin_wall_open_approx`.
- Axis transforms: `shift`, `rotate`, `principal`.

A `Section` result has area, centroid, moments, radii, fibre distances and moduli.
`Section.zpx` and `Section.zpy` are `None` where no closed form exists, for example for polygons.
Angles are in radians.

## Errors and number types

A failed call raises a subclass of `SectionsError`.

- `InvalidInputError` (also a `ValueError`): an input breaks a geometry constraint.
- `TooFewVerticesError` (also a `ValueError`): a polygon has fewer than three vertices.
- `ZeroAreaError` (also a `ValueError`): a polygon has zero area, or a composite has nonpositive weighted area.
- `OutOfRangeError` (also an `ArithmeticError`): a result is outside the floating point range.
- `LibraryNotFoundError` (an `OSError`): the native library did not load.

An error has the fields `status`, `status_name`, `name`, `reason` and `count`.
Arguments and results are Python `float`.
The `_f32` form rounds its inputs to f32 and returns exact Python floats.
A polygon is a sequence of `(x, y)` pairs.

## Accuracy

The validation report covers 29 reference sets, each at f64 and at f32.
Route O is the closed form at 60 digits (mpmath).
Route S is a second calculation without the closed form.
Route P checks properties such as the parallel axis rule.
The largest `max_ratio` is 0.1788 for f64 and 0.2115 for f32, and 1 is the limit.
Read the [validation report](https://github.com/ricemath/ricemath-sections/blob/main/docs/validation-report.json) for the numbers.

## Rust core

The package calls the Rust crate `ricemath-sections` (https://crates.io/crates/ricemath-sections).
The [Python guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/python.md) describes the package in full.

## Licence

MIT OR Apache-2.0
