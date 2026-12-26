# Excel XLL

This page is for the XLL add-in: it installs in 64-bit Excel for Windows desktop and calls the native library. For every function, with its inputs, result, errors and examples, read [the main Excel page](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md). That page also tells you which add-in to choose. This page keeps the install steps and the technical text of the XLL.

## Status

The XLL supports **64-bit Excel for Windows desktop only**. It offers double precision and the single-precision forms listed below
through the C library. It is not signed and is not published.
Owner decision D55: this add-in is **never code-signed**.

The results are geometry only, with no shape database, design code checks,
material data or assigned units. A result is not a design. The user is
responsible for its use.

## Which route

Use the Office.js add-in where available on Excel for the web, Mac and Windows.
It needs its web assets served to Excel. The XLL runs in Windows desktop Excel
without a web server and offers a faster route for large sheets by calling the
native library directly. No speed ratio is promised.

Both routes use the same `SECTIONS.<ID>` names. **Load only one route** in an
Excel session to avoid conflicting registrations. The XLL does not support Mac,
Excel for the web or 32-bit Excel.

## Functions

Use one length unit `L` for all lengths. Angles are radians. A two-column range
contains one pair per row: `segments` is length and thickness (L, L); `vertices`
is x and y (L, L), in boundary order, with the closing edge implied. Either
polygon orientation is accepted; self-intersection is not checked. `m` is a
single row with three numeric cells: ixx, iyy, ixy (L⁴).

The complete registration list is below. Arguments appear in Excel order.
C names without `_f32` refer to the f64 functions in [the C API](c-api.md); those functions
also take output and optional diagnostic pointers, which the XLL supplies.

| Excel name | Arguments with units | C function |
|---|---|---|
| `SECTIONS.TORSION_CIRCLE` | diameter (L) | `rm_sections_torsion_circle` |
| `SECTIONS.TORSION_HOLLOW_CIRCLE` | diameter, thickness (L) | `rm_sections_torsion_hollow_circle` |
| `SECTIONS.TORSION_ELLIPSE` | width, height: full axes (L) | `rm_sections_torsion_ellipse` |
| `SECTIONS.TORSION_EQUILATERAL_TRIANGLE` | side (L) | `rm_sections_torsion_equilateral_triangle` |
| `SECTIONS.TORSION_RECTANGLE` | width, height (L) | `rm_sections_torsion_rectangle` |
| `SECTIONS.TORSION_THIN_WALL_CLOSED` | enclosed_area (L²), segments (L, L) | `rm_sections_torsion_thin_wall_closed` |
| `SECTIONS.TORSION_THIN_WALL_OPEN_APPROX` | segments (L, L) | `rm_sections_torsion_thin_wall_open_approx` |
| `SECTIONS.SHIFT` | m (L⁴), area (L²), dx, dy (L) | `rm_sections_shift` |
| `SECTIONS.ROTATE` | m (L⁴), angle (rad) | `rm_sections_rotate` |
| `SECTIONS.PRINCIPAL` | m (L⁴) | `rm_sections_principal` |
| `SECTIONS.POLYGON_PLASTIC` | vertices (L, L) | `rm_sections_polygon_plastic` |
| `SECTIONS.POLYGON` | vertices (L, L) | `rm_sections_polygon` |
| `SECTIONS.HOLLOW_RECTANGLE_ROUNDED` | width, height, thickness, outer_radius (L) | `rm_sections_hollow_rectangle_rounded` |
| `SECTIONS.I_SHAPE_SYMMETRIC_FILLETED` | depth, flange_width, flange_thickness, web_thickness, root_radius (L) | `rm_sections_i_shape_symmetric_filleted` |
| `SECTIONS.FEM_TORSION_CONSTANT` | nodes (L, L), triangles (node row numbers from 1) | `rm_sections_fem_torsion_constant` |
| `SECTIONS.FEM_WARPING_CONSTANT` | nodes (L, L), triangles (node row numbers from 1) | `rm_sections_fem_warping_constant` |
| `SECTIONS.FEM_SHEAR_CENTRE` | nodes (L, L), triangles (node row numbers from 1) | `rm_sections_fem_shear_centre` |
| `SECTIONS.FEM_SHEAR_AREAS_PILKEY` | nodes (L, L), triangles (node row numbers from 1), poisson_ratio | `rm_sections_fem_shear_areas_pilkey` |
| `SECTIONS.FEM_SHEAR_AREAS_COWPER` | nodes (L, L), triangles (node row numbers from 1), poisson_ratio | `rm_sections_fem_shear_areas_cowper` |
| `SECTIONS.CIRCULAR_SECTOR` | radius (L), half_angle (rad) | `rm_sections_circular_sector` |
| `SECTIONS.CIRCULAR_SEGMENT` | radius (L), half_angle (rad) | `rm_sections_circular_segment` |
| `SECTIONS.HOLLOW_RECTANGLE` | width, height, thickness (L) | `rm_sections_hollow_rectangle` |
| `SECTIONS.I_SHAPE` | depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness (L) | `rm_sections_i_shape` |
| `SECTIONS.SEMICIRCLE` | diameter (L) | `rm_sections_semicircle` |
| `SECTIONS.TEE` | depth, flange_width, flange_thickness, web_thickness (L) | `rm_sections_tee` |
| `SECTIONS.TORSION_CIRCLE_F32` | diameter (L) | `rm_sections_torsion_circle_f32` |
| `SECTIONS.TORSION_HOLLOW_CIRCLE_F32` | diameter, thickness (L) | `rm_sections_torsion_hollow_circle_f32` |
| `SECTIONS.TORSION_ELLIPSE_F32` | width, height: full axes (L) | `rm_sections_torsion_ellipse_f32` |
| `SECTIONS.TORSION_EQUILATERAL_TRIANGLE_F32` | side (L) | `rm_sections_torsion_equilateral_triangle_f32` |
| `SECTIONS.TORSION_RECTANGLE_F32` | width, height (L) | `rm_sections_torsion_rectangle_f32` |
| `SECTIONS.TORSION_THIN_WALL_CLOSED_F32` | enclosed_area (L²), segments (L, L) | `rm_sections_torsion_thin_wall_closed_f32` |
| `SECTIONS.TORSION_THIN_WALL_OPEN_APPROX_F32` | segments (L, L) | `rm_sections_torsion_thin_wall_open_approx_f32` |
| `SECTIONS.SHIFT_F32` | m (L⁴), area (L²), dx, dy (L) | `rm_sections_shift_f32` |
| `SECTIONS.ROTATE_F32` | m (L⁴), angle (rad) | `rm_sections_rotate_f32` |
| `SECTIONS.PRINCIPAL_F32` | m (L⁴) | `rm_sections_principal_f32` |
| `SECTIONS.POLYGON_PLASTIC_F32` | vertices (L, L) | `rm_sections_polygon_plastic_f32` |
| `SECTIONS.CIRCULAR_SECTOR_F32` | radius (L), half_angle (rad) | `rm_sections_circular_sector_f32` |
| `SECTIONS.CIRCULAR_SEGMENT_F32` | radius (L), half_angle (rad) | `rm_sections_circular_segment_f32` |
| `SECTIONS.HOLLOW_RECTANGLE_F32` | width, height, thickness (L) | `rm_sections_hollow_rectangle_f32` |
| `SECTIONS.I_SHAPE_F32` | depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness (L) | `rm_sections_i_shape_f32` |
| `SECTIONS.SEMICIRCLE_F32` | diameter (L) | `rm_sections_semicircle_f32` |
| `SECTIONS.TEE_F32` | depth, flange_width, flange_thickness, web_thickness (L) | `rm_sections_tee_f32` |

Use an `_F32` form to reproduce the library's single-precision calculation,
for example `=SECTIONS.TORSION_CIRCLE_F32(4)`. Each numeric input, including
range cells, is rounded to f32 once before the f32 library call. Each result
is widened exactly to Excel's double-precision cell value without further
rounding. Arguments, units, output order, absent plastic moduli (NaN), and
error mapping match the corresponding function without `_F32`. Use the
unsuffixed form when you need double precision; `_F32` has fewer significant
digits and a smaller finite range. The transform forms also preserve the
core API's behavior for nonfinite inputs.

Torsion functions return J (L⁴), distinct from the polar second moment.
The open thin-wall function is an approximation; the closed function uses
Bredt's single-cell formula and the area enclosed by the wall centreline.

`SHIFT` and `ROTATE` return one row: ixx, iyy, ixy (L⁴). `SHIFT` uses the
parallel-axis rule. `ROTATE` turns the axes counterclockwise, not the area.
`PRINCIPAL` returns i1, i2 (L⁴), theta (rad), with i2 ≤ i1. These transform
functions follow the core API and do not validate finite input values.

`POLYGON_PLASTIC` returns zpx, zpy (L³), x_pna, y_pna (L).
`POLYGON` returns one row of 24 fields, in this order:

| Fields | Units |
|---|---|
| area | L² |
| cx, cy | L |
| ixx, iyy, ixy, polar, i1, i2 | L⁴ |
| theta | rad |
| rx, ry, r1, r2 | L |
| c_left, c_right, c_bottom, c_top | L |
| zx_bottom, zx_top, zy_left, zy_right, zpx, zpy | L³ |

The plain polygon function has no plastic moduli; its final two C fields are
NaN. Use `POLYGON_PLASTIC` for those results. Array results occupy one row;
reserve enough empty cells for the result (use array entry in Excel versions
without dynamic arrays).

`HOLLOW_RECTANGLE_ROUNDED` and `I_SHAPE_SYMMETRIC_FILLETED` return the same 24
fields as `POLYGON`, with `zpx` and `zpy` empty. Example, with the first fields
shown (the other 21 follow in the order above):

```text
SECTIONS.HOLLOW_RECTANGLE_ROUNDED(100,200,10,20) = 5342.47779608, ..., ixx 25309667.6194, ..., zx_top 253096.676194, ...
```

`CIRCULAR_SECTOR`, `CIRCULAR_SEGMENT`, `HOLLOW_RECTANGLE`, `I_SHAPE`,
`SEMICIRCLE` and `TEE` return the same row of 24 fields. The circular shapes
have no `zpx` (the C value is NaN); their `zpy` is supplied. Both plastic
moduli are supplied for the hollow rectangle, I shape and tee. `half_angle`
is half the sector or segment's central angle, greater than zero and at most
pi radians. `I_SHAPE` accepts independent top and bottom flange sizes;
`depth` includes both flange thicknesses.

There is no enum selector argument in these UDFs. In the private Excel ABI,
`xltypeNum=1`, `xltypeStr=2`, `xltypeBool=4`, `xltypeErr=16`, `xltypeMulti=64`,
`xltypeMissing=128`, `xltypeNil=256`, `xltypeInt=2048`;
`xlerrValue=15`, `xlerrNum=36`, and `xlretSuccess=0`.
C error-kind enum numbers are 0 (success), 1 (invalid input), 2 (too few
vertices), 3 (zero area), 4 (out of range), 7 (unknown error). These are
implementation codes, not worksheet arguments; detailed C status values
are documented in the C API.

## Errors

Invalid dimensions, too few vertices, zero area and out-of-range results map
to `#NUM!`. A failed range coercion, wrong range width, wrong moment row size,
non-numeric range cell, allocation failure or unknown C error maps to `#VALUE!`.
Ranges must contain numbers; blanks, text and Boolean cells are not accepted
by the numeric range conversion. The harness checks both error classes.

## Build

Run from the repository root. Install mingw-w64 (`x86_64-w64-mingw32-gcc`),
the Rust `x86_64-pc-windows-gnu` target and wine before running the XLL checks.
Use the project gate:

```sh
nice -n 10 tools/gate.sh
```

The gate builds the static library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-sections-capi
```

It queries the Rust native static libraries with `cargo rustc --offline
--locked -j 2 --release --target x86_64-pc-windows-gnu -p
ricemath-sections-capi --crate-type staticlib -- --print native-static-libs`.
It links `excel-xll/src/xll.c` with that library using mingw-w64, `-shared`
and `-static-libgcc`. The output is **`target/xll/ricemath_sections.xll`**;
the host test program is `target/xll/harness.exe`. There is no signing step,
certificate requirement or certificate placeholder in the build.

The gate reports skipped steps if prerequisites are absent. To validate this
binding, check that all four XLL steps actually run and that the final line is
`GATE GREEN`.

## Install and unblock (owner steps)

These are manual owner steps on a Windows computer with 64-bit desktop Excel.
Only load a binary whose origin you trust.

1. Copy `ricemath_sections.xll` to a trusted local folder that will remain in place.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock** on the General tab, then select **Apply** and **OK**. Do this
   before adding the file to Excel. If no Unblock box appears, the file may
   already be unblocked.
3. In Excel, select **File > Options > Add-ins**. In **Manage**, select
   **Excel Add-ins**, then **Go > Browse**. Select the copied XLL and enable
   its checkbox.
4. Enter `=SECTIONS.TORSION_CIRCLE(4)` in a cell to check that it is loaded.

The add-in is never signed (D55). **Windows SmartScreen or Excel may warn
about an unsigned add-in.** Unblocking does not sign the binary. Follow the
organization's security policy; an administrator may prohibit unsigned XLLs.
Do not disable security controls to bypass that policy.

## The declarations

`excel-xll/src/xll_abi.h` contains the project's own small interface declarations,
written from the public reference named in that header: `data-types-used-by-excel`,
`calling-into-excel-from-the-dll-or-xll`, `excel4v-excel12v` and
`xlfregister-form-1` under `learn.microsoft.com/office/client-developer/excel/`.
These are interface facts, not copied SDK source. No Microsoft SDK file is in
the tree or fetched by the build. The project's declarations carry the project's
MIT OR Apache-2.0 licence; no Microsoft SDK licence is needed for an SDK file
because no such file is included.

Compile-time size checks pin 64-bit pointers, two-byte UTF-16 `XCHAR`, the
32-byte `XLOPER12`, and its type field at offset 24. The harness supplies the
Excel callback and checks registration, exports, coercion and result layouts.
It does not replace an owner installation check in Excel.

## Lint and tests

The gate compiles C11 at `-O2` with `-Wall -Wextra -Wpedantic -Werror`,
`-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`.
It runs clang-tidy with `excel-xll/.clang-tidy`, warnings as errors, the
`x86_64-w64-mingw32` target and MinGW system headers. It runs cppcheck for
`win64` with warning, style, performance and portability checks,
`--error-exitcode=1 --inline-suppr --std=c11`.

Lint exceptions must use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`. The replay and document checks are embedded in `harness.c`, matching
`replay.c` and `docs.c`, so the fixed gate compiles and checks them together.

The gate generates the Rust fixture replay results, then runs this command
from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_sections.xll target/xll/fixture_results.tsv tests/fixtures
```

The wine prefix is isolated in `target/xll/wine`. The DLL overrides disable
Mono and HTML components. The harness loads the XLL, checks all 42
registrations and exports, compares results bit for bit with the C API,
and replays the supported f64 and f32 fixture rows against Rust outputs.
All 17 f32 forms are also compared directly with the f32 C API using inputs
that require rounding; checked functions require invalid-input coverage. For each of the
six sharp-corner/circular section functions above, the replay requires valid
and invalid fixture rows and compares all 24 output cells with direct C API
results and the Rust result bits. Invalid rows must give `#NUM!`.
`excel-xll/tests/docs.c` calls exported UDFs from three modules (torsion,
transform and plastic), prints the example below using 12 significant digits,
and compares it line by line with this document. Integers omit trailing zeros.
It also requires one function-table row per registered ID. A missing document,
changed example or missing ID fails the harness; an example mismatch reports
the first differing document line and both values.

## Example

The inline ranges below use comma-separated columns and semicolon-separated
rows. `SHIFT` returns the three moments; `POLYGON_PLASTIC` returns both plastic
moduli and both plastic neutral axes. The fourth call demonstrates invalid input.
These four lines are the harness example output, separate from its test summary.

<!-- expected output of the XLL harness example -->
```text
SECTIONS.TORSION_CIRCLE(4) = 25.1327412287
SECTIONS.SHIFT({72,32,4},24,2,3) = 288, 128, 148
SECTIONS.POLYGON_PLASTIC({0,0;4,0;4,6;0,6}) = 36, 24, 2, 3
SECTIONS.TORSION_CIRCLE(-1) = #NUM!
```
## Root fillets and tapered flanges

| Function | Inputs | C function |
|---|---|---|
| `SECTIONS.CHANNEL_FILLETED` | depth, flange_width, flange_thickness, web_thickness, root_radius | `rm_sections_channel_filleted` |
| `SECTIONS.CHANNEL_FILLETED_F32` | depth, flange_width, flange_thickness, web_thickness, root_radius | `rm_sections_channel_filleted_f32` |
| `SECTIONS.TEE_FILLETED` | depth, flange_width, flange_thickness, web_thickness, root_radius | `rm_sections_tee_filleted` |
| `SECTIONS.TEE_FILLETED_F32` | depth, flange_width, flange_thickness, web_thickness, root_radius | `rm_sections_tee_filleted_f32` |
| `SECTIONS.ANGLE_FILLETED` | leg_x, leg_y, thickness, root_radius | `rm_sections_angle_filleted` |
| `SECTIONS.ANGLE_FILLETED_F32` | leg_x, leg_y, thickness, root_radius | `rm_sections_angle_filleted_f32` |
| `SECTIONS.I_SHAPE_SYMMETRIC_TAPERED` | depth, flange_width, flange_thickness, web_thickness, slope | `rm_sections_i_shape_symmetric_tapered` |
| `SECTIONS.I_SHAPE_SYMMETRIC_TAPERED_F32` | depth, flange_width, flange_thickness, web_thickness, slope | `rm_sections_i_shape_symmetric_tapered_f32` |
| `SECTIONS.CHANNEL_TAPERED` | depth, flange_width, flange_thickness, web_thickness, slope | `rm_sections_channel_tapered` |
| `SECTIONS.CHANNEL_TAPERED_F32` | depth, flange_width, flange_thickness, web_thickness, slope | `rm_sections_channel_tapered_f32` |
| `SECTIONS.ANGLE_EQUAL` | leg, thickness (L) | `rm_sections_angle_equal` |
| `SECTIONS.ANGLE_EQUAL_F32` | leg, thickness (L) | `rm_sections_angle_equal_f32` |
| `SECTIONS.COMPOSITE` | parts: a range with 11 columns | `rm_sections_composite` |
| `SECTIONS.COMPOSITE_F32` | parts: a range with 11 columns | `rm_sections_composite_f32` |
| `SECTIONS.HOLLOW_ELLIPSE` | width, height, inner_width, inner_height (L) | `rm_sections_hollow_ellipse` |
| `SECTIONS.HOLLOW_ELLIPSE_F32` | width, height, inner_width, inner_height (L) | `rm_sections_hollow_ellipse_f32` |
| `SECTIONS.REGULAR_POLYGON` | sides (whole number), circumradius (L) | `rm_sections_regular_polygon` |
| `SECTIONS.REGULAR_POLYGON_F32` | sides (whole number), circumradius (L) | `rm_sections_regular_polygon_f32` |
| `SECTIONS.TRAPEZOID` | bottom_width, top_width, height (L) | `rm_sections_trapezoid` |
| `SECTIONS.TRAPEZOID_F32` | bottom_width, top_width, height (L) | `rm_sections_trapezoid_f32` |
| `SECTIONS.RECTANGLE` | width, height (L) | `rm_sections_rectangle` |
| `SECTIONS.RECTANGLE_F32` | width, height (L) | `rm_sections_rectangle_f32` |
| `SECTIONS.CIRCLE` | diameter (L) | `rm_sections_circle` |
| `SECTIONS.CIRCLE_F32` | diameter (L) | `rm_sections_circle_f32` |
| `SECTIONS.ELLIPSE` | width, height (L) | `rm_sections_ellipse` |
| `SECTIONS.ELLIPSE_F32` | width, height (L) | `rm_sections_ellipse_f32` |
| `SECTIONS.HOLLOW_CIRCLE` | diameter, thickness (L) | `rm_sections_hollow_circle` |
| `SECTIONS.HOLLOW_CIRCLE_F32` | diameter, thickness (L) | `rm_sections_hollow_circle_f32` |
| `SECTIONS.CHANNEL` | depth, flange_width, flange_thickness, web_thickness (L) | `rm_sections_channel` |
| `SECTIONS.CHANNEL_F32` | depth, flange_width, flange_thickness, web_thickness (L) | `rm_sections_channel_f32` |
| `SECTIONS.I_SHAPE_SYMMETRIC` | depth, flange_width, flange_thickness, web_thickness (L) | `rm_sections_i_shape_symmetric` |
| `SECTIONS.I_SHAPE_SYMMETRIC_F32` | depth, flange_width, flange_thickness, web_thickness (L) | `rm_sections_i_shape_symmetric_f32` |
| `SECTIONS.Z_SHAPE` | depth, flange_width, flange_thickness, web_thickness (L) | `rm_sections_z_shape` |
| `SECTIONS.Z_SHAPE_F32` | depth, flange_width, flange_thickness, web_thickness (L) | `rm_sections_z_shape_f32` |
| `SECTIONS.ANGLE` | leg_x, leg_y, thickness (L) | `rm_sections_angle` |
| `SECTIONS.ANGLE_F32` | leg_x, leg_y, thickness (L) | `rm_sections_angle_f32` |
| `SECTIONS.TRIANGLE` | base, height, apex_offset (L) | `rm_sections_triangle` |
| `SECTIONS.TRIANGLE_F32` | base, height, apex_offset (L) | `rm_sections_triangle_f32` |

### `CHANNEL_FILLETED`

Plain call: `=SECTIONS.CHANNEL_FILLETED(10.0, 6.0, 1.0, 0.5, 0.25)`. The area cell is `16.02682523`.

Inputs are `depth flange_width flange_thickness web_thickness root_radius` in that order. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Use `SECTIONS.CHANNEL_FILLETED_F32` for single precision.
The result spills 24 properties in the usual section field order. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.
Bad dimensions or an out-of-range result give `#NUM!`. Missing plastic moduli show `#N/A`. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

### `TEE_FILLETED`

Plain call: `=SECTIONS.TEE_FILLETED(10.0, 6.0, 1.0, 0.5, 0.25)`. The area cell is `10.52682523`.

Inputs are `depth flange_width flange_thickness web_thickness root_radius` in that order. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Use `SECTIONS.TEE_FILLETED_F32` for single precision.
The result spills 24 properties in the usual section field order. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.
Bad dimensions or an out-of-range result give `#NUM!`. Missing plastic moduli show `#N/A`. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

### `ANGLE_FILLETED`

Plain call: `=SECTIONS.ANGLE_FILLETED(6.0, 10.0, 1.0, 0.25)`. The area cell is `15.01341261`.

Inputs are `leg_x leg_y thickness root_radius` in that order. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Use `SECTIONS.ANGLE_FILLETED_F32` for single precision.
The result spills 24 properties in the usual section field order. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.
Bad dimensions or an out-of-range result give `#NUM!`. Missing plastic moduli show `#N/A`. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

### `I_SHAPE_SYMMETRIC_TAPERED`

Plain call: `=SECTIONS.I_SHAPE_SYMMETRIC_TAPERED(10.0, 6.0, 1.0, 0.5, 0.1)`. The area cell is `17.5125`.

Inputs are `depth flange_width flange_thickness web_thickness slope` in that order. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Use `SECTIONS.I_SHAPE_SYMMETRIC_TAPERED_F32` for single precision.
The result spills 24 properties in the usual section field order. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.
Bad dimensions or an out-of-range result give `#NUM!`. Missing plastic moduli show `#N/A`. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

### `CHANNEL_TAPERED`

Plain call: `=SECTIONS.CHANNEL_TAPERED(10.0, 6.0, 1.0, 0.5, 0.1)`. The area cell is `19.025`.

Inputs are `depth flange_width flange_thickness web_thickness slope` in that order. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. Use `SECTIONS.CHANNEL_TAPERED_F32` for single precision.
The result spills 24 properties in the usual section field order. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.
Bad dimensions or an out-of-range result give `#NUM!`. Missing plastic moduli show `#N/A`. Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range.

### `ANGLE_EQUAL`

Plain call: `=SECTIONS.ANGLE_EQUAL(5.0, 0.5)`.

Inputs are `leg thickness` in that order. Use one length unit. The two legs have the same length. The thickness must be less than the leg. Use `SECTIONS.ANGLE_EQUAL_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `COMPOSITE`

Plain call: `=SECTIONS.COMPOSITE(A1:K2)`.

The input is a range with 11 columns and one row for each part: `shape`, six shape parameters, `dx`, `dy`, `angle`, `weight`. The `shape` number and the parameter order are those of the C type `rm_sections_part`. Unused parameters are ignored. A part with a `shape` that is not a whole number, or is negative, gives `#NUM!`. Use `SECTIONS.COMPOSITE_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `HOLLOW_ELLIPSE`

Plain call: `=SECTIONS.HOLLOW_ELLIPSE(10.0, 6.0, 8.0, 4.0)`.

Inputs are `width height inner_width inner_height` in that order. Use one length unit. Each inner size must be less than its outer size. Use `SECTIONS.HOLLOW_ELLIPSE_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `REGULAR_POLYGON`

Plain call: `=SECTIONS.REGULAR_POLYGON(6, 5.0)`.

Inputs are `sides circumradius` in that order. The number of sides must be a whole number of 3 or more. A number that is not whole gives `#NUM!`. Use `SECTIONS.REGULAR_POLYGON_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `TRAPEZOID`

Plain call: `=SECTIONS.TRAPEZOID(8.0, 4.0, 6.0)`.

Inputs are `bottom_width top_width height` in that order. Use one length unit. Use `SECTIONS.TRAPEZOID_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

None of these five functions has a `_U` form, because the C library has no uncertain form for them. None of them takes a callback, so all five are in the XLL.

### `RECTANGLE`

Plain call: `=SECTIONS.RECTANGLE(6.0, 4.0)`.

Inputs are `width height` in that order. Use one length unit. Use `SECTIONS.RECTANGLE_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `CIRCLE`

Plain call: `=SECTIONS.CIRCLE(5.0)`.

Inputs are `diameter` in that order. Use one length unit. Use `SECTIONS.CIRCLE_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `ELLIPSE`

Plain call: `=SECTIONS.ELLIPSE(8.0, 5.0)`.

Inputs are `width height` in that order. Use one length unit. Use `SECTIONS.ELLIPSE_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `HOLLOW_CIRCLE`

Plain call: `=SECTIONS.HOLLOW_CIRCLE(10.0, 1.0)`.

Inputs are `diameter thickness` in that order. Use one length unit. Use `SECTIONS.HOLLOW_CIRCLE_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `CHANNEL`

Plain call: `=SECTIONS.CHANNEL(10.0, 4.0, 0.6, 0.4)`.

Inputs are `depth flange_width flange_thickness web_thickness` in that order. Use one length unit. Use `SECTIONS.CHANNEL_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `I_SHAPE_SYMMETRIC`

Plain call: `=SECTIONS.I_SHAPE_SYMMETRIC(10.0, 5.0, 0.6, 0.4)`.

Inputs are `depth flange_width flange_thickness web_thickness` in that order. Use one length unit. Use `SECTIONS.I_SHAPE_SYMMETRIC_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `Z_SHAPE`

Plain call: `=SECTIONS.Z_SHAPE(10.0, 4.0, 0.6, 0.4)`.

Inputs are `depth flange_width flange_thickness web_thickness` in that order. Use one length unit. Use `SECTIONS.Z_SHAPE_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `ANGLE`

Plain call: `=SECTIONS.ANGLE(6.0, 4.0, 0.5)`.

Inputs are `leg_x leg_y thickness` in that order. Use one length unit. Use `SECTIONS.ANGLE_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

### `TRIANGLE`

Plain call: `=SECTIONS.TRIANGLE(6.0, 4.0, 1.0)`.

Inputs are `base height apex_offset` in that order. Use one length unit. Use `SECTIONS.TRIANGLE_F32` for single precision.
The result spills 24 properties in the usual section field order: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Bad input gives `#NUM!`. 

None of these nine functions has a `_U` form, because the C library has no uncertain form for them. None of them takes a callback, so all nine are in the XLL. The function `SECTIONS.CIRCLE` is a section; the torsion constant of a circle is `SECTIONS.TORSION_CIRCLE`.

## Uncertain inputs (optional)

Existing formulas do not change. The functions below add a form with `_U` at the end for a user who has a measured value with a standard deviation.

The same name cannot work, because a cell holds one number: the plain function gives one number, and the uncertain form must give value, standard deviation and note. So the `_U` function is a separate name.

Arguments: the inputs in the same order as the plain function, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0 (an exact input). The result is a row of three cells: value, std_dev, note. A function with more than one output gives one row for each output. The note cell is empty, or holds the text of the near_limit warning. An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell. A refused call (for example a negative, infinite or NaN standard deviation) shows the error that the add-in uses for bad input, with the reason in the text.

| Plain formula | Uncertain formula |
| --- | --- |
| `=TORSION_CIRCLE(10)` | `=TORSION_CIRCLE_U(10, 0.1)` |
| `=TORSION_RECTANGLE(20, 10)` | `=TORSION_RECTANGLE_U(20, 10, 0.2, 0.1)` |
| `=SHIFT(A2:C2, 1, 2)` | `=SHIFT_U(A2:C2, 1, 2, A3:C3, 0, 0)` |

The `_U` forms exist for the functions that `docs/uncertainty-scope.md` marks as in scope and that Excel already has: `TORSION_CIRCLE_U`, `TORSION_HOLLOW_CIRCLE_U`, `TORSION_ELLIPSE_U`, `TORSION_EQUILATERAL_TRIANGLE_U`, `TORSION_RECTANGLE_U`, `SHIFT_U` and `ROTATE_U`. A function that Excel does not have today is not in scope and has no `_U` form here.

