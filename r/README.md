# ricemathsections

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

It is for R users who do structural and mechanical engineering and science calculations.

## Install

You need R, a C compiler and the C library of this project (`libricemath_sections_capi.a`). Build the library once, then install the package from the `r` folder of the source:

```sh
git clone https://github.com/ricemath/ricemath-sections
cd ricemath-sections
cargo build --release -p ricemath-sections-capi
R CMD INSTALL r
```

To use a library in another place, set `RICEMATH_SECTIONS_INCLUDE` (the folder of the header) and `RICEMATH_SECTIONS_STATIC` (the library file) before you run `R CMD INSTALL`.

## Quick start

```r
library(ricemathsections)

s <- rectangle(100, 200)
cat("area:", s$area, "\n")
cat("ixx:", s$ixx, "\n")
cat("zx_top:", s$zx_top, "\n")
```

```text
area: 20000
ixx: 66666667
zx_top: 666666.7
```

Use one length unit for all inputs. The area is in unit^2, the moduli are in unit^3 and the second moments are in unit^4. Angles are in radians.

## Errors

A function signals an R error of class `ricemath_sections_error` when an input breaks a rule. R does not stop: use `tryCatch` to handle it. The error has these fields:

| Field | Meaning |
|---|---|
| `status` | The status code of the C library. |
| `kind` | Error kind: 1 invalid input, 2 too few vertices, 3 zero area, 4 out of range. |
| `kind_name` | The name of the error kind. |
| `position` | The place of the bad input, counted from 0, or `NA`. |
| `field` | The name of the input, or an empty string. |
| `reason` | The rule that failed, or an empty string. |

```r
r <- tryCatch(rectangle(-100, 200), ricemath_sections_error = function(e) e)
cat("kind:", r$kind_name, "\n")
cat("field:", r$field, "\n")
cat("reason:", r$reason, "\n")
```

```text
kind: invalid_input
field: width
reason: must be finite and greater than 0
```

Catch `ricemath_sections_error` to handle all geometry errors. Argument errors of R, such as text instead of a number, are ordinary R errors.

## Functions

Each shape function returns a named list. Each torsion function returns one number. The functions `shift`, `rotate` and `principal` take the moments list that a shape function returns.

### `angle`

Call: `angle(leg_x, leg_y, thickness)`

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

**Inputs:**
- `leg_x`: the length of the leg along x, with the corner; a length. It must be a finite number greater than 0.
- `leg_y`: the length of the leg along y, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`.

### `angle_equal`

Call: `angle_equal(leg, thickness)`

**In plain words:** Makes an L-shaped angle with two equal legs.

**Inputs:**
- `leg`: the length of each leg, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness; less than `leg`; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`.

### `channel`

Call: `channel(depth, flange_width, flange_thickness, web_thickness)`

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

### `circle`

Call: `circle(diameter)`

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

**Inputs:**
- `diameter`: the width of the circle; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).

### `circular_sector`

Call: `circular_sector(radius, half_angle)`

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

**Inputs:**
- `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the opening angle, in radians; greater than 0 and not more than pi.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.

### `circular_segment`

Call: `circular_segment(radius, half_angle)`

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

**Inputs:**
- `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the angle that the cut spans, in radians; greater than 0 and not more than pi.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.

### `composite`

Call: `composite(parts)`

**In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

**Inputs:**
- None.

**Result:** An empty `Composite`.

**It fails when:** It never fails. Asking for `section` before you add a part gives `ZeroArea`.

### `ellipse`

Call: `ellipse(width, height)`

**In plain words:** Makes a solid oval. Use it for an oval bar.

**Inputs:**
- `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).

### `hollow_circle`

Call: `hollow_circle(diameter, thickness)`

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

**Inputs:**
- `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `diameter`.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`.

### `hollow_ellipse`

Call: `hollow_ellipse(width, height, inner_width, inner_height)`

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `inner_width`: the inner size along x; less than `width`; a length. It must be a finite number greater than 0.
- `inner_height`: the inner size along y; less than `height`; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size.

### `hollow_rectangle`

Call: `hollow_rectangle(width, height, thickness)`

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `width` and less than half of `height`.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height.

### `i_shape`

Call: `i_shape(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness)`

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

**Inputs:**
- `depth`: the total height; a length. It must be a finite number greater than 0.
- `top_width`: the top flange width; a length. It must be a finite number greater than 0.
- `top_thickness`: the top flange thickness; a length. It must be a finite number greater than 0.
- `bottom_width`: the bottom flange width; a length. It must be a finite number greater than 0.
- `bottom_thickness`: the bottom flange thickness; a length. It must be a finite number greater than 0.
- `web_thickness`: the web thickness; a length. It must be a finite number greater than 0.
- The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width.

### `i_shape_symmetric`

Call: `i_shape_symmetric(depth, flange_width, flange_thickness, web_thickness)`

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

### `polygon`

Call: `polygon(xy)`

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

**Inputs:**
- `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The plastic fields are `None`.

**It fails when:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`). The library does not check that the edges cross.

### `polygon_plastic`

Call: `polygon_plastic(xy)`

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

**Inputs:**
- `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit).

**It fails when:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`).

### `principal`

Call: `principal(moments)`

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.

**Result:** A `Principal` record: `i1` (larger), `i2` (smaller) and `theta`, the angle in radians from the x axis to the axis of `i1`, in (-pi/2, pi/2].

**It fails when:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

### `rectangle`

Call: `rectangle(width, height)`

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

**Inputs:**
- `width`: the size along x; a length. It must be a finite number greater than 0.
- `height`: the size along y; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).

### `regular_polygon`

Call: `regular_polygon(sides, circumradius)`

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

**Inputs:**
- `sides`: the number of sides, a whole number of 3 or more.
- `circumradius`: the distance from the middle to a corner; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3.

### `rotate`

Call: `rotate(moments, angle)`

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `angle`: the turn of the axes, in radians, counterclockwise.

**Result:** A `Moments` record about the turned axes.

**It fails when:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

### `semicircle`

Call: `semicircle(diameter)`

**In plain words:** Makes a half disc. Use it for half of a round bar.

**Inputs:**
- `diameter`: the width of the full circle; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).

### `shift`

Call: `shift(moments, area, dx, dy)`

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `area`: the area of the shape, in unit^2.
- `dx`, `dy`: the distance between the new axes and the centroid, in your length unit.

**Result:** A `Moments` record about the new axes.

**It fails when:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

### `tee`

Call: `tee(depth, flange_width, flange_thickness, web_thickness)`

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`.

### `torsion_circle`

Call: `torsion_circle(diameter)`

**In plain words:** Tells you how well a solid round bar resists twisting.

**Inputs:**
- `diameter`: the width of the bar; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `diameter` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

### `torsion_ellipse`

Call: `torsion_ellipse(width, height)`

**In plain words:** Tells you how well a solid oval bar resists twisting.

**Inputs:**
- `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

### `torsion_equilateral_triangle`

Call: `torsion_equilateral_triangle(side)`

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

**Inputs:**
- `side`: the length of one side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `side` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

### `torsion_hollow_circle`

Call: `torsion_hollow_circle(diameter, thickness)`

**In plain words:** Tells you how well a round pipe resists twisting.

**Inputs:**
- `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; less than half of `diameter`; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`InvalidInput`), or the result is out of range (`OutOfRange`).

### `torsion_rectangle`

Call: `torsion_rectangle(width, height)`

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

**Inputs:**
- `width`: one side; a length. It must be a finite number greater than 0.
- `height`: the other side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

### `torsion_thin_wall_closed`

Call: `torsion_thin_wall_closed(enclosed_area, segments)`

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

**Inputs:**
- `enclosed_area`: the area inside the wall midline, in unit^2; finite and greater than 0.
- `segments`: a list of `[length, thickness]` pairs for the wall pieces, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the wall is thin or closed.

### `torsion_thin_wall_open_approx`

Call: `torsion_thin_wall_open_approx(segments)`

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

**Inputs:**
- `segments`: a list of `[length, thickness]` pairs for the strips, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the strips are thin.

### `trapezoid`

Call: `trapezoid(bottom_width, top_width, height)`

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

**Inputs:**
- `bottom_width`: the bottom edge; a length. It must be a finite number greater than 0.
- `top_width`: the top edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: bottom_width, top_width, height).

### `triangle`

Call: `triangle(base, height, apex_offset)`

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

**Inputs:**
- `base`: the bottom edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.
- `apex_offset`: the sideways position of the top point; any finite number.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite.

### `z_shape`

Call: `z_shape(depth, flange_width, flange_thickness, web_thickness)`

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A named list of the section numbers: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy`. The area uses unit^2, the moduli unit^3 and the moments unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

### `fem_torsion_constant`

Call: `fem_torsion_constant(nodes, triangles)`

**In plain words:** Finds the torsion constant of any solid shape that you cut into triangles.

**Inputs:**
- `nodes`: a matrix with two columns (x, y), one row per corner point.
- `triangles`: a matrix with three columns of node numbers, one row per triangle.

**Result:** The torsion constant, as a number in unit^4.

**It fails when:** The mesh is not valid. You get an error that you can read as shown under Errors.

### `fem_warping_constant`

Call: `fem_warping_constant(nodes, triangles)`

**In plain words:** Finds the warping constant of a mesh. The inputs are the same as for `fem_torsion_constant`. The result is a number in unit^6.

### `fem_shear_centre`

Call: `fem_shear_centre(nodes, triangles)`

**In plain words:** Finds the shear centre of a mesh. The inputs are the same as for `fem_torsion_constant`. The result is a named list with `x` and `y`.

### `fem_shear_areas_pilkey` and `fem_shear_areas_cowper`

Call: `fem_shear_areas_pilkey(nodes, triangles, poisson_ratio)` and `fem_shear_areas_cowper(nodes, triangles, poisson_ratio)`

**In plain words:** Find the shear areas of a mesh by two methods. The inputs are the mesh and the Poisson ratio of the material. The result is a named list.

### `version`

Call: `version()`

**In plain words:** Gives the version of the C library as text.

Not in this language: Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::add, Composite::section, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel

## Numbers with an uncertainty

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

Plain calls do not change. `torsion_circle`, `torsion_hollow_circle`, `torsion_ellipse`,
`torsion_equilateral_triangle`, `torsion_rectangle`, `shift` and `rotate` also accept objects of
the S3 class `uncertain` in any argument, mixed with plain numbers. The package does not import
another package. It knows the class name, the accessors `nominal()` and `std_dev()`, an optional
`covariance(a, b)` and the operators of the class.

```r
library(ricemathsections)

# A measured number: a value and its standard deviation. The package reads it with the
# accessors nominal() and std_dev() and uses the operators of the class, so this small
# example defines them. The operators work on the values only (a sketch, not a full type).
measured <- function(value, sd) structure(list(value = value, sd = sd), class = "uncertain")
nominal <- function(x) x$value
std_dev <- function(x) x$sd
Ops.uncertain <- function(e1, e2) {
  v1 <- if (inherits(e1, "uncertain")) e1$value else e1
  v2 <- if (inherits(e2, "uncertain")) e2$value else e2
  get(.Generic)(v1, v2)
}

torsion_rectangle(6, 4)                                # plain call
torsion_rectangle(measured(6, 0.1), measured(4, 0.1))  # uncertain call
```

The result is made with the operators of your objects, so correlations are kept. A result with
several fields (`shift`, `rotate`) has an uncertain value in each field; an unavailable field is
`NA` and the attribute `unavailable` maps its name to the reason (printing shows it). An input
within 2 standard deviations of its limit gives the full result and a warning of class
`ricemath_sections_near_limit` that names the input.

## Number types

Arguments and results are R numbers (64-bit floating point, `double`). The count of sides is a whole number.

## Release notes

### R 0.1.1 — 2026-12-17

- First release of `ricemathsections`.
- Includes the standard shape functions, polygon functions, composite sections, torsion constants and mesh functions of the core library.

Read the [full changelog](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sections/issues).
The source is in the [r folder](https://github.com/ricemath/ricemath-sections/tree/main/r).

## Root fillets and tapered flanges

### `channel_filleted`

**In plain words:** Makes a channel with two rounded inside corners.

**Call:** `s <- channel_filleted(10.0, 6.0, 1.0, 0.5, 0.25)`

**Inputs:** `depth flange_width flange_thickness web_thickness root_radius`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A named list. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN. R uses double precision; no `channel_filleted_f32` form is offered because this binding uses R numeric vectors of doubles.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. An error has class `ricemath_sections_error`.

**Example:** `s <- channel_filleted(10.0, 6.0, 1.0, 0.5, 0.25); cat(sprintf("%.10g", s$area))` prints `16.02682523`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `tee_filleted`

**In plain words:** Makes a tee with two rounded corners below the flange.

**Call:** `s <- tee_filleted(10.0, 6.0, 1.0, 0.5, 0.25)`

**Inputs:** `depth flange_width flange_thickness web_thickness root_radius`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A named list. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN. R uses double precision; no `tee_filleted_f32` form is offered because this binding uses R numeric vectors of doubles.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. An error has class `ricemath_sections_error`.

**Example:** `s <- tee_filleted(10.0, 6.0, 1.0, 0.5, 0.25); cat(sprintf("%.10g", s$area))` prints `10.52682523`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `angle_filleted`

**In plain words:** Makes an angle with one rounded inside corner.

**Call:** `s <- angle_filleted(6.0, 10.0, 1.0, 0.25)`

**Inputs:** `leg_x leg_y thickness root_radius`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A named list. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN. R uses double precision; no `angle_filleted_f32` form is offered because this binding uses R numeric vectors of doubles.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. An error has class `ricemath_sections_error`.

**Example:** `s <- angle_filleted(6.0, 10.0, 1.0, 0.25); cat(sprintf("%.10g", s$area))` prints `15.01341261`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `i_shape_symmetric_tapered`

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Call:** `s <- i_shape_symmetric_tapered(10.0, 6.0, 1.0, 0.5, 0.1)`

**Inputs:** `depth flange_width flange_thickness web_thickness slope`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A named list. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN. R uses double precision; no `i_shape_symmetric_tapered_f32` form is offered because this binding uses R numeric vectors of doubles.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. An error has class `ricemath_sections_error`.

**Example:** `s <- i_shape_symmetric_tapered(10.0, 6.0, 1.0, 0.5, 0.1); cat(sprintf("%.10g", s$area))` prints `17.5125`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `channel_tapered`

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Call:** `s <- channel_tapered(10.0, 6.0, 1.0, 0.5, 0.1)`

**Inputs:** `depth flange_width flange_thickness web_thickness slope`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A named list. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN. R uses double precision; no `channel_tapered_f32` form is offered because this binding uses R numeric vectors of doubles.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. An error has class `ricemath_sections_error`.

**Example:** `s <- channel_tapered(10.0, 6.0, 1.0, 0.5, 0.1); cat(sprintf("%.10g", s$area))` prints `19.025`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `hollow_rectangle_rounded`

**In plain words:** Makes a rectangular tube with rounded outer corners.

**Call:** `s <- hollow_rectangle_rounded(10.0, 6.0, 1.0, 2.0)`

**Inputs:** `width height thickness outer_radius`. Use one length unit for all dimensions. Outer radius is the radius of the outer corners; the inner corners have that radius less the thickness.

**Result:** A named list. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. R uses double precision; no `hollow_rectangle_rounded_f32` form is offered because this binding uses R numeric vectors of doubles.

**It fails when:** Dimensions must be finite and positive. Outer radius must be finite and at least the thickness, and at most half the smaller outer side. Results must fit the number range. An error has class `ricemath_sections_error`.

**Example:** `s <- hollow_rectangle_rounded(10.0, 6.0, 1.0, 2.0); cat(sprintf("%.10g", s$area))` prints `25.42477796`.

**Method:** Exact integration of the outline with its circular arcs.

### `i_shape_symmetric_filleted`

**In plain words:** Makes a symmetric I shape with rounded roots between web and flanges.

**Call:** `s <- i_shape_symmetric_filleted(10.0, 6.0, 1.0, 0.5, 0.4)`

**Inputs:** `depth flange_width flange_thickness web_thickness root_radius`. Use one length unit for all dimensions. Root radius may be zero.

**Result:** A named list. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. R uses double precision; no `i_shape_symmetric_filleted_f32` form is offered because this binding uses R numeric vectors of doubles.

**It fails when:** Dimensions must be finite and positive. Root radius must be finite and nonnegative, and roots must fit within the clear runs. Results must fit the number range. An error has class `ricemath_sections_error`.

**Example:** `s <- i_shape_symmetric_filleted(10.0, 6.0, 1.0, 0.5, 0.4); cat(sprintf("%.10g", s$area))` prints `16.13734518`.

**Method:** Exact integration of the outline with its circular arcs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
