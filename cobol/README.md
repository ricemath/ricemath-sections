# ricemath-sections for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

This library measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you its area, where its middle is, and how well it resists bending and twisting. You use it from GnuCOBOL 3 or later. It does geometry only. You must check your own design.

The source is in [the cobol folder](https://github.com/ricemath/ricemath-sections/tree/main/cobol).

## How to install

You need GnuCOBOL 3 or later and Rust. Get the source of the repository. Then build the C library:

```sh
cargo build --release -p ricemath-sections-capi
```

Compile your program with the copybooks and the library:

```sh
cobc -x -free -fstatic-call -I cobol/copy cobol/examples/pipe.cob \
    -L target/release -lricemath_sections_capi
LD_LIBRARY_PATH=target/release ./pipe
```

## Example

This is `cobol/examples/pipe.cob`. It measures a pipe with an outside diameter of 100 and a wall of 5. If the diameter is in millimetres, the area is in square millimetres.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. pipe.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rm-constants.cpy".
       COPY "rm-detail.cpy".
       COPY "rm-section.cpy".
       01 ST          BINARY-LONG SIGNED.
       01 DIAMETER    COMP-2 VALUE 100.
       01 WALL        COMP-2 VALUE 5.
       01 SHOWN       PIC Z(8)9.999.
       PROCEDURE DIVISION.
           CALL "rm_sections_hollow_circle" USING BY VALUE DIAMETER WALL
               BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST
           IF ST NOT = RM-OK
               DISPLAY "error " ST
               STOP RUN RETURNING 1
           END-IF
           MOVE RM-AREA TO SHOWN
           DISPLAY "area      " FUNCTION TRIM(SHOWN)
           MOVE RM-IXX TO SHOWN
           DISPLAY "ixx       " FUNCTION TRIM(SHOWN)
           MOVE RM-ZX-TOP TO SHOWN
           DISPLAY "modulus   " FUNCTION TRIM(SHOWN)
           STOP RUN.
```

The output is:

<!-- expected output of cobol/examples/pipe.cob -->
```text
area      1492.256
ixx       1688115.177
modulus   33762.303
```

## How to pass values

- A C `double` is `COMP-2`. A C `float` is `COMP-1`. Pass numbers `BY VALUE`.
- One exception: GnuCOBOL turns a `COMP-1` passed `BY VALUE` into a double, so a `_f32` function reads a wrong number. Put the 4 bytes of the float first in a `COMP-2` filled with zero bytes, and pass that `COMP-2` `BY VALUE`. This works on x86-64 and ARM64. The `double` functions need no such step. Arrays and records of `COMP-1` need no such step.

```cobol
       01 WIDE         COMP-2.
       01 WIDE-BYTES REDEFINES WIDE.
          05 NARROW    COMP-1.
          05 FILLER    PIC X(4).
      *> ...
           MOVE LOW-VALUES TO WIDE-BYTES
           MOVE 2.5 TO NARROW
           CALL "rm_sections_circle_f32" USING BY VALUE WIDE
               BY REFERENCE RM-SECTION-F32 RM-DETAIL RETURNING ST
```
- A count (`size_t`) is `BINARY-DOUBLE UNSIGNED`. Pass it `BY VALUE UNSIGNED SIZE IS AUTO`. Do the same for the number of sides (`BINARY-LONG UNSIGNED`).
- Arrays and result records go `BY REFERENCE`.
- Points are pairs x, y. Thin-wall segments are pairs length, thickness. Triangle node numbers start at 0.
- The last argument is the error record. You can write `BY REFERENCE OMITTED`.
- No function of this library takes a callback, so every function can be called from COBOL.

| Copybook | What it holds |
|---|---|
| `rm-constants.cpy` | status codes, detail flags, shape numbers |
| `rm-detail.cpy` | the error record |
| `rm-section.cpy`, `rm-section-f32.cpy` | the section results |
| `rm-results.cpy` | plastic, shear area, moment and principal results |
| `rm-part.cpy` | one part of a composite section |

## How to read an error

Each function returns a status in `RETURNING` (`BINARY-LONG SIGNED`). The value 0 means success. Any other value means that the output record was not changed. Your program goes on running.

- `CALL "rm_sections_error_kind" USING BY VALUE ST RETURNING KIND-CODE` gives the kind: 1 invalid input, 2 too few vertices, 3 zero area, 4 out of range, 5 null pointer, 6 panic, 7 unknown.
- `rm_sections_error_kind_name` (takes the status) and `rm_sections_status_name` (takes the kind) return a pointer to a name. `rm_sections_version` returns a pointer to the version. `cobol/tests/errors.cob` shows how to read such text.
- `ST / 256 - 1` is the position of the bad argument, counted from 0, when the status is 256 or more.
- `RM-DETAIL-FIELD` holds the name of the bad input and `RM-DETAIL-REASON` says why. Each text ends at the first zero byte.

## Functions

Each function also has a float form whose name ends in `_f32`. Lengths use one unit of your choice. Areas are in unit^2, moduli in unit^3, second moments and torsion constants in unit^4. Angles are in radians.

### `Shape::section`

**In plain words:** Gives all the section numbers of a shape that you made. Use it when you want the area, the centroid, the moments and the moduli.

**Call:** every shape function fills the `RM-SECTION` record itself.

### `polygon_plastic`

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

**Call:** `CALL "rm_sections_polygon_plastic"` (float form: `"rm_sections_polygon_plastic_f32"`).

**Inputs:**
- `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit).

### `polygon`

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

**Call:** `CALL "rm_sections_polygon"` (float form: `"rm_sections_polygon_f32"`).

**Inputs:**
- `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The plastic fields are NaN.

### `torsion_circle`

**In plain words:** Tells you how well a solid round bar resists twisting.

**Call:** `CALL "rm_sections_torsion_circle"` (float form: `"rm_sections_torsion_circle_f32"`).

**Inputs:**
- `diameter`: the width of the bar; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### `torsion_ellipse`

**In plain words:** Tells you how well a solid oval bar resists twisting.

**Call:** `CALL "rm_sections_torsion_ellipse"` (float form: `"rm_sections_torsion_ellipse_f32"`).

**Inputs:**
- `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### `torsion_equilateral_triangle`

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

**Call:** `CALL "rm_sections_torsion_equilateral_triangle"` (float form: `"rm_sections_torsion_equilateral_triangle_f32"`).

**Inputs:**
- `side`: the length of one side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### `torsion_hollow_circle`

**In plain words:** Tells you how well a round pipe resists twisting.

**Call:** `CALL "rm_sections_torsion_hollow_circle"` (float form: `"rm_sections_torsion_hollow_circle_f32"`).

**Inputs:**
- `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; less than half of `diameter`; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### `torsion_rectangle`

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

**Call:** `CALL "rm_sections_torsion_rectangle"` (float form: `"rm_sections_torsion_rectangle_f32"`).

**Inputs:**
- `width`: one side; a length. It must be a finite number greater than 0.
- `height`: the other side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

### `torsion_thin_wall_closed`

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

**Call:** `CALL "rm_sections_torsion_thin_wall_closed"` (float form: `"rm_sections_torsion_thin_wall_closed_f32"`).

**Inputs:**
- `enclosed_area`: the area inside the wall midline, in unit^2; finite and greater than 0.
- `segments`: a list of `[length, thickness]` pairs for the wall pieces, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

### `torsion_thin_wall_open_approx`

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

**Call:** `CALL "rm_sections_torsion_thin_wall_open_approx"` (float form: `"rm_sections_torsion_thin_wall_open_approx_f32"`).

**Inputs:**
- `segments`: a list of `[length, thickness]` pairs for the strips, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

### `principal`

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

**Call:** `CALL "rm_sections_principal"` (float form: `"rm_sections_principal_f32"`).

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.

**Result:** A `Principal` record: `i1` (larger), `i2` (smaller) and `theta`, the angle in radians from the x axis to the axis of `i1`, in (-pi/2, pi/2].

### `rotate`

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

**Call:** `CALL "rm_sections_rotate"` (float form: `"rm_sections_rotate_f32"`).

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `angle`: the turn of the axes, in radians, counterclockwise.

**Result:** A `Moments` record about the turned axes.

### `shift`

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

**Call:** `CALL "rm_sections_shift"` (float form: `"rm_sections_shift_f32"`).

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `area`: the area of the shape, in unit^2.
- `dx`, `dy`: the distance between the new axes and the centroid, in your length unit.

**Result:** A `Moments` record about the new axes.

### `Angle::new`

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

**Call:** `CALL "rm_sections_angle"` (float form: `"rm_sections_angle_f32"`).

**Inputs:**
- `leg_x`: the length of the leg along x, with the corner; a length. It must be a finite number greater than 0.
- `leg_y`: the length of the leg along y, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `Angle::equal`

**In plain words:** Makes an L-shaped angle with two equal legs.

**Call:** `CALL "rm_sections_angle_equal"` (float form: `"rm_sections_angle_equal_f32"`).

**Inputs:**
- `leg`: the length of each leg, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness; less than `leg`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `ZShape::new`

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

**Call:** `CALL "rm_sections_z_shape"` (float form: `"rm_sections_z_shape_f32"`).

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `Circle::new`

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

**Call:** `CALL "rm_sections_circle"` (float form: `"rm_sections_circle_f32"`).

**Inputs:**
- `diameter`: the width of the circle; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `HollowCircle::new`

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

**Call:** `CALL "rm_sections_hollow_circle"` (float form: `"rm_sections_hollow_circle_f32"`).

**Inputs:**
- `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `diameter`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `Rectangle::new`

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

**Call:** `CALL "rm_sections_rectangle"` (float form: `"rm_sections_rectangle_f32"`).

**Inputs:**
- `width`: the size along x; a length. It must be a finite number greater than 0.
- `height`: the size along y; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `Channel::new`

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

**Call:** `CALL "rm_sections_channel"` (float form: `"rm_sections_channel_f32"`).

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `Tee::new`

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

**Call:** `CALL "rm_sections_tee"` (float form: `"rm_sections_tee_f32"`).

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `CircularSector::new`

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

**Call:** `CALL "rm_sections_circular_sector"` (float form: `"rm_sections_circular_sector_f32"`).

**Inputs:**
- `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the opening angle, in radians; greater than 0 and not more than pi.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `Semicircle::new`

**In plain words:** Makes a half disc. Use it for half of a round bar.

**Call:** `CALL "rm_sections_semicircle"` (float form: `"rm_sections_semicircle_f32"`).

**Inputs:**
- `diameter`: the width of the full circle; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `Composite::new`

**In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

**Call:** `CALL "rm_sections_composite"` (float form: `"rm_sections_composite_f32"`).

**Inputs:**
- None.

**Result:** An empty `Composite`.

### `Ellipse::new`

**In plain words:** Makes a solid oval. Use it for an oval bar.

**Call:** `CALL "rm_sections_ellipse"` (float form: `"rm_sections_ellipse_f32"`).

**Inputs:**
- `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `HollowEllipse::new`

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

**Call:** `CALL "rm_sections_hollow_ellipse"` (float form: `"rm_sections_hollow_ellipse_f32"`).

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `inner_width`: the inner size along x; less than `width`; a length. It must be a finite number greater than 0.
- `inner_height`: the inner size along y; less than `height`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `HollowRectangle::new`

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

**Call:** `CALL "rm_sections_hollow_rectangle"` (float form: `"rm_sections_hollow_rectangle_f32"`).

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `width` and less than half of `height`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `IShape::new`

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

**Call:** `CALL "rm_sections_i_shape"` (float form: `"rm_sections_i_shape_f32"`).

**Inputs:**
- `depth`: the total height; a length. It must be a finite number greater than 0.
- `top_width`: the top flange width; a length. It must be a finite number greater than 0.
- `top_thickness`: the top flange thickness; a length. It must be a finite number greater than 0.
- `bottom_width`: the bottom flange width; a length. It must be a finite number greater than 0.
- `bottom_thickness`: the bottom flange thickness; a length. It must be a finite number greater than 0.
- `web_thickness`: the web thickness; a length. It must be a finite number greater than 0.
- The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `IShape::symmetric`

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

**Call:** `CALL "rm_sections_i_shape_symmetric"` (float form: `"rm_sections_i_shape_symmetric_f32"`).

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `CircularSegment::new`

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

**Call:** `CALL "rm_sections_circular_segment"` (float form: `"rm_sections_circular_segment_f32"`).

**Inputs:**
- `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the angle that the cut spans, in radians; greater than 0 and not more than pi.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `RegularPolygon::new`

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

**Call:** `CALL "rm_sections_regular_polygon"` (float form: `"rm_sections_regular_polygon_f32"`).

**Inputs:**
- `sides`: the number of sides, a whole number of 3 or more.
- `circumradius`: the distance from the middle to a corner; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `Trapezoid::new`

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

**Call:** `CALL "rm_sections_trapezoid"` (float form: `"rm_sections_trapezoid_f32"`).

**Inputs:**
- `bottom_width`: the bottom edge; a length. It must be a finite number greater than 0.
- `top_width`: the top edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### `Triangle::new`

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

**Call:** `CALL "rm_sections_triangle"` (float form: `"rm_sections_triangle_f32"`).

**Inputs:**
- `base`: the bottom edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.
- `apex_offset`: the sideways position of the top point; any finite number.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

### Finite element functions

These work on a triangle mesh of the section. Each takes the node pairs x, y, the number of nodes, the node numbers of the triangles (three per triangle, each `BINARY-DOUBLE UNSIGNED`, the first node is 0) and the number of triangles.

| Call | Extra input | Result |
|---|---|---|
| `rm_sections_fem_torsion_constant` | none | one number, the torsion constant, unit^4 |
| `rm_sections_fem_warping_constant` | none | one number, the warping constant, unit^6 |
| `rm_sections_fem_shear_centre` | none | two numbers, x and y of the shear centre, a length |
| `rm_sections_fem_shear_areas_pilkey` | Poisson's ratio | `RM-SHEAR-AREAS`: shear areas in unit^2 and their factors |
| `rm_sections_fem_shear_areas_cowper` | Poisson's ratio | `RM-SHEAR-AREAS`: shear areas in unit^2 and their factors |

Not in this language: `Angle::leg_x`, `Angle::leg_y`, `Angle::thickness`, `Angle::shear_centre`, `ZShape::depth`, `ZShape::flange_width`, `ZShape::flange_thickness`, `ZShape::web_thickness`, `ZShape::shear_centre`, `ZShape::warping_constant`, `Circle::diameter`, `HollowCircle::diameter`, `HollowCircle::thickness`, `Rectangle::width`, `Rectangle::height`, `Channel::shear_centre_x`, `Channel::warping_constant`, `Tee::shear_centre_y`, `CircularSector::annular`, `CircularSector::inner_radius`, `CircularSector::radius`, `CircularSector::half_angle`, `Semicircle::diameter`, `Composite::add`, `Composite::section`, `HollowRectangle::rounded`, `IShape::shear_centre_y`, `IShape::warping_constant`, `IShape::symmetric_filleted`, `IShape::root_radius`, `IShape::depth`, `IShape::top_width`, `IShape::top_thickness`, `IShape::bottom_width`, `IShape::bottom_thickness`, `IShape::web_thickness`, `CircularSegment::radius`, `CircularSegment::half_angle`, `polygon_batch`, `rectangle_batch`, `batch_kernel`

## Release notes

- First COBOL release: copybooks, calls to every function of the C library, and an example.

## Root fillets and tapered flanges

### `channel_filleted` (`Channel::filleted`)

**In plain words:** Makes a channel with two rounded inside corners.

**Call:** `CALL "rm_sections_channel_filleted" USING BY VALUE DEPTH FLANGE-WIDTH FLANGE-THICKNESS WEB-THICKNESS ROOT-RADIUS BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST`.

**Inputs:** The scalar arguments are `COMP-2`, in the order shown. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. The `_f32` form uses the float calling convention described above and `RM-SECTION-F32`.

**Result:** Caller-owned `RM-SECTION`. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. A nonzero status identifies the input; the output stays unchanged.

**Example:** With inputs `10.0, 6.0, 1.0, 0.5, 0.25` the call returns status `0` and area `16.02682523`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `tee_filleted` (`Tee::filleted`)

**In plain words:** Makes a tee with two rounded corners below the flange.

**Call:** `CALL "rm_sections_tee_filleted" USING BY VALUE DEPTH FLANGE-WIDTH FLANGE-THICKNESS WEB-THICKNESS ROOT-RADIUS BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST`.

**Inputs:** The scalar arguments are `COMP-2`, in the order shown. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. The `_f32` form uses the float calling convention described above and `RM-SECTION-F32`.

**Result:** Caller-owned `RM-SECTION`. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. A nonzero status identifies the input; the output stays unchanged.

**Example:** With inputs `10.0, 6.0, 1.0, 0.5, 0.25` the call returns status `0` and area `10.52682523`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `hollow_rectangle_rounded` (`HollowRectangle::rounded`)

**In plain words:** Makes a rectangular tube with round outer corners.

**Call:** `CALL "rm_sections_hollow_rectangle_rounded" USING BY VALUE WIDTH HEIGHT THICKNESS OUTER-RADIUS BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST`.

**Inputs:** The scalar arguments are `COMP-2`, in the order shown. Use one length unit for all dimensions. The `_f32` form uses the float calling convention described above and `RM-SECTION-F32`.

**Result:** Caller-owned `RM-SECTION`. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians.

**It fails when:** Dimensions must be finite and positive. The outer radius must be greater than the wall thickness and less than half the width and half the height. A nonzero status identifies the input; the output stays unchanged.

**Example:** With inputs `4.0, 6.0, 1.0, 1.5` the call returns status `0` and area `14.28318531`.

**Method:** Rectangles minus rounded corner regions, combined by the parallel-axis theorem.

### `i_shape_symmetric_filleted` (`IShape::symmetric_filleted`)

**In plain words:** Makes an equal-flange I beam with four rounded inside corners.

**Call:** `CALL "rm_sections_i_shape_symmetric_filleted" USING BY VALUE DEPTH FLANGE-WIDTH FLANGE-THICKNESS WEB-THICKNESS ROOT-RADIUS BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST`.

**Inputs:** The scalar arguments are `COMP-2`, in the order shown. Use one length unit for all dimensions. Radius may be zero. The `_f32` form uses the float calling convention described above and `RM-SECTION-F32`.

**Result:** Caller-owned `RM-SECTION`. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians.

**It fails when:** Dimensions must be finite and positive. The radius must be finite and nonnegative, and the corners must fit within the flange and web. A nonzero status identifies the input; the output stays unchanged.

**Example:** With inputs `10.0, 6.0, 1.0, 0.5, 0.75` the call returns status `0` and area `16.48285413`.

**Method:** Exact integration of the added corner pieces.

### `angle_filleted` (`Angle::filleted`)

**In plain words:** Makes an angle with one rounded inside corner.

**Call:** `CALL "rm_sections_angle_filleted" USING BY VALUE LEG-X LEG-Y THICKNESS ROOT-RADIUS BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST`.

**Inputs:** The scalar arguments are `COMP-2`, in the order shown. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. The `_f32` form uses the float calling convention described above and `RM-SECTION-F32`.

**Result:** Caller-owned `RM-SECTION`. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. A nonzero status identifies the input; the output stays unchanged.

**Example:** With inputs `6.0, 10.0, 1.0, 0.25` the call returns status `0` and area `15.01341261`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `i_shape_symmetric_tapered` (`IShape::symmetric_tapered`)

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Call:** `CALL "rm_sections_i_shape_symmetric_tapered" USING BY VALUE DEPTH FLANGE-WIDTH FLANGE-THICKNESS WEB-THICKNESS SLOPE BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST`.

**Inputs:** The scalar arguments are `COMP-2`, in the order shown. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. The `_f32` form uses the float calling convention described above and `RM-SECTION-F32`.

**Result:** Caller-owned `RM-SECTION`. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. A nonzero status identifies the input; the output stays unchanged.

**Example:** With inputs `10.0, 6.0, 1.0, 0.5, 0.1` the call returns status `0` and area `17.5125`.

**Method:** Exact integration of added root pieces or of the straight outline.

### `channel_tapered` (`Channel::tapered`)

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Call:** `CALL "rm_sections_channel_tapered" USING BY VALUE DEPTH FLANGE-WIDTH FLANGE-THICKNESS WEB-THICKNESS SLOPE BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST`.

**Inputs:** The scalar arguments are `COMP-2`, in the order shown. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. The `_f32` form uses the float calling convention described above and `RM-SECTION-F32`.

**Result:** Caller-owned `RM-SECTION`. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. A nonzero status identifies the input; the output stays unchanged.

**Example:** With inputs `10.0, 6.0, 1.0, 0.5, 0.1` the call returns status `0` and area `19.025`.

**Method:** Exact integration of added root pieces or of the straight outline.

## Uncertainty (optional)

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

This section is for a caller who has a measured number with a standard deviation. Plain calls do not change.

Copy `rm-uncertain.cpy`. Its entries end in `-U`. Call the C function with the ending `_propagate` (COBOL passes arrays by reference). Plain call and uncertain call side by side (see `cobol/examples/uncertain.cob`):

```cobol
CALL "rm_sections_torsion_rectangle" USING BY VALUE W-WIDTH W-HEIGHT
    BY REFERENCE W-J RM-DETAIL RETURNING ST
CALL "rm_sections_torsion_rectangle_propagate" USING
    BY REFERENCE RM-U-VALUE-U RM-U-STD-DEV-U OMITTED
    RM-U-OUT-VALUE-U RM-U-OUT-STD-DEV-U RM-U-NOTE-U RM-U-GRAD-U
    RM-DETAIL RETURNING ST
```

How to read the note: status 0 does not mean note 0. `RM-U-NOTE(1)` is kind + 256 * (input position + 1). Kind 1 (`RM-NOTE-NEAR-LIMIT-U`) is not an error: the result is complete, and the input is within 2 standard deviations of its limit. Kind 2 is unavailable. `CALL "rm_sections_note_text"` gives the text.

Plain calls do not change.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
