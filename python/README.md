# pyrmathsections

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sections/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sections/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sections/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sections/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

`pyrmathsections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

It is for Python users who do structural and mechanical engineering and science calculations.

## Install

```sh
pip install pyrmathsections
```

- Python 3.11 or later is required.
- A wheel is a prebuilt package. Wheels are available for these platforms: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (Python 3.11 or later) | wheel | on PyPI |
| Other systems that have Rust (for example FreeBSD, riscv64 or ppc64le) | source package | source install required |
| Free-threaded Python 3.14t | wheel for 3.14t | built by the release workflow; source install required |

Read the [install guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-sections/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-sections/blob/main/docs/python-notes.md).

[Try it in a notebook](https://colab.research.google.com/github/ricemath/ricemath-sections/blob/main/notebooks/first_steps.ipynb).

Import with `import pyrmathsections as sections`.

## Number types

Keep the same function name. Python `float` arguments use the existing double precision
calculation. Python `int` and `fractions.Fraction` arguments select the rounded ratio form
where the shared number-form list provides one. A float beside an integer or fraction uses
the double precision calculation. Every integer must fit in a double exactly; for example,
`2**53 + 1` raises `ValueError`. Fractions are rounded once before the calculation.
An integral fraction has the same integer check. A zero denominator raises
`ZeroDivisionError` when the Fraction is constructed. `bool` is refused with `TypeError`.

```python
from fractions import Fraction
import pyrmathsections as sections

print(round(sections.torsion_circle(2.0), 6))
print(round(sections.torsion_circle(2), 6))
print(round(sections.torsion_circle(Fraction(2, 1)), 6))
```

```text
1.570796
1.570796
1.570796
```

When all real arguments are `numpy.float32`, the same name uses the existing single
precision calculation. The package does not import NumPy; NumPy is optional and must
already be loaded by the caller. For example, after `import numpy as np`,
`round(sections.torsion_circle(np.float32(2)), 6)` prints `1.570796`.
The existing explicit names ending in `_f32` remain available. A value above the finite
single precision range is an error in an explicit single precision call.
Mixed single and double arguments use double precision. Results retain the existing
Python result types. Every ratio result in the current shared list is rounded, so no
current function returns an exact Fraction result.

The following index entries have restrictions. Real fields in a `Moments` record count
as arguments for `shift`, `rotate`, and single precision selection. Python converts caller
records and sequences; the geometry library allocates no conversion buffer.

| Functions | Unavailable forms and reason |
| --- | --- |
| `polygon_batch`, `rectangle_batch` | No present Python batch binding; their Rust APIs require caller output buffers. |
| `torsion_constant_fem`, `shear_centre_trefftz`, `warping_constant_fem`, `shear_areas_pilkey`, `shear_areas_cowper` | No ratio or integer form in the shared index: mesh and work arrays. Existing float forms remain. |
| `polygon`, `polygon_plastic`, `torsion_thin_wall_open_approx` | No ratio or integer form in the shared index: vertex or segment slices. Existing float forms remain. |
| `torsion_thin_wall_closed` | No ratio form in the C binding: segment pairs require caller conversion buffers. Existing float forms and checked integer conversion remain. |
| `principal` | No ratio or integer form in the shared index: its argument is a Moments record. Existing float forms remain. |
| Shape constructors and `composite` | No constructor row in the shared index. Existing float forms and checked integer conversion remain; Fraction inputs have no ratio form. |

## Quick start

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

```text
area: 20000.0
ixx: 66666666.7
zx_top: 666666.7
zpx: 1000000.0
```

A negative width gives an error. This program catches it and shows the details:

```python
import pyrmathsections as sections

try:
    sections.rectangle(-100.0, 200.0)
except sections.InvalidInputError as error:
    print(f"status: {error.status} ({error.status_name})")
    print(f"name: {error.name}")
    print(f"reason: {error.reason}")
    print(f"count: {error.count}")
```

```text
status: 1 (invalid_input)
name: width
reason: must be finite and greater than 0
count: 0
```

## Functions

Each function has an `_f32` form with the same arguments and result type.
Use `from collections.abc import Sequence` for the sequence type hints below.
A sequence is a list or tuple of values. A `float` is a Python floating point number.
An `int` is a whole number. `None` means that a value is not available.

- Basic shapes: [rectangle](#rectangle), [circle](#circle), [hollow_circle](#hollow_circle), [hollow_rectangle](#hollow_rectangle), [hollow_rectangle_rounded](#hollow_rectangle_rounded), [ellipse](#ellipse), [hollow_ellipse](#hollow_ellipse), [triangle](#triangle), [trapezoid](#trapezoid), [regular_polygon](#regular_polygon).
- Circular parts: [circular_sector](#circular_sector), [circular_segment](#circular_segment), [semicircle](#semicircle).
- Beam shapes: [i_shape](#i_shape), [i_shape_symmetric](#i_shape_symmetric), [i_shape_symmetric_filleted](#i_shape_symmetric_filleted), [channel](#channel), [tee](#tee), [z_shape](#z_shape), [angle](#angle), [angle_equal](#angle_equal).
- Polygons and composites: [polygon](#polygon), [polygon_plastic](#polygon_plastic), [composite](#composite).
- Torsion constants: [torsion_circle](#torsion_circle), [torsion_hollow_circle](#torsion_hollow_circle), [torsion_ellipse](#torsion_ellipse), [torsion_equilateral_triangle](#torsion_equilateral_triangle), [torsion_rectangle](#torsion_rectangle), [torsion_thin_wall_closed](#torsion_thin_wall_closed), [torsion_thin_wall_open_approx](#torsion_thin_wall_open_approx).
- Finite elements: [torsion_constant_fem](#torsion_constant_fem), [warping_constant_fem](#warping_constant_fem), [shear_centre_trefftz](#shear_centre_trefftz), [shear_areas_pilkey](#shear_areas_pilkey), [shear_areas_cowper](#shear_areas_cowper).
- Axis transforms: [shift](#shift), [rotate](#rotate), [principal](#principal).

All lengths use the same unit, called L below. L² is area; L³ is a section modulus.
L⁴ is a second moment or a torsion constant. Angles use radians.
A radian is a unit of angle: pi radians is 180 degrees.
Standard shapes have sharp corners. Their origin is the lower-left corner of the bounding box.
The bounding box is the smallest rectangle around the shape, along the input axes.
A flange is a wide plate of a beam. The web joins the flanges.

A finite number is neither NaN (not a number) nor infinity.
A closed form is a formula that does not need repeated numerical steps.

Words used in the results:

- **Cross section:** the flat face that you see when you cut an object straight across.
- **Centroid:** the balance point of a cross section. It is the middle of the area.
- **Second moment of area:** a number that tells how well a shape resists bending. A tall shape has a larger number than a flat shape of the same area. People also call it the moment of inertia.
- **Product of inertia:** a number that tells how lopsided a shape is. It is 0 for a shape that is symmetric about the axes.
- **Principal axes:** the two perpendicular directions in which the second moment is largest and smallest.
- **Radius of gyration:** a length that tells how far the area is spread from an axis.
- **Section modulus (elastic):** the second moment divided by the distance to the outer edge. It tells how much bending the shape can take before the outer edge reaches a given stress.
- **Plastic section modulus:** a section modulus for a beam that has yielded all the way through.
- **Plastic neutral axis:** the line that splits the area into two equal halves.
- **Torsion constant:** a number that tells how well a shape resists twisting. It is not the polar moment.
- **Shear centre:** the point where a sideways load causes no twist.
- **Warping constant:** a number that tells how much a thin open shape bends out of its plane when it twists.
- **Thin-wall:** a shape whose wall is much thinner than the other sizes. Thin-wall formulas are only close for such shapes.
- **Flange and web:** in an I, channel or T shape, the flanges are the wide plates. The web is the plate that joins them.
- **Fillet:** a rounded inside corner.
- **Radian:** a unit of angle. 180 degrees is about 3.14159 radians.
- **Composite section:** a shape made of several parts, for example a steel beam with a concrete slab.
- **f32 and f64:** two number types of the computer. `f64` is more exact. `f32` is smaller.
- **Unit:** the library has no units. Use one length unit for all inputs. Then the area is in unit^2, the moduli are in unit^3 and the second moments are in unit^4. Angles are in radians.

### `rectangle`

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

**Call:**

```text
rectangle(width: float, height: float) -> Section
rectangle_f32(width: float, height: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | L | the size along x. | Finite and greater than 0. |
| `height` | `float` | L | the size along y. | Finite and greater than 0. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.

A `Section` is an immutable object: its fields cannot change.
Each field is a `float`, except `zpx` and `zpy`, which are `float \| None`.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `area` | `float` | L² | Cross section area. |
| `cx`, `cy` | `float` | L | Centroid coordinates in the input frame. |
| `ixx` | `float` | L⁴ | Integral of (y - cy)² over the area. |
| `iyy` | `float` | L⁴ | Integral of (x - cx)² over the area. |
| `ixy` | `float` | L⁴ | Integral of (x - cx)(y - cy) over the area. |
| `polar` | `float` | L⁴ | Sum of `ixx` and `iyy`. |
| `i1`, `i2` | `float` | L⁴ | Largest and smallest principal second moments. |
| `theta` | `float` | radian | Angle from x to the axis of `i1`, in (-pi/2, pi/2]. |
| `rx`, `ry` | `float` | L | Radii of gyration: square roots of `ixx/area` and `iyy/area`. |
| `r1`, `r2` | `float` | L | Radii of gyration along the principal axes. |
| `c_left`, `c_right` | `float` | L | Distances from the centroid to the left and right edges. |
| `c_bottom`, `c_top` | `float` | L | Distances from the centroid to the bottom and top edges. |
| `zx_bottom`, `zx_top` | `float` | L³ | Elastic moduli: `ixx` divided by each y edge distance. |
| `zy_left`, `zy_right` | `float` | L³ | Elastic moduli: `iyy` divided by each x edge distance. |
| `zpx`, `zpy` | `float \| None` | L³ | Plastic moduli about x and y; `None` where no closed form is available. |

The rectangle has both plastic moduli. A triangle has only `zpx`.
A sector, segment or semicircle has only `zpy`.
A regular polygon, a polygon or a composite has neither.
Use `polygon_plastic` for a polygon.
The other standard shapes have both.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.rectangle(100.0, 200.0)
print(f"area: {result.area:.3f}")
```

```text
area: 20000.000
```

**Method:** It uses the exact rectangle formulas, including width times height cubed divided by 12 for `ixx`.

### `circle`

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

**Call:**

```text
circle(diameter: float) -> Section
circle_f32(diameter: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `float` | L | the width of the circle. | Finite and greater than 0. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.circle(50.0)
print(f"area: {result.area:.3f}")
```

```text
area: 1963.495
```

**Method:** It uses the exact circle formulas: area is pi times diameter squared divided by 4.

### `hollow_circle`

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

**Call:**

```text
hollow_circle(diameter: float, thickness: float) -> Section
hollow_circle_f32(diameter: float, thickness: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `float` | L | the outer width. | Finite and greater than 0. |
| `thickness` | `float` | L | the wall. | Finite and greater than 0. Less than diameter / 2. |

`thickness` must be less than half of `diameter`.

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.hollow_circle(100.0, 5.0)
print(f"area: {result.area:.3f}")
```

```text
area: 1492.257
```

**Method:** It uses factored differences of the circle formulas to keep thin-wall results accurate.

### `hollow_rectangle`

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

**Call:**

```text
hollow_rectangle(width: float, height: float, thickness: float) -> Section
hollow_rectangle_f32(width: float, height: float, thickness: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | L | the outer size along x. | Finite and greater than 0. |
| `height` | `float` | L | the outer size along y. | Finite and greater than 0. |
| `thickness` | `float` | L | the wall. | Finite and greater than 0. Less than width / 2 and height / 2. |

`thickness` must be less than half of `width` and less than half of `height`.

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.hollow_rectangle(100.0, 200.0, 5.0)
print(f"area: {result.area:.3f}")
```

```text
area: 2900.000
```

**Method:** It sums four non-overlapping rectangles about the centroid.

### `hollow_rectangle_rounded`

**In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

**Call:**

```text
hollow_rectangle_rounded(width: float, height: float, thickness: float, outer_radius: float) -> Section
hollow_rectangle_rounded_f32(width: float, height: float, thickness: float, outer_radius: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | L | outer size along x. | Finite and greater than 0. |
| `height` | `float` | L | outer size along y. | Finite and greater than 0. |
| `thickness` | `float` | L | wall thickness. | Finite and greater than 0; less than half of width and height. |
| `outer_radius` | `float` | L | radius of the outer corners. | Finite, greater than thickness, and less than half of width and height. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.hollow_rectangle_rounded(100.0, 200.0, 5.0, 10.0)
print(f"area: {result.area:.3f}")
```

```text
area: 2835.619
```

**Method:** It combines the rounded outer rectangle with an offset inner rectangle.

### `ellipse`

**In plain words:** Makes a solid oval. Use it for an oval bar.

**Call:**

```text
ellipse(width: float, height: float) -> Section
ellipse_f32(width: float, height: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | L | the full size along x. | Finite and greater than 0. |
| `height` | `float` | L | the full size along y. | Finite and greater than 0. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.ellipse(100.0, 60.0)
print(f"area: {result.area:.3f}")
```

```text
area: 4712.389
```

**Method:** It uses the exact ellipse area and second-moment formulas.

### `hollow_ellipse`

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

**Call:**

```text
hollow_ellipse(width: float, height: float, inner_width: float, inner_height: float) -> Section
hollow_ellipse_f32(width: float, height: float, inner_width: float, inner_height: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | L | the outer size along x. | Finite and greater than 0. |
| `height` | `float` | L | the outer size along y. | Finite and greater than 0. |
| `inner_width` | `float` | L | the inner size along x; less than `width`. | Finite and greater than 0. Less than width. |
| `inner_height` | `float` | L | the inner size along y; less than `height`. | Finite and greater than 0. Less than height. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.hollow_ellipse(100.0, 60.0, 90.0, 50.0)
print(f"area: {result.area:.3f}")
```

```text
area: 1178.097
```

**Method:** It uses factored differences of the outer and inner ellipse formulas.

### `triangle`

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

**Call:**

```text
triangle(base: float, height: float, apex_offset: float) -> Section
triangle_f32(base: float, height: float, apex_offset: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `base` | `float` | L | the bottom edge. | Finite and greater than 0. |
| `height` | `float` | L | the height. | Finite and greater than 0. |
| `apex_offset` | `float` | L | Position of the apex along x, measured from the left base point. | Any finite number. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.triangle(100.0, 80.0, 30.0)
print(f"area: {result.area:.3f}")
```

```text
area: 4000.000
```

**Method:** It uses the exact triangle area and centroidal moment formulas.

### `trapezoid`

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

**Call:**

```text
trapezoid(bottom_width: float, top_width: float, height: float) -> Section
trapezoid_f32(bottom_width: float, top_width: float, height: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bottom_width` | `float` | L | the bottom edge. | Finite and greater than 0. |
| `top_width` | `float` | L | the top edge. | Finite and greater than 0. |
| `height` | `float` | L | the height. | Finite and greater than 0. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.trapezoid(120.0, 80.0, 60.0)
print(f"area: {result.area:.3f}")
```

```text
area: 6000.000
```

**Method:** It uses the exact area and moment formulas for an isosceles trapezoid, whose sloped sides are equal.

### `regular_polygon`

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

**Call:**

```text
regular_polygon(sides: int, circumradius: float) -> Section
regular_polygon_f32(sides: int, circumradius: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sides` | `int` | 1 | Number of equal sides. | Integer from 3 through 4294967295. |
| `circumradius` | `float` | L | the distance from the middle to a corner. | Finite and greater than 0. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.
A side count outside the integer range can raise `OverflowError` (`ArithmeticError`); use the range above.

**Example:**

```python
import pyrmathsections as sections

result = sections.regular_polygon(6, 50.0)
print(f"area: {result.area:.3f}")
```

```text
area: 6495.191
```

**Method:** It uses polygon sums for small side counts and closed forms for large counts.

### `circular_sector`

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

**Call:**

```text
circular_sector(radius: float, half_angle: float) -> Section
circular_sector_f32(radius: float, half_angle: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `float` | L | the radius. | Finite and greater than 0. |
| `half_angle` | `float` | radian | half of the opening angle, in radians; greater than 0 and not more than pi. | Finite; 0 < half_angle <= pi. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.circular_sector(50.0, 0.8)
print(f"area: {result.area:.3f}")
```

```text
area: 2000.000
```

**Method:** It uses the exact sector area and moment formulas.

### `circular_segment`

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

**Call:**

```text
circular_segment(radius: float, half_angle: float) -> Section
circular_segment_f32(radius: float, half_angle: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `float` | L | the radius. | Finite and greater than 0. |
| `half_angle` | `float` | radian | half of the angle that the cut spans, in radians; greater than 0 and not more than pi. | Finite; 0 < half_angle <= pi. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.circular_segment(50.0, 0.8)
print(f"area: {result.area:.3f}")
```

```text
area: 750.533
```

**Method:** It integrates strips with Gauss-Legendre quadrature, a weighted sum of strip values.

### `semicircle`

**In plain words:** Makes a half disc. Use it for half of a round bar.

**Call:**

```text
semicircle(diameter: float) -> Section
semicircle_f32(diameter: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `float` | L | the width of the full circle. | Finite and greater than 0. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.semicircle(100.0)
print(f"area: {result.area:.3f}")
```

```text
area: 3926.991
```

**Method:** It uses the exact half-disc area and moment formulas.

### `i_shape`

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

**Call:**

```text
i_shape(depth: float, top_width: float, top_thickness: float, bottom_width: float, bottom_thickness: float, web_thickness: float) -> Section
i_shape_f32(depth: float, top_width: float, top_thickness: float, bottom_width: float, bottom_thickness: float, web_thickness: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | the total height. | Finite and greater than 0. |
| `top_width` | `float` | L | the top flange width. | Finite and greater than 0. |
| `top_thickness` | `float` | L | the top flange thickness. | Finite and greater than 0. Together with bottom_thickness, less than depth. |
| `bottom_width` | `float` | L | the bottom flange width. | Finite and greater than 0. |
| `bottom_thickness` | `float` | L | the bottom flange thickness. | Finite and greater than 0. Together with top_thickness, less than depth. |
| `web_thickness` | `float` | L | the web thickness. | Finite and greater than 0. Less than both flange widths. |

The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width.

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.i_shape(300.0, 150.0, 12.0, 180.0, 15.0, 8.0)
print(f"area: {result.area:.3f}")
```

```text
area: 6684.000
```

**Method:** It sums non-overlapping rectangles with the parallel-axis rule.

### `i_shape_symmetric`

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

**Call:**

```text
i_shape_symmetric(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section
i_shape_symmetric_f32(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | the total height, with both flanges. | Finite and greater than 0. |
| `flange_width` | `float` | L | the width of the flange, with the web. | Finite and greater than 0. |
| `flange_thickness` | `float` | L | the thickness of a flange; less than half of `depth`. | Finite and greater than 0. Less than depth / 2. |
| `web_thickness` | `float` | L | the thickness of the web; less than `flange_width`. | Finite and greater than 0. Less than flange_width. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.i_shape_symmetric(300.0, 150.0, 12.0, 8.0)
print(f"area: {result.area:.3f}")
```

```text
area: 5808.000
```

**Method:** It sums non-overlapping rectangles with the parallel-axis rule.

### `i_shape_symmetric_filleted`

**In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

**Call:**

```text
i_shape_symmetric_filleted(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, root_radius: float) -> Section
i_shape_symmetric_filleted_f32(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, root_radius: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | total height. | Finite and greater than 0. |
| `flange_width` | `float` | L | width of each flange. | Finite and greater than 0. |
| `flange_thickness` | `float` | L | thickness of each flange. | Finite and greater than 0; less than half depth. |
| `web_thickness` | `float` | L | web thickness. | Finite and greater than 0; less than flange width. |
| `root_radius` | `float` | L | radius of the four inside corners. | Finite and greater than 0; `2 * root_radius` is less than `depth - 2 * flange_thickness` and `flange_width - web_thickness`. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.i_shape_symmetric_filleted(300.0, 150.0, 12.0, 8.0, 10.0)
print(f"area: {result.area:.3f}")
```

```text
area: 5893.841
```

**Method:** It checks the inputs. Each fillet adds a square of side `root_radius` and removes a quarter disc.

### `channel`

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

**Call:**

```text
channel(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section
channel_f32(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | the total height, with both flanges. | Finite and greater than 0. |
| `flange_width` | `float` | L | the width of the flange, with the web. | Finite and greater than 0. |
| `flange_thickness` | `float` | L | the thickness of a flange; less than half of `depth`. | Finite and greater than 0. Less than depth / 2. |
| `web_thickness` | `float` | L | the thickness of the web; less than `flange_width`. | Finite and greater than 0. Less than flange_width. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.channel(200.0, 75.0, 10.0, 6.0)
print(f"area: {result.area:.3f}")
```

```text
area: 2580.000
```

**Method:** It sums non-overlapping rectangles with the parallel-axis rule.

### `tee`

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

**Call:**

```text
tee(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section
tee_f32(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | the total height, including the top flange. | Finite and greater than 0. |
| `flange_width` | `float` | L | the width of the flange, with the web. | Finite and greater than 0. |
| `flange_thickness` | `float` | L | the thickness of a flange; less than `depth`. | Finite and greater than 0. Less than depth. |
| `web_thickness` | `float` | L | the thickness of the web; less than `flange_width`. | Finite and greater than 0. Less than flange_width. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.tee(150.0, 100.0, 10.0, 6.0)
print(f"area: {result.area:.3f}")
```

```text
area: 1840.000
```

**Method:** It sums non-overlapping rectangles with the parallel-axis rule.

### `z_shape`

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

**Call:**

```text
z_shape(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section
z_shape_f32(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | the total height, with both flanges. | Finite and greater than 0. |
| `flange_width` | `float` | L | the width of the flange, with the web. | Finite and greater than 0. |
| `flange_thickness` | `float` | L | the thickness of a flange; less than half of `depth`. | Finite and greater than 0. Less than depth / 2. |
| `web_thickness` | `float` | L | the thickness of the web; less than `flange_width`. | Finite and greater than 0. Less than flange_width. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.z_shape(200.0, 75.0, 10.0, 6.0)
print(f"area: {result.area:.3f}")
```

```text
area: 2580.000
```

**Method:** It sums non-overlapping rectangles with the parallel-axis rule.

### `angle`

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

**Call:**

```text
angle(leg_x: float, leg_y: float, thickness: float) -> Section
angle_f32(leg_x: float, leg_y: float, thickness: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leg_x` | `float` | L | the length of the leg along x, with the corner. | Finite and greater than 0. |
| `leg_y` | `float` | L | the length of the leg along y, with the corner. | Finite and greater than 0. |
| `thickness` | `float` | L | the thickness of both legs; less than both legs. | Finite and greater than 0. Less than leg_x and leg_y. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.angle(100.0, 75.0, 8.0)
print(f"area: {result.area:.3f}")
```

```text
area: 1336.000
```

**Method:** It sums non-overlapping rectangles with the parallel-axis rule.

### `angle_equal`

**In plain words:** Makes an L-shaped angle with two equal legs.

**Call:**

```text
angle_equal(leg: float, thickness: float) -> Section
angle_equal_f32(leg: float, thickness: float) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leg` | `float` | L | the length of each leg, with the corner. | Finite and greater than 0. |
| `thickness` | `float` | L | the thickness; less than `leg`. | Finite and greater than 0. Less than leg. |

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.angle_equal(75.0, 8.0)
print(f"area: {result.area:.3f}")
```

```text
area: 1136.000
```

**Method:** It sums non-overlapping rectangles with the parallel-axis rule.

### `polygon`

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

**Call:**

```text
polygon(vertices: Sequence[tuple[float, float]]) -> Section
polygon_f32(vertices: Sequence[tuple[float, float]]) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `Sequence[tuple[float, float]]` | L per coordinate | Corner points in boundary order. | At least 3 finite pairs; nonzero area. |

Either boundary direction is allowed. The closing edge is automatic.

Edges must not cross. The function does not check for crossings.

The result keeps the coordinate frame of your points.

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`TooFewVerticesError` (`ValueError`): fewer than 3 points; add points.
`ZeroAreaError` (`ValueError`): zero area; give a boundary that encloses area.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.polygon([(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)])
print(f"area: {result.area:.3f}")
```

```text
area: 6000.000
```

**Method:** It applies Green's theorem to the edges.

### `polygon_plastic`

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

**Call:**

```text
polygon_plastic(vertices: Sequence[tuple[float, float]]) -> Plastic
polygon_plastic_f32(vertices: Sequence[tuple[float, float]]) -> Plastic
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `Sequence[tuple[float, float]]` | L per coordinate | Corner points in boundary order. | At least 3 finite pairs; nonzero area. |

Either boundary direction is allowed. The closing edge is automatic.

Edges must not cross. The function does not check for crossings.

The result keeps the coordinate frame of your points.

**Result:** An immutable `Plastic` object:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `zpx`, `zpy` | `float` | L³ | Plastic section moduli about x and y. |
| `x_pna`, `y_pna` | `float` | L | Positions of the vertical and horizontal equal-area lines. |

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`TooFewVerticesError` (`ValueError`): fewer than 3 points; add points.
`ZeroAreaError` (`ValueError`): zero area; give a boundary that encloses area.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.polygon_plastic([(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)])
print(f"zpx: {result.zpx:.3f}, zpy: {result.zpy:.3f}")
print(f"x_pna: {result.x_pna:.3f}, y_pna: {result.y_pna:.3f}")
```

```text
zpx: 90000.000, zpy: 150000.000
x_pna: 50.000, y_pna: 30.000
```

**Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `composite`

**In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

The Python call adds all supplied parts and returns their combined section.

**Call:**

```text
composite(parts: Sequence[Part]) -> Section
composite_f32(parts: Sequence[Part]) -> Section
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `parts` | `Sequence[Part]` | Mixed; see fields below | Shapes with positions and weights. | Nonempty; total weighted area greater than 0. |

`Part` is an immutable object. Its fields are:

| Field | Type | Unit | Meaning and limits |
|---|---|---|---|
| `shape` | `int` | 1 | A `ShapeKind` value from the list below. |
| `params` | `Sequence[float]` | As in the shape call | Arguments in the order of that function; at most 6. All shape limits apply. |
| `dx`, `dy` | `float` | L | Finite offsets; default 0.0. |
| `angle` | `float` | radian | Finite counterclockwise turn; default 0.0. |
| `weight` | `float` | 1 | Finite and nonzero; default 1.0; -1.0 for a hole. |

`ShapeKind` is an integer enum. Use the uppercase shape function name: `RECTANGLE`, `CIRCLE`, `HOLLOW_CIRCLE`, `HOLLOW_RECTANGLE`, `ELLIPSE`, `HOLLOW_ELLIPSE`, `TRIANGLE`, `TRAPEZOID`, `REGULAR_POLYGON`, `CIRCULAR_SECTOR`, `CIRCULAR_SEGMENT`, `SEMICIRCLE`, `I_SHAPE`, `I_SHAPE_SYMMETRIC`, `CHANNEL`, `TEE`, `ANGLE`, `ANGLE_EQUAL`, `Z_SHAPE`.

Give every required shape argument in `params`. Missing entries become zero; unused entries are ignored.

The part turns about its own origin, then moves by (`dx`, `dy`).

A weight can be a ratio for a different material. A negative weight subtracts an area.

The result keeps your coordinate frame. Its centroid must lie in the bounding box of the parts.

**Result:** A `Section` with area in L², distances in L, moduli in L³ and moments in L⁴.
See the [Section fields](#rectangle).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`ZeroAreaError` (`ValueError`): no parts or nonpositive weighted area; add solid area or correct weights.
`ValueError`: more than 6 values in `params`; keep only the shape arguments.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
This error also occurs if the centroid is outside the parts; correct the positions or weights.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.composite(
    [
        sections.Part(sections.ShapeKind.RECTANGLE, [100.0, 200.0]),
        sections.Part(sections.ShapeKind.RECTANGLE, [80.0, 180.0], dx=10.0, dy=10.0, weight=-1.0),
    ]
)
print(f"area: {result.area:.3f}")
```

```text
area: 5600.000
```

**Method:** It sums weighted areas and moments, then applies the parallel-axis rule about the new centroid.

### `torsion_circle`

**In plain words:** Tells you how well a solid round bar resists twisting.

**Call:**

```text
torsion_circle(diameter: float) -> float
torsion_circle_f32(diameter: float) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `float` | L | the width of the bar. | Finite and greater than 0. |

**Result:** A `float`: the torsion constant, in L⁴.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.torsion_circle(50.0)
print(f"torsion: {result:.3f}")
```

```text
torsion: 613592.315
```

**Method:** It uses the exact formula for a circle.

### `torsion_hollow_circle`

**In plain words:** Tells you how well a round pipe resists twisting.

**Call:**

```text
torsion_hollow_circle(diameter: float, thickness: float) -> float
torsion_hollow_circle_f32(diameter: float, thickness: float) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `float` | L | the outer width. | Finite and greater than 0. |
| `thickness` | `float` | L | the wall; less than half of `diameter`. | Finite and greater than 0. Less than diameter / 2. |

**Result:** A `float`: the torsion constant, in L⁴.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.torsion_hollow_circle(100.0, 5.0)
print(f"torsion: {result:.3f}")
```

```text
torsion: 3376230.355
```

**Method:** It uses the exact formula for a ring.

### `torsion_ellipse`

**In plain words:** Tells you how well a solid oval bar resists twisting.

**Call:**

```text
torsion_ellipse(width: float, height: float) -> float
torsion_ellipse_f32(width: float, height: float) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | L | the full size along x. | Finite and greater than 0. |
| `height` | `float` | L | the full size along y. | Finite and greater than 0. |

**Result:** A `float`: the torsion constant, in L⁴.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.torsion_ellipse(100.0, 60.0)
print(f"torsion: {result:.3f}")
```

```text
torsion: 3118492.708
```

**Method:** It uses the exact formula for an ellipse.

### `torsion_equilateral_triangle`

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

**Call:**

```text
torsion_equilateral_triangle(side: float) -> float
torsion_equilateral_triangle_f32(side: float) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `side` | `float` | L | the length of one side. | Finite and greater than 0. |

**Result:** A `float`: the torsion constant, in L⁴.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.torsion_equilateral_triangle(50.0)
print(f"torsion: {result:.3f}")
```

```text
torsion: 135316.469
```

**Method:** It uses the exact formula for an equilateral triangle.

### `torsion_rectangle`

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

**Call:**

```text
torsion_rectangle(width: float, height: float) -> float
torsion_rectangle_f32(width: float, height: float) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | L | one side. | Finite and greater than 0. |
| `height` | `float` | L | the other side. | Finite and greater than 0. |

**Result:** A `float`: the torsion constant, in L⁴.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.torsion_rectangle(100.0, 60.0)
print(f"torsion: {result:.3f}")
```

```text
torsion: 4506019.448
```

**Method:** It sums an exact series.

### `torsion_thin_wall_closed`

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

**Call:**

```text
torsion_thin_wall_closed(enclosed_area: float, segments: Sequence[tuple[float, float]]) -> float
torsion_thin_wall_closed_f32(enclosed_area: float, segments: Sequence[tuple[float, float]]) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enclosed_area` | `float` | L² | the area inside the wall midline, in unit^2; finite and greater than 0. | Finite and greater than 0. |
| `segments` | `Sequence[tuple[float, float]]` | L for each value | a list of `[length, thickness]` pairs for the wall pieces, in your length unit. The list must not be empty. Each number is finite and greater than 0. | Nonempty; each length and thickness finite and greater than 0. |

**Result:** A `float`: the torsion constant, in L⁴.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.torsion_thin_wall_closed(
    6000.0, [(100.0, 2.0), (60.0, 2.0), (100.0, 2.0), (60.0, 2.0)]
)
print(f"torsion: {result:.3f}")
```

```text
torsion: 900000.000
```

**Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `torsion_thin_wall_open_approx`

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

**Call:**

```text
torsion_thin_wall_open_approx(segments: Sequence[tuple[float, float]]) -> float
torsion_thin_wall_open_approx_f32(segments: Sequence[tuple[float, float]]) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | `Sequence[tuple[float, float]]` | L for each value | a list of `[length, thickness]` pairs for the strips, in your length unit. The list must not be empty. Each number is finite and greater than 0. | Nonempty; each length and thickness finite and greater than 0. |

**Result:** A `float`: the torsion constant, in L⁴.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): a result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.torsion_thin_wall_open_approx([(100.0, 2.0), (60.0, 2.0)])
print(f"torsion: {result:.3f}")
```

```text
torsion: 426.667
```

**Method:** It sums length times thickness cubed over all strips, then divides by 3.

### `torsion_constant_fem`

**In plain words:** Gives the torsion constant of a section of any shape, from a triangle mesh. Use it when no closed form exists.

**Call:**

```text
torsion_constant_fem(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]) -> float
torsion_constant_fem_f32(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `Sequence[tuple[float, float]]` | L | the `(x, y)` points of the mesh, in your length unit. | At least 3 points; each number finite. |
| `triangles` | `Sequence[tuple[int, int, int]]` | none | three point numbers for each triangle, counted from 0. Either turning direction is allowed. | At least 1 triangle; each number below the point count; no zero-area triangle. |

**Result:** A `float`: the torsion constant, in L⁴.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): the solver or the result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

nodes = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.0, 1.0), (1.0, 1.0), (2.0, 1.0)]
triangles = [(0, 1, 4), (0, 4, 3), (1, 2, 5), (1, 5, 4)]
print(f"torsion: {sections.torsion_constant_fem(nodes, triangles):.4f}")
```

```text
torsion: 0.6667
```

**Method:** It solves the Saint-Venant warping problem on linear triangles and takes twice the energy of the stress function. A finer mesh gives a closer value.

### `warping_constant_fem`

**In plain words:** Gives the warping constant of a section of any shape, from a triangle mesh.

**Call:**

```text
warping_constant_fem(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]) -> float
warping_constant_fem_f32(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `Sequence[tuple[float, float]]` | L | the `(x, y)` points of the mesh, in your length unit. | At least 3 points; each number finite. |
| `triangles` | `Sequence[tuple[int, int, int]]` | none | three point numbers for each triangle, counted from 0. Either turning direction is allowed. | At least 1 triangle; each number below the point count; no zero-area triangle. |

**Result:** A `float`: the warping constant, in L⁶.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): the solver or the result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

nodes = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.0, 1.0), (1.0, 1.0), (2.0, 1.0)]
triangles = [(0, 1, 4), (0, 4, 3), (1, 2, 5), (1, 5, 4)]
print(f"warping: {sections.warping_constant_fem(nodes, triangles):.4f}")
```

```text
warping: 0.0077
```

**Method:** It solves the warping problem about the shear centre and integrates the square of the warping function over the mesh.

### `shear_centre_trefftz`

**In plain words:** Gives the shear centre of a section of any shape, from a triangle mesh.

**Call:**

```text
shear_centre_trefftz(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]) -> tuple[float, float]
shear_centre_trefftz_f32(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]]) -> tuple[float, float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `Sequence[tuple[float, float]]` | L | the `(x, y)` points of the mesh, in your length unit. | At least 3 points; each number finite. |
| `triangles` | `Sequence[tuple[int, int, int]]` | none | three point numbers for each triangle, counted from 0. Either turning direction is allowed. | At least 1 triangle; each number below the point count; no zero-area triangle. |

**Result:** A `tuple` of two `float` values: the `x` and `y` of the shear centre, in your length unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): the solver or the result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

nodes = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.0, 1.0), (1.0, 1.0), (2.0, 1.0)]
triangles = [(0, 1, 4), (0, 4, 3), (1, 2, 5), (1, 5, 4)]
x, y = sections.shear_centre_trefftz(nodes, triangles)
print(f"centre: {x:.4f} {y:.4f}")
```

```text
centre: 1.0000 0.5000
```

**Method:** It uses Trefftz's definition: the point about which a shear force causes no twist.

### `shear_areas_pilkey`

**In plain words:** Gives the shear area for a force along each axis of a section of any shape, from a triangle mesh. It uses the energy method.

**Call:**

```text
shear_areas_pilkey(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]], poisson_ratio: float) -> ShearAreas
shear_areas_pilkey_f32(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]], poisson_ratio: float) -> ShearAreas
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `Sequence[tuple[float, float]]` | L | the `(x, y)` points of the mesh, in your length unit. | At least 3 points; each number finite. |
| `triangles` | `Sequence[tuple[int, int, int]]` | none | three point numbers for each triangle, counted from 0. Either turning direction is allowed. | At least 1 triangle; each number below the point count; no zero-area triangle. |
| `poisson_ratio` | `float` | none | Poisson's ratio of the material. | Greater than -1 and at most 0.5. |

**Result:** An immutable `ShearAreas` object: `asy` and `asz` are the shear areas for a force along the first and second coordinate, in L². `ky` and `kz` are `asy` and `asz` divided by the area of the mesh.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): the solver or the result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

nodes = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.0, 1.0), (1.0, 1.0), (2.0, 1.0)]
triangles = [(0, 1, 4), (0, 4, 3), (1, 2, 5), (1, 5, 4)]
result = sections.shear_areas_pilkey(nodes, triangles, 0.3)
print(f"asy: {result.asy:.4f} asz: {result.asz:.4f}")
```

```text
asy: 1.9381 asz: 1.7486
```

**Method:** It equates the shear strain energy of the stress field to the energy of a uniform shear stress on the shear area.

### `shear_areas_cowper`

**In plain words:** Gives the shear area for a force along each axis of a section of any shape, from a triangle mesh. It uses Cowper's 1966 mean shear angle.

**Call:**

```text
shear_areas_cowper(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]], poisson_ratio: float) -> ShearAreas
shear_areas_cowper_f32(nodes: Sequence[tuple[float, float]], triangles: Sequence[tuple[int, int, int]], poisson_ratio: float) -> ShearAreas
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `Sequence[tuple[float, float]]` | L | the `(x, y)` points of the mesh, in your length unit. | At least 3 points; each number finite. |
| `triangles` | `Sequence[tuple[int, int, int]]` | none | three point numbers for each triangle, counted from 0. Either turning direction is allowed. | At least 1 triangle; each number below the point count; no zero-area triangle. |
| `poisson_ratio` | `float` | none | Poisson's ratio of the material. | Greater than -1 and at most 0.5. |

**Result:** An immutable `ShearAreas` object: `asy` and `asz` are the shear areas for a force along the first and second coordinate, in L². `ky` and `kz` are `asy` and `asz` divided by the area of the mesh.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit above. Correct that input.
`OutOfRangeError` (`ArithmeticError`): the solver or the result is outside the number range; rescale lengths or use the form without `_f32`.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

nodes = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.0, 1.0), (1.0, 1.0), (2.0, 1.0)]
triangles = [(0, 1, 4), (0, 4, 3), (1, 2, 5), (1, 5, 4)]
result = sections.shear_areas_cowper(nodes, triangles, 0.3)
print(f"ky: {result.ky:.4f} kz: {result.kz:.4f}")
```

```text
ky: 0.9765 kz: 1.0000
```

**Method:** It uses the mean displacement plus the least-squares plane fit of the warping, as in Cowper's paper.

### `shift`

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

**Call:**

```text
shift(moments: Moments, area: float, dx: float, dy: float) -> Moments
shift_f32(moments: Moments, area: float, dx: float, dy: float) -> Moments
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `moments` | `Moments` | L⁴ per field | Second moments and product of inertia. | Use finite fields. |
| `area` | `float` | L² | Area of the shape. | Use a finite positive area. |
| `dx` | `float` | L | Distance along x between axes. | Use a finite value. |
| `dy` | `float` | L | Distance along y between axes. | Use a finite value. |

**Result:** An immutable `Moments` object about the new axes.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `ixx` | `float` | L⁴ | Second moment about x. |
| `iyy` | `float` | L⁴ | Second moment about y. |
| `ixy` | `float` | L⁴ | Product of inertia about x and y. |

Use the same fields when you create a `Moments` input.

**Errors:** No geometry exceptions. Inputs are not checked. NaN, infinity or overflow can give nonfinite fields.
Use finite inputs and check that result fields are finite.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.shift(sections.Moments(1800000.0, 5000000.0, 0.0), 6000.0, 10.0, 20.0)
print(f"ixx: {result.ixx:.3f}, iyy: {result.iyy:.3f}, ixy: {result.ixy:.3f}")
```

```text
ixx: 4200000.000, iyy: 5600000.000, ixy: 1200000.000
```

**Method:** It applies the parallel-axis rule: add area times the distance squared.

### `rotate`

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

**Call:**

```text
rotate(moments: Moments, angle: float) -> Moments
rotate_f32(moments: Moments, angle: float) -> Moments
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `moments` | `Moments` | L⁴ per field | Second moments and product of inertia. | Use finite fields. |
| `angle` | `float` | radian | Counterclockwise turn of the axes. | Use a finite value. |

To turn the area in fixed axes, use the negative angle.

**Result:** An immutable `Moments` object about the new axes.
See the [Moments fields](#shift).

**Errors:** No geometry exceptions. Inputs are not checked. NaN, infinity or overflow can give nonfinite fields.
Use finite inputs and check that result fields are finite.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.rotate(sections.Moments(1800000.0, 5000000.0, 0.0), 0.4)
print(f"ixx: {result.ixx:.3f}, iyy: {result.iyy:.3f}, ixy: {result.ixy:.3f}")
```

```text
ixx: 2285269.265, iyy: 4514730.735, ixy: -1147769.745
```

**Method:** It uses the second-moment rotation formulas with sine and cosine of twice the angle.

### `principal`

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

**Call:**

```text
principal(moments: Moments) -> Principal
principal_f32(moments: Moments) -> Principal
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `moments` | `Moments` | L⁴ per field | Second moments and product of inertia. | Use finite fields. |

**Result:** An immutable `Principal` object:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `i1` | `float` | L⁴ | Larger principal second moment. |
| `i2` | `float` | L⁴ | Smaller principal second moment. |
| `theta` | `float` | radian | Angle from x to the axis of `i1`, in (-pi/2, pi/2]. |

**Errors:** No geometry exceptions. Inputs are not checked. NaN, infinity or overflow can give nonfinite fields.
Use finite inputs and check that result fields are finite.
Wrong Python argument types can raise `TypeError`; use the types in the call.

**Example:**

```python
import pyrmathsections as sections

result = sections.principal(sections.Moments(1800000.0, 5000000.0, 400000.0))
print(f"i1: {result.i1:.3f}, i2: {result.i2:.3f}, theta: {result.theta:.6f}")
```

```text
i1: 5049242.250, i2: 1750757.750, theta: -1.448307
```

**Method:** It finds the two eigenvalues (principal moments) and eigenvector direction of the 2 by 2 moment matrix.

These Rust-only operations have no Python function. Standard Python calls above return section results directly.
Not in this language: Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::add, Composite::section, Composite::section, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel

[channel_filleted](#channel_filleted) | [tee_filleted](#tee_filleted) | [angle_filleted](#angle_filleted) | [i_shape_symmetric_tapered](#i_shape_symmetric_tapered) | [channel_tapered](#channel_tapered) |

### `channel_filleted`

**In plain words:** Makes a channel with two rounded inside corners.

**Call:**

```text
channel_filleted(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, root_radius: float) -> Section
channel_filleted_f32(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, root_radius: float) -> Section
```

**Inputs:** Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | depth | Finite and positive. |
| `flange_width` | `float` | L | flange width | Finite and positive. |
| `flange_thickness` | `float` | L | flange thickness | Finite and positive. |
| `web_thickness` | `float` | L | web thickness | Finite and positive. |
| `root_radius` | `float` | L | root radius | Finite and nonnegative. |

**Result:** The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are `None`.

**Errors:** `InvalidInputError` for bad dimensions; `OutOfRangeError` for results outside the number range. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

**Example:**

```python
import pyrmathsections as sections

result = sections.channel_filleted(10.0, 6.0, 1.0, 0.5, 0.25)
print(f"area: {result.area:.10g}")
```

```text
area: 16.02682523
```

**Method:** Exact integration of added root pieces or of the straight outline.

### `tee_filleted`

**In plain words:** Makes a tee with two rounded corners below the flange.

**Call:**

```text
tee_filleted(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, root_radius: float) -> Section
tee_filleted_f32(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, root_radius: float) -> Section
```

**Inputs:** Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | depth | Finite and positive. |
| `flange_width` | `float` | L | flange width | Finite and positive. |
| `flange_thickness` | `float` | L | flange thickness | Finite and positive. |
| `web_thickness` | `float` | L | web thickness | Finite and positive. |
| `root_radius` | `float` | L | root radius | Finite and nonnegative. |

**Result:** The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are `None`.

**Errors:** `InvalidInputError` for bad dimensions; `OutOfRangeError` for results outside the number range. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

**Example:**

```python
import pyrmathsections as sections

result = sections.tee_filleted(10.0, 6.0, 1.0, 0.5, 0.25)
print(f"area: {result.area:.10g}")
```

```text
area: 10.52682523
```

**Method:** Exact integration of added root pieces or of the straight outline.

### `angle_filleted`

**In plain words:** Makes an angle with one rounded inside corner.

**Call:**

```text
angle_filleted(leg_x: float, leg_y: float, thickness: float, root_radius: float) -> Section
angle_filleted_f32(leg_x: float, leg_y: float, thickness: float, root_radius: float) -> Section
```

**Inputs:** Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leg_x` | `float` | L | leg x | Finite and positive. |
| `leg_y` | `float` | L | leg y | Finite and positive. |
| `thickness` | `float` | L | thickness | Finite and positive. |
| `root_radius` | `float` | L | root radius | Finite and nonnegative. |

**Result:** The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are `None`.

**Errors:** `InvalidInputError` for bad dimensions; `OutOfRangeError` for results outside the number range. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

**Example:**

```python
import pyrmathsections as sections

result = sections.angle_filleted(6.0, 10.0, 1.0, 0.25)
print(f"area: {result.area:.10g}")
```

```text
area: 15.01341261
```

**Method:** Exact integration of added root pieces or of the straight outline.

### `i_shape_symmetric_tapered`

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Call:**

```text
i_shape_symmetric_tapered(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, slope: float) -> Section
i_shape_symmetric_tapered_f32(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, slope: float) -> Section
```

**Inputs:** Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | depth | Finite and positive. |
| `flange_width` | `float` | L | flange width | Finite and positive. |
| `flange_thickness` | `float` | L | flange thickness | Finite and positive. |
| `web_thickness` | `float` | L | web thickness | Finite and positive. |
| `slope` | `float` | 1 | slope | Finite and nonnegative. |

**Result:** The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are `None`.

**Errors:** `InvalidInputError` for bad dimensions; `OutOfRangeError` for results outside the number range. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

**Example:**

```python
import pyrmathsections as sections

result = sections.i_shape_symmetric_tapered(10.0, 6.0, 1.0, 0.5, 0.1)
print(f"area: {result.area:.10g}")
```

```text
area: 17.5125
```

**Method:** Exact integration of added root pieces or of the straight outline.

### `channel_tapered`

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Call:**

```text
channel_tapered(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, slope: float) -> Section
channel_tapered_f32(depth: float, flange_width: float, flange_thickness: float, web_thickness: float, slope: float) -> Section
```

**Inputs:** Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `float` | L | depth | Finite and positive. |
| `flange_width` | `float` | L | flange width | Finite and positive. |
| `flange_thickness` | `float` | L | flange thickness | Finite and positive. |
| `web_thickness` | `float` | L | web thickness | Finite and positive. |
| `slope` | `float` | 1 | slope | Finite and nonnegative. |

**Result:** The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are `None`.

**Errors:** `InvalidInputError` for bad dimensions; `OutOfRangeError` for results outside the number range. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

**Example:**

```python
import pyrmathsections as sections

result = sections.channel_tapered(10.0, 6.0, 1.0, 0.5, 0.1)
print(f"area: {result.area:.10g}")
```

```text
area: 19.025
```

**Method:** Exact integration of added root pieces or of the straight outline.



## Errors

A failed geometry calculation raises a subclass of `SectionsError` (`Exception`).

- `InvalidInputError` (also `ValueError`): an input breaks a geometry limit.
- `TooFewVerticesError` (also `ValueError`): a polygon has fewer than three vertices.
- `ZeroAreaError` (also `ValueError`): a polygon has zero area, or a composite has nonpositive weighted area.
- `OutOfRangeError` (also `ArithmeticError`): a result is outside the floating point range.
- `LibraryNotFoundError` (`OSError`): the package could not load. Reinstall a wheel for your platform.

Each `SectionsError` has these attributes:

| Attribute | Type | Meaning |
|---|---|---|
| `status` | `int` | Error kind: 1 invalid input, 2 too few vertices, 3 zero area, 4 out of range. |
| `status_name` | `str` | Name of the error kind. |
| `name` | `str` | Name of the input or result field, or an empty string. |
| `reason` | `str` | Input rule that failed, or an empty string. |
| `count` | `int` | Observed count when available, otherwise 0. |

Catch a specific exception to correct one input. Catch `SectionsError` to handle all geometry errors.
`LibraryNotFoundError` uses the standard `OSError` attributes.
Python argument errors can also raise `TypeError`, `ValueError` or `OverflowError`.
Use the documented argument types and ranges.

```python
import pyrmathsections as sections

try:
    sections.rectangle(-100.0, 200.0)
except sections.SectionsError as error:
    print(f"status: {error.status} ({error.status_name})")
    print(f"name: {error.name}")
    print(f"reason: {error.reason}")
    print(f"count: {error.count}")
```

```text
status: 1 (invalid_input)
name: width
reason: must be finite and greater than 0
count: 0
```

## Number types

Arguments and results are Python `float`, except the integer side count and the objects shown above.
Functions without a suffix compute with 64-bit floating point numbers (f64).
The `_f32` form rounds inputs to 32-bit floating point numbers and computes in f32.
It returns each f32 result as an exact Python `float`.
The f32 type has less precision and a smaller range than f64.
A small positive dimension can round to zero in f32 and cause `InvalidInputError`.
Use one length unit throughout each calculation.

## Numbers with an uncertainty

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

Plain calls do not change. This section is only for callers who have measured numbers with a
standard deviation. `torsion_circle`, `torsion_hollow_circle`, `torsion_ellipse`,
`torsion_equilateral_triangle`, `torsion_rectangle`, `shift` and `rotate` (and the `_f32` forms)
also accept any object that has the attributes `nominal` and `std_dev`, such as
`pyrmathuncertain.Uncertain`, in any argument, mixed with plain numbers. This package does not
import such a library and does not need one.

```text
plain call:      sections.torsion_rectangle(6.0, 4.0)
uncertain call:  sections.torsion_rectangle(Uncertain(6.0, 0.1), Uncertain(4.0, 0.1))
```

The result is made with the operators of your objects, so correlations between inputs are kept.
The value has the same bits as the plain result. A function with several fields (`shift`, `rotate`)
returns an `UncertainMoments` with an uncertain value in each field. A field that cannot be given
is `None`, and `unavailable` maps its name to the reason. When an input is within two standard
deviations of its limit, the call gives the full result and issues a `NearLimitWarning` (a
`UserWarning`) that names the input. A negative, infinite or NaN `std_dev` raises an error.
Arrays of the batch functions do not take uncertain numbers.

## Accuracy

The validation report covers 29 reference sets, each at f64 and at f32.
Results were compared with closed formulas calculated at 60 decimal digits with mpmath.
A second calculation did not use those closed formulas.
Checks also cover geometric rules such as the parallel-axis rule.
The largest error as a fraction of its allowed tolerance is 0.1788 for f64 and 0.2115 for f32.
A fraction of 1 is the limit. These fractions are not relative errors or percentages of the result.
Read the [validation report](https://github.com/ricemath/ricemath-sections/blob/main/docs/validation-report.json) for the numbers.
For the same inputs, Python results were also compared bit for bit with the core library in both precisions.

## Release notes

### Python 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1 — 2026-12-11

- First PyPI release of `pyrmathsections`. Import it with the same name.
- Includes all standard shape functions, polygon functions, composite sections and torsion constants of the core library.

Read the [full changelog](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sections/issues).
The [Python guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/python.md) has technical setup details.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
