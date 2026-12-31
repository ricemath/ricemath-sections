# PHP: ricemath-sections

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sections/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sections/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sections/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sections/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

This package calls the C library from PHP.
It gives the area, the centroid and the second moments of a flat cross section.
It gives the elastic moduli and the plastic moduli.
It also gives torsion constants.
For a triangle mesh it gives torsion, warping and shear results.
These numbers are geometry.
They do not check a design and they do not choose a material.

Use one length unit for every input.
Area uses unit^2.
Moduli use unit^3.
Second moments and torsion constants use unit^4.
A warping constant uses unit^6.
Angles use radians.

## Install

Copy the `php/` folder.
Build the C library from the repository root.

```sh
cargo build --release -p ricemath-sections-capi
```

Point Composer at that folder with a path repository.
Put this in the `composer.json` of your program.

```json
{
  "repositories": [
    {"type": "path", "url": "php"}
  ],
  "require": {
    "ricemath/sections": "*"
  }
}
```

Run `composer update` in your program.
The package name in that file is `ricemath/sections`.

The program needs the FFI extension.
For a command-line program, enable FFI for the run.

```sh
php -d ffi.enable=1 example.php
```

You can also set `ffi.enable=true` in `php.ini`.

A web server must load the library before it serves a request.
Set `ffi.enable=preload`.
Set `opcache.preload` to a PHP file.
That file requires `php/src/bootstrap.php`.
It calls one function, for example `RiceMath\Sections\Sections::version`.
The preload runs once.
Each worker keeps the library.

The loader checks three places, in this order.
It reads the environment variable `RICEMATH_SECTIONS_LIB`.
Then it reads `php/lib/`.
Then it uses the system library search.
If every place fails, the exception names each place that it tried.

The library file is `libricemath_sections_capi.so` on Linux.
It is `libricemath_sections_capi.dylib` on macOS.
It is `ricemath_sections_capi.dll` on Windows.

## Example

Save this program as `example.php` in the repository root.

```php
<?php
declare(strict_types=1);
require 'php/src/bootstrap.php';

use RiceMath\Sections\Sections;
use RiceMath\Sections\SectionsException;

$beam = Sections::rectangle(100.0, 200.0);
printf(
    "area: %.1f\nixx: %.1f\nzxTop: %.1f\nzpx: %.1f\n",
    $beam->area,
    $beam->ixx,
    $beam->zxTop,
    $beam->zpx
);
try {
    Sections::rectangle(-100.0, 200.0);
} catch (SectionsException $error) {
    echo 'kind: ' . $error->kind->name . "\n";
    echo 'field: ' . $error->field . "\n";
    echo 'reason: ' . $error->reason . "\n";
}
```

Run the program from the repository root.

```sh
php -d ffi.enable=1 example.php
```

Output:

```text
area: 20000.0
ixx: 66666666.7
zxTop: 666666.7
zpx: 1000000.0
kind: INVALID_INPUT
field: width
reason: must be finite and greater than 0
```

## How to read an error

`SectionsException` is the calculation exception.
`kind` is an enum.
`field` is the core name of the input or the result.
`reason` explains the failure.
`code` is the encoded C diagnostic.
`argumentPosition()` is the zero-based C argument, or -1 when no argument applies.
The count includes output arguments.
`set` holds presence flags: 1 expected, 2 found, 4 index, 8 expected value, 16 found value.
`expected`, `found` and `index` are unsigned counts.
`expectedValue` and `foundValue` are numbers.
A bad PHP array raises `InvalidArgumentException` before the call.

## A result with a standard deviation

Some torsion and axis calls take a measured number.
A measured number has a value and a standard deviation.
The standard deviation uses the unit of the value.
A standard deviation of 0 is an exact input.
A standard deviation that is negative, infinite or not a number is an error.
The error names `std_dev`.

The result has the same value bits as the plain call.
It also has a standard deviation and a note.
Read the note of every output.
A status of 0 does not mean that the note is 0.

A note of 0 means there is nothing to report.
A note of kind 1 is `near_limit`.
The result is valid, and the named input is within 2 standard deviations of a limit.
A note of kind 2 is `unavailable`.
That value and its standard deviation are not numbers.
The other outputs stay valid.
`Sections::noteText` returns the static text of a note.
`warnings()` names each `near_limit` input.
The propagate form also returns the gradient, one partial derivative for each input.

## Functions

<!-- php-functions:start -->
| Function | Inputs | Result |
| --- | --- | --- |
| `Sections::rectangle`, `Sections::rectangleF32` | - `width`: the size along x; a length. It must be a finite number greater than 0. - `height`: the size along y; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::circle`, `Sections::circleF32` | - `diameter`: the width of the circle; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::hollowCircle`, `Sections::hollowCircleF32` | - `diameter`: the outer width; a length. It must be a finite number greater than 0. - `thickness`: the wall; a length. It must be a finite number greater than 0. - `thickness` must be less than half of `diameter`. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::hollowRectangle`, `Sections::hollowRectangleF32` | - `width`: the outer size along x; a length. It must be a finite number greater than 0. - `height`: the outer size along y; a length. It must be a finite number greater than 0. - `thickness`: the wall; a length. It must be a finite number greater than 0. - `thickness` must be less than half of `width` and less than half of `height`. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::hollowRectangleRounded`, `Sections::hollowRectangleRoundedF32` | - `width`: the outer size along x; a length. It must be a finite number greater than 0. - `height`: the outer size along y; a length. It must be a finite number greater than 0. - `thickness`: the wall; a length. It must be a finite number greater than 0. - `outer_radius`: the radius of the outer corners; a length. It must be a finite number greater than 0. - `outer_radius` must be greater than `thickness` and less than half of `width` and half of `height`. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::ellipse`, `Sections::ellipseF32` | - `width`: the full size along x; a length. It must be a finite number greater than 0. - `height`: the full size along y; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::hollowEllipse`, `Sections::hollowEllipseF32` | - `width`: the outer size along x; a length. It must be a finite number greater than 0. - `height`: the outer size along y; a length. It must be a finite number greater than 0. - `inner_width`: the inner size along x; less than `width`; a length. It must be a finite number greater than 0. - `inner_height`: the inner size along y; less than `height`; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::triangle`, `Sections::triangleF32` | - `base`: the bottom edge; a length. It must be a finite number greater than 0. - `height`: the height; a length. It must be a finite number greater than 0. - `apex_offset`: the sideways position of the top point; any finite number. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::trapezoid`, `Sections::trapezoidF32` | - `bottom_width`: the bottom edge; a length. It must be a finite number greater than 0. - `top_width`: the top edge; a length. It must be a finite number greater than 0. - `height`: the height; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::regularPolygon`, `Sections::regularPolygonF32` | - `sides`: the number of sides, a whole number of 3 or more. - `circumradius`: the distance from the middle to a corner; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::circularSector`, `Sections::circularSectorF32` | - `radius`: the radius; a length. It must be a finite number greater than 0. - `half_angle`: half of the opening angle, in radians; greater than 0 and not more than pi. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::circularSegment`, `Sections::circularSegmentF32` | - `radius`: the radius; a length. It must be a finite number greater than 0. - `half_angle`: half of the angle that the cut spans, in radians; greater than 0 and not more than pi. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::semicircle`, `Sections::semicircleF32` | - `diameter`: the width of the full circle; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::iShape`, `Sections::iShapeF32` | - `depth`: the total height; a length. It must be a finite number greater than 0. - `top_width`: the top flange width; a length. It must be a finite number greater than 0. - `top_thickness`: the top flange thickness; a length. It must be a finite number greater than 0. - `bottom_width`: the bottom flange width; a length. It must be a finite number greater than 0. - `bottom_thickness`: the bottom flange thickness; a length. It must be a finite number greater than 0. - `web_thickness`: the web thickness; a length. It must be a finite number greater than 0. - The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::iShapeSymmetric`, `Sections::iShapeSymmetricF32` | - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::iShapeSymmetricFilleted`, `Sections::iShapeSymmetricFilletedF32` | - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. - `root_radius`: the radius of the four inside corners; a length. It must be a finite number greater than 0. It must also satisfy `2*r < depth - 2*flange_thickness` and `2*r < flange_width - web_thickness`. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::channel`, `Sections::channelF32` | - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::tee`, `Sections::teeF32` | - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::channelFilleted`, `Sections::channelFilletedF32` | `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < width - web and 2*r < depth - 2*flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor. | A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Radius zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`. The float form and the uncertain form share this row. |
| `Sections::teeFilleted`, `Sections::teeFilletedF32` | `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; 2*r < width - web and r < depth - flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor. | A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Radius zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`. The float form and the uncertain form share this row. |
| `Sections::angleFilleted`, `Sections::angleFilletedF32` | `leg_x`, `leg_y`, `thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < leg_x - thickness and r < leg_y - thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor. | A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Radius zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`. The float form and the uncertain form share this row. |
| `Sections::iShapeSymmetricTapered`, `Sections::iShapeSymmetricTaperedF32` | `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor. | A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Slope zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`. The float form and the uncertain form share this row. |
| `Sections::channelTapered`, `Sections::channelTaperedF32` | `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor. | A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Slope zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`. The float form and the uncertain form share this row. |
| `Sections::angle`, `Sections::angleF32` | - `leg_x`: the length of the leg along x, with the corner; a length. It must be a finite number greater than 0. - `leg_y`: the length of the leg along y, with the corner; a length. It must be a finite number greater than 0. - `thickness`: the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::angleEqual`, `Sections::angleEqualF32` | - `leg`: the length of each leg, with the corner; a length. It must be a finite number greater than 0. - `thickness`: the thickness; less than `leg`; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::zShape`, `Sections::zShapeF32` | - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. | A shape value. Call `Shape::section` on it to get the numbers. The float form and the uncertain form share this row. |
| `Sections::polygon`, `Sections::polygonF32` | - `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. | A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The plastic fields are `None`. The float form and the uncertain form share this row. |
| `Sections::polygonPlastic`, `Sections::polygonPlasticF32` | - `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. | A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit). The float form and the uncertain form share this row. |
| `Sections::composite`, `Sections::compositeF32` | - None. You call it on a `Composite`. | A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The float form and the uncertain form share this row. |
| `Sections::torsionCircle`, `Sections::torsionCircleF32`, `Sections::torsionCircleU`, `Sections::torsionCircleF32U`, `Sections::torsionCirclePropagate`, `Sections::torsionCircleF32Propagate` | - `diameter`: the width of the bar; a length. It must be a finite number greater than 0. | The the torsion constant, in unit^4. The float form and the uncertain form share this row. |
| `Sections::torsionHollowCircle`, `Sections::torsionHollowCircleF32`, `Sections::torsionHollowCircleU`, `Sections::torsionHollowCircleF32U`, `Sections::torsionHollowCirclePropagate`, `Sections::torsionHollowCircleF32Propagate` | - `diameter`: the outer width; a length. It must be a finite number greater than 0. - `thickness`: the wall; less than half of `diameter`; a length. It must be a finite number greater than 0. | The the torsion constant, in unit^4. The float form and the uncertain form share this row. |
| `Sections::torsionEllipse`, `Sections::torsionEllipseF32`, `Sections::torsionEllipseU`, `Sections::torsionEllipseF32U`, `Sections::torsionEllipsePropagate`, `Sections::torsionEllipseF32Propagate` | - `width`: the full size along x; a length. It must be a finite number greater than 0. - `height`: the full size along y; a length. It must be a finite number greater than 0. | The the torsion constant, in unit^4. The float form and the uncertain form share this row. |
| `Sections::torsionEquilateralTriangle`, `Sections::torsionEquilateralTriangleF32`, `Sections::torsionEquilateralTriangleU`, `Sections::torsionEquilateralTriangleF32U`, `Sections::torsionEquilateralTrianglePropagate`, `Sections::torsionEquilateralTriangleF32Propagate` | - `side`: the length of one side; a length. It must be a finite number greater than 0. | The the torsion constant, in unit^4. The float form and the uncertain form share this row. |
| `Sections::torsionRectangle`, `Sections::torsionRectangleF32`, `Sections::torsionRectangleU`, `Sections::torsionRectangleF32U`, `Sections::torsionRectanglePropagate`, `Sections::torsionRectangleF32Propagate` | - `width`: one side; a length. It must be a finite number greater than 0. - `height`: the other side; a length. It must be a finite number greater than 0. | The the torsion constant, in unit^4. The float form and the uncertain form share this row. |
| `Sections::torsionThinWallClosed`, `Sections::torsionThinWallClosedF32` | - `enclosed_area`: the area inside the wall midline, in unit^2; finite and greater than 0. - `segments`: a list of `[length, thickness]` pairs for the wall pieces, in your length unit. The list must not be empty. Each number is finite and greater than 0. | The the torsion constant, in unit^4. The float form and the uncertain form share this row. |
| `Sections::torsionThinWallOpenApprox`, `Sections::torsionThinWallOpenApproxF32` | - `segments`: a list of `[length, thickness]` pairs for the strips, in your length unit. The list must not be empty. Each number is finite and greater than 0. | The the torsion constant, in unit^4. The float form and the uncertain form share this row. |
| `Sections::femTorsionConstant`, `Sections::femTorsionConstantF32` | `nodes` (length pairs), `triangles` (node index triples). | Torsion constant, in unit^4. The float form and the uncertain form share this row. |
| `Sections::femWarpingConstant`, `Sections::femWarpingConstantF32` | `nodes` (length pairs), `triangles` (node index triples). | Warping constant, in unit^6. The float form and the uncertain form share this row. |
| `Sections::femShearCentre`, `Sections::femShearCentreF32` | `nodes` (length pairs), `triangles` (node index triples). | Shear centre coordinates, in length. The float form and the uncertain form share this row. |
| `Sections::femShearAreasPilkey`, `Sections::femShearAreasPilkeyF32` | `nodes` (length pairs), `triangles` (node index triples), `poisson_ratio` (no unit). | Shear areas in unit^2 and coefficients with no unit. The float form and the uncertain form share this row. |
| `Sections::femShearAreasCowper`, `Sections::femShearAreasCowperF32` | `nodes` (length pairs), `triangles` (node index triples), `poisson_ratio` (no unit). | Shear areas in unit^2 and coefficients with no unit. The float form and the uncertain form share this row. |
| `Sections::shift`, `Sections::shiftF32`, `Sections::shiftU`, `Sections::shiftF32U`, `Sections::shiftPropagate`, `Sections::shiftF32Propagate` | - `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers. - `area`: the area of the shape, in unit^2. - `dx`, `dy`: the distance between the new axes and the centroid, in your length unit. | A `Moments` record about the new axes. The float form and the uncertain form share this row. |
| `Sections::rotate`, `Sections::rotateF32`, `Sections::rotateU`, `Sections::rotateF32U`, `Sections::rotatePropagate`, `Sections::rotateF32Propagate` | - `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers. - `angle`: the turn of the axes, in radians, counterclockwise. | A `Moments` record about the turned axes. The float form and the uncertain form share this row. |
| `Sections::principal`, `Sections::principalF32`, `Sections::principalU`, `Sections::principalF32U`, `Sections::principalPropagate`, `Sections::principalF32Propagate` | - `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers. | A `Principal` record: `i1` (larger), `i2` (smaller) and `theta`, the angle in radians from the x axis to the axis of `i1`, in (-pi/2, pi/2]. The float form and the uncertain form share this row. |
| `Sections::errorKind` | `code` (length). | A status code. |
| `Sections::errorKindName` | `code` (length). | Text. |
| `Sections::statusName` | `status` (length). | Text. |
| `Sections::version` | No numeric input. | Text. |
| `Sections::noteText` | `note` (length). | Text. |
| `polygon_batch` | - `x`, `y`: the corner coordinates of all polygons. Corner i of polygon k is at place `i * polygons + k`. - `polygons`: the number of polygons. - `out`: a list of `polygons` result slots that the call fills. | The call fills `out`. Each slot holds the same `Section` that `polygon` gives, or its error. |
| `rectangle_batch` | - `width`, `height`: the sizes of the rectangles, in your length unit. - `out`: a list of result slots, one for each rectangle. | The call fills `out`. Each slot holds the same `Section` that a `Rectangle` gives, or its error. |
| `batch_kernel` | - None. | A text: `scalar`, `x86-64-v3 avx2` or `aarch64 neon`. Without the `simd` feature it is always `scalar`. |

### Rectangle::new

`Sections::rectangle`, `Sections::rectangleF32`. C: `rm_sections_rectangle`, `rm_sections_rectangle_f32`.

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

**Inputs:** - `width`: the size along x; a length. It must be a finite number greater than 0. - `height`: the size along y; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Circle::new

`Sections::circle`, `Sections::circleF32`. C: `rm_sections_circle`, `rm_sections_circle_f32`.

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

**Inputs:** - `diameter`: the width of the circle; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### HollowCircle::new

`Sections::hollowCircle`, `Sections::hollowCircleF32`. C: `rm_sections_hollow_circle`, `rm_sections_hollow_circle_f32`.

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

**Inputs:** - `diameter`: the outer width; a length. It must be a finite number greater than 0. - `thickness`: the wall; a length. It must be a finite number greater than 0. - `thickness` must be less than half of `diameter`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### HollowRectangle::new

`Sections::hollowRectangle`, `Sections::hollowRectangleF32`. C: `rm_sections_hollow_rectangle`, `rm_sections_hollow_rectangle_f32`.

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

**Inputs:** - `width`: the outer size along x; a length. It must be a finite number greater than 0. - `height`: the outer size along y; a length. It must be a finite number greater than 0. - `thickness`: the wall; a length. It must be a finite number greater than 0. - `thickness` must be less than half of `width` and less than half of `height`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### HollowRectangle::rounded

`Sections::hollowRectangleRounded`, `Sections::hollowRectangleRoundedF32`. C: `rm_sections_hollow_rectangle_rounded`, `rm_sections_hollow_rectangle_rounded_f32`.

**In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

**Inputs:** - `width`: the outer size along x; a length. It must be a finite number greater than 0. - `height`: the outer size along y; a length. It must be a finite number greater than 0. - `thickness`: the wall; a length. It must be a finite number greater than 0. - `outer_radius`: the radius of the outer corners; a length. It must be a finite number greater than 0. - `outer_radius` must be greater than `thickness` and less than half of `width` and half of `height`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Ellipse::new

`Sections::ellipse`, `Sections::ellipseF32`. C: `rm_sections_ellipse`, `rm_sections_ellipse_f32`.

**In plain words:** Makes a solid oval. Use it for an oval bar.

**Inputs:** - `width`: the full size along x; a length. It must be a finite number greater than 0. - `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### HollowEllipse::new

`Sections::hollowEllipse`, `Sections::hollowEllipseF32`. C: `rm_sections_hollow_ellipse`, `rm_sections_hollow_ellipse_f32`.

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

**Inputs:** - `width`: the outer size along x; a length. It must be a finite number greater than 0. - `height`: the outer size along y; a length. It must be a finite number greater than 0. - `inner_width`: the inner size along x; less than `width`; a length. It must be a finite number greater than 0. - `inner_height`: the inner size along y; less than `height`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Triangle::new

`Sections::triangle`, `Sections::triangleF32`. C: `rm_sections_triangle`, `rm_sections_triangle_f32`.

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

**Inputs:** - `base`: the bottom edge; a length. It must be a finite number greater than 0. - `height`: the height; a length. It must be a finite number greater than 0. - `apex_offset`: the sideways position of the top point; any finite number.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Trapezoid::new

`Sections::trapezoid`, `Sections::trapezoidF32`. C: `rm_sections_trapezoid`, `rm_sections_trapezoid_f32`.

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

**Inputs:** - `bottom_width`: the bottom edge; a length. It must be a finite number greater than 0. - `top_width`: the top edge; a length. It must be a finite number greater than 0. - `height`: the height; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### RegularPolygon::new

`Sections::regularPolygon`, `Sections::regularPolygonF32`. C: `rm_sections_regular_polygon`, `rm_sections_regular_polygon_f32`.

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

**Inputs:** - `sides`: the number of sides, a whole number of 3 or more. - `circumradius`: the distance from the middle to a corner; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### CircularSector::new

`Sections::circularSector`, `Sections::circularSectorF32`. C: `rm_sections_circular_sector`, `rm_sections_circular_sector_f32`.

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

**Inputs:** - `radius`: the radius; a length. It must be a finite number greater than 0. - `half_angle`: half of the opening angle, in radians; greater than 0 and not more than pi.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### CircularSegment::new

`Sections::circularSegment`, `Sections::circularSegmentF32`. C: `rm_sections_circular_segment`, `rm_sections_circular_segment_f32`.

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

**Inputs:** - `radius`: the radius; a length. It must be a finite number greater than 0. - `half_angle`: half of the angle that the cut spans, in radians; greater than 0 and not more than pi.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Semicircle::new

`Sections::semicircle`, `Sections::semicircleF32`. C: `rm_sections_semicircle`, `rm_sections_semicircle_f32`.

**In plain words:** Makes a half disc. Use it for half of a round bar.

**Inputs:** - `diameter`: the width of the full circle; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### IShape::new

`Sections::iShape`, `Sections::iShapeF32`. C: `rm_sections_i_shape`, `rm_sections_i_shape_f32`.

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

**Inputs:** - `depth`: the total height; a length. It must be a finite number greater than 0. - `top_width`: the top flange width; a length. It must be a finite number greater than 0. - `top_thickness`: the top flange thickness; a length. It must be a finite number greater than 0. - `bottom_width`: the bottom flange width; a length. It must be a finite number greater than 0. - `bottom_thickness`: the bottom flange thickness; a length. It must be a finite number greater than 0. - `web_thickness`: the web thickness; a length. It must be a finite number greater than 0. - The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### IShape::symmetric

`Sections::iShapeSymmetric`, `Sections::iShapeSymmetricF32`. C: `rm_sections_i_shape_symmetric`, `rm_sections_i_shape_symmetric_f32`.

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### IShape::symmetric_filleted

`Sections::iShapeSymmetricFilleted`, `Sections::iShapeSymmetricFilletedF32`. C: `rm_sections_i_shape_symmetric_filleted`, `rm_sections_i_shape_symmetric_filleted_f32`.

**In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. - `root_radius`: the radius of the four inside corners; a length. It must be a finite number greater than 0. It must also satisfy `2*r < depth - 2*flange_thickness` and `2*r < flange_width - web_thickness`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Channel::new

`Sections::channel`, `Sections::channelF32`. C: `rm_sections_channel`, `rm_sections_channel_f32`.

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Tee::new

`Sections::tee`, `Sections::teeF32`. C: `rm_sections_tee`, `rm_sections_tee_f32`.

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Channel::filleted

`Sections::channelFilleted`, `Sections::channelFilletedF32`. C: `rm_sections_channel_filleted`, `rm_sections_channel_filleted_f32`.

**In plain words:** Makes a channel with two rounded inside corners.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < width - web and 2*r < depth - 2*flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Radius zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

### Tee::filleted

`Sections::teeFilleted`, `Sections::teeFilletedF32`. C: `rm_sections_tee_filleted`, `rm_sections_tee_filleted_f32`.

**In plain words:** Makes a tee with two rounded corners below the flange.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; 2*r < width - web and r < depth - flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Radius zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

### Angle::filleted

`Sections::angleFilleted`, `Sections::angleFilletedF32`. C: `rm_sections_angle_filleted`, `rm_sections_angle_filleted_f32`.

**In plain words:** Makes an angle with one rounded inside corner.

**Inputs:** `leg_x`, `leg_y`, `thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < leg_x - thickness and r < leg_y - thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Radius zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

### IShape::symmetric_tapered

`Sections::iShapeSymmetricTapered`, `Sections::iShapeSymmetricTaperedF32`. C: `rm_sections_i_shape_symmetric_tapered`, `rm_sections_i_shape_symmetric_tapered_f32`.

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Slope zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

### Channel::tapered

`Sections::channelTapered`, `Sections::channelTaperedF32`. C: `rm_sections_channel_tapered`, `rm_sections_channel_tapered_f32`.

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Slope zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

### Angle::new

`Sections::angle`, `Sections::angleF32`. C: `rm_sections_angle`, `rm_sections_angle_f32`.

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

**Inputs:** - `leg_x`: the length of the leg along x, with the corner; a length. It must be a finite number greater than 0. - `leg_y`: the length of the leg along y, with the corner; a length. It must be a finite number greater than 0. - `thickness`: the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Angle::equal

`Sections::angleEqual`, `Sections::angleEqualF32`. C: `rm_sections_angle_equal`, `rm_sections_angle_equal_f32`.

**In plain words:** Makes an L-shaped angle with two equal legs.

**Inputs:** - `leg`: the length of each leg, with the corner; a length. It must be a finite number greater than 0. - `thickness`: the thickness; less than `leg`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### ZShape::new

`Sections::zShape`, `Sections::zShapeF32`. C: `rm_sections_z_shape`, `rm_sections_z_shape_f32`.

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0. - `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0. - `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. - `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### polygon

`Sections::polygon`, `Sections::polygonF32`. C: `rm_sections_polygon`, `rm_sections_polygon_f32`.

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

**Inputs:** - `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The plastic fields are `None`.

### polygon_plastic

`Sections::polygonPlastic`, `Sections::polygonPlasticF32`. C: `rm_sections_polygon_plastic`, `rm_sections_polygon_plastic_f32`.

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

**Inputs:** - `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit).

### Composite::section

`Sections::composite`, `Sections::compositeF32`. C: `rm_sections_composite`, `rm_sections_composite_f32`.

**In plain words:** Gives the section numbers of all parts together.

**Inputs:** - None. You call it on a `Composite`.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4.

### torsion_circle

`Sections::torsionCircle`, `Sections::torsionCircleF32`, `Sections::torsionCircleU`, `Sections::torsionCircleF32U`, `Sections::torsionCirclePropagate`, `Sections::torsionCircleF32Propagate`. C: `rm_sections_torsion_circle`, `rm_sections_torsion_circle_f32`, `rm_sections_torsion_circle_u`, `rm_sections_torsion_circle_f32_u`, `rm_sections_torsion_circle_propagate`, `rm_sections_torsion_circle_f32_propagate`.

**In plain words:** Tells you how well a solid round bar resists twisting.

**Inputs:** - `diameter`: the width of the bar; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### torsion_hollow_circle

`Sections::torsionHollowCircle`, `Sections::torsionHollowCircleF32`, `Sections::torsionHollowCircleU`, `Sections::torsionHollowCircleF32U`, `Sections::torsionHollowCirclePropagate`, `Sections::torsionHollowCircleF32Propagate`. C: `rm_sections_torsion_hollow_circle`, `rm_sections_torsion_hollow_circle_f32`, `rm_sections_torsion_hollow_circle_u`, `rm_sections_torsion_hollow_circle_f32_u`, `rm_sections_torsion_hollow_circle_propagate`, `rm_sections_torsion_hollow_circle_f32_propagate`.

**In plain words:** Tells you how well a round pipe resists twisting.

**Inputs:** - `diameter`: the outer width; a length. It must be a finite number greater than 0. - `thickness`: the wall; less than half of `diameter`; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### torsion_ellipse

`Sections::torsionEllipse`, `Sections::torsionEllipseF32`, `Sections::torsionEllipseU`, `Sections::torsionEllipseF32U`, `Sections::torsionEllipsePropagate`, `Sections::torsionEllipseF32Propagate`. C: `rm_sections_torsion_ellipse`, `rm_sections_torsion_ellipse_f32`, `rm_sections_torsion_ellipse_u`, `rm_sections_torsion_ellipse_f32_u`, `rm_sections_torsion_ellipse_propagate`, `rm_sections_torsion_ellipse_f32_propagate`.

**In plain words:** Tells you how well a solid oval bar resists twisting.

**Inputs:** - `width`: the full size along x; a length. It must be a finite number greater than 0. - `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### torsion_equilateral_triangle

`Sections::torsionEquilateralTriangle`, `Sections::torsionEquilateralTriangleF32`, `Sections::torsionEquilateralTriangleU`, `Sections::torsionEquilateralTriangleF32U`, `Sections::torsionEquilateralTrianglePropagate`, `Sections::torsionEquilateralTriangleF32Propagate`. C: `rm_sections_torsion_equilateral_triangle`, `rm_sections_torsion_equilateral_triangle_f32`, `rm_sections_torsion_equilateral_triangle_u`, `rm_sections_torsion_equilateral_triangle_f32_u`, `rm_sections_torsion_equilateral_triangle_propagate`, `rm_sections_torsion_equilateral_triangle_f32_propagate`.

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

**Inputs:** - `side`: the length of one side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### torsion_rectangle

`Sections::torsionRectangle`, `Sections::torsionRectangleF32`, `Sections::torsionRectangleU`, `Sections::torsionRectangleF32U`, `Sections::torsionRectanglePropagate`, `Sections::torsionRectangleF32Propagate`. C: `rm_sections_torsion_rectangle`, `rm_sections_torsion_rectangle_f32`, `rm_sections_torsion_rectangle_u`, `rm_sections_torsion_rectangle_f32_u`, `rm_sections_torsion_rectangle_propagate`, `rm_sections_torsion_rectangle_f32_propagate`.

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

**Inputs:** - `width`: one side; a length. It must be a finite number greater than 0. - `height`: the other side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### torsion_thin_wall_closed

`Sections::torsionThinWallClosed`, `Sections::torsionThinWallClosedF32`. C: `rm_sections_torsion_thin_wall_closed`, `rm_sections_torsion_thin_wall_closed_f32`.

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

**Inputs:** - `enclosed_area`: the area inside the wall midline, in unit^2; finite and greater than 0. - `segments`: a list of `[length, thickness]` pairs for the wall pieces, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

### torsion_thin_wall_open_approx

`Sections::torsionThinWallOpenApprox`, `Sections::torsionThinWallOpenApproxF32`. C: `rm_sections_torsion_thin_wall_open_approx`, `rm_sections_torsion_thin_wall_open_approx_f32`.

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

**Inputs:** - `segments`: a list of `[length, thickness]` pairs for the strips, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

### femTorsionConstant

`Sections::femTorsionConstant`, `Sections::femTorsionConstantF32`. C: `rm_sections_fem_torsion_constant`, `rm_sections_fem_torsion_constant_f32`.

**In plain words:** Torsion constant, in unit^4. The float form and the uncertain form share this row.

### femWarpingConstant

`Sections::femWarpingConstant`, `Sections::femWarpingConstantF32`. C: `rm_sections_fem_warping_constant`, `rm_sections_fem_warping_constant_f32`.

**In plain words:** Warping constant, in unit^6. The float form and the uncertain form share this row.

### femShearCentre

`Sections::femShearCentre`, `Sections::femShearCentreF32`. C: `rm_sections_fem_shear_centre`, `rm_sections_fem_shear_centre_f32`.

**In plain words:** Shear centre coordinates, in length. The float form and the uncertain form share this row.

### femShearAreasPilkey

`Sections::femShearAreasPilkey`, `Sections::femShearAreasPilkeyF32`. C: `rm_sections_fem_shear_areas_pilkey`, `rm_sections_fem_shear_areas_pilkey_f32`.

**In plain words:** Shear areas in unit^2 and coefficients with no unit. The float form and the uncertain form share this row.

### femShearAreasCowper

`Sections::femShearAreasCowper`, `Sections::femShearAreasCowperF32`. C: `rm_sections_fem_shear_areas_cowper`, `rm_sections_fem_shear_areas_cowper_f32`.

**In plain words:** Shear areas in unit^2 and coefficients with no unit. The float form and the uncertain form share this row.

### shift

`Sections::shift`, `Sections::shiftF32`, `Sections::shiftU`, `Sections::shiftF32U`, `Sections::shiftPropagate`, `Sections::shiftF32Propagate`. C: `rm_sections_shift`, `rm_sections_shift_f32`, `rm_sections_shift_u`, `rm_sections_shift_f32_u`, `rm_sections_shift_propagate`, `rm_sections_shift_f32_propagate`.

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

**Inputs:** - `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers. - `area`: the area of the shape, in unit^2. - `dx`, `dy`: the distance between the new axes and the centroid, in your length unit.

**Result:** A `Moments` record about the new axes.

### rotate

`Sections::rotate`, `Sections::rotateF32`, `Sections::rotateU`, `Sections::rotateF32U`, `Sections::rotatePropagate`, `Sections::rotateF32Propagate`. C: `rm_sections_rotate`, `rm_sections_rotate_f32`, `rm_sections_rotate_u`, `rm_sections_rotate_f32_u`, `rm_sections_rotate_propagate`, `rm_sections_rotate_f32_propagate`.

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

**Inputs:** - `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers. - `angle`: the turn of the axes, in radians, counterclockwise.

**Result:** A `Moments` record about the turned axes.

### principal

`Sections::principal`, `Sections::principalF32`, `Sections::principalU`, `Sections::principalF32U`, `Sections::principalPropagate`, `Sections::principalF32Propagate`. C: `rm_sections_principal`, `rm_sections_principal_f32`, `rm_sections_principal_u`, `rm_sections_principal_f32_u`, `rm_sections_principal_propagate`, `rm_sections_principal_f32_propagate`.

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

**Inputs:** - `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.

**Result:** A `Principal` record: `i1` (larger), `i2` (smaller) and `theta`, the angle in radians from the x axis to the axis of `i1`, in (-pi/2, pi/2].

### errorKind

`Sections::errorKind`. C: `rm_sections_error_kind`.

**In plain words:** A status code.

### errorKindName

`Sections::errorKindName`. C: `rm_sections_error_kind_name`.

**In plain words:** Text.

### statusName

`Sections::statusName`. C: `rm_sections_status_name`.

**In plain words:** Text.

### version

`Sections::version`. C: `rm_sections_version`.

**In plain words:** Text.

### noteText

`Sections::noteText`. C: `rm_sections_note_text`.

**In plain words:** Text.

### polygon_batch

This call has no C function in this package.

**In plain words:** Computes many polygons that have the same number of corners in one call. Use it when you have thousands of shapes.

**Inputs:** - `x`, `y`: the corner coordinates of all polygons. Corner i of polygon k is at place `i * polygons + k`. - `polygons`: the number of polygons. - `out`: a list of `polygons` result slots that the call fills.

**Result:** The call fills `out`. Each slot holds the same `Section` that `polygon` gives, or its error.

### rectangle_batch

This call has no C function in this package.

**In plain words:** Computes many solid rectangles in one call.

**Inputs:** - `width`, `height`: the sizes of the rectangles, in your length unit. - `out`: a list of result slots, one for each rectangle.

**Result:** The call fills `out`. Each slot holds the same `Section` that a `Rectangle` gives, or its error.

### batch_kernel

This call has no C function in this package.

**In plain words:** Tells you which code path the batch functions use in this build.

**Inputs:** - None.

**Result:** A text: `scalar`, `x86-64-v3 avx2` or `aarch64 neon`. Without the `simd` feature it is always `scalar`.

Not in this language: Shape::section, torsion_circle_ratio, torsion_ellipse_ratio, torsion_equilateral_triangle_ratio, torsion_hollow_circle_ratio, torsion_rectangle_ratio, torsion_thin_wall_closed_ratio, rotate_ratio, shift_ratio, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::new, Composite::add, IShape::shear_centre_y, IShape::warping_constant, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle
<!-- php-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
