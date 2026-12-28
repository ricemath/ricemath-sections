# ricemath-sections for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sections/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sections/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sections/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sections/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

Use the module `ricemath_sections` and `iso_c_binding`. Each function below calls the C library: the name is `rm_sections_<name>`, and each function returns an integer status (zero means success). Each shape and calculation function has a double form and an `_f32` form (single precision). The torsion, transform and polygon functions are in the same module.

## Example

This complete program uses the module, calls three functions, prints the results and shows how an error is read. It is also in `fortran/example/rectangle.f90`.

```fortran
! A rectangle 3 wide and 1 high: print its area and moments, then a bad-input code.
program rectangle
  use, intrinsic :: iso_c_binding
  use ricemath_sections
  implicit none
  type(rm_sections_section) :: s
  type(rm_sections_error_detail) :: d
  integer(c_int32_t) :: st

  st = rm_sections_rectangle(3.0_c_double, 1.0_c_double, s)
  if (st /= 0) error stop 'rectangle failed'
  print '(a,f8.4)', 'area = ', s%area
  print '(a,f8.4)', 'ixx  = ', s%ixx
  print '(a,f8.4)', 'iyy  = ', s%iyy

  st = rm_sections_rectangle(-1.0_c_double, 1.0_c_double, s, d)
  print '(a,a)', 'error: ', rm_kind_name(st)
  print '(a,i0)', 'argument position: ', rm_position(st)
  print '(a,a)', 'reason: ', rm_detail_reason(d)
end program rectangle
```

Output:

```text
area =   3.0000
ixx  =   0.2500
iyy  =   2.2500
error: invalid_input
argument position: 0
reason: must be finite and greater than 0
```

To compile and run it, build the C library once from the repository root, then compile the module and the program together:

```sh
cargo build --release -p ricemath-sections-capi
mkdir -p build
gfortran -std=f2018 -Wall -Jbuild -Ibuild fortran/src/ricemath_sections.f90 fortran/example/rectangle.f90 \
  target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o build/rectangle
./build/rectangle
```

The check `tools/check_fortran_example.py` compiles this program, runs it and compares its output with the block above.

## Functions

### polygon_plastic

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

`status = rm_sections_polygon_plastic(xy, count, out, detail)`

**Inputs:**

- `xy` (real(c_double)): the corner points as x1, y1, x2, y2, and so on, in one length unit, listed in order along the edge. Each coordinate must be finite. The last point joins to the first point by itself.
- `count` (integer(c_size_t)): the number of points, as `int(n, c_size_t)`. It must be at least 3.

**Result:** `out` is `rm_sections_plastic`: the plastic section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`).

### polygon

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

`status = rm_sections_polygon(xy, count, out, detail)`

**Inputs:**

- `xy` (real(c_double)): the corner points as x1, y1, x2, y2, and so on, in one length unit, listed in order along the edge. Each coordinate must be finite. The last point joins to the first point by itself.
- `count` (integer(c_size_t)): the number of points, as `int(n, c_size_t)`. It must be at least 3.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`). The library does not check that the edges cross.

### torsion_circle

**In plain words:** Tells you how well a solid round bar resists twisting.

`status = rm_sections_torsion_circle(diameter, out, detail)`

**Inputs:**

- `diameter` (real(c_double)): the width of the bar; a length. It must be a finite number greater than 0.

**Result:** `out` is a `real(c_double)`: the torsion constant. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** `diameter` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

### torsion_ellipse

**In plain words:** Tells you how well a solid oval bar resists twisting.

`status = rm_sections_torsion_ellipse(width, height, out, detail)`

**Inputs:**

- `width` (real(c_double)): the full size along x; a length. It must be a finite number greater than 0.
- `height` (real(c_double)): the full size along y; a length. It must be a finite number greater than 0.

**Result:** `out` is a `real(c_double)`: the torsion constant. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

### torsion_equilateral_triangle

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

`status = rm_sections_torsion_equilateral_triangle(side, out, detail)`

**Inputs:**

- `side` (real(c_double)): the length of one side; a length. It must be a finite number greater than 0.

**Result:** `out` is a `real(c_double)`: the torsion constant. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** `side` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

### torsion_hollow_circle

**In plain words:** Tells you how well a round pipe resists twisting.

`status = rm_sections_torsion_hollow_circle(diameter, thickness, out, detail)`

**Inputs:**

- `diameter` (real(c_double)): the outer width; a length. It must be a finite number greater than 0.
- `thickness` (real(c_double)): the wall; less than half of `diameter`; a length. It must be a finite number greater than 0.

**Result:** `out` is a `real(c_double)`: the torsion constant. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`InvalidInput`), or the result is out of range (`OutOfRange`).

### torsion_rectangle

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

`status = rm_sections_torsion_rectangle(width, height, out, detail)`

**Inputs:**

- `width` (real(c_double)): one side; a length. It must be a finite number greater than 0.
- `height` (real(c_double)): the other side; a length. It must be a finite number greater than 0.

**Result:** `out` is a `real(c_double)`: the torsion constant. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

### torsion_thin_wall_closed

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

`status = rm_sections_torsion_thin_wall_closed(enclosed_area, segments, count, out, detail)`

**Inputs:**

- `enclosed_area` (real(c_double)): the area inside the wall midline, in unit^2; finite and greater than 0.
- `segments` (real(c_double)): a list of `[length, thickness]` pairs for the wall pieces, in your length unit. The list must not be empty. Each number is finite and greater than 0.
- `count` (integer(c_size_t)): the number of points, as `int(n, c_size_t)`. It must be at least 3.

**Result:** `out` is a `real(c_double)`: the torsion constant. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the wall is thin or closed.

### torsion_thin_wall_open_approx

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

`status = rm_sections_torsion_thin_wall_open_approx(segments, count, out, detail)`

**Inputs:**

- `segments` (real(c_double)): a list of `[length, thickness]` pairs for the strips, in your length unit. The list must not be empty. Each number is finite and greater than 0.
- `count` (integer(c_size_t)): the number of points, as `int(n, c_size_t)`. It must be at least 3.

**Result:** `out` is a `real(c_double)`: the torsion constant. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the strips are thin.

### principal

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

`status = rm_sections_principal(ixx, iyy, ixy, out, detail)`

**Inputs:**

- `ixx` (real(c_double)): the second moment about the x axis, in unit^4. Use a finite number.
- `iyy` (real(c_double)): the second moment about the y axis, in unit^4. Use a finite number.
- `ixy` (real(c_double)): the product of inertia, in unit^4. Use a finite number.

**Result:** `out` is `rm_sections_principal`: the larger moment `i1`, the smaller moment `i2` and the angle `theta` in radians. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

**With an uncertainty:** `status = rm_sections_principal_u(ixx, iyy, ixy, out, detail, corr)` takes a `measured` (value and `std_dev`) for each input. `out` is a `principal_u` with `i1`, `i2` and `theta`, each a `measured_out` with `value`, `std_dev`, `note` and `grad`. Read the note of each output: status 0 does not mean note 0. A `std_dev` that is negative, infinite or NaN gives an error. `detail` and `corr` are optional. This procedure has its own name, because the name `rm_sections_principal` is also the name of the result type.

### rotate

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

`status = rm_sections_rotate(ixx, iyy, ixy, angle, out, detail)`

**Inputs:**

- `ixx` (real(c_double)): the second moment about the x axis, in unit^4. Use a finite number.
- `iyy` (real(c_double)): the second moment about the y axis, in unit^4. Use a finite number.
- `ixy` (real(c_double)): the product of inertia, in unit^4. Use a finite number.
- `angle` (real(c_double)): the turn of the axes, in radians, counterclockwise.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

### shift

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

`status = rm_sections_shift(ixx, iyy, ixy, area, dx, dy, out, detail)`

**Inputs:**

- `ixx` (real(c_double)): the second moment about the x axis, in unit^4. Use a finite number.
- `iyy` (real(c_double)): the second moment about the y axis, in unit^4. Use a finite number.
- `ixy` (real(c_double)): the product of inertia, in unit^4. Use a finite number.
- `area` (real(c_double)): the area of the shape, in unit^2.
- `dx` (real(c_double)): the distance between the new axes and the centroid, in your length unit.
- `dy` (real(c_double)): the distance between the new axes and the centroid, in your length unit.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

### angle

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

`status = rm_sections_angle(leg_x, leg_y, thickness, out, detail)`

**Inputs:**

- `leg_x` (real(c_double)): the length of the leg along x, with the corner; a length. It must be a finite number greater than 0.
- `leg_y` (real(c_double)): the length of the leg along y, with the corner; a length. It must be a finite number greater than 0.
- `thickness` (real(c_double)): the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`.

### angle_equal

**In plain words:** Makes an L-shaped angle with two equal legs.

`status = rm_sections_angle_equal(leg, thickness, out, detail)`

**Inputs:**

- `leg` (real(c_double)): the length of each leg, with the corner; a length. It must be a finite number greater than 0.
- `thickness` (real(c_double)): the thickness; less than `leg`; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`.

### angle_filleted

**In plain words:** Makes an angle with one rounded inside corner.

`status = rm_sections_angle_filleted(leg_x, leg_y, thickness, root_radius, out, detail)`

Inputs: leg_x leg_y thickness root_radius. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 6.0_c_double, 10.0_c_double, 1.0_c_double, 0.25_c_double return area 15.01341261 and status zero.

### z_shape

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

`status = rm_sections_z_shape(depth, flange_width, flange_thickness, web_thickness, out, detail)`

**Inputs:**

- `depth` (real(c_double)): the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width` (real(c_double)): the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness` (real(c_double)): the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness` (real(c_double)): the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

### circle

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

`status = rm_sections_circle(diameter, out, detail)`

**Inputs:**

- `diameter` (real(c_double)): the width of the circle; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).

### hollow_circle

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

`status = rm_sections_hollow_circle(diameter, thickness, out, detail)`

**Inputs:**

- `diameter` (real(c_double)): the outer width; a length. It must be a finite number greater than 0.
- `thickness` (real(c_double)): the wall; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`.

### rectangle

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

`status = rm_sections_rectangle(width, height, out, detail)`

**Inputs:**

- `width` (real(c_double)): the size along x; a length. It must be a finite number greater than 0.
- `height` (real(c_double)): the size along y; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).

### channel

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

`status = rm_sections_channel(depth, flange_width, flange_thickness, web_thickness, out, detail)`

**Inputs:**

- `depth` (real(c_double)): the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width` (real(c_double)): the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness` (real(c_double)): the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness` (real(c_double)): the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

### channel_filleted

**In plain words:** Makes a channel with two rounded inside corners.

`status = rm_sections_channel_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness root_radius. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.25_c_double return area 16.02682523 and status zero.

### channel_tapered

**In plain words:** Makes a channel with flanges that thicken toward the web.

`status = rm_sections_channel_tapered(depth, flange_width, flange_thickness, web_thickness, slope, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness slope. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.1_c_double return area 19.025 and status zero.

### tee

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

`status = rm_sections_tee(depth, flange_width, flange_thickness, web_thickness, out, detail)`

**Inputs:**

- `depth` (real(c_double)): the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width` (real(c_double)): the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness` (real(c_double)): the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0.
- `web_thickness` (real(c_double)): the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`.

### tee_filleted

**In plain words:** Makes a tee with two rounded corners below the flange.

`status = rm_sections_tee_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness root_radius. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.25_c_double return area 10.52682523 and status zero.

### circular_sector

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

`status = rm_sections_circular_sector(radius, half_angle, out, detail)`

**Inputs:**

- `radius` (real(c_double)): the radius; a length. It must be a finite number greater than 0.
- `half_angle` (real(c_double)): half of the opening angle, in radians; greater than 0 and not more than pi.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.

### semicircle

**In plain words:** Makes a half disc. Use it for half of a round bar.

`status = rm_sections_semicircle(diameter, out, detail)`

**Inputs:**

- `diameter` (real(c_double)): the width of the full circle; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).

### composite

**In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

`status = rm_sections_composite(parts, count, out, detail)`

**Inputs:**

- `parts` (type(rm_sections_part)): an array of `rm_sections_part` records. Each record has a shape code `shape`, six parameters `params`, the offsets `dx` and `dy`, an `angle` and a `weight`.
- `count` (integer(c_size_t)): the number of points, as `int(n, c_size_t)`. It must be at least 3.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** It never fails. Asking for `section` before you add a part gives `ZeroArea`.

### ellipse

**In plain words:** Makes a solid oval. Use it for an oval bar.

`status = rm_sections_ellipse(width, height, out, detail)`

**Inputs:**

- `width` (real(c_double)): the full size along x; a length. It must be a finite number greater than 0.
- `height` (real(c_double)): the full size along y; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).

### hollow_ellipse

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

`status = rm_sections_hollow_ellipse(width, height, inner_width, inner_height, out, detail)`

**Inputs:**

- `width` (real(c_double)): the outer size along x; a length. It must be a finite number greater than 0.
- `height` (real(c_double)): the outer size along y; a length. It must be a finite number greater than 0.
- `inner_width` (real(c_double)): the inner size along x; less than `width`; a length. It must be a finite number greater than 0.
- `inner_height` (real(c_double)): the inner size along y; less than `height`; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size.

### hollow_rectangle

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

`status = rm_sections_hollow_rectangle(width, height, thickness, out, detail)`

**Inputs:**

- `width` (real(c_double)): the outer size along x; a length. It must be a finite number greater than 0.
- `height` (real(c_double)): the outer size along y; a length. It must be a finite number greater than 0.
- `thickness` (real(c_double)): the wall; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height.

### hollow_rectangle_rounded

**In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

`status = rm_sections_hollow_rectangle_rounded(width, height, thickness, outer_radius, out, detail)`

Inputs: width height thickness outer_radius. Use one length unit for all dimensions. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians.

Errors: Dimensions must be finite and positive. The outer radius must be greater than the wall thickness and less than half the width and half the height. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 4.0_c_double, 6.0_c_double, 1.0_c_double, 1.5_c_double return area 14.28318531 and status zero.

### i_shape

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

`status = rm_sections_i_shape(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness, out, detail)`

**Inputs:**

- `depth` (real(c_double)): the total height; a length. It must be a finite number greater than 0.
- `top_width` (real(c_double)): the top flange width; a length. It must be a finite number greater than 0.
- `top_thickness` (real(c_double)): the top flange thickness; a length. It must be a finite number greater than 0.
- `bottom_width` (real(c_double)): the bottom flange width; a length. It must be a finite number greater than 0.
- `bottom_thickness` (real(c_double)): the bottom flange thickness; a length. It must be a finite number greater than 0.
- `web_thickness` (real(c_double)): the web thickness; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width.

### i_shape_symmetric

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

`status = rm_sections_i_shape_symmetric(depth, flange_width, flange_thickness, web_thickness, out, detail)`

**Inputs:**

- `depth` (real(c_double)): the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width` (real(c_double)): the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness` (real(c_double)): the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness` (real(c_double)): the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

### i_shape_symmetric_filleted

**In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

`status = rm_sections_i_shape_symmetric_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness root_radius. Use one length unit for all dimensions. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians.

Errors: Dimensions must be finite and positive. The radius must be finite and nonnegative, and the corners must fit within the flange and web. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.75_c_double return area 16.48285413 and status zero.

### i_shape_symmetric_tapered

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

`status = rm_sections_i_shape_symmetric_tapered(depth, flange_width, flange_thickness, web_thickness, slope, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness slope. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.1_c_double return area 17.5125 and status zero.

### circular_segment

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

`status = rm_sections_circular_segment(radius, half_angle, out, detail)`

**Inputs:**

- `radius` (real(c_double)): the radius; a length. It must be a finite number greater than 0.
- `half_angle` (real(c_double)): half of the angle that the cut spans, in radians; greater than 0 and not more than pi.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.

### regular_polygon

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

`status = rm_sections_regular_polygon(sides, circumradius, out, detail)`

**Inputs:**

- `sides` (integer(c_int32_t)): the number of sides, a whole number of 3 or more.
- `circumradius` (real(c_double)): the distance from the middle to a corner; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3.

### trapezoid

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

`status = rm_sections_trapezoid(bottom_width, top_width, height, out, detail)`

**Inputs:**

- `bottom_width` (real(c_double)): the bottom edge; a length. It must be a finite number greater than 0.
- `top_width` (real(c_double)): the top edge; a length. It must be a finite number greater than 0.
- `height` (real(c_double)): the height; a length. It must be a finite number greater than 0.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: bottom_width, top_width, height).

### triangle

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

`status = rm_sections_triangle(base, height, apex_offset, out, detail)`

**Inputs:**

- `base` (real(c_double)): the bottom edge; a length. It must be a finite number greater than 0.
- `height` (real(c_double)): the height; a length. It must be a finite number greater than 0.
- `apex_offset` (real(c_double)): the sideways position of the top point; any finite number.

**Result:** `out` is `rm_sections_section` (use `rm_sections_section_f32` for the `_f32` form): the 24 section properties. Status zero means success; otherwise `out` is unchanged. `detail` is optional.

**Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite.

Not in this language: `Shape::section`, `Angle::leg_x`, `Angle::leg_y`, `Angle::thickness`, `Angle::shear_centre`, `ZShape::depth`, `ZShape::flange_width`, `ZShape::flange_thickness`, `ZShape::web_thickness`, `ZShape::shear_centre`, `ZShape::warping_constant`, `Circle::diameter`, `HollowCircle::diameter`, `HollowCircle::thickness`, `Rectangle::width`, `Rectangle::height`, `Channel::shear_centre_x`, `Channel::warping_constant`, `Tee::shear_centre_y`, `CircularSector::annular`, `CircularSector::inner_radius`, `CircularSector::radius`, `CircularSector::half_angle`, `Semicircle::diameter`, `Composite::add`, `Composite::section`, `IShape::shear_centre_y`, `IShape::warping_constant`, `IShape::root_radius`, `IShape::depth`, `IShape::top_width`, `IShape::top_thickness`, `IShape::bottom_width`, `IShape::bottom_thickness`, `IShape::web_thickness`, `CircularSegment::radius`, `CircularSegment::half_angle`, `polygon_batch`, `rectangle_batch`, `batch_kernel`.

## Examples

The page test `fortran/test/page.f90` runs each example below and checks its output.

### Example: a basic shape

```fortran
type(rm_sections_section) :: s
integer(c_int32_t) :: st
st = rm_sections_rectangle(4.0_c_double, 6.0_c_double, s)
print '(a,i0,a,f0.6,a,f0.6)', 'rectangle: status ', st, ' area ', s%area, ' ixx ', s%ixx
```

Output:

```text
rectangle: status 0 area 24.000000 ixx 72.000000
```

### Example: the torsion functions

```fortran
real(c_double) :: j
integer(c_int32_t) :: st
st = rm_sections_torsion_circle(2.0_c_double, j)
print '(a,i0,a,f0.6)', 'torsion_circle: status ', st, ' j ', j
st = rm_sections_torsion_hollow_circle(2.0_c_double, 0.5_c_double, j)
print '(a,i0,a,f0.6)', 'torsion_hollow_circle: status ', st, ' j ', j
st = rm_sections_torsion_ellipse(4.0_c_double, 2.0_c_double, j)
print '(a,i0,a,f0.6)', 'torsion_ellipse: status ', st, ' j ', j
st = rm_sections_torsion_equilateral_triangle(2.0_c_double, j)
print '(a,i0,a,f0.6)', 'torsion_equilateral_triangle: status ', st, ' j ', j
```

Output:

```text
torsion_circle: status 0 j 1.570796
torsion_hollow_circle: status 0 j 1.472622
torsion_ellipse: status 0 j 5.026548
torsion_equilateral_triangle: status 0 j .346410
```

### Example: shift and rotate

```fortran
type(rm_sections_moments) :: m
integer(c_int32_t) :: st
st = rm_sections_shift(10.0_c_double, 20.0_c_double, 0.0_c_double, 4.0_c_double, &
                       1.0_c_double, 2.0_c_double, m)
print '(a,i0,3(a,f0.6))', 'shift: status ', st, ' ixx ', m%ixx, ' iyy ', m%iyy, ' ixy ', m%ixy
st = rm_sections_rotate(10.0_c_double, 20.0_c_double, 0.0_c_double, pi / 2.0_c_double, m)
print '(a,i0,3(a,f0.6))', 'rotate: status ', st, ' ixx ', m%ixx, ' iyy ', m%iyy, ' ixy ', abs(m%ixy)
```

Here `pi` is 3.14159265358979323846 as a `real(c_double)` constant.

Output:

```text
shift: status 0 ixx 26.000000 iyy 24.000000 ixy 8.000000
rotate: status 0 ixx 20.000000 iyy 10.000000 ixy .000000
```

### Uncertainty (optional)

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

This section is for a caller who has a measured number with a standard deviation. Plain calls do not change.

Plain call and uncertain call side by side:

```fortran
st = rm_sections_torsion_rectangle(6.0_c_double, 4.0_c_double, j)
st = rm_sections_torsion_rectangle(measured(6.0_c_double, 0.1_c_double), &
                                   measured(4.0_c_double, 0.1_c_double), out)
```

The name is the same: the plain procedure is a specific procedure of the generic. `out` is a `measured_out` with `value`, `std_dev`, `note` and `grad`. The optional argument `corr` takes the correlation matrix.

How to read the note: status 0 does not mean `out%note` is 0. `rm_note_kind(out%note)` is `RM_NOTE_NEAR_LIMIT` when an input is within 2 standard deviations of its limit; this is not an error, and `rm_note_input` gives the position of the input (from 0). `rm_note_text(out%note)` gives the text. A std_dev that is negative, infinite or NaN gives an error that names std_dev.

Plain calls do not change.

## Release notes

### Fortran 0.1.2

- Each function that the Fortran module has now has a section with its call, inputs, result and errors.
- A line names the functions that this language does not have.
- No change to the functions or their results.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
