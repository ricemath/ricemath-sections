# ricemath.sections, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

In MATLAB and Octave you call the library as `ricemath.sections.<function>`. The functions are not in a package registry: you build them from a checkout of the repository.

## Install

You need Rust, a C compiler and one of these:

- **Octave 8.0.0 or newer** with `mkoctfile`. Octave can also install the result as a package.
- **MATLAB R2018a or newer.** The gate does not run MATLAB, so the MATLAB steps are not tested here. The Octave steps are tested.

The build was made and checked on Linux. On another platform, use the matching static library and linker options.

**Octave.** From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-sections-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sections_mex.mex
```

Use absolute paths so Octave can change directory during package steps. Then add the folders and install the package:

```matlab
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'), fullfile(pwd(), 'matlab/pkg'));
out_dir = tempname();
tarball = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_sections_mex.mex'));
pkg('install', '-local', tarball);
pkg('load', 'ricemath-sections');
```

`build_pkg(out_dir, mex_file)` writes `ricemath-sections-0.1.2.tar.gz` in `out_dir`. Choose a folder outside the checkout. The archive holds the compiled MEX file, so it fits only the Octave version and the platform that made it. To remove the package, use `pkg unload ricemath-sections` and `pkg uninstall ricemath-sections`.

**MATLAB.** Build the C static library with the `cargo` command above. Then, in MATLAB, from the repository root on Linux:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_sections_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_sections_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

**Import.** MATLAB and Octave have no import line. Put the folders on the path, as above. Then write the full name, for example `ricemath.sections.rectangle(3, 2)`.

**What differs between MATLAB and Octave.**

- Octave can install the library as a package (`pkg install`). MATLAB uses `addpath` only.
- The build command is `mkoctfile --mex` in Octave and `mex` in MATLAB.
- Octave 8.0.0 or newer is needed. MATLAB R2018a or newer is needed.
- The Octave steps are tested. The MATLAB steps are not run by the gate.

## Quick start

This program gets results and then shows an error. It is the file `matlab/examples/example.m`.

```matlab
% EXAMPLE Typical calls of ricemath.sections, with fixed output text.
%
% Run it with the folders matlab/src, matlab/generated and the MEX file on the path.
%
% Copyright (c) 2026 Kevin J. Rice

r = ricemath.sections.rectangle(3, 2);
fprintf('rectangle area %.12g ixx %.12g\n', r.area, r.ixx);

c = ricemath.sections.circle(2);
fprintf('circle area %.12g ixx %.12g\n', c.area, c.ixx);

fprintf('torsion_circle %.12g\n', ricemath.sections.torsion_circle(2));

p = ricemath.sections.principal(4, 2, 1);
fprintf('principal i1 %.12g i2 %.12g theta %.12g\n', p.i1, p.i2, p.theta);

fprintf('version %s\n', ricemath.sections.version());

[bad, err] = ricemath.sections.rectangle(0, 2);
fprintf('error empty %d kind %s code %d field %s\n', isempty(bad), err.kind_name, err.code, ...
        err.field);
fprintf('message %s\n', err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
rectangle area 6 ixx 2
circle area 3.14159265359 ixx 0.785398163397
torsion_circle 1.57079632679
principal i1 4.41421356237 i2 1.58578643763 theta -0.392699081699
version 0.1.2
error empty 1 kind invalid_input code 257 field width
message invalid input width: must be finite and greater than 0
```

## Functions

Units: use one length unit L for all inputs. Area is in L², section moduli are in L³, second moments and torsion constants are in L⁴. Angles are in radians. The library has no units of its own, no shape database, no material data and no design code check.

The tables list the types. Every number argument is a real, full (not sparse) numeric array. The arguments can have any one size, and a scalar is repeated to that size. The result fields have that size too. `polygon`, `polygon_plastic`, `composite` and the thin-wall functions take one vector and give scalar results.

| Function | Call | Result |
|---|---|---|
| [`angle`](#angle) | `ricemath.sections.angle(leg_x, leg_y, thickness)` | a struct |
| [`angle_equal`](#angle_equal) | `ricemath.sections.angle_equal(leg, thickness)` | a struct |
| [`channel`](#channel) | `ricemath.sections.channel(depth, flange_width, flange_thickness, web_thickness)` | a struct |
| [`circle`](#circle) | `ricemath.sections.circle(diameter)` | a struct |
| [`circular_sector`](#circular_sector) | `ricemath.sections.circular_sector(radius, half_angle)` | a struct |
| [`circular_segment`](#circular_segment) | `ricemath.sections.circular_segment(radius, half_angle)` | a struct |
| [`composite`](#composite) | `ricemath.sections.composite(parts)` | a struct |
| [`ellipse`](#ellipse) | `ricemath.sections.ellipse(width, height)` | a struct |
| [`hollow_circle`](#hollow_circle) | `ricemath.sections.hollow_circle(diameter, thickness)` | a struct |
| [`hollow_ellipse`](#hollow_ellipse) | `ricemath.sections.hollow_ellipse(width, height, inner_width, inner_height)` | a struct |
| [`hollow_rectangle`](#hollow_rectangle) | `ricemath.sections.hollow_rectangle(width, height, thickness)` | a struct |
| [`hollow_rectangle_rounded`](#hollow_rectangle_rounded) | `ricemath.sections.hollow_rectangle_rounded(width, height, thickness, outer_radius)` | a struct |
| [`i_shape`](#i_shape) | `ricemath.sections.i_shape(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness)` | a struct |
| [`i_shape_symmetric`](#i_shape_symmetric) | `ricemath.sections.i_shape_symmetric(depth, flange_width, flange_thickness, web_thickness)` | a struct |
| [`i_shape_symmetric_filleted`](#i_shape_symmetric_filleted) | `ricemath.sections.i_shape_symmetric_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius)` | a struct |
| [`polygon`](#polygon) | `ricemath.sections.polygon(xy)` | a struct |
| [`polygon_plastic`](#polygon_plastic) | `ricemath.sections.polygon_plastic(xy)` | a struct |
| [`principal`](#principal) | `ricemath.sections.principal(ixx, iyy, ixy)` | a struct |
| [`rectangle`](#rectangle) | `ricemath.sections.rectangle(width, height)` | a struct |
| [`regular_polygon`](#regular_polygon) | `ricemath.sections.regular_polygon(sides, circumradius)` | a struct |
| [`rotate`](#rotate) | `ricemath.sections.rotate(ixx, iyy, ixy, angle)` | a struct |
| [`semicircle`](#semicircle) | `ricemath.sections.semicircle(diameter)` | a struct |
| [`shift`](#shift) | `ricemath.sections.shift(ixx, iyy, ixy, area, dx, dy)` | a struct |
| [`tee`](#tee) | `ricemath.sections.tee(depth, flange_width, flange_thickness, web_thickness)` | a struct |
| [`torsion_circle`](#torsion_circle) | `ricemath.sections.torsion_circle(diameter)` | a number |
| [`torsion_ellipse`](#torsion_ellipse) | `ricemath.sections.torsion_ellipse(width, height)` | a number |
| [`torsion_equilateral_triangle`](#torsion_equilateral_triangle) | `ricemath.sections.torsion_equilateral_triangle(side)` | a number |
| [`torsion_hollow_circle`](#torsion_hollow_circle) | `ricemath.sections.torsion_hollow_circle(diameter, thickness)` | a number |
| [`torsion_rectangle`](#torsion_rectangle) | `ricemath.sections.torsion_rectangle(width, height)` | a number |
| [`torsion_thin_wall_closed`](#torsion_thin_wall_closed) | `ricemath.sections.torsion_thin_wall_closed(enclosed_area, segments)` | a number |
| [`torsion_thin_wall_open_approx`](#torsion_thin_wall_open_approx) | `ricemath.sections.torsion_thin_wall_open_approx(segments)` | a number |
| [`trapezoid`](#trapezoid) | `ricemath.sections.trapezoid(bottom_width, top_width, height)` | a struct |
| [`triangle`](#triangle) | `ricemath.sections.triangle(base, height, apex_offset)` | a struct |
| [`version`](#version) | `ricemath.sections.version()` | text |
| [`z_shape`](#z_shape) | `ricemath.sections.z_shape(depth, flange_width, flange_thickness, web_thickness)` | a struct |

Not in this language: Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::add, Composite::section, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel.

The getters, the extra builders and the batch functions of the Rust library have no MATLAB call. Each shape function returns the full section at once, so `Shape::section` is not needed. To add parts to a composite, put them in the `parts` vector.

### `angle`

- **In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

- **Call:** `r = ricemath.sections.angle(leg_x, leg_y, thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg_x` | real array, double or single | L | the length of the leg along x, with the corner | must be a finite number greater than 0. |
  | `leg_y` | real array, double or single | L | the length of the leg along y, with the corner | must be a finite number greater than 0. |
  | `thickness` | real array, double or single | L | the thickness of both legs | less than both legs; must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.angle(100, 75, 8);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 1336 cx 31.5449101796 cy 19.0449101796 ixx 656122.638723 iyy 1348672.63872
```

- **Method:** It checks the inputs and stores them.

### `angle_equal`

- **In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:** `r = ricemath.sections.angle_equal(leg, thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg` | real array, double or single | L | length of each of the two legs | finite and greater than 0; greater than `thickness` |
  | `thickness` | real array, double or single | L | the thickness | less than `leg`; must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.angle_equal(75, 8);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 1136 cx 21.6936619718 cy 21.6936619718 ixx 601816.061033 iyy 601816.061033
```

- **Method:** It checks the inputs and stores them.

### `channel`

- **In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

- **Call:** `r = ricemath.sections.channel(depth, flange_width, flange_thickness, web_thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | real array, double or single | L | the total height, with both flanges | must be a finite number greater than 0. |
  | `flange_width` | real array, double or single | L | the width of the flange, with the web | must be a finite number greater than 0. |
  | `flange_thickness` | real array, double or single | L | the thickness of a flange | less than half of `depth`; must be a finite number greater than 0. |
  | `web_thickness` | real array, double or single | L | the thickness of the web | less than `flange_width`; must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.channel(200, 75, 11, 6);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 2718 cx 23.9437086093 cy 100 ixx 17571426 iyy 1548333.38742
```

- **Method:** It checks the inputs and stores them.

### `circle`

- **In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

- **Call:** `r = ricemath.sections.circle(diameter)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | real array, double or single | L | the width of the circle | must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: diameter). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.circle(2);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 3.14159265359 cx 1 cy 1 ixx 0.785398163397 iyy 0.785398163397
```

- **Method:** It checks the input and stores it.

### `circular_sector`

- **In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

- **Call:** `r = ricemath.sections.circular_sector(radius, half_angle)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | real array, double or single | L | the radius | must be a finite number greater than 0. |
  | `half_angle` | real array, double or single | rad | half of the opening angle, in radians | greater than 0 and not more than pi. none |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.circular_sector(2, 0.5);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 2 cx 0.958851077208 cy 1.27846810294 ixx 0.413980589123 iyy 0.317058030384
```

- **Method:** It checks the inputs and stores them.

### `circular_segment`

- **In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

- **Call:** `r = ricemath.sections.circular_segment(radius, half_angle)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | real array, double or single | L | the radius | must be a finite number greater than 0. |
  | `half_angle` | real array, double or single | rad | half of the angle that the cut spans, in radians | greater than 0 and not more than pi. none |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.circular_segment(2, 0.5);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 0.317058030384 cx 0.958851077208 cy 0.0984666490293 ixx 0.00130679614505 iyy 0.0591765161208
```

- **Method:** It checks the inputs and stores them. The section step uses strip quadrature.

### `composite`

- **In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

- **Call:** `r = ricemath.sections.composite(parts)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `parts` | real vector, double or single | mixed | packed parts, 11 numbers each: `[shape code, 6 shape numbers, dx, dy, angle, weight]` | a multiple of 11 numbers; unused shape numbers are 0; shape codes follow the C header; a negative weight makes a hole |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** It never fails. Asking for `section` before you add a part gives `ricemath:sections:zero_area`. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.composite([0 3 2 0 0 0 0 0 0 0 1, 0 1 1 0 0 0 0 3 0 0 1]);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 7 cx 1.78571428571 cy 0.928571428571 ixx 2.29761904762 iyy 8.0119047619
```

- **Method:** It sets all sums to 0.

### `ellipse`

- **In plain words:** Makes a solid oval. Use it for an oval bar.

- **Call:** `r = ricemath.sections.ellipse(width, height)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | real array, double or single | L | the full size along x | must be a finite number greater than 0. |
  | `height` | real array, double or single | L | the full size along y | must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: width, height). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.ellipse(60, 40);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 1884.95559215 cx 30 cy 20 ixx 188495.559215 iyy 424115.008235
```

- **Method:** It checks the inputs and stores them.

### `hollow_circle`

- **In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

- **Call:** `r = ricemath.sections.hollow_circle(diameter, thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | real array, double or single | L | the outer width | must be a finite number greater than 0. |
  | `thickness` | real array, double or single | L | the wall | must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.hollow_circle(100, 5);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 1492.25651046 cx 50 cy 50 ixx 1688115.17745 iyy 1688115.17745
```

- **Method:** It checks the inputs and stores them.

### `hollow_ellipse`

- **In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

- **Call:** `r = ricemath.sections.hollow_ellipse(width, height, inner_width, inner_height)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | real array, double or single | L | the outer size along x | must be a finite number greater than 0. |
  | `height` | real array, double or single | L | the outer size along y | must be a finite number greater than 0. |
  | `inner_width` | real array, double or single | L | the inner size along x | less than `width`; must be a finite number greater than 0. |
  | `inner_height` | real array, double or single | L | the inner size along y | less than `height`; must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.hollow_ellipse(60, 40, 50, 30);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 706.858347058 cx 30 cy 20 ixx 122227.589179 iyy 240037.313688
```

- **Method:** It checks the inputs and stores them.

### `hollow_rectangle`

- **In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

- **Call:** `r = ricemath.sections.hollow_rectangle(width, height, thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | real array, double or single | L | the outer size along x | must be a finite number greater than 0. |
  | `height` | real array, double or single | L | the outer size along y | must be a finite number greater than 0. |
  | `thickness` | real array, double or single | L | the wall | must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.hollow_rectangle(100, 60, 5);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 1500 cx 50 cy 30 ixx 862500 iyy 1962500
```

- **Method:** It checks the inputs and stores them.

### `hollow_rectangle_rounded`

- **In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

- **Call:** `r = ricemath.sections.hollow_rectangle_rounded(width, height, thickness, outer_radius)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:** `width` is the outer size along x; a length. `height` is the outer size along y; a length. `thickness` is the wall; a length. `outer_radius` is the radius of the outer corners; a length. Each input must be a finite number greater than 0. `outer_radius` must be greater than `thickness` and less than half of `width` and half of `height`.

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `ixx_p`, `iyy_p` (L⁴, the second moments about the origin); `rx`, `ry` (L, radii of gyration); `zx_top`, `zx_bottom`, `zy_left`, `zy_right` (L³, elastic section moduli); `zpx`, `zpy` (L³, plastic section moduli); and the bounding box fields.

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; checks run in order: width, height, thickness, outer_radius). Also fails when `outer_radius` is not greater than `thickness`, or not less than half the width or half the height.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.hollow_rectangle_rounded(100, 60, 5, 10);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 1435.61944902 cx 50 cy 30 ixx 808277.554056 iyy 1807687.55955
```

- **Method:** It checks the inputs and stores them. The inner corner radius is `outer_radius - thickness`.


### `i_shape`

- **In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

- **Call:** `r = ricemath.sections.i_shape(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | real array, double or single | L | the total height | must be a finite number greater than 0. |
  | `top_width` | real array, double or single | L | the top flange width | must be a finite number greater than 0. |
  | `top_thickness` | real array, double or single | L | the top flange thickness | must be a finite number greater than 0. |
  | `bottom_width` | real array, double or single | L | the bottom flange width | must be a finite number greater than 0. |
  | `bottom_thickness` | real array, double or single | L | the bottom flange thickness | must be a finite number greater than 0. |
  | `web_thickness` | real array, double or single | L | the web thickness | must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.i_shape(200, 100, 10, 80, 8, 6);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 2732 cx 50 cy 111.884333821 ixx 17564502.1162 iyy 1177942.66667
```

- **Method:** It checks the inputs and stores them.

### `i_shape_symmetric`

- **In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

- **Call:** `r = ricemath.sections.i_shape_symmetric(depth, flange_width, flange_thickness, web_thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | real array, double or single | L | the total height, with both flanges | must be a finite number greater than 0. |
  | `flange_width` | real array, double or single | L | the width of the flange, with the web | must be a finite number greater than 0. |
  | `flange_thickness` | real array, double or single | L | the thickness of a flange | less than half of `depth`; must be a finite number greater than 0. |
  | `web_thickness` | real array, double or single | L | the thickness of the web | less than `flange_width`; must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.i_shape_symmetric(200, 100, 10, 6);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 3080 cx 50 cy 100 ixx 20982666.6667 iyy 1669906.66667
```

- **Method:** It checks the inputs and stores them.

### `i_shape_symmetric_filleted`

- **In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

- **Call:** `r = ricemath.sections.i_shape_symmetric_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:** `depth` is the total height, with both flanges; a length. `flange_width` is the width of the flange, with the web; a length. `flange_thickness` is the thickness of a flange; less than half of `depth`; a length. `web_thickness` is the thickness of the web; less than `flange_width`; a length. `root_radius` is the radius of the four inside corners; a length. All inputs must be finite numbers greater than 0. It must also satisfy `2*r < depth - 2*flange_thickness` and `2*r < flange_width - web_thickness`.

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); and the other section result fields.

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; checks run in order: depth, flange_width, flange_thickness, web_thickness, root_radius). Also fails when `root_radius` is too large for the web or depth.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.i_shape_symmetric_filleted(200, 100, 10, 6, 12);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 3203.61065788 cx 50 cy 100 ixx 21925787.8929 iyy 1674521.04837
```

- **Method:** It checks the inputs. Each fillet adds a square of side r and removes a quarter disc.


### `polygon`

- **In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:** `r = ricemath.sections.polygon(xy)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xy` | real vector, double or single | L | the corners `[x1 y1 x2 y2 ...]`, in order along the edge | at least 3 corners (6 numbers), even count, all finite; no closing corner needed |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** There are fewer than 3 points (`ricemath:sections:too_few_vertices`), a coordinate is NaN or infinite (`ricemath:sections:invalid_input`), the area is 0 (`ricemath:sections:zero_area`), or a result is out of range (`ricemath:sections:out_of_range`). The library does not check that the edges cross. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.polygon([0 0 4 0 4 6 0 6]);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 24 cx 2 cy 3 ixx 72 iyy 32
```

- **Method:** It applies Green's theorem to the edges.

### `polygon_plastic`

- **In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:** `r = ricemath.sections.polygon_plastic(xy)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xy` | real vector, double or single | L | the corners `[x1 y1 x2 y2 ...]`, in order along the edge | at least 3 corners (6 numbers), even count, all finite; no closing corner needed |

- **Result:** A struct with the fields `zpx`, `zpy` (L³, the plastic section moduli) and `x_pna`, `y_pna` (L, the positions of the equal-area axes).

- **Errors:** There are fewer than 3 points (`ricemath:sections:too_few_vertices`), a coordinate is NaN or infinite (`ricemath:sections:invalid_input`), the area is 0 (`ricemath:sections:zero_area`), or a result is out of range (`ricemath:sections:out_of_range`). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.polygon_plastic([0 0 4 0 4 6 0 6]);
fprintf('zpx %.12g zpy %.12g x_pna %.12g y_pna %.12g\n', r.zpx, r.zpy, r.x_pna, r.y_pna);
```

```text
zpx 36 zpy 24 x_pna 2 y_pna 3
```

- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `principal`

- **In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:** `r = ricemath.sections.principal(ixx, iyy, ixy)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ixx` | real array, double or single | L⁴ | second moment about x | finite |
  | `iyy` | real array, double or single | L⁴ | second moment about y | finite |
  | `ixy` | real array, double or single | L⁴ | product of inertia | finite |

- **Result:** A struct with the fields `i1` (L⁴, the larger moment), `i2` (L⁴, the smaller moment) and `theta` (rad, the angle from the x axis to the axis of `i1`, in (-pi/2, pi/2]).

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.principal(4, 2, 1);
fprintf('i1 %.12g i2 %.12g theta %.12g\n', r.i1, r.i2, r.theta);
```

```text
i1 4.41421356237 i2 1.58578643763 theta -0.392699081699
```

- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

### `rectangle`

- **In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

- **Call:** `r = ricemath.sections.rectangle(width, height)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | real array, double or single | L | the size along x | must be a finite number greater than 0. |
  | `height` | real array, double or single | L | the size along y | must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: width, height). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.rectangle(3, 2);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 6 cx 1.5 cy 1 ixx 2 iyy 4.5
```

- **Method:** It checks the inputs and stores them.

### `regular_polygon`

- **In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

- **Call:** `r = ricemath.sections.regular_polygon(sides, circumradius)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sides` | real array, double or single | count | number of sides | a whole number, at least 3 |
  | `circumradius` | real array, double or single | L | the distance from the middle to a corner | must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.regular_polygon(6, 2);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 10.3923048454 cx 2 cy 1.73205080757 ixx 8.66025403784 iyy 8.66025403784
```

- **Method:** It checks the inputs and stores them. For a large side count it uses closed forms.

### `rotate`

- **In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:** `r = ricemath.sections.rotate(ixx, iyy, ixy, angle)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ixx` | real array, double or single | L⁴ | second moment about x | finite |
  | `iyy` | real array, double or single | L⁴ | second moment about y | finite |
  | `ixy` | real array, double or single | L⁴ | product of inertia | finite |
  | `angle` | real array, double or single | rad | turn of the axes, counterclockwise | finite |

- **Result:** A struct with the fields `ixx`, `iyy` and `ixy` (L⁴), about the new axes.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.rotate(72, 32, 0, 0.5);
fprintf('ixx %.12g iyy %.12g ixy %.12g\n', r.ixx, r.iyy, r.ixy);
```

```text
ixx 62.8060461174 iyy 41.1939538826 ixy 16.8294196962
```

- **Method:** It applies the tensor rotation formulas.

### `semicircle`

- **In plain words:** Makes a half disc. Use it for half of a round bar.

- **Call:** `r = ricemath.sections.semicircle(diameter)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | real array, double or single | L | the width of the full circle | must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: diameter). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.semicircle(4);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 6.28318530718 cx 2 cy 0.848826363157 ixx 1.75611137034 iyy 6.28318530718
```

- **Method:** It checks the input and stores it.

### `shift`

- **In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:** `r = ricemath.sections.shift(ixx, iyy, ixy, area, dx, dy)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ixx` | real array, double or single | L⁴ | second moment about x | finite |
  | `iyy` | real array, double or single | L⁴ | second moment about y | finite |
  | `ixy` | real array, double or single | L⁴ | product of inertia | finite |
  | `area` | real array, double or single | L² | area of the shape | greater than 0 is expected |
  | `dx` | real array, double or single | L | shift along x (signed) | finite |
  | `dy` | real array, double or single | L | shift along y (signed) | finite |

- **Result:** A struct with the fields `ixx`, `iyy` and `ixy` (L⁴), about the new axes.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.shift(72, 32, 0, 24, 2, 3);
fprintf('ixx %.12g iyy %.12g ixy %.12g\n', r.ixx, r.iyy, r.ixy);
```

```text
ixx 288 iyy 128 ixy 144
```

- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `tee`

- **In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

- **Call:** `r = ricemath.sections.tee(depth, flange_width, flange_thickness, web_thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | real array, double or single | L | the total height, with both flanges | must be a finite number greater than 0. |
  | `flange_width` | real array, double or single | L | the width of the flange, with the web | must be a finite number greater than 0. |
  | `flange_thickness` | real array, double or single | L | the thickness of a flange | less than `depth`; must be a finite number greater than 0. |
  | `web_thickness` | real array, double or single | L | the thickness of the web | less than `flange_width`; must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.tee(150, 100, 10, 6);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 1840 cx 50 cy 110.760869565 ixx 3948268.11594 iyy 835853.333333
```

- **Method:** It checks the inputs and stores them. The depth includes the flange.

### `torsion_circle`

- **In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:** `x = ricemath.sections.torsion_circle(diameter)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | real array, double or single | L | the width of the bar | must be a finite number greater than 0. |

- **Result:** A real number of the same size as the inputs: the torsion constant, in L⁴.

- **Errors:** `diameter` is not a finite number greater than 0 (`ricemath:sections:invalid_input`), or the result is out of range (`ricemath:sections:out_of_range`). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
fprintf('%.12g\n', ricemath.sections.torsion_circle(2));
```

```text
1.57079632679
```

- **Method:** It uses the exact formula for a circle.

### `torsion_ellipse`

- **In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:** `x = ricemath.sections.torsion_ellipse(width, height)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | real array, double or single | L | the full size along x | must be a finite number greater than 0. |
  | `height` | real array, double or single | L | the full size along y | must be a finite number greater than 0. |

- **Result:** A real number of the same size as the inputs: the torsion constant, in L⁴.

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`), or the result is out of range (`ricemath:sections:out_of_range`). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
fprintf('%.12g\n', ricemath.sections.torsion_ellipse(60, 40));
```

```text
521987.702443
```

- **Method:** It uses the exact formula for an ellipse.

### `torsion_equilateral_triangle`

- **In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:** `x = ricemath.sections.torsion_equilateral_triangle(side)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `side` | real array, double or single | L | the length of one side | must be a finite number greater than 0. |

- **Result:** A real number of the same size as the inputs: the torsion constant, in L⁴.

- **Errors:** `side` is not a finite number greater than 0 (`ricemath:sections:invalid_input`), or the result is out of range (`ricemath:sections:out_of_range`). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
fprintf('%.12g\n', ricemath.sections.torsion_equilateral_triangle(10));
```

```text
216.506350946
```

- **Method:** It uses the exact formula for an equilateral triangle.

### `torsion_hollow_circle`

- **In plain words:** Tells you how well a round pipe resists twisting.

- **Call:** `x = ricemath.sections.torsion_hollow_circle(diameter, thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | real array, double or single | L | the outer width | must be a finite number greater than 0. |
  | `thickness` | real array, double or single | L | the wall | less than half of `diameter`; must be a finite number greater than 0. |

- **Result:** A real number of the same size as the inputs: the torsion constant, in L⁴.

- **Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`ricemath:sections:invalid_input`), or the result is out of range (`ricemath:sections:out_of_range`). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
fprintf('%.12g\n', ricemath.sections.torsion_hollow_circle(100, 5));
```

```text
3376230.3549
```

- **Method:** It uses the exact formula for a ring.

### `torsion_rectangle`

- **In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:** `x = ricemath.sections.torsion_rectangle(width, height)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | real array, double or single | L | one side | must be a finite number greater than 0. |
  | `height` | real array, double or single | L | the other side | must be a finite number greater than 0. |

- **Result:** A real number of the same size as the inputs: the torsion constant, in L⁴.

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`), or the result is out of range (`ricemath:sections:out_of_range`). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
fprintf('%.12g\n', ricemath.sections.torsion_rectangle(4, 6));
```

```text
75.1721122082
```

- **Method:** It sums an exact series.

### `torsion_thin_wall_closed`

- **In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:** `x = ricemath.sections.torsion_thin_wall_closed(enclosed_area, segments)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enclosed_area` | real array, double or single | L² | the area inside the wall midline, in unit^2 | finite and greater than 0. none |
  | `segments` | real vector, double or single | L | the wall pieces `[length1 thickness1 length2 thickness2 ...]` | not empty, even count, every number finite and greater than 0 |

- **Result:** A real number of the same size as the inputs: the torsion constant, in L⁴.

- **Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`ricemath:sections:invalid_input`), or the result is not finite or is 0 (`ricemath:sections:out_of_range`). The library does not check that the wall is thin or closed. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
fprintf('%.12g\n', ricemath.sections.torsion_thin_wall_closed(2500, [50 4 50 4 50 4 50 4]));
```

```text
500000
```

- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `torsion_thin_wall_open_approx`

- **In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:** `x = ricemath.sections.torsion_thin_wall_open_approx(segments)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | real vector, double or single | L | the wall pieces `[length1 thickness1 length2 thickness2 ...]` | not empty, even count, every number finite and greater than 0 |

- **Result:** A real number of the same size as the inputs: the torsion constant, in L⁴.

- **Errors:** `segments` is empty or holds a bad number (`ricemath:sections:invalid_input`), or the result is not finite or is 0 (`ricemath:sections:out_of_range`). The library does not check that the strips are thin. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
fprintf('%.12g\n', ricemath.sections.torsion_thin_wall_open_approx([100 10 50 5]));
```

```text
35416.6666667
```

- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

### `trapezoid`

- **In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

- **Call:** `r = ricemath.sections.trapezoid(bottom_width, top_width, height)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bottom_width` | real array, double or single | L | the bottom edge | must be a finite number greater than 0. |
  | `top_width` | real array, double or single | L | the top edge | must be a finite number greater than 0. |
  | `height` | real array, double or single | L | the height | must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: bottom_width, top_width, height). A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.trapezoid(8, 4, 3);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 18 cx 4 cy 1.33333333333 ixx 13 iyy 60
```

- **Method:** It checks the inputs and stores them.

### `triangle`

- **In plain words:** Makes a triangle. Use it for a gusset or a wedge.

- **Call:** `r = ricemath.sections.triangle(base, height, apex_offset)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `base` | real array, double or single | L | the bottom edge | must be a finite number greater than 0. |
  | `height` | real array, double or single | L | the height | must be a finite number greater than 0. |
  | `apex_offset` | real array, double or single | L | how far the top point is to the right of the lower-left corner of the base | finite |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.triangle(6, 4, 1);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 12 cx 2.33333333333 cy 1.33333333333 ixx 10.6666666667 iyy 20.6666666667
```

- **Method:** It checks the inputs and stores them.

### `version`

- **In plain words:** Gives the version of the library as text. Use it to check which build you call.

- **Call:** `text = ricemath.sections.version()`.

- **Inputs:** none.

- **Result:** A character vector with the version, for example `0.1.2`.

- **Errors:** none.

- **Example:** the call below prints its result.

```matlab
fprintf('%s\n', ricemath.sections.version());
```

```text
0.1.2
```

- **Method:** It returns the version text of the C library.

### `z_shape`

- **In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

- **Call:** `r = ricemath.sections.z_shape(depth, flange_width, flange_thickness, web_thickness)`. With two outputs, `[r, err] = ...` gives the error as a struct and does not throw. If any input is `single`, the call works in single precision and every result is `single`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | real array, double or single | L | the total height, with both flanges | must be a finite number greater than 0. |
  | `flange_width` | real array, double or single | L | the width of the flange, with the web | must be a finite number greater than 0. |
  | `flange_thickness` | real array, double or single | L | the thickness of a flange | less than half of `depth`; must be a finite number greater than 0. |
  | `web_thickness` | real array, double or single | L | the thickness of the web | less than `flange_width`; must be a finite number greater than 0. |

- **Result:** A struct with 24 fields, each of the same size as the inputs. L is your length unit. `area` (L²); `cx`, `cy` (L, the centroid); `ixx`, `iyy`, `ixy`, `polar` (L⁴, the second moments, the product of inertia and ixx plus iyy); `i1`, `i2` (L⁴, the principal moments) and `theta` (rad, the angle of the axis of `i1`); `rx`, `ry`, `r1`, `r2` (L, the radii of gyration); `c_left`, `c_right`, `c_bottom`, `c_top` (L, the distances from the centroid to the edges); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³, the elastic section moduli); `zpx`, `zpy` (L³, the plastic section moduli; NaN when the shape has no closed form).

- **Errors:** An input is not a finite number greater than 0 (`ricemath:sections:invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. A wrong class, a sparse or complex array, or arrays of different sizes also give an error.

- **Example:** the call below prints its result.

```matlab
r = ricemath.sections.z_shape(200, 60, 10, 6);
fprintf('area %.12g cx %.12g cy %.12g ixx %.12g iyy %.12g\n', r.area, r.cx, r.cy, r.ixx, r.iyy);
```

```text
area 2280 cx 57 cy 100 ixx 13756000 iyy 1238040
```

- **Method:** It checks the inputs and stores them.

## Finite-element functions

`nodes` is N by 2 (x, y) and `triangles` is M by 3 (node numbers from 1). In `ricemath.sections`, `fem_torsion_constant(nodes, triangles)` gives J, `fem_warping_constant` gives Cw and `fem_shear_centre` gives `[x y]`. `fem_shear_areas_pilkey(nodes, triangles, poisson_ratio)` and `fem_shear_areas_cowper` give a struct `asy, asz, ky, kz`.

## Errors

A call can fail for two reasons. The input can be wrong for the shape, or the arguments can be of a wrong class or size.

- **One output** (`r = ricemath.sections.rectangle(w, h)`): the call throws an error. Its identifier has the form `ricemath:sections:<kind>`. The kinds are `invalid_input` (a bad number), `too_few_vertices`, `zero_area` and `out_of_range` (a result that is not finite or is 0). Catch it with `try` and `catch`:

```matlab
try
    ricemath.sections.rectangle(-1, 2);
catch err
    fprintf('%s\n', err.identifier);
    fprintf('%s\n', err.message);
end
```

```text
ricemath:sections:invalid_input
invalid input width: must be finite and greater than 0
```

- **Two outputs** (`[r, err] = ...`): the call does not throw. On an error, `r` is `[]` and `err` is a struct. On success, `err` is `[]`.
- The error struct has `status`, `code`, `kind`, `kind_name`, `set` and `message`. The fields `field` and `reason` appear when the library gives them. The fields `expected`, `found`, `index`, `expected_value` and `found_value` appear only when their bits in `set` are present. `argument`, when present, is the zero-based number of the argument that is wrong.
- A sparse array, a complex array, a wrong class or arrays of different sizes are rejected before the library runs.

## Number types

- **double** (`f64`): the default. Inputs of any other numeric class are converted to double.
- **single** (`f32`): if any input is `single`, all inputs convert to single and the result fields are `single`.
- `ricemath.sections.version()` returns character text.
- An unavailable plastic modulus is NaN.
- Standard shapes have their origin at the lower-left corner of the bounding box. Polygons and composites keep your own frame.

## Accuracy

The library was compared with a reference calculation at 60 digits, and with a second calculation that does not use the closed form. It has 669 test cases in double precision and 669 in single precision. The largest error is 0.1788 of the allowed limit for double and 0.2115 for single, where 1 is the limit. The MATLAB and Octave functions give the same bits as the Rust library for every case. The printed `%.12g` values in this page are 12 digits of the result.

## Release notes

MATLAB and Octave have no release yet. The functions are in this repository and in no package registry. The shared geometry is the Rust library; its releases are 0.1.0 and 0.1.1, both on 2026-12-08. See the [full CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Root fillets and tapered flanges

### `channel_filleted`

**In plain words:** Makes a channel with two rounded inside corners.

**Call:** `s = ricemath.sections.channel_filleted(10.0, 6.0, 1.0, 0.5, 0.25)`

**Inputs:** `depth flange_width flange_thickness web_thickness root_radius`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Pass single inputs for f32; double inputs use f64.

**Result:** A struct. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. With one output an error is raised; `[s, err]` returns error details instead.

**Example:** `s = ricemath.sections.channel_filleted(10.0, 6.0, 1.0, 0.5, 0.25); fprintf('%.10g', s.area)` prints `16.02682523`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `tee_filleted`

**In plain words:** Makes a tee with two rounded corners below the flange.

**Call:** `s = ricemath.sections.tee_filleted(10.0, 6.0, 1.0, 0.5, 0.25)`

**Inputs:** `depth flange_width flange_thickness web_thickness root_radius`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Pass single inputs for f32; double inputs use f64.

**Result:** A struct. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. With one output an error is raised; `[s, err]` returns error details instead.

**Example:** `s = ricemath.sections.tee_filleted(10.0, 6.0, 1.0, 0.5, 0.25); fprintf('%.10g', s.area)` prints `10.52682523`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `angle_filleted`

**In plain words:** Makes an angle with one rounded inside corner.

**Call:** `s = ricemath.sections.angle_filleted(6.0, 10.0, 1.0, 0.25)`

**Inputs:** `leg_x leg_y thickness root_radius`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Pass single inputs for f32; double inputs use f64.

**Result:** A struct. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. With one output an error is raised; `[s, err]` returns error details instead.

**Example:** `s = ricemath.sections.angle_filleted(6.0, 10.0, 1.0, 0.25); fprintf('%.10g', s.area)` prints `15.01341261`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `i_shape_symmetric_tapered`

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Call:** `s = ricemath.sections.i_shape_symmetric_tapered(10.0, 6.0, 1.0, 0.5, 0.1)`

**Inputs:** `depth flange_width flange_thickness web_thickness slope`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Pass single inputs for f32; double inputs use f64.

**Result:** A struct. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. With one output an error is raised; `[s, err]` returns error details instead.

**Example:** `s = ricemath.sections.i_shape_symmetric_tapered(10.0, 6.0, 1.0, 0.5, 0.1); fprintf('%.10g', s.area)` prints `17.5125`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `channel_tapered`

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Call:** `s = ricemath.sections.channel_tapered(10.0, 6.0, 1.0, 0.5, 0.1)`

**Inputs:** `depth flange_width flange_thickness web_thickness slope`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Pass single inputs for f32; double inputs use f64.

**Result:** A struct. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are NaN.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. With one output an error is raised; `[s, err]` returns error details instead.

**Example:** `s = ricemath.sections.channel_tapered(10.0, 6.0, 1.0, 0.5, 0.1); fprintf('%.10g', s.area)` prints `19.025`.

**Method:** Exact integration of added root pieces or of the straight outline.


## Technical notes

The gateway is one MEX file. It calls the C library, which calls the Rust core. The wrappers add no geometry formulas. `tools/matlab/gen_mex.py` writes `matlab/generated/`; never edit that folder by hand. See the [C API](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) for the input checks, the shape codes and the diagnostics.

### Bits

The gateway copies the f64 and f32 results from the C library. Transcendental math uses libm through the core's Float trait. The replay test compares equal IEEE bits with the native results in both precisions, and also the error codes and detail fields.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the root. Its MATLAB steps check the generated files with `python3 -I tools/matlab/gen_mex.py --check`, run MISS_HIT `mh_style`, `mh_lint` and `mh_metric --ci`, lint the gateway C, build the MEX gateway, and run every `matlab/tests/test_*.m` through `run_tests.m`. MATLAB `checkcode` is an owner step (D54).

Lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. The script name rule is set in `matlab/miss_hit.cfg`.

`test_docs.m` checks every listed function, the script text, each output line of the quick start and each example of this page. `test_pkg.m` builds and installs into a temporary prefix, calls a rectangle, uninstalls the package and removes the temporary files. These Octave tests take under one minute.

### Numbers with an uncertainty

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

Plain calls do not change. Use this part only when you have a measured number with a standard deviation.

A plain call and an uncertain call, side by side. The uncertain call takes one scalar struct with the fields `value` and `std_dev` for each input, in the same order. A plain number and a struct can be mixed. The result has the same value bits, `std_dev`, `gradient` and `unavailable`.

```matlab
plain = ricemath.sections.torsion_circle(10);
measured = ricemath.sections.torsion_circle(struct('value', 10, 'std_dev', 0.1));
% measured.value == plain; measured.std_dev is 39.2699...; measured.gradient is 392.699...
```

The inputs count as independent. If they are linked, use `gradient` with your own correlation matrix: variance = sum over i and j of g(i) g(j) u(i) u(j) r(i,j). A `std_dev` of 0 is an exact input. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`. An array of structs gives an error. Single precision is not supported with structs.

When an input is within 2 standard deviations of its limit, the result is complete and MATLAB calls `warning` with the identifier `ricemath:sections:near_limit`. An output with no correct `std_dev` is NaN, and `unavailable` maps its name to the reason. An `Uncertain` object of the RiceMath uncertain library is a handle inside a plain double, so the library cannot recognize it. Do not pass one.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
