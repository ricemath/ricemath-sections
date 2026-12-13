# pyrmathsections

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb)

`pyrmathsections` is the Python package of the library `ricemath-sections`. The library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

## Install

```sh
pip install pyrmathsections
```

- Python 3.11 or later is required.
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.

Use this line in your code:

```python
import pyrmathsections as sections
```

Read the [install guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-sections/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-sections/blob/main/docs/python-notes.md).

## Quick start

This program calculates a rectangle that is 100 wide and 200 high.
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

This program shows an error. A width of -1 is not valid, so the call raises `InvalidInputError`.

```python
import pyrmathsections as sections

try:
    sections.rectangle(-1.0, 200.0)
except sections.InvalidInputError as error:
    print(f"status_name: {error.status_name}")
    print(f"name: {error.name}")
    print(f"is a ValueError: {isinstance(error, ValueError)}")
```

The program prints these lines:

```text
status_name: invalid_input
name: width
is a ValueError: True
```

## Functions

Each function in the index has its own section below. Each function also has an `_f32` form that rounds its inputs to f32.
The word "L" in a unit column means one length unit. You choose the unit and use it for all inputs.
Angles are in radians.

| Function | What it does |
| --- | --- |
| [`rectangle`](#rectangle) | Makes a solid rectangle. |
| [`circle`](#circle) | Makes a solid round bar. |
| [`hollow_circle`](#hollow_circle) | Makes a round pipe. |
| [`hollow_rectangle`](#hollow_rectangle) | Makes a rectangular tube with sharp corners. |
| [`ellipse`](#ellipse) | Makes a solid oval. |
| [`hollow_ellipse`](#hollow_ellipse) | Makes an oval tube. |
| [`triangle`](#triangle) | Makes a triangle. |
| [`trapezoid`](#trapezoid) | Makes a trapezoid with two parallel edges. |
| [`regular_polygon`](#regular_polygon) | Makes a shape with equal sides and equal angles, such as a hexagon. |
| [`circular_sector`](#circular_sector) | Makes a pie slice of a disc. |
| [`circular_segment`](#circular_segment) | Makes the cap of a disc that a straight cut leaves. |
| [`semicircle`](#semicircle) | Makes a half disc. |
| [`i_shape`](#i_shape) | Makes an I beam whose top and bottom flanges can differ. |
| [`i_shape_symmetric`](#i_shape_symmetric) | Makes an I beam with two equal flanges. |
| [`channel`](#channel) | Makes a C-shaped channel with two flanges on one side of the web. |
| [`tee`](#tee) | Makes a T shape: one flange on top of a stem. |
| [`angle`](#angle) | Makes an L-shaped angle with two legs that can differ. |
| [`angle_equal`](#angle_equal) | Makes an L-shaped angle with two equal legs. |
| [`z_shape`](#z_shape) | Makes a Z shape: two flanges that point to opposite sides of the web. |
| [`polygon`](#polygon) | Gives the section numbers of any flat shape that you describe by its corner points. |
| [`polygon_plastic`](#polygon_plastic) | Gives the plastic section moduli and the two lines that split the area into equal halves. |
| [`composite`](#composite) | Starts an empty composite section. |
| [`shift`](#shift) | Moves second moments from the centroid to a parallel axis. |
| [`rotate`](#rotate) | Turns the axes by an angle and gives the new second moments. |
| [`principal`](#principal) | Finds the largest and smallest second moments and the angle of the largest. |
| [`torsion_circle`](#torsion_circle) | Tells you how well a solid round bar resists twisting. |
| [`torsion_hollow_circle`](#torsion_hollow_circle) | Tells you how well a round pipe resists twisting. |
| [`torsion_ellipse`](#torsion_ellipse) | Tells you how well a solid oval bar resists twisting. |
| [`torsion_equilateral_triangle`](#torsion_equilateral_triangle) | Tells you how well a bar with an equal-sided triangle section resists twisting. |
| [`torsion_rectangle`](#torsion_rectangle) | Tells you how well a solid rectangular bar resists twisting. |
| [`torsion_thin_wall_closed`](#torsion_thin_wall_closed) | Tells you how well a thin closed tube of any shape resists twisting. |
| [`torsion_thin_wall_open_approx`](#torsion_thin_wall_open_approx) | Gives a close value for how well a thin open section resists twisting. |


### `rectangle`

- **In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

- **Call:** `rectangle(width: float, height: float) -> Section`
  The form `rectangle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `width` | `float` | L | the size along x | It must be a finite number greater than 0 |
  | `height` | `float` | L | the size along y | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section`. The area is in L², the moduli in L³ and the moments in L⁴.

  `Section` is a frozen dataclass. Each field is a Python `float`. This table lists the fields once. Every function that returns a `Section` gives these fields.

  | Field | Unit | Meaning |
  | --- | --- | --- |
  | `area` | L² | area of the cross section |
  | `cx`, `cy` | L | position of the centroid, which is the middle of the area |
  | `ixx`, `iyy` | L⁴ | second moments of area about the x and y axes through the centroid |
  | `ixy` | L⁴ | product of inertia about those axes |
  | `polar` | L⁴ | polar second moment about the centroid |
  | `i1`, `i2` | L⁴ | principal second moments: the larger and the smaller |
  | `theta` | radians | angle from the x axis to the principal axis of `i1` |
  | `rx`, `ry` | L | radii of gyration about the x and y axes |
  | `r1`, `r2` | L | radii of gyration about the principal axes |
  | `c_left`, `c_right`, `c_bottom`, `c_top` | L | distances from the centroid to the outer edges |
  | `zx_bottom`, `zx_top` | L³ | elastic section moduli for the bottom and top edges |
  | `zy_left`, `zy_right` | L³ | elastic section moduli for the left and right edges |
  | `zpx`, `zpy` | L³ | plastic section moduli, or `None` when no closed form exists |

- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: width, height).
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.rectangle(100.0, 200.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 20000.00
  ixx: 66666666.67
  ```

- **Method:** It checks the inputs and stores them.

### `circle`

- **In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

- **Call:** `circle(diameter: float) -> Section`
  The form `circle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | L | the width of the circle | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: diameter).
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.circle(100.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 7853.98
  ixx: 4908738.52
  ```

- **Method:** It checks the input and stores it.

### `hollow_circle`

- **In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

- **Call:** `hollow_circle(diameter: float, thickness: float) -> Section`
  The form `hollow_circle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | L | the outer width | It must be a finite number greater than 0 |
  | `thickness` | `float` | L | the wall | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.
  Note: `thickness` must be less than half of `diameter`.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.hollow_circle(100.0, 10.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 2827.43
  ixx: 2898119.22
  ```

- **Method:** It checks the inputs and stores them.

### `hollow_rectangle`

- **In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

- **Call:** `hollow_rectangle(width: float, height: float, thickness: float) -> Section`
  The form `hollow_rectangle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `width` | `float` | L | the outer size along x | It must be a finite number greater than 0 |
  | `height` | `float` | L | the outer size along y | It must be a finite number greater than 0 |
  | `thickness` | `float` | L | the wall | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.
  Note: `thickness` must be less than half of `width` and less than half of `height`.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.hollow_rectangle(100.0, 200.0, 10.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 5600.00
  ixx: 27786666.67
  ```

- **Method:** It checks the inputs and stores them.

### `ellipse`

- **In plain words:** Makes a solid oval. Use it for an oval bar.

- **Call:** `ellipse(width: float, height: float) -> Section`
  The form `ellipse_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `width` | `float` | L | the full size along x | It must be a finite number greater than 0 |
  | `height` | `float` | L | the full size along y | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: width, height).
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.ellipse(100.0, 60.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 4712.39
  ixx: 1060287.52
  ```

- **Method:** It checks the inputs and stores them.

### `hollow_ellipse`

- **In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

- **Call:** `hollow_ellipse(width: float, height: float, inner_width: float, inner_height: float) -> Section`
  The form `hollow_ellipse_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `width` | `float` | L | the outer size along x | It must be a finite number greater than 0 |
  | `height` | `float` | L | the outer size along y | It must be a finite number greater than 0 |
  | `inner_width` | `float` | L | the inner size along x | less than `width`. It must be a finite number greater than 0 |
  | `inner_height` | `float` | L | the inner size along y | less than `height`. It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.hollow_ellipse(100.0, 60.0, 80.0, 40.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 2199.11
  ixx: 808960.11
  ```

- **Method:** It checks the inputs and stores them.

### `triangle`

- **In plain words:** Makes a triangle. Use it for a gusset or a wedge.

- **Call:** `triangle(base: float, height: float, apex_offset: float) -> Section`
  The form `triangle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `base` | `float` | L | the bottom edge | It must be a finite number greater than 0 |
  | `height` | `float` | L | the height | It must be a finite number greater than 0 |
  | `apex_offset` | `float` | L | the sideways position of the top point | any finite number |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.triangle(100.0, 150.0, 20.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 7500.00
  ixx: 9375000.00
  ```

- **Method:** It checks the inputs and stores them.

### `trapezoid`

- **In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

- **Call:** `trapezoid(bottom_width: float, top_width: float, height: float) -> Section`
  The form `trapezoid_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `bottom_width` | `float` | L | the bottom edge | It must be a finite number greater than 0 |
  | `top_width` | `float` | L | the top edge | It must be a finite number greater than 0 |
  | `height` | `float` | L | the height | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: bottom_width, top_width, height).
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.trapezoid(100.0, 60.0, 80.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 6400.00
  ixx: 3342222.22
  ```

- **Method:** It checks the inputs and stores them.

### `regular_polygon`

- **In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

- **Call:** `regular_polygon(sides: int, circumradius: float) -> Section`
  The form `regular_polygon_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sides` | `int` | none | the number of sides, a whole number of 3 or more | none |
  | `circumradius` | `float` | L | the distance from the middle to a corner | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.regular_polygon(6, 50.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 6495.19
  ixx: 3382911.73
  ```

- **Method:** It checks the inputs and stores them. For a large side count it uses closed forms.


### `circular_sector`

- **In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

- **Call:** `circular_sector(radius: float, half_angle: float) -> Section`
  The form `circular_sector_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `radius` | `float` | L | the radius | It must be a finite number greater than 0 |
  | `half_angle` | `float` | radians | half of the opening angle, in radians | greater than 0 and not more than pi |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.circular_sector(50.0, 1.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 2500.00
  ixx: 306018.01
  ```

- **Method:** It checks the inputs and stores them.

### `circular_segment`

- **In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

- **Call:** `circular_segment(radius: float, half_angle: float) -> Section`
  The form `circular_segment_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `radius` | `float` | L | the radius | It must be a finite number greater than 0 |
  | `half_angle` | `float` | radians | half of the angle that the cut spans, in radians | greater than 0 and not more than pi |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.circular_segment(50.0, 1.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 1363.38
  ixx: 49886.15
  ```

- **Method:** It checks the inputs and stores them. The section step uses strip quadrature.

### `semicircle`

- **In plain words:** Makes a half disc. Use it for half of a round bar.

- **Call:** `semicircle(diameter: float) -> Section`
  The form `semicircle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | L | the width of the full circle | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: diameter).
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.semicircle(100.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 3926.99
  ixx: 685981.00
  ```

- **Method:** It checks the input and stores it.


### `i_shape`

- **In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

- **Call:** `i_shape(depth: float, top_width: float, top_thickness: float, bottom_width: float, bottom_thickness: float, web_thickness: float) -> Section`
  The form `i_shape_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `depth` | `float` | L | the total height | It must be a finite number greater than 0 |
  | `top_width` | `float` | L | the top flange width | It must be a finite number greater than 0 |
  | `top_thickness` | `float` | L | the top flange thickness | It must be a finite number greater than 0 |
  | `bottom_width` | `float` | L | the bottom flange width | It must be a finite number greater than 0 |
  | `bottom_thickness` | `float` | L | the bottom flange thickness | It must be a finite number greater than 0 |
  | `web_thickness` | `float` | L | the web thickness | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.
  Note: The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.i_shape(300.0, 150.0, 15.0, 120.0, 12.0, 8.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 5874.00
  ixx: 87118048.87
  ```

- **Method:** It checks the inputs and stores them.

### `i_shape_symmetric`

- **In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

- **Call:** `i_shape_symmetric(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section`
  The form `i_shape_symmetric_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `depth` | `float` | L | the total height, with both flanges | It must be a finite number greater than 0 |
  | `flange_width` | `float` | L | the width of the flange, with the web | It must be a finite number greater than 0 |
  | `flange_thickness` | `float` | L | the thickness of a flange | less than half of `depth`. It must be a finite number greater than 0 |
  | `web_thickness` | `float` | L | the thickness of the web | less than `flange_width`. It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.i_shape_symmetric(300.0, 150.0, 15.0, 8.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 6660.00
  ixx: 104584500.00
  ```

- **Method:** It checks the inputs and stores them.

### `channel`

- **In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

- **Call:** `channel(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section`
  The form `channel_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `depth` | `float` | L | the total height, with both flanges | It must be a finite number greater than 0 |
  | `flange_width` | `float` | L | the width of the flange, with the web | It must be a finite number greater than 0 |
  | `flange_thickness` | `float` | L | the thickness of a flange | less than half of `depth`. It must be a finite number greater than 0 |
  | `web_thickness` | `float` | L | the thickness of the web | less than `flange_width`. It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.channel(200.0, 75.0, 11.0, 6.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 2718.00
  ixx: 17571426.00
  ```

- **Method:** It checks the inputs and stores them.

### `tee`

- **In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

- **Call:** `tee(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section`
  The form `tee_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `depth` | `float` | L | the total height, with both flanges | It must be a finite number greater than 0 |
  | `flange_width` | `float` | L | the width of the flange, with the web | It must be a finite number greater than 0 |
  | `flange_thickness` | `float` | L | the thickness of a flange | less than `depth`. It must be a finite number greater than 0 |
  | `web_thickness` | `float` | L | the thickness of the web | less than `flange_width`. It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.tee(150.0, 100.0, 12.0, 8.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 2304.00
  ixx: 5000823.00
  ```

- **Method:** It checks the inputs and stores them. The depth includes the flange.

### `angle`

- **In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

- **Call:** `angle(leg_x: float, leg_y: float, thickness: float) -> Section`
  The form `angle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `leg_x` | `float` | L | the length of the leg along x, with the corner | It must be a finite number greater than 0 |
  | `leg_y` | `float` | L | the length of the leg along y, with the corner | It must be a finite number greater than 0 |
  | `thickness` | `float` | L | the thickness of both legs | less than both legs. It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.angle(100.0, 75.0, 10.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 1650.00
  ixx: 791164.77
  ```

- **Method:** It checks the inputs and stores them.

### `angle_equal`

- **In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:** `angle_equal(leg: float, thickness: float) -> Section`
  The form `angle_equal_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `leg` | `float` | L | the length of each leg, with the corner | It must be a finite number greater than 0 |
  | `thickness` | `float` | L | the thickness | less than `leg`. It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.angle_equal(80.0, 8.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 1216.00
  ixx: 737297.96
  ```

- **Method:** It checks the inputs and stores them.

### `z_shape`

- **In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

- **Call:** `z_shape(depth: float, flange_width: float, flange_thickness: float, web_thickness: float) -> Section`
  The form `z_shape_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `depth` | `float` | L | the total height, with both flanges | It must be a finite number greater than 0 |
  | `flange_width` | `float` | L | the width of the flange, with the web | It must be a finite number greater than 0 |
  | `flange_thickness` | `float` | L | the thickness of a flange | less than half of `depth`. It must be a finite number greater than 0 |
  | `web_thickness` | `float` | L | the thickness of the web | less than `flange_width`. It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.z_shape(200.0, 80.0, 10.0, 6.0)
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 2680.00
  ixx: 17369333.33
  ```

- **Method:** It checks the inputs and stores them.


### `polygon`

- **In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:** `polygon(vertices: Sequence[tuple[float, float]]) -> Section`
  The form `polygon_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `vertices` | `Sequence[tuple[float, float]]` | L | a list of at least 3 corner points `[x, y]`, in one length unit | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields). The plastic fields `zpx` and `zpy` are `None`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - `TooFewVerticesError` (also `ValueError`): The polygon has fewer than 3 points. Correct: Give at least 3 points.
  - `ZeroAreaError` (also `ValueError`): The area is 0 or less. Correct: Give points that enclose an area.
  - `OutOfRangeError` (also `ArithmeticError`): A result is outside the range of the number type. Correct: Use smaller or less extreme values.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.polygon([(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)])
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 5000.00
  ixx: 1041666.67
  ```

- **Method:** It applies Green's theorem to the edges.

### `polygon_plastic`

- **In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:** `polygon_plastic(vertices: Sequence[tuple[float, float]]) -> Plastic`
  The form `polygon_plastic_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `vertices` | `Sequence[tuple[float, float]]` | L | a list of at least 3 corner points `[x, y]`, in one length unit | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Plastic`: a frozen dataclass of floats. `zpx` and `zpy` are plastic section moduli (L³). `x_pna` and `y_pna` are the positions of the two lines that split the area into equal halves (L).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - `TooFewVerticesError` (also `ValueError`): The polygon has fewer than 3 points. Correct: Give at least 3 points.
  - `ZeroAreaError` (also `ValueError`): The area is 0 or less. Correct: Give points that enclose an area.
  - `OutOfRangeError` (also `ArithmeticError`): A result is outside the range of the number type. Correct: Use smaller or less extreme values.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.polygon_plastic([(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)])
  print(f"zpx: {result.zpx:.2f}")
  print(f"zpy: {result.zpy:.2f}")
  print(f"x_pna: {result.x_pna:.2f}")
  print(f"y_pna: {result.y_pna:.2f}")
  ```

  It prints:

  ```text
  zpx: 62500.00
  zpy: 125000.00
  x_pna: 50.00
  y_pna: 25.00
  ```

- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `composite`

- **In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

- **Call:** `composite(parts: Sequence[Part]) -> Section`
  The form `composite_f32` has the same inputs and rounds them to f32 first.
  In Python, one call takes all the parts and gives the section of the whole.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `parts` | `Sequence[Part]` | none | the parts to add, in any order | at least one part; the weighted area must be greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Section` (see [`rectangle`](#rectangle) for the fields). Plastic fields can be `None` where no closed form exists.

  `Part` is a frozen dataclass: `shape` (a `ShapeKind` value), `params` (the inputs of that shape, in the order of its function, at most 6), `dx` and `dy` (the move of the part, L), `angle` (the turn of the part in radians, counterclockwise) and `weight` (1 for solid, -1 for a hole, or a ratio for another material; default 1.0). `ShapeKind` is an `IntEnum` with one member for each basic shape, for example `RECTANGLE`, `CIRCLE` and `I_SHAPE`.

- **Errors:**
  - `ZeroAreaError` (also `ValueError`): There is no part, or the weighted area is not greater than 0. Correct: Add a part, or give less negative weights.
  - `InvalidInputError` (also `ValueError`): `dx`, `dy` or `angle` is NaN or infinite, or `weight` is NaN, infinite or 0, or a part has bad shape inputs. Correct: Give finite numbers and a weight that is not 0.
  - `OutOfRangeError` (also `ArithmeticError`): A result is out of range. Correct: Use smaller or less extreme values.
  - `ValueError`: A part has more than 6 values in `params`. Correct: Give at most 6 values.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.composite(
      [
          sections.Part(sections.ShapeKind.RECTANGLE, [100.0, 20.0]),
          sections.Part(sections.ShapeKind.RECTANGLE, [20.0, 100.0], dy=60.0),
      ]
  )
  print(f"area: {result.area:.2f}")
  print(f"ixx: {result.ixx:.2f}")
  ```

  It prints:

  ```text
  area: 4000.00
  ixx: 11733333.33
  ```

- **Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.


### `shift`

- **In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:** `shift(moments: Moments, area: float, dx: float, dy: float) -> Moments`
  The form `shift_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `moments` | `Moments` | L⁴ | the moments about the centroid axes | finite numbers |
  | `area` | `float` | L² | the area of the shape, in unit^2 | none |
  | `dx` | `float` | L | the distance between the new axes and the centroid, in your length unit | none |
  | `dy` | `float` | L | the distance between the new axes and the centroid, in your length unit | none |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Moments`: a new object with the fields `ixx`, `iyy` and `ixy` (L⁴), about the new axes.

  `Moments` is a frozen dataclass with three float fields: `ixx`, `iyy` and `ixy`, all in L⁴.

- **Errors:**
  - None. This function does not check its inputs. A NaN or infinite input gives a NaN or infinite field.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.shift(
      sections.Moments(ixx=1000000.0, iyy=500000.0, ixy=200000.0), 2000.0, 10.0, 20.0
  )
  print(f"ixx: {result.ixx:.2f}")
  print(f"iyy: {result.iyy:.2f}")
  print(f"ixy: {result.ixy:.2f}")
  ```

  It prints:

  ```text
  ixx: 1800000.00
  iyy: 700000.00
  ixy: 600000.00
  ```

- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `rotate`

- **In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:** `rotate(moments: Moments, angle: float) -> Moments`
  The form `rotate_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `moments` | `Moments` | L⁴ | the moments about the centroid axes | finite numbers |
  | `angle` | `float` | radians | the turn of the axes, in radians, counterclockwise | none |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Moments`: a new object with the fields `ixx`, `iyy` and `ixy` (L⁴), about the new axes.
- **Errors:**
  - None. This function does not check its inputs. A NaN or infinite input gives a NaN or infinite field.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.rotate(sections.Moments(ixx=1000000.0, iyy=500000.0, ixy=200000.0), 0.5)
  print(f"ixx: {result.ixx:.2f}")
  print(f"iyy: {result.iyy:.2f}")
  print(f"ixy: {result.ixy:.2f}")
  ```

  It prints:

  ```text
  ixx: 716781.38
  iyy: 783218.62
  ixy: 318428.21
  ```

- **Method:** It applies the tensor rotation formulas.

### `principal`

- **In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:** `principal(moments: Moments) -> Principal`
  The form `principal_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `moments` | `Moments` | L⁴ | the moments about the centroid axes | finite numbers |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A `Principal`: a frozen dataclass with `i1` (the larger moment, L⁴), `i2` (the smaller moment, L⁴) and `theta` (radians, from the x axis to the axis of `i1`, in the range (-π/2, π/2]).
- **Errors:**
  - None. This function does not check its inputs. A NaN or infinite input gives a NaN or infinite field.
- **Example:**

  ```python
  import pyrmathsections as sections

  result = sections.principal(sections.Moments(ixx=1000000.0, iyy=500000.0, ixy=200000.0))
  print(f"i1: {result.i1:.4f}")
  print(f"i2: {result.i2:.4f}")
  print(f"theta: {result.theta:.4f}")
  ```

  It prints:

  ```text
  i1: 1070156.2119
  i2: 429843.7881
  theta: -0.3374
  ```

- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.


### `torsion_circle`

- **In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:** `torsion_circle(diameter: float) -> float`
  The form `torsion_circle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | L | the width of the bar | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A Python `float`: the torsion constant, in L⁴.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - `OutOfRangeError` (also `ArithmeticError`): A result is outside the range of the number type. Correct: Use smaller or less extreme values.
  - Details: `diameter` is not a finite number greater than 0 (`InvalidInputError`), or the result is out of range (`OutOfRangeError`).
- **Example:**

  ```python
  import pyrmathsections as sections

  value = sections.torsion_circle(100.0)
  print(f"value: {value:.4f}")
  ```

  It prints:

  ```text
  value: 9817477.0425
  ```

- **Method:** It uses the exact formula for a circle.

### `torsion_hollow_circle`

- **In plain words:** Tells you how well a round pipe resists twisting.

- **Call:** `torsion_hollow_circle(diameter: float, thickness: float) -> float`
  The form `torsion_hollow_circle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | L | the outer width | It must be a finite number greater than 0 |
  | `thickness` | `float` | L | the wall | less than half of `diameter`. It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A Python `float`: the torsion constant, in L⁴.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - `OutOfRangeError` (also `ArithmeticError`): A result is outside the range of the number type. Correct: Use smaller or less extreme values.
  - Details: An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`InvalidInputError`), or the result is out of range (`OutOfRangeError`).
- **Example:**

  ```python
  import pyrmathsections as sections

  value = sections.torsion_hollow_circle(100.0, 10.0)
  print(f"value: {value:.4f}")
  ```

  It prints:

  ```text
  value: 5796238.4459
  ```

- **Method:** It uses the exact formula for a ring.

### `torsion_ellipse`

- **In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:** `torsion_ellipse(width: float, height: float) -> float`
  The form `torsion_ellipse_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `width` | `float` | L | the full size along x | It must be a finite number greater than 0 |
  | `height` | `float` | L | the full size along y | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A Python `float`: the torsion constant, in L⁴.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - `OutOfRangeError` (also `ArithmeticError`): A result is outside the range of the number type. Correct: Use smaller or less extreme values.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`), or the result is out of range (`OutOfRangeError`).
- **Example:**

  ```python
  import pyrmathsections as sections

  value = sections.torsion_ellipse(100.0, 60.0)
  print(f"value: {value:.4f}")
  ```

  It prints:

  ```text
  value: 3118492.7076
  ```

- **Method:** It uses the exact formula for an ellipse.

### `torsion_equilateral_triangle`

- **In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:** `torsion_equilateral_triangle(side: float) -> float`
  The form `torsion_equilateral_triangle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `side` | `float` | L | the length of one side | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A Python `float`: the torsion constant, in L⁴.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - `OutOfRangeError` (also `ArithmeticError`): A result is outside the range of the number type. Correct: Use smaller or less extreme values.
  - Details: `side` is not a finite number greater than 0 (`InvalidInputError`), or the result is out of range (`OutOfRangeError`).
- **Example:**

  ```python
  import pyrmathsections as sections

  value = sections.torsion_equilateral_triangle(100.0)
  print(f"value: {value:.4f}")
  ```

  It prints:

  ```text
  value: 2165063.5095
  ```

- **Method:** It uses the exact formula for an equilateral triangle.

### `torsion_rectangle`

- **In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:** `torsion_rectangle(width: float, height: float) -> float`
  The form `torsion_rectangle_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `width` | `float` | L | one side | It must be a finite number greater than 0 |
  | `height` | `float` | L | the other side | It must be a finite number greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A Python `float`: the torsion constant, in L⁴.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - `OutOfRangeError` (also `ArithmeticError`): A result is outside the range of the number type. Correct: Use smaller or less extreme values.
  - Details: An input is not a finite number greater than 0 (`InvalidInputError`), or the result is out of range (`OutOfRangeError`).
- **Example:**

  ```python
  import pyrmathsections as sections

  value = sections.torsion_rectangle(100.0, 60.0)
  print(f"value: {value:.4f}")
  ```

  It prints:

  ```text
  value: 4506019.4475
  ```

- **Method:** It sums an exact series.

### `torsion_thin_wall_closed`

- **In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:** `torsion_thin_wall_closed(enclosed_area: float, segments: Sequence[tuple[float, float]]) -> float`
  The form `torsion_thin_wall_closed_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `enclosed_area` | `float` | L² | the area inside the wall midline, in unit^2 | finite and greater than 0 |
  | `segments` | `Sequence[tuple[float, float]]` | L | a list of `[length, thickness]` pairs for the wall pieces, in your length unit | The list must not be empty. Each number is finite and greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A Python `float`: the torsion constant, in L⁴.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - `OutOfRangeError` (also `ArithmeticError`): A result is outside the range of the number type. Correct: Use smaller or less extreme values.
  - Details: `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`InvalidInputError`), or the result is not finite or is 0 (`OutOfRangeError`). The library does not check that the wall is thin or closed.
- **Example:**

  ```python
  import pyrmathsections as sections

  value = sections.torsion_thin_wall_closed(5000.0, [(100.0, 2.0), (50.0, 3.0)])
  print(f"value: {value:.4f}")
  ```

  It prints:

  ```text
  value: 1500000.0000
  ```

- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `torsion_thin_wall_open_approx`

- **In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:** `torsion_thin_wall_open_approx(segments: Sequence[tuple[float, float]]) -> float`
  The form `torsion_thin_wall_open_approx_f32` has the same inputs and rounds them to f32 first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `segments` | `Sequence[tuple[float, float]]` | L | a list of `[length, thickness]` pairs for the strips, in your length unit | The list must not be empty. Each number is finite and greater than 0 |

  L means one length unit. Use the same unit for all inputs.

- **Result:** A Python `float`: the torsion constant, in L⁴.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input breaks a limit of the table above. Correct: Check each input against the table.
  - `OutOfRangeError` (also `ArithmeticError`): A result is outside the range of the number type. Correct: Use smaller or less extreme values.
  - Details: `segments` is empty or holds a bad number (`InvalidInputError`), or the result is not finite or is 0 (`OutOfRangeError`). The library does not check that the strips are thin.
- **Example:**

  ```python
  import pyrmathsections as sections

  value = sections.torsion_thin_wall_open_approx([(100.0, 2.0), (50.0, 3.0)])
  print(f"value: {value:.4f}")
  ```

  It prints:

  ```text
  value: 716.6667
  ```

- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

The Rust crate has more items than this package. The Python functions above return a whole `Section` in one call, so the Rust getters, the batch functions and the `Composite` methods have no Python form. The functions of the Rust crate that Python does not have are these:

Not in this language: Shape::section, hape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::add, Composite::section, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel

## Errors

A failed call raises a subclass of `SectionsError`.

- `InvalidInputError` (also a `ValueError`): an input breaks a geometry constraint.
- `TooFewVerticesError` (also a `ValueError`): a polygon has fewer than three vertices.
- `ZeroAreaError` (also a `ValueError`): a polygon has zero area, or a composite has nonpositive weighted area.
- `OutOfRangeError` (also an `ArithmeticError`): a result is outside the floating point range.
- `LibraryNotFoundError` (an `OSError`): the native library did not load.

An error has the attributes `status`, `status_name`, `name`, `reason` and `count`.
Catch the error that you expect, and read its attributes:

```python
import pyrmathsections as sections

try:
    sections.polygon([(0.0, 0.0), (1.0, 0.0)])
except sections.TooFewVerticesError as error:
    print(f"status_name: {error.status_name}")
    print(f"count: {error.count}")
    print(f"reason: {error.reason!r}")
```

The program prints these lines:

```text
status_name: too_few_vertices
count: 2
reason: ''
```

The [Python guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/python.md) describes how the package loads its native library.

## Number types

- Arguments and results are Python `float`. The sides count of `regular_polygon` is an `int`.
- The `_f32` form of a function rounds its inputs to f32, does the work in f32 and returns exact Python floats.
- A polygon is a sequence of `(x, y)` pairs.

```python
import pyrmathsections as sections

exact = sections.circle(0.1)
rounded = sections.circle_f32(0.1)
print(f"same area: {exact.area == rounded.area}")
print(f"type: {type(rounded.area).__name__}")
```

The program prints these lines:

```text
same area: False
type: float
```

## Accuracy

The validation report compares 29 reference sets, each at f64 and at f32.
Each result is compared with a value that is calculated at 60 digits, with a second calculation that does not use the closed form, and with properties such as the parallel axis rule.
The largest error is 0.1788 of the allowed error for f64 and 0.2115 for f32. The allowed error is 1.
Read the [validation report](https://github.com/ricemath/ricemath-sections/blob/main/docs/validation-report.json) for the numbers.

## Release notes

Newest first. Read the [full list of changes](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

### Python 0.1.1 - 2026-12-11

- The Python package is `pyrmathsections` on PyPI. The module has the same name.
- It gives every shape, the polygon functions, the composite section and the torsion constants of the Rust library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
