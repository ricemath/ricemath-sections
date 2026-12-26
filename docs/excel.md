# ricemath-sections, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

In Excel you use the library as worksheet functions with the prefix `SECTIONS.`, for example `=SECTIONS.TORSION_CIRCLE(2)`. Excel has 25 of the functions: the torsion constants, the moment changes, the numbers of a polygon section, eight standard shapes, and the finite-element functions of a triangle mesh.

## Install

Nothing is published: there is no AppSource listing and no package registry entry. You build the add-in from a checkout of the repository. There are two add-ins. Both give the same `SECTIONS.<NAME>` functions.

| | Office add-in (this page) | XLL add-in |
|---|---|---|
| Works in | Excel on the web, on Mac and on Windows, with custom functions and a shared runtime | 64-bit Excel for Windows desktop only |
| Needs | a web server for its files, on HTTPS | no web server |
| How it calculates | WebAssembly, in double precision | the native C library, in double precision |
| Install steps | below | [the XLL page](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel-xll.md) |

**Which one to choose.** Use the Office add-in if you use Excel on the web or on a Mac. Use the XLL if you use 64-bit Windows desktop Excel and want no web server. **Load only one of them** in an Excel session, because both register the same names. Neither add-in is signed.

**Office add-in steps.** Owner steps, not run by the gate as an Excel installation procedure. Run the commands from the repository root. The gate checks the local build but never serves HTTPS, opens Excel, uploads manifests, or runs the online validator.

1. Install the wasm target and the host tools, if needed. You need Rust and Node.

   ```sh
   rustup target add wasm32-unknown-unknown
   npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   ```

2. Build and stage wasm, then build the add-in:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-sections-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_sections_wasm.wasm target/wasm/ricemath_sections_wasm.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with your own server and a certificate that Excel trusts. Check that `https://localhost:3000/excel/src/functions.html` and the wasm and JavaScript files next to it load. The URLs in the manifest are placeholders for local sideloading, not a deployed service.
4. In Excel, use **Insert > Add-ins > Upload My Add-in**, and select `target/excel/dist/excel/manifest.xml`. If the menu differs, use the sideload steps of your Excel. Wait for the runtime to start, then enter `=SECTIONS.TORSION_CIRCLE(2)`.
5. Optional: run `office-addin-manifest validate` on `target/excel/dist/excel/manifest.xml`. This online check differs from the offline manifest check of the gate.

**Import.** Excel has no import line. After step 4, the `SECTIONS.` functions are in every worksheet.

## Quick start

Type each formula in a cell. A cell with an array result spills to the right. Comma-separated results below stand for adjacent cells. The last two lines show an error: the cell shows the error code, and a hover shows the message.

The program `excel/examples/example.ts` runs the same formulas without Excel. After you stage wasm, run `node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_sections_wasm.wasm`. Its full source is in the technical notes.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Result (12 significant digits)
=SECTIONS.TORSION_CIRCLE(2) | 1.57079632679
=SECTIONS.TORSION_RECTANGLE(4,6) | 75.1721122082
=SECTIONS.SHIFT({72,32,0},24,2,3) | 288.000000000, 128.000000000, 144.000000000
=SECTIONS.PRINCIPAL({72,32,0}) | 72.0000000000, 32.0000000000, 0.00000000000
=SECTIONS.POLYGON_PLASTIC({0,0;4,0;4,6;0,6}) | 36.0000000000, 24.0000000000, 2.00000000000, 3.00000000000
=SECTIONS.TORSION_CIRCLE(-1) | #NUM!: invalid_input (status 1): diameter must be finite and greater than 0
=SECTIONS.POLYGON_PLASTIC({0,0;1,0}) | #VALUE!: too_few_vertices (status 2)
```

## Functions

Units: use one length unit L for all lengths. Areas are in L², moduli in L³, second moments and torsion constants in L⁴, and angles in radians. Excel does no unit conversion. The library has no shape database, no material data and no design code check.

Limits of the cells: a range is a block of numbers, with no blanks, text or Boolean cells. In an array constant, a comma starts a new column and a semicolon starts a new row. Your Excel can use other separators. Dimensions must be finite and greater than 0, unless the section says otherwise.

| Excel name | Section | Arguments | Result |
|---|---|---|---|
| `SECTIONS.TORSION_CIRCLE` | [TORSION_CIRCLE](#torsion_circle) | diameter | one number |
| `SECTIONS.TORSION_HOLLOW_CIRCLE` | [TORSION_HOLLOW_CIRCLE](#torsion_hollow_circle) | diameter, thickness | one number |
| `SECTIONS.TORSION_ELLIPSE` | [TORSION_ELLIPSE](#torsion_ellipse) | width, height | one number |
| `SECTIONS.TORSION_EQUILATERAL_TRIANGLE` | [TORSION_EQUILATERAL_TRIANGLE](#torsion_equilateral_triangle) | side | one number |
| `SECTIONS.TORSION_RECTANGLE` | [TORSION_RECTANGLE](#torsion_rectangle) | width, height | one number |
| `SECTIONS.TORSION_THIN_WALL_CLOSED` | [TORSION_THIN_WALL_CLOSED](#torsion_thin_wall_closed) | enclosed_area, segments | one number |
| `SECTIONS.TORSION_THIN_WALL_OPEN_APPROX` | [TORSION_THIN_WALL_OPEN_APPROX](#torsion_thin_wall_open_approx) | segments | one number |
| `SECTIONS.SHIFT` | [SHIFT](#shift) | m, area, dx, dy | a row of cells |
| `SECTIONS.ROTATE` | [ROTATE](#rotate) | m, angle | a row of cells |
| `SECTIONS.PRINCIPAL` | [PRINCIPAL](#principal) | m | a row of cells |
| `SECTIONS.POLYGON_PLASTIC` | [POLYGON_PLASTIC](#polygon_plastic) | vertices | a row of cells |
| `SECTIONS.POLYGON` | [POLYGON](#polygon) | vertices | a row of cells |
| `SECTIONS.CIRCULAR_SECTOR` | [CIRCULAR_SECTOR](#circular_sector) | radius, half_angle | a row of 24 cells |
| `SECTIONS.CIRCULAR_SEGMENT` | [CIRCULAR_SEGMENT](#circular_segment) | radius, half_angle | a row of 24 cells |
| `SECTIONS.HOLLOW_RECTANGLE` | [HOLLOW_RECTANGLE](#hollow_rectangle) | width, height, thickness | a row of 24 cells |
| `SECTIONS.RECTANGLE` | [RECTANGLE](#rectangle) | width, height | a row of 24 cells |
| `SECTIONS.CIRCLE` | [CIRCLE](#circle) | diameter | a row of 24 cells |
| `SECTIONS.HOLLOW_CIRCLE` | [HOLLOW_CIRCLE](#hollow_circle) | diameter, thickness | a row of 24 cells |
| `SECTIONS.ELLIPSE` | [ELLIPSE](#ellipse) | width, height | a row of 24 cells |
| `SECTIONS.HOLLOW_ELLIPSE` | [HOLLOW_ELLIPSE](#hollow_ellipse) | width, height, inner_width, inner_height | a row of 24 cells |
| `SECTIONS.TRIANGLE` | [TRIANGLE](#triangle) | base, height, apex_offset | a row of 24 cells |
| `SECTIONS.TRAPEZOID` | [TRAPEZOID](#trapezoid) | bottom_width, top_width, height | a row of 24 cells |
| `SECTIONS.REGULAR_POLYGON` | [REGULAR_POLYGON](#regular_polygon) | sides, circumradius | a row of 24 cells |
| `SECTIONS.I_SHAPE_SYMMETRIC` | [I_SHAPE_SYMMETRIC](#i_shape_symmetric) | depth, flange_width, flange_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.CHANNEL` | [CHANNEL](#channel) | depth, flange_width, flange_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.ANGLE` | [ANGLE](#angle) | leg_x, leg_y, thickness | a row of 24 cells |
| `SECTIONS.Z_SHAPE` | [Z_SHAPE](#z_shape) | depth, flange_width, flange_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.COMPOSITE` | [COMPOSITE](#composite) | range | a row of 24 cells |
| `SECTIONS.I_SHAPE` | [I_SHAPE](#i_shape) | depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.SEMICIRCLE` | [SEMICIRCLE](#semicircle) | diameter | a row of 24 cells |
| `SECTIONS.TEE` | [TEE](#tee) | depth, flange_width, flange_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.HOLLOW_RECTANGLE_ROUNDED` | [HOLLOW_RECTANGLE_ROUNDED](#hollow_rectangle_rounded) | width, height, thickness, outer_radius | a row of cells |
| `SECTIONS.I_SHAPE_SYMMETRIC_FILLETED` | [I_SHAPE_SYMMETRIC_FILLETED](#i_shape_symmetric_filleted) | depth, flange_width, flange_thickness, web_thickness, root_radius | a row of cells |
| `SECTIONS.CHANNEL_FILLETED` | [CHANNEL_FILLETED](#channel_filleted) | depth, flange_width, flange_thickness, web_thickness, root_radius | a row of 24 cells |
| `SECTIONS.TEE_FILLETED` | [TEE_FILLETED](#tee_filleted) | depth, flange_width, flange_thickness, web_thickness, root_radius | a row of 24 cells |
| `SECTIONS.ANGLE_FILLETED` | [ANGLE_FILLETED](#angle_filleted) | leg_x, leg_y, thickness, root_radius | a row of 24 cells |
| `SECTIONS.ANGLE_EQUAL` | [ANGLE_EQUAL](#angle_equal) | leg, thickness | a row of 24 cells |
| `SECTIONS.I_SHAPE_SYMMETRIC_TAPERED` | [I_SHAPE_SYMMETRIC_TAPERED](#i_shape_symmetric_tapered) | depth, flange_width, flange_thickness, web_thickness, slope | a row of 24 cells |
| `SECTIONS.CHANNEL_TAPERED` | [CHANNEL_TAPERED](#channel_tapered) | depth, flange_width, flange_thickness, web_thickness, slope | a row of 24 cells |
| `SECTIONS.FEM_TORSION_CONSTANT` | [FEM_TORSION_CONSTANT](#finite-element-functions) | nodes, triangles | one number |
| `SECTIONS.FEM_WARPING_CONSTANT` | [FEM_WARPING_CONSTANT](#finite-element-functions) | nodes, triangles | one number |
| `SECTIONS.FEM_SHEAR_CENTRE` | [FEM_SHEAR_CENTRE](#finite-element-functions) | nodes, triangles | a row of cells |
| `SECTIONS.FEM_SHEAR_AREAS_PILKEY` | [FEM_SHEAR_AREAS_PILKEY](#finite-element-functions) | nodes, triangles, poisson_ratio | a row of cells |
| `SECTIONS.FEM_SHEAR_AREAS_COWPER` | [FEM_SHEAR_AREAS_COWPER](#finite-element-functions) | nodes, triangles, poisson_ratio | a row of cells |
| `SECTIONS.CIRCULAR_SECTOR_F32` | [CIRCULAR_SECTOR_F32](#single-precision-f32-functions) | radius, half_angle | a row of 24 cells |
| `SECTIONS.CIRCULAR_SEGMENT_F32` | [CIRCULAR_SEGMENT_F32](#single-precision-f32-functions) | radius, half_angle | a row of 24 cells |
| `SECTIONS.HOLLOW_RECTANGLE_F32` | [HOLLOW_RECTANGLE_F32](#single-precision-f32-functions) | width, height, thickness | a row of 24 cells |
| `SECTIONS.RECTANGLE_F32` | [RECTANGLE_F32](#single-precision-f32-functions) | width, height | a row of 24 cells |
| `SECTIONS.CIRCLE_F32` | [CIRCLE_F32](#single-precision-f32-functions) | diameter | a row of 24 cells |
| `SECTIONS.HOLLOW_CIRCLE_F32` | [HOLLOW_CIRCLE_F32](#single-precision-f32-functions) | diameter, thickness | a row of 24 cells |
| `SECTIONS.ELLIPSE_F32` | [ELLIPSE_F32](#single-precision-f32-functions) | width, height | a row of 24 cells |
| `SECTIONS.HOLLOW_ELLIPSE_F32` | [HOLLOW_ELLIPSE_F32](#single-precision-f32-functions) | width, height, inner_width, inner_height | a row of 24 cells |
| `SECTIONS.TRIANGLE_F32` | [TRIANGLE_F32](#single-precision-f32-functions) | base, height, apex_offset | a row of 24 cells |
| `SECTIONS.TRAPEZOID_F32` | [TRAPEZOID_F32](#single-precision-f32-functions) | bottom_width, top_width, height | a row of 24 cells |
| `SECTIONS.REGULAR_POLYGON_F32` | [REGULAR_POLYGON_F32](#single-precision-f32-functions) | sides, circumradius | a row of 24 cells |
| `SECTIONS.I_SHAPE_SYMMETRIC_F32` | [I_SHAPE_SYMMETRIC_F32](#single-precision-f32-functions) | depth, flange_width, flange_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.CHANNEL_F32` | [CHANNEL_F32](#single-precision-f32-functions) | depth, flange_width, flange_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.ANGLE_F32` | [ANGLE_F32](#single-precision-f32-functions) | leg_x, leg_y, thickness | a row of 24 cells |
| `SECTIONS.Z_SHAPE_F32` | [Z_SHAPE_F32](#single-precision-f32-functions) | depth, flange_width, flange_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.COMPOSITE_F32` | [COMPOSITE_F32](#single-precision-f32-functions) | range | a row of 24 cells |
| `SECTIONS.I_SHAPE_F32` | [I_SHAPE_F32](#single-precision-f32-functions) | depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.SEMICIRCLE_F32` | [SEMICIRCLE_F32](#single-precision-f32-functions) | diameter | a row of 24 cells |
| `SECTIONS.TEE_F32` | [TEE_F32](#single-precision-f32-functions) | depth, flange_width, flange_thickness, web_thickness | a row of 24 cells |
| `SECTIONS.POLYGON_PLASTIC_F32` | [POLYGON_PLASTIC_F32](#single-precision-f32-functions) | vertices | a row of cells |
| `SECTIONS.PRINCIPAL_F32` | [PRINCIPAL_F32](#single-precision-f32-functions) | m | a row of cells |
| `SECTIONS.ROTATE_F32` | [ROTATE_F32](#single-precision-f32-functions) | m, angle | a row of cells |
| `SECTIONS.SHIFT_F32` | [SHIFT_F32](#single-precision-f32-functions) | m, area, dx, dy | a row of cells |
| `SECTIONS.TORSION_CIRCLE_F32` | [TORSION_CIRCLE_F32](#single-precision-f32-functions) | diameter | one number |
| `SECTIONS.TORSION_ELLIPSE_F32` | [TORSION_ELLIPSE_F32](#single-precision-f32-functions) | width, height | one number |
| `SECTIONS.TORSION_EQUILATERAL_TRIANGLE_F32` | [TORSION_EQUILATERAL_TRIANGLE_F32](#single-precision-f32-functions) | side | one number |
| `SECTIONS.TORSION_HOLLOW_CIRCLE_F32` | [TORSION_HOLLOW_CIRCLE_F32](#single-precision-f32-functions) | diameter, thickness | one number |
| `SECTIONS.TORSION_RECTANGLE_F32` | [TORSION_RECTANGLE_F32](#single-precision-f32-functions) | width, height | one number |
| `SECTIONS.TORSION_THIN_WALL_CLOSED_F32` | [TORSION_THIN_WALL_CLOSED_F32](#single-precision-f32-functions) | enclosed_area, segments | one number |
| `SECTIONS.TORSION_THIN_WALL_OPEN_APPROX_F32` | [TORSION_THIN_WALL_OPEN_APPROX_F32](#single-precision-f32-functions) | segments | one number |
| `SECTIONS.TORSION_CIRCLE_U` | [Uncertain inputs](#uncertain-inputs-optional) | the inputs of TORSION_CIRCLE, then one standard deviation for each | value, std_dev and note in a row |
| `SECTIONS.TORSION_HOLLOW_CIRCLE_U` | [Uncertain inputs](#uncertain-inputs-optional) | the inputs of TORSION_HOLLOW_CIRCLE, then one standard deviation for each | value, std_dev and note in a row |
| `SECTIONS.TORSION_ELLIPSE_U` | [Uncertain inputs](#uncertain-inputs-optional) | the inputs of TORSION_ELLIPSE, then one standard deviation for each | value, std_dev and note in a row |
| `SECTIONS.TORSION_EQUILATERAL_TRIANGLE_U` | [Uncertain inputs](#uncertain-inputs-optional) | the inputs of TORSION_EQUILATERAL_TRIANGLE, then one standard deviation for each | value, std_dev and note in a row |
| `SECTIONS.TORSION_RECTANGLE_U` | [Uncertain inputs](#uncertain-inputs-optional) | the inputs of TORSION_RECTANGLE, then one standard deviation for each | value, std_dev and note in a row |
| `SECTIONS.SHIFT_U` | [Uncertain inputs](#uncertain-inputs-optional) | the inputs of SHIFT, then one standard deviation for each | value, std_dev and note in a row |
| `SECTIONS.ROTATE_U` | [Uncertain inputs](#uncertain-inputs-optional) | the inputs of ROTATE, then one standard deviation for each | value, std_dev and note in a row |
| `SECTIONS.PRINCIPAL_U` | [Uncertain inputs](#uncertain-inputs-optional) | the inputs of PRINCIPAL, then one standard deviation for each | value, std_dev and note in a row |

Not in this language: Shape::section, Angle::new, Angle::equal, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::new, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::new, Circle::diameter, HollowCircle::new, HollowCircle::diameter, HollowCircle::thickness, Rectangle::new, Rectangle::width, Rectangle::height, Channel::new, Channel::shear_centre_x, Channel::warping_constant, Composite::new, Composite::add, Composite::section, Ellipse::new, HollowEllipse::new, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric, IShape::root_radius, RegularPolygon::new, Trapezoid::new, Triangle::new, polygon_batch, rectangle_batch, batch_kernel, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle.

The Excel functions give torsion constants, moment changes, section properties of polygons and thirteen standard shapes, and torsion, warping and shear numbers of a triangle mesh. The remaining standard shapes and composite sections are available in the Rust, C and wasm APIs.

### `ANGLE_EQUAL`

- **In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:** type `=SECTIONS.ANGLE_EQUAL(leg, thickness)` in a cell. Use a cell address or a range for each argument. Excel uses double precision (`f64`) only.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg` | number (cell or value) | L | the length of each leg | must be a finite number greater than 0. |
  | `thickness` | number (cell or value) | L | the thickness of the legs | must be a finite number greater than 0 and less than `leg`. |

- **Errors:** an input outside its limits gives an error text in the cell, as for the other functions.

### Finite-element functions

These functions use 3-node triangles. `nodes` is a range of 2 columns (x, y of each node, in L). `triangles` is a range of 3 columns (node row numbers, counted from 1). `poisson_ratio` is greater than -1 and at most 0.5.

The results are J (L⁴), Cw (L⁶), the shear centre `x, y` (L), or one row `asy, asz` (L²), `ky, kz`. Pilkey uses the energy method; Cowper is the method of 1966. A bad mesh or value gives `#NUM!`; a wrong number of columns gives `#VALUE!`.

The examples use a unit square of two triangles. They show the call only; use a fine mesh for a result.

```text
=SECTIONS.FEM_TORSION_CONSTANT({0,0;1,0;1,1;0,1},{1,2,3;1,3,4}) | 0.166666666667
=SECTIONS.FEM_WARPING_CONSTANT({0,0;1,0;1,1;0,1},{1,2,3;1,3,4}) | 0.00000000000
=SECTIONS.FEM_SHEAR_CENTRE({0,0;1,0;1,1;0,1},{1,2,3;1,3,4}) | 0.500000000000, 0.500000000000
=SECTIONS.FEM_SHEAR_AREAS_PILKEY({0,0;1,0;1,1;0,1},{1,2,3;1,3,4},0.3) | 0.989461358314, 0.989461358314, 0.989461358314, 0.989461358314
=SECTIONS.FEM_SHEAR_AREAS_COWPER({0,0;1,0;1,1;0,1},{1,2,3;1,3,4},0.3) | 1.00000000000, 1.00000000000, 1.00000000000, 1.00000000000
```

### `TORSION_CIRCLE`

- **In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:** type `=SECTIONS.TORSION_CIRCLE(diameter)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.TORSION_CIRCLE(A1)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (cell or value) | L | the width of the bar | must be a finite number greater than 0. |

- **Result:** One number: the torsion constant, in L⁴.

- **Errors:** `diameter` is not a finite number greater than 0 (`#NUM!` (invalid_input)), or the result is out of range (`#VALUE!` (out_of_range)). The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.TORSION_CIRCLE(2) | 1.57079632679
```

- **Method:** It uses the exact formula for a circle.

### `TORSION_HOLLOW_CIRCLE`

- **In plain words:** Tells you how well a round pipe resists twisting.

- **Call:** type `=SECTIONS.TORSION_HOLLOW_CIRCLE(diameter, thickness)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.TORSION_HOLLOW_CIRCLE(A1, A2)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (cell or value) | L | the outer width | must be a finite number greater than 0. |
  | `thickness` | number (cell or value) | L | the wall | less than half of `diameter`; must be a finite number greater than 0. |

- **Result:** One number: the torsion constant, in L⁴.

- **Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`#NUM!` (invalid_input)), or the result is out of range (`#VALUE!` (out_of_range)). The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.TORSION_HOLLOW_CIRCLE(100,5) | 3376230.35490
```

- **Method:** It uses the exact formula for a ring.

### `TORSION_ELLIPSE`

- **In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:** type `=SECTIONS.TORSION_ELLIPSE(width, height)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.TORSION_ELLIPSE(A1, A2)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number (cell or value) | L | the full size along x | must be a finite number greater than 0. |
  | `height` | number (cell or value) | L | the full size along y | must be a finite number greater than 0. |

- **Result:** One number: the torsion constant, in L⁴.

- **Errors:** An input is not a finite number greater than 0 (`#NUM!` (invalid_input)), or the result is out of range (`#VALUE!` (out_of_range)). The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.TORSION_ELLIPSE(60,40) | 521987.702443
```

- **Method:** It uses the exact formula for an ellipse.

### `TORSION_EQUILATERAL_TRIANGLE`

- **In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:** type `=SECTIONS.TORSION_EQUILATERAL_TRIANGLE(side)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.TORSION_EQUILATERAL_TRIANGLE(A1)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `side` | number (cell or value) | L | the length of one side | must be a finite number greater than 0. |

- **Result:** One number: the torsion constant, in L⁴.

- **Errors:** `side` is not a finite number greater than 0 (`#NUM!` (invalid_input)), or the result is out of range (`#VALUE!` (out_of_range)). The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.TORSION_EQUILATERAL_TRIANGLE(10) | 216.506350946
```

- **Method:** It uses the exact formula for an equilateral triangle.

### `TORSION_RECTANGLE`

- **In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:** type `=SECTIONS.TORSION_RECTANGLE(width, height)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.TORSION_RECTANGLE(A1, A2)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number (cell or value) | L | one side | must be a finite number greater than 0. |
  | `height` | number (cell or value) | L | the other side | must be a finite number greater than 0. |

- **Result:** One number: the torsion constant, in L⁴.

- **Errors:** An input is not a finite number greater than 0 (`#NUM!` (invalid_input)), or the result is out of range (`#VALUE!` (out_of_range)). The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.TORSION_RECTANGLE(4,6) | 75.1721122082
```

- **Method:** It sums an exact series.

### `TORSION_THIN_WALL_CLOSED`

- **In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:** type `=SECTIONS.TORSION_THIN_WALL_CLOSED(enclosed_area, segments)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.TORSION_THIN_WALL_CLOSED(A1, A2)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enclosed_area` | number (cell or value) | L² | the area inside the wall midline, in unit^2 | finite and greater than 0. none |
  | `segments` | range, 1 or more rows by 2 columns | L | the wall pieces `[length, thickness]`, one per row | not empty; every number finite and greater than 0 |

- **Result:** One number: the torsion constant, in L⁴.

- **Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`#NUM!` (invalid_input)), or the result is not finite or is 0 (`#VALUE!` (out_of_range)). The library does not check that the wall is thin or closed. The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.TORSION_THIN_WALL_CLOSED(2500,{50,4;50,4;50,4;50,4}) | 500000.000000
```

- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `TORSION_THIN_WALL_OPEN_APPROX`

- **In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:** type `=SECTIONS.TORSION_THIN_WALL_OPEN_APPROX(segments)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.TORSION_THIN_WALL_OPEN_APPROX(A1)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | range, 1 or more rows by 2 columns | L | the wall pieces `[length, thickness]`, one per row | not empty; every number finite and greater than 0 |

- **Result:** One number: the torsion constant, in L⁴.

- **Errors:** `segments` is empty or holds a bad number (`#NUM!` (invalid_input)), or the result is not finite or is 0 (`#VALUE!` (out_of_range)). The library does not check that the strips are thin. The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.TORSION_THIN_WALL_OPEN_APPROX({100,10;50,5}) | 35416.6666667
```

- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

### `SHIFT`

- **In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:** type `=SECTIONS.SHIFT(m, area, dx, dy)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.SHIFT(A1, A2, A3, A4)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | range, 1 row by 3 columns | L⁴ | `[ixx, iyy, ixy]`: the second moments and the product of inertia | 3 numbers in one row |
  | `area` | number (cell or value) | L² | area of the shape | greater than 0 is expected |
  | `dx` | number (cell or value) | L | shift along x (signed) | finite |
  | `dy` | number (cell or value) | L | shift along y (signed) | finite |

- **Result:** One row of 3 cells `[ixx, iyy, ixy]` (L⁴). It spills to the right into 3 cells.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.SHIFT({72,32,0},24,2,3) | 288.000000000, 128.000000000, 144.000000000
```

- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `ROTATE`

- **In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:** type `=SECTIONS.ROTATE(m, angle)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.ROTATE(A1, A2)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | range, 1 row by 3 columns | L⁴ | `[ixx, iyy, ixy]`: the second moments and the product of inertia | 3 numbers in one row |
  | `angle` | number (cell or value) | rad | turn of the axes, counterclockwise | finite |

- **Result:** One row of 3 cells `[ixx, iyy, ixy]` (L⁴). It spills to the right into 3 cells.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.ROTATE({72,32,0},0.5) | 62.8060461174, 41.1939538826, 16.8294196962
```

- **Method:** It applies the tensor rotation formulas.

### `PRINCIPAL`

- **In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:** type `=SECTIONS.PRINCIPAL(m)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.PRINCIPAL(A1)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | range, 1 row by 3 columns | L⁴ | `[ixx, iyy, ixy]`: the second moments and the product of inertia | 3 numbers in one row |

- **Result:** One row of 3 cells `[i1, i2, theta]`: the larger and smaller moments (L⁴) and the angle in rad, in (-pi/2, pi/2].

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.PRINCIPAL({72,32,10}) | 74.3606797750, 29.6393202250, -0.231823804500
```

- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

### `POLYGON_PLASTIC`

- **In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:** type `=SECTIONS.POLYGON_PLASTIC(vertices)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.POLYGON_PLASTIC(A1)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | range, 3 or more rows by 2 columns | L | the corners `[x, y]`, one per row, in order along the edge | finite numbers; either direction; the closing edge is implied; crossing edges are not checked |

- **Result:** One row of 4 cells `[zpx, zpy, x_pna, y_pna]`: the plastic moduli (L³) and the equal-area axes (L).

- **Errors:** There are fewer than 3 points (`#VALUE!` (too_few_vertices)), a coordinate is NaN or infinite (`#NUM!` (invalid_input)), the area is 0 (`#VALUE!` (zero_area)), or a result is out of range (`#VALUE!` (out_of_range)). The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.POLYGON_PLASTIC({0,0;4,0;4,6;0,6}) | 36.0000000000, 24.0000000000, 2.00000000000, 3.00000000000
```

- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `POLYGON`

- **In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:** type `=SECTIONS.POLYGON(vertices)` in a cell. Use a cell address or a range for each argument, for example `=SECTIONS.POLYGON(A1)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | range, 3 or more rows by 2 columns | L | the corners `[x, y]`, one per row, in order along the edge | finite numbers; either direction; the closing edge is implied; crossing edges are not checked |

- **Result:** One row of 24 cells. The order and units are: `area` (L²); `cx`, `cy` (L); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (L⁴; `polar` is `ixx + iyy`, not the torsion constant); `theta` (rad); `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top` (L); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (L³); `zpx`, `zpy` (empty text: use `POLYGON_PLASTIC` for the plastic moduli).

- **Errors:** There are fewer than 3 points (`#VALUE!` (too_few_vertices)), a coordinate is NaN or infinite (`#NUM!` (invalid_input)), the area is 0 (`#VALUE!` (zero_area)), or a result is out of range (`#VALUE!` (out_of_range)). The library does not check that the edges cross. The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The cell shows the result.

```text
=SECTIONS.POLYGON({0,0;4,0;4,6;0,6}) | 24.0000000000, 2.00000000000, 3.00000000000, 72.0000000000, 32.0000000000, 0.00000000000, 104.000000000, 72.0000000000, 32.0000000000, 0.00000000000, 1.73205080757, 1.15470053838, 1.73205080757, 1.15470053838, 2.00000000000, 2.00000000000, 3.00000000000, 3.00000000000, 24.0000000000, 24.0000000000, 16.0000000000, 16.0000000000, , 
```

- **Method:** It applies Green's theorem to the edges.

### `CIRCULAR_SECTOR`

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

Circular sector symmetric about its vertical axis.

Call `=SECTIONS.CIRCULAR_SECTOR(radius, half_angle)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `radius` | L | Radius in length units, finite and greater than zero. |
| `half_angle` | radians | Half the sector angle in radians, finite, greater than zero and at most pi. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order: area (L²); cx, cy (L); ixx, iyy, ixy, polar, i1, i2 (L⁴); theta (radians); rx, ry, r1, r2 and the four extreme-fibre distances (L); the four elastic and two plastic moduli (L³). Unavailable plastic moduli are blank. Invalid dimensions give `#NUM!` with the input name.

### `CIRCULAR_SEGMENT`

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

Circular segment bounded by a chord and an arc.

Call `=SECTIONS.CIRCULAR_SEGMENT(radius, half_angle)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `radius` | L | Radius in length units, finite and greater than zero. |
| `half_angle` | radians | Half the arc angle in radians, finite, greater than zero and at most pi. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order: area (L²); cx, cy (L); ixx, iyy, ixy, polar, i1, i2 (L⁴); theta (radians); rx, ry, r1, r2 and the four extreme-fibre distances (L); the four elastic and two plastic moduli (L³). Unavailable plastic moduli are blank. Invalid dimensions give `#NUM!` with the input name.

### `HOLLOW_RECTANGLE`

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

Rectangular tube with sharp corners.

Call `=SECTIONS.HOLLOW_RECTANGLE(width, height, thickness)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `width` | L | Outer width in length units, finite and greater than zero. |
| `height` | L | Outer height in length units, finite and greater than zero. |
| `thickness` | L | Wall thickness in length units, finite, positive and less than half of width and height. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order: area (L²); cx, cy (L); ixx, iyy, ixy, polar, i1, i2 (L⁴); theta (radians); rx, ry, r1, r2 and the four extreme-fibre distances (L); the four elastic and two plastic moduli (L³). Unavailable plastic moduli are blank. Invalid dimensions give `#NUM!` with the input name.

### `I_SHAPE`

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

I beam with independently sized top and bottom flanges.

Call `=SECTIONS.I_SHAPE(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `depth` | L | Total depth in length units, finite and greater than zero. |
| `top_width` | L | Top flange width in length units, finite and greater than zero. |
| `top_thickness` | L | Top flange thickness in length units, finite and positive; top_thickness plus bottom_thickness must be less than depth. |
| `bottom_width` | L | Bottom flange width in length units, finite and greater than zero. |
| `bottom_thickness` | L | Bottom flange thickness in length units, finite and greater than zero. |
| `web_thickness` | L | Web thickness in length units, finite, positive and less than both flange widths. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order: area (L²); cx, cy (L); ixx, iyy, ixy, polar, i1, i2 (L⁴); theta (radians); rx, ry, r1, r2 and the four extreme-fibre distances (L); the four elastic and two plastic moduli (L³). Unavailable plastic moduli are blank. Invalid dimensions give `#NUM!` with the input name.

### `SEMICIRCLE`

**In plain words:** Makes a half disc. Use it for half of a round bar.

Solid semicircle with its diameter on the bottom edge.

Call `=SECTIONS.SEMICIRCLE(diameter)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `diameter` | L | Diameter in length units, finite and greater than zero. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order: area (L²); cx, cy (L); ixx, iyy, ixy, polar, i1, i2 (L⁴); theta (radians); rx, ry, r1, r2 and the four extreme-fibre distances (L); the four elastic and two plastic moduli (L³). Unavailable plastic moduli are blank. Invalid dimensions give `#NUM!` with the input name.

### `TEE`

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

Tee section with a top flange and a centred web.

Call `=SECTIONS.TEE(depth, flange_width, flange_thickness, web_thickness)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `depth` | L | Total depth in length units, finite and greater than zero. |
| `flange_width` | L | Flange width in length units, finite and greater than zero. |
| `flange_thickness` | L | Flange thickness in length units, finite, positive and less than depth. |
| `web_thickness` | L | Web thickness in length units, finite, positive and less than flange_width. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order: area (L²); cx, cy (L); ixx, iyy, ixy, polar, i1, i2 (L⁴); theta (radians); rx, ry, r1, r2 and the four extreme-fibre distances (L); the four elastic and two plastic moduli (L³). Unavailable plastic moduli are blank. Invalid dimensions give `#NUM!` with the input name.

### `RECTANGLE`

**In plain words:** Rectangle with its corner at the origin.

Rectangle with its corner at the origin.

Call `=SECTIONS.RECTANGLE(width, height)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `width` | L | Width in length units, finite and greater than zero. |
| `height` | L | Height in length units, finite and greater than zero. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `CIRCLE`

**In plain words:** Solid circle.

Solid circle.

Call `=SECTIONS.CIRCLE(diameter)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `diameter` | L | Diameter in length units, finite and greater than zero. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `HOLLOW_CIRCLE`

**In plain words:** Circular tube.

Circular tube.

Call `=SECTIONS.HOLLOW_CIRCLE(diameter, thickness)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `diameter` | L | Outer diameter in length units, finite and greater than zero. |
| `thickness` | L | Wall thickness in length units, finite, positive and less than diameter/2. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `ELLIPSE`

**In plain words:** Solid ellipse.

Solid ellipse.

Call `=SECTIONS.ELLIPSE(width, height)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `width` | L | Full width in length units, finite and greater than zero. |
| `height` | L | Full height in length units, finite and greater than zero. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `HOLLOW_ELLIPSE`

**In plain words:** Hollow ellipse.

Hollow ellipse.

Call `=SECTIONS.HOLLOW_ELLIPSE(width, height, inner_width, inner_height)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `width` | L | Outer width in length units, finite and greater than zero. |
| `height` | L | Outer height in length units, finite and greater than zero. |
| `inner_width` | L | Inner width in length units, finite, positive and less than width. |
| `inner_height` | L | Inner height in length units, finite, positive and less than height. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `TRIANGLE`

**In plain words:** Triangle on a horizontal base.

Triangle on a horizontal base.

Call `=SECTIONS.TRIANGLE(base, height, apex_offset)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `base` | L | Base length in length units, finite and greater than zero. |
| `height` | L | Height in length units, finite and greater than zero. |
| `apex_offset` | L | Horizontal offset of the apex from the base start, in length units, finite. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `TRAPEZOID`

**In plain words:** Trapezoid with horizontal parallel sides.

Trapezoid with horizontal parallel sides.

Call `=SECTIONS.TRAPEZOID(bottom_width, top_width, height)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `bottom_width` | L | Bottom width in length units, finite and greater than zero. |
| `top_width` | L | Top width in length units, finite and greater than zero. |
| `height` | L | Height in length units, finite and greater than zero. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `REGULAR_POLYGON`

**In plain words:** Regular polygon.

Regular polygon.

Call `=SECTIONS.REGULAR_POLYGON(sides, circumradius)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `sides` | none | Number of sides, a whole number of 3 or more. |
| `circumradius` | L | Circumradius in length units, finite and greater than zero. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `I_SHAPE_SYMMETRIC`

**In plain words:** I beam with equal flanges and sharp corners.

I beam with equal flanges and sharp corners.

Call `=SECTIONS.I_SHAPE_SYMMETRIC(depth, flange_width, flange_thickness, web_thickness)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `depth` | L | Total depth in length units, finite and greater than zero. |
| `flange_width` | L | Flange width in length units, finite and greater than zero. |
| `flange_thickness` | L | Flange thickness in length units, finite, positive and less than depth/2. |
| `web_thickness` | L | Web thickness in length units, finite, positive and less than flange_width. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `CHANNEL`

**In plain words:** Channel section with sharp corners.

Channel section with sharp corners.

Call `=SECTIONS.CHANNEL(depth, flange_width, flange_thickness, web_thickness)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `depth` | L | Total depth in length units, finite and greater than zero. |
| `flange_width` | L | Flange width in length units, finite and greater than zero. |
| `flange_thickness` | L | Flange thickness in length units, finite, positive and less than depth/2. |
| `web_thickness` | L | Web thickness in length units, finite, positive and less than flange_width. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `ANGLE`

**In plain words:** Angle section with unequal legs.

Angle section with unequal legs.

Call `=SECTIONS.ANGLE(leg_x, leg_y, thickness)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `leg_x` | L | Leg length along x in length units, finite and greater than zero. |
| `leg_y` | L | Leg length along y in length units, finite and greater than zero. |
| `thickness` | L | Leg thickness in length units, finite, positive and less than both legs. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `Z_SHAPE`

**In plain words:** Z section with sharp corners.

Z section with sharp corners.

Call `=SECTIONS.Z_SHAPE(depth, flange_width, flange_thickness, web_thickness)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `depth` | L | Total depth in length units, finite and greater than zero. |
| `flange_width` | L | Flange width in length units, finite and greater than zero. |
| `flange_thickness` | L | Flange thickness in length units, finite, positive and less than depth/2. |
| `web_thickness` | L | Web thickness in length units, finite, positive and less than flange_width. |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `COMPOSITE`

**In plain words:** Composite of shape parts.

Composite of shape parts.

Call `=SECTIONS.COMPOSITE(range)`. Inputs can be numbers or cell addresses; calculations use double precision (`f64`).

| Input | Unit | Meaning and limits |
|---|---|---|
| `range` | mixed | One row for each part: shape number (0 rectangle, 1 circle, 2 hollow_circle, 3 hollow_rectangle, 4 ellipse, 5 hollow_ellipse, 6 triangle, 7 trapezoid, 8 regular_polygon, 9 circular_sector, 10 circular_segment, 11 semicircle, 12 i_shape, 13 i_shape_symmetric, 14 channel, 15 tee, 16 angle, 17 angle_equal, 18 z_shape), six shape parameters (unused ones 0), dx, dy, angle in radians, weight (1 solid, -1 hole). |

The result spills into one row of 24 cells in the [POLYGON](#polygon) order. Cells that are not computed are blank. Invalid input gives `#NUM!` with the input name.

### `HOLLOW_RECTANGLE_ROUNDED`

- **In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

- **Call:** type `=SECTIONS.HOLLOW_RECTANGLE_ROUNDED(width, height, thickness, outer_radius)` in a cell. Use a cell address or a number for each argument, for example `=SECTIONS.HOLLOW_RECTANGLE_ROUNDED(A1, A2, A3, A4)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | L | the outer size along x | finite and greater than 0 |
  | `height` | number | L | the outer size along y | finite and greater than 0 |
  | `thickness` | number | L | the wall | finite, greater than 0 and less than `outer_radius` |
  | `outer_radius` | number | L | the outer corner radius | finite, greater than 0 and at most half of `width` and of `height` |

- **Result:** One row of 24 cells, in the same order and with the same units as `POLYGON`. The cells for `zpx` and `zpy` are empty, because the library has no closed form for the plastic moduli of this shape.

- **Errors:** An input is not a finite number greater than 0, or the wall is not less than `outer_radius`, or `outer_radius` is more than half of `width` or of `height` (`#NUM!` (invalid_input)). The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The first cells of the row are shown here; the other 21 follow in the order above.

```text
=SECTIONS.HOLLOW_RECTANGLE_ROUNDED(100,200,10,20) | 5342.47779608, 50.0000000000, 100.000000000, 25309667.6194, 8392706.40765, 0.00000000000, 33702374.0270, 25309667.6194, 8392706.40765, 0.00000000000, 68.8290630972, 39.6350720993, 68.8290630972, 39.6350720993, 50.0000000000, 50.0000000000, 100.000000000, 100.000000000, 253096.676194, 253096.676194, 167854.128153, 167854.128153, 326731.557019, 199607.667216
```

- **Method:** It checks the inputs and then uses the closed form of the outer rounded rectangle less the inner rectangle.

### `I_SHAPE_SYMMETRIC_FILLETED`

- **In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

- **Call:** type `=SECTIONS.I_SHAPE_SYMMETRIC_FILLETED(depth, flange_width, flange_thickness, web_thickness, root_radius)` in a cell. Use a cell address or a number for each argument, for example `=SECTIONS.I_SHAPE_SYMMETRIC_FILLETED(A1, A2, A3, A4, A5)`. Excel uses double precision (`f64`) only. Your list separator can be `;` in some locales.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | L | the total height, with both flanges | finite and greater than 0 |
  | `flange_width` | number | L | the width of the flange, with the web | finite and greater than 0 |
  | `flange_thickness` | number | L | the thickness of a flange | finite, greater than 0 and less than half of `depth` |
  | `web_thickness` | number | L | the thickness of the web | finite, greater than 0 and less than `flange_width` |
  | `root_radius` | number | L | the fillet radius at each root | finite and greater than 0; at most `depth` minus twice `flange_thickness`, and at most `flange_width` minus `web_thickness` |

- **Result:** One row of 24 cells, in the same order and with the same units as `POLYGON`. The cells for `zpx` and `zpy` are empty, because the library has no closed form for the plastic moduli of this shape.

- **Errors:** An input is not a finite number greater than 0, or `flange_thickness` is not less than half of `depth`, or `web_thickness` is not less than `flange_width`, or `root_radius` is too large for the flange or the web (`#NUM!` (invalid_input)). The cell shows the error. Point at the cell to read the message. A range with the wrong number of columns or rows gives `#VALUE!` (bad_call).

- **Example:** type the formula in a cell. The first cells of the row are shown here; the other 21 follow in the order above.

```text
=SECTIONS.I_SHAPE_SYMMETRIC_FILLETED(300,150,15,8,12) | 6783.61065788, 75.0000000000, 150.000000000, 106749359.627, 8455162.31210, 0.00000000000, 115204521.939, 106749359.627, 8455162.31210, 0.00000000000, 125.444661026, 35.3045367798, 125.444661026, 35.3045367798, 75.0000000000, 75.0000000000, 150.000000000, 150.000000000, 711662.397512, 711662.397512, 112735.497495, 112735.497495, 803406.110920, 173895.770526
```

- **Method:** It checks the inputs and then uses the closed form of the two flanges, the web and the four root fillets.

### `CHANNEL_FILLETED`

**Call:** `=SECTIONS.CHANNEL_FILLETED(10,6,1,0.5,0.4)`.

**In plain words:** Makes a channel with two rounded inside corners.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < width - web and 2*r < depth - 2*flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** One row of 24 section values, in the usual order. Lengths use L, area L², moduli L³ and moments L⁴. Plastic cells are blank for positive radius or slope. Excel uses double precision.

**It fails when:** Invalid dimensions, radius or slope give #NUM!; results outside the numeric range give #VALUE!.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Example:** The call above spills a row whose first cell (area) is `16.068673` (six decimal places).

### `TEE_FILLETED`

**Call:** `=SECTIONS.TEE_FILLETED(10,6,1,0.5,0.4)`.

**In plain words:** Makes a tee with two rounded corners below the flange.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; 2*r < width - web and r < depth - flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** One row of 24 section values, in the usual order. Lengths use L, area L², moduli L³ and moments L⁴. Plastic cells are blank for positive radius or slope. Excel uses double precision.

**It fails when:** Invalid dimensions, radius or slope give #NUM!; results outside the numeric range give #VALUE!.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Example:** The call above spills a row whose first cell (area) is `10.568673` (six decimal places).

### `ANGLE_FILLETED`

**Call:** `=SECTIONS.ANGLE_FILLETED(6,10,1,0.4)`.

**In plain words:** Makes an angle with one rounded inside corner.

**Inputs:** `leg_x`, `leg_y`, `thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < leg_x - thickness and r < leg_y - thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** One row of 24 section values, in the usual order. Lengths use L, area L², moduli L³ and moments L⁴. Plastic cells are blank for positive radius or slope. Excel uses double precision.

**It fails when:** Invalid dimensions, radius or slope give #NUM!; results outside the numeric range give #VALUE!.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Example:** The call above spills a row whose first cell (area) is `15.034336` (six decimal places).

### `I_SHAPE_SYMMETRIC_TAPERED`

**Call:** `=SECTIONS.I_SHAPE_SYMMETRIC_TAPERED(10,6,1,0.5,0.1)`.

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** One row of 24 section values, in the usual order. Lengths use L, area L², moduli L³ and moments L⁴. Plastic cells are blank for positive radius or slope. Excel uses double precision.

**It fails when:** Invalid dimensions, radius or slope give #NUM!; results outside the numeric range give #VALUE!.

**Method:** Exact straight outline integrated by the polygon method. No table of shapes is used.

**Example:** The call above spills a row whose first cell (area) is `17.512500` (six decimal places).

### `CHANNEL_TAPERED`

**Call:** `=SECTIONS.CHANNEL_TAPERED(10,6,1,0.5,0.1)`.

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** One row of 24 section values, in the usual order. Lengths use L, area L², moduli L³ and moments L⁴. Plastic cells are blank for positive radius or slope. Excel uses double precision.

**It fails when:** Invalid dimensions, radius or slope give #NUM!; results outside the numeric range give #VALUE!.

**Method:** Exact straight outline integrated by the polygon method. No table of shapes is used.

**Example:** The call above spills a row whose first cell (area) is `19.025000` (six decimal places).

### Single-precision (f32) functions

Each of these 30 functions has a second form with the ending `_F32`, for example `SECTIONS.TORSION_CIRCLE_F32(diameter)`: CIRCULAR_SECTOR, CIRCULAR_SEGMENT, HOLLOW_RECTANGLE, RECTANGLE, CIRCLE, HOLLOW_CIRCLE, ELLIPSE, HOLLOW_ELLIPSE, TRIANGLE, TRAPEZOID, REGULAR_POLYGON, I_SHAPE_SYMMETRIC, CHANNEL, ANGLE, Z_SHAPE, COMPOSITE, I_SHAPE, SEMICIRCLE, TEE, POLYGON_PLASTIC, PRINCIPAL, ROTATE, SHIFT, TORSION_CIRCLE, TORSION_ELLIPSE, TORSION_EQUILATERAL_TRIANGLE, TORSION_HOLLOW_CIRCLE, TORSION_RECTANGLE, TORSION_THIN_WALL_CLOSED and TORSION_THIN_WALL_OPEN_APPROX. The arguments and the order of the results are those of the function without the ending.

Use an `_F32` function when you must get the same bits as the f32 function of the library, for example to compare a result with a single-precision program. Each input is rounded to f32 one time, the library f32 function runs, and the result goes to the cell with no more rounding. The errors are the same as for the f64 function. For all other work, use the f64 function: it has more digits.

## Errors

The add-in gives an Excel cell error. Point at the cell to read the message. The message has the status, the name of the input and the reason.

| Cause | Library error | Excel cell |
|---|---|---|
| A bad dimension or a bad relation, for example a negative diameter | `invalid_input` (status 1) | `#NUM!` |
| A value that is not available | `no_value` | `#NUM!` |
| Fewer than 3 corners, an area of 0, or a result out of range | `too_few_vertices`, `zero_area`, `out_of_range` | `#VALUE!` |
| A wrong number of columns or rows | `bad_call` | `#VALUE!` |
| Any other library error | - | `#VALUE!` |

This is the error example. A hollow circle needs a wall thinner than half the diameter:

```text
=SECTIONS.TORSION_HOLLOW_CIRCLE(100,60) | #NUM!: invalid_input (status 1): thickness must be less than half of the dimension it sits in
=SECTIONS.POLYGON({0,0;1,0}) | #VALUE!: too_few_vertices (status 2)
```

The XLL gives `#NUM!` for invalid dimensions, too few vertices, an area of 0 and an out-of-range result. It gives `#VALUE!` for a wrong range width, a wrong moment row size and a cell that is not a number. See [the XLL page](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel-xll.md).

The add-in does not check the numbers for `SHIFT`, `ROTATE` and `PRINCIPAL`. It checks only the size of the matrix. A NaN or infinite number gives a NaN or infinite result.

## Number types

- Each number in a cell is a double number. The functions without an ending use double precision (`f64`).
- The 17 functions with the ending `_F32` use single precision. See "Single-precision (f32) functions".
- A function that gives many numbers spills them to the right, into adjacent cells.

## Accuracy

The library was compared with a reference calculation at 60 digits, and with a second calculation that does not use the closed form. It has 669 test cases in double precision. The largest error is 0.1788 of the allowed limit, where 1 is the limit. The Excel functions give the same bits as the Rust library for every case. The numbers in this page have 12 significant digits.

## Release notes

The Excel add-ins have no release yet. They are in this repository and in no package registry. The shared geometry is the Rust library; its releases are 0.1.0 and 0.1.1, both on 2026-12-08. See the [full CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Uncertain inputs (optional)

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

Existing formulas do not change. The functions below add a form with `_U` at the end for a user who has a measured value with a standard deviation.

The same name cannot work, because a cell holds one number: the plain function gives one number, and the uncertain form must give value, standard deviation and note. So the `_U` function is a separate name.

Arguments: the inputs in the same order as the plain function, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0 (an exact input). The result is a row of three cells: value, std_dev, note. A function with more than one output gives one row for each output. The note cell is empty, or holds the text of the near_limit warning. An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell. A refused call (for example a negative, infinite or NaN standard deviation) shows the error that the add-in uses for bad input, with the reason in the text.

| Plain formula | Uncertain formula |
| --- | --- |
| `=TORSION_CIRCLE(10)` | `=TORSION_CIRCLE_U(10, 0.1)` |
| `=TORSION_RECTANGLE(20, 10)` | `=TORSION_RECTANGLE_U(20, 10, 0.2, 0.1)` |
| `=SHIFT(A2:C2, 1, 2)` | `=SHIFT_U(A2:C2, 1, 2, A3:C3, 0, 0)` |

The `_U` forms exist for the functions that `docs/uncertainty-scope.md` marks as in scope and that Excel already has: `TORSION_CIRCLE_U`, `TORSION_HOLLOW_CIRCLE_U`, `TORSION_ELLIPSE_U`, `TORSION_EQUILATERAL_TRIANGLE_U`, `TORSION_RECTANGLE_U`, `SHIFT_U` and `ROTATE_U`. A function that Excel does not have today is not in scope and has no `_U` form here.

## Technical notes

The XLL has its own technical page: [docs/excel-xll.md](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel-xll.md).

### How it works

`excel/manifest.xml` declares namespace `SECTIONS` and the long-lived shared runtime page `excel/src/functions.html`. The page loads Office.js and `register.js`. On Office readiness, registration fetches wasm, loads the JavaScript wrapper, calls `setEngine`, installs the Office.js error factory, and associates every metadata ID with its TypeScript function.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from `@customfunction`, `@param`, and result declarations in `excel/src/functions.ts`. The manifest points to this metadata, the script, and the shared page. The build checks metadata and manifest, compiles erasable TypeScript, and copies runtime assets and wrapper. It copies wasm when already built; otherwise it prints an explicit skip, so build wasm before sideloading.

Calls use `engine().f64` in `wasm/js/sections.js`, then the plain wasm ABI in `wasm/`, the C boundary in `capi/`, and Rust geometry in `src/`. See the [wasm guide](wasm.md) for ABI and native-versus-wasm bit checks.

### Lint and tests

`nice -n 10 tools/gate.sh` installs no npm packages. Install host tools with `npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node`. `RICEMATH_JS_TOOLS` overrides this prefix; the gate adds its `node_modules/.bin` to `PATH`.

The Excel gate steps are:

- `node excel/tools/addin.mjs functions-json --check`: metadata matches JSDoc.
- `tsc -p excel/tsconfig.json --noEmit`, then strict test type checks using host `@types/node`, including example imports.
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests` and `prettier --config excel/package.json --check excel`, plus lint exception syntax checks.
- `node excel/tools/addin.mjs check-manifest`: offline XML, namespace, version, and resource checks.
- `node --experimental-strip-types --test excel/tests/*.test.ts` with `RICEMATH_SECTIONS_WASM` set to staged wasm and `RICEMATH_SECTIONS_RESULTS` to the native fixture-results stream.
- `node excel/tools/addin.mjs build target/excel/dist`: local build.

Lint exceptions use `// eslint-disable-next-line <rule> -- <reason>` with a named rule and reason. Never edit generated metadata by hand; regenerate with `node excel/tools/addin.mjs functions-json` after declaration changes, then run `--check`.

Node tests cover dispatch, errors, registration, metadata and manifest rejection, and f64 fixture replay against native results. Documentation tests compare output line by line with line diagnostics, require exact example source, and check every metadata ID. Missing host tools or wasm target produce explicit `SKIPPED` messages; skips do not prove omitted checks. A full successful gate ends with `GATE GREEN`.

The test `excel/tests/docs.test.ts` also replays every formula that this page shows, through the same code as the add-in, and compares the cell text with the page.

### The example program

The complete source of `excel/examples/example.ts` is:

```ts
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/sections.js";
import { setEngine } from "../src/engine.ts";
import {
  polygon_plastic,
  principal,
  shift,
  torsion_circle,
  torsion_rectangle,
} from "../src/functions.ts";

export function formatCell(value: number | number[][]): string {
  return typeof value === "number"
    ? value.toPrecision(12)
    : value
        .map((row: number[]): string =>
          row.map((n: number): string => n.toPrecision(12)).join(", "),
        )
        .join("; ");
}

function printCell(formula: string, calculate: () => number | number[][]): void {
  let cell: string;
  try {
    cell = formatCell(calculate());
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    cell = error.message;
  }
  console.log(`${formula} | ${cell}`);
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path)
    throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
  setEngine(await load(await readFile(path)));
  console.log("Formula | Result (12 significant digits)");
  printCell("=SECTIONS.TORSION_CIRCLE(2)", (): number => torsion_circle(2));
  printCell("=SECTIONS.TORSION_RECTANGLE(4,6)", (): number => torsion_rectangle(4, 6));
  printCell("=SECTIONS.SHIFT({72,32,0},24,2,3)", (): number[][] => shift([[72, 32, 0]], 24, 2, 3));
  printCell("=SECTIONS.PRINCIPAL({72,32,0})", (): number[][] => principal([[72, 32, 0]]));
  printCell("=SECTIONS.POLYGON_PLASTIC({0,0;4,0;4,6;0,6})", (): number[][] =>
    polygon_plastic([
      [0, 0],
      [4, 0],
      [4, 6],
      [0, 6],
    ]),
  );
  printCell("=SECTIONS.TORSION_CIRCLE(-1)", (): number => torsion_circle(-1));
  printCell("=SECTIONS.POLYGON_PLASTIC({0,0;1,0})", (): number[][] =>
    polygon_plastic([
      [0, 0],
      [1, 0],
    ]),
  );
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
