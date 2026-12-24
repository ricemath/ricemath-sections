# Python

## Status

Parts 1 to 4 of the ctypes binding are done: package, functions, fixture replay, thread tests,
and this checked example. The package `pyrmathsections` is built as platform wheels with the compiled
pyo3 module inside. Results
describe geometry only, with no material data or design code checks. Use one length unit throughout; areas are in L², moduli in L³, moments and torsion
constants in L⁴, and angles in radians.

## Why ctypes

`python/pyrmathsections` is pure Python over the C library, using only the Python standard
library. Users who have the shared library need no compiler. The repository has both this ctypes
binding and a separate pyo3 package. This binding calls the Rust core through C and adds no
geometry formulas.

## Install

Install the platform wheel from PyPI and import the package. It needs Python 3.11 or later and has no
runtime dependency. `.github/workflows/wheels.yml` builds the wheels for Linux (x86_64, aarch64),
macOS (x86_64, arm64) and Windows (x64).

```sh
pip install pyrmathsections
```

```python
import pyrmathsections as sections
```

The wheel uses the compiled module. Each wheel (`pyrmathsections-<version>-cp311-abi3-<platform>.whl`,
one per platform for Python 3.11 and later) holds the pyo3 module `pyrmathsections._native_pyo3`, and
`import pyrmathsections` uses it, so no compiler and no C library are needed. The ctypes layer
(`pyrmathsections/_ctypes.py`) remains in the package for a self-built C library: when the compiled
module is absent (for example `PYTHONPATH=python` in a checkout), `import pyrmathsections` loads the
ctypes layer instead, which takes the library from `RICEMATH_SECTIONS_LIB` if set, else from
`target/release/` of the repository checkout. Both layers expose the same names, signatures and
error classes.

To build from source, install Rust and maturin, then build a wheel from the `python/` folder:

```sh
cd python && maturin build --release --locked -o ../target/wheels
```

`.github/workflows/wheels.yml` builds the wheels for Linux, macOS and Windows with maturin.

## Setup

Build the shared library from the repository root (this build requires Rust):

```sh
cargo build --release -p ricemath-sections-capi
PYTHONPATH=python python3 python/examples/example.py
```

Set `PYTHONPATH=python` to make the package importable from the repository root. By default it
loads the platform's shared library from `target/release/`: `libricemath_sections_capi.so` on
Linux, `libricemath_sections_capi.dylib` on macOS, or `ricemath_sections_capi.dll` on Windows.
Set `RICEMATH_SECTIONS_LIB=<path>` to select another shared library; the package must still be
on Python's import path. For example, on Linux:

```sh
PYTHONPATH=python RICEMATH_SECTIONS_LIB=/path/to/libricemath_sections_capi.so python3 python/examples/example.py
```

## API

Import with `import pyrmathsections as sections`. Unsuffixed functions compute in f64;
`_f32` functions round inputs to f32 and compute in f32. Both return Python floats, with f32
results promoted exactly to Python's double precision. The table lists every public computing
function and its C counterpart. C functions additionally receive output and detail pointers;
Python manages these for each call. See [the C API](c-api.md) for argument ordering and constraints.

| Python f64 | Python f32 | C f64 / C f32 | Result |
|---|---|---|---|
| `rectangle` | `rectangle_f32` | `rm_sections_rectangle` / `rm_sections_rectangle_f32` | `Section` |
| `circle` | `circle_f32` | `rm_sections_circle` / `rm_sections_circle_f32` | `Section` |
| `hollow_circle` | `hollow_circle_f32` | `rm_sections_hollow_circle` / `rm_sections_hollow_circle_f32` | `Section` |
| `hollow_rectangle` | `hollow_rectangle_f32` | `rm_sections_hollow_rectangle` / `rm_sections_hollow_rectangle_f32` | `Section` |
| `ellipse` | `ellipse_f32` | `rm_sections_ellipse` / `rm_sections_ellipse_f32` | `Section` |
| `hollow_ellipse` | `hollow_ellipse_f32` | `rm_sections_hollow_ellipse` / `rm_sections_hollow_ellipse_f32` | `Section` |
| `triangle` | `triangle_f32` | `rm_sections_triangle` / `rm_sections_triangle_f32` | `Section` |
| `trapezoid` | `trapezoid_f32` | `rm_sections_trapezoid` / `rm_sections_trapezoid_f32` | `Section` |
| `regular_polygon` | `regular_polygon_f32` | `rm_sections_regular_polygon` / `rm_sections_regular_polygon_f32` | `Section` |
| `circular_sector` | `circular_sector_f32` | `rm_sections_circular_sector` / `rm_sections_circular_sector_f32` | `Section` |
| `circular_segment` | `circular_segment_f32` | `rm_sections_circular_segment` / `rm_sections_circular_segment_f32` | `Section` |
| `semicircle` | `semicircle_f32` | `rm_sections_semicircle` / `rm_sections_semicircle_f32` | `Section` |
| `i_shape` | `i_shape_f32` | `rm_sections_i_shape` / `rm_sections_i_shape_f32` | `Section` |
| `i_shape_symmetric` | `i_shape_symmetric_f32` | `rm_sections_i_shape_symmetric` / `rm_sections_i_shape_symmetric_f32` | `Section` |
| `i_shape_symmetric_filleted` | `i_shape_symmetric_filleted_f32` | `rm_sections_i_shape_symmetric_filleted` / `rm_sections_i_shape_symmetric_filleted_f32` | `Section` |
| `hollow_rectangle_rounded` | `hollow_rectangle_rounded_f32` | `rm_sections_hollow_rectangle_rounded` / `rm_sections_hollow_rectangle_rounded_f32` | `Section` |
| `channel` | `channel_f32` | `rm_sections_channel` / `rm_sections_channel_f32` | `Section` |
| `tee` | `tee_f32` | `rm_sections_tee` / `rm_sections_tee_f32` | `Section` |
| `angle` | `angle_f32` | `rm_sections_angle` / `rm_sections_angle_f32` | `Section` |
| `angle_equal` | `angle_equal_f32` | `rm_sections_angle_equal` / `rm_sections_angle_equal_f32` | `Section` |
| `z_shape` | `z_shape_f32` | `rm_sections_z_shape` / `rm_sections_z_shape_f32` | `Section` |
| `polygon` | `polygon_f32` | `rm_sections_polygon` / `rm_sections_polygon_f32` | `Section` |
| `polygon_plastic` | `polygon_plastic_f32` | `rm_sections_polygon_plastic` / `rm_sections_polygon_plastic_f32` | `Plastic` |
| `composite` | `composite_f32` | `rm_sections_composite` / `rm_sections_composite_f32` | `Section` |
| `torsion_circle` | `torsion_circle_f32` | `rm_sections_torsion_circle` / `rm_sections_torsion_circle_f32` | `float` |
| `torsion_hollow_circle` | `torsion_hollow_circle_f32` | `rm_sections_torsion_hollow_circle` / `rm_sections_torsion_hollow_circle_f32` | `float` |
| `torsion_ellipse` | `torsion_ellipse_f32` | `rm_sections_torsion_ellipse` / `rm_sections_torsion_ellipse_f32` | `float` |
| `torsion_equilateral_triangle` | `torsion_equilateral_triangle_f32` | `rm_sections_torsion_equilateral_triangle` / `rm_sections_torsion_equilateral_triangle_f32` | `float` |
| `torsion_rectangle` | `torsion_rectangle_f32` | `rm_sections_torsion_rectangle` / `rm_sections_torsion_rectangle_f32` | `float` |
| `torsion_thin_wall_closed` | `torsion_thin_wall_closed_f32` | `rm_sections_torsion_thin_wall_closed` / `rm_sections_torsion_thin_wall_closed_f32` | `float` |
| `torsion_thin_wall_open_approx` | `torsion_thin_wall_open_approx_f32` | `rm_sections_torsion_thin_wall_open_approx` / `rm_sections_torsion_thin_wall_open_approx_f32` | `float` |
| `torsion_constant_fem` | `torsion_constant_fem_f32` | `rm_sections_fem_torsion_constant` / `rm_sections_fem_torsion_constant_f32` | `float` |
| `warping_constant_fem` | `warping_constant_fem_f32` | `rm_sections_fem_warping_constant` / `rm_sections_fem_warping_constant_f32` | `float` |
| `shear_centre_trefftz` | `shear_centre_trefftz_f32` | `rm_sections_fem_shear_centre` / `rm_sections_fem_shear_centre_f32` | `tuple[float, float]` |
| `shear_areas_pilkey` | `shear_areas_pilkey_f32` | `rm_sections_fem_shear_areas_pilkey` / `rm_sections_fem_shear_areas_pilkey_f32` | `ShearAreas` |
| `shear_areas_cowper` | `shear_areas_cowper_f32` | `rm_sections_fem_shear_areas_cowper` / `rm_sections_fem_shear_areas_cowper_f32` | `ShearAreas` |
| `shift` | `shift_f32` | `rm_sections_shift` / `rm_sections_shift_f32` | `ShearAreas` | Immutable `asy`, `asz`, `ky`, `kz`. |
| `Moments` |
| `rotate` | `rotate_f32` | `rm_sections_rotate` / `rm_sections_rotate_f32` | `Moments` |
| `principal` | `principal_f32` | `rm_sections_principal` / `rm_sections_principal_f32` | `Principal` |

| Public type | Fields and behavior |
|---|---|
| `Section` | Immutable result: `area`; centroid `cx`, `cy`; centroidal `ixx`, `iyy`, `ixy`; `polar`; principal `i1`, `i2`, `theta`; radii `rx`, `ry`, `r1`, `r2`; extreme fibre distances `c_left`, `c_right`, `c_bottom`, `c_top`; elastic moduli `zx_bottom`, `zx_top`, `zy_left`, `zy_right`; plastic moduli `zpx`, `zpy`. |
| `Plastic` | Immutable `zpx`, `zpy`, `x_pna`, `y_pna`, from `polygon_plastic`. |
| `Part` | Immutable `shape`, `params`, `dx=0.0`, `dy=0.0`, `angle=0.0`, `weight=1.0`. `params` holds up to six shape arguments in function order. Turn about the part's origin, then translate. A negative weight makes a hole. |
| `ShapeKind` | Integer enum for `Part.shape`: `RECTANGLE`, `CIRCLE`, `HOLLOW_CIRCLE`, `HOLLOW_RECTANGLE`, `ELLIPSE`, `HOLLOW_ELLIPSE`, `TRIANGLE`, `TRAPEZOID`, `REGULAR_POLYGON`, `CIRCULAR_SECTOR`, `CIRCULAR_SEGMENT`, `SEMICIRCLE`, `I_SHAPE`, `I_SHAPE_SYMMETRIC`, `CHANNEL`, `TEE`, `ANGLE`, `ANGLE_EQUAL`, `Z_SHAPE` (values 0 through 18). |
| `Moments` | Immutable `ixx`, `iyy`, `ixy`. `shift(moments, area, dx, dy)` and `rotate(moments, angle)` return `Moments`; `principal(moments)` returns `Principal`. |
| `Principal` | Immutable `i1`, `i2`, `theta`, with `i2 <= i1`. |

`Section.zpx` and `Section.zpy` are `None` wherever the core has no closed form, including
polygon and composite sections. They are never NaN sentinels in Python. `polygon_plastic`
computes polygon plastic moduli separately. Polygon functions accept a sequence of `(x, y)`
pairs in either boundary order; the closing edge is implied. Thin-wall functions accept
`(length, thickness)` pairs, and `composite` accepts a sequence of `Part` values. `rotate`
turns the axes; to turn the area in fixed axes use the negative angle. The transforms do not
validate inputs, as in the core.

| Public exception | Meaning |
|---|---|
| `SectionsError` | Base for C calculation errors. |
| `InvalidInputError` | An input violates a geometry constraint; also a `ValueError`. |
| `TooFewVerticesError` | A polygon has fewer than three vertices; also a `ValueError`. |
| `ZeroAreaError` | A polygon has zero area or a composite has nonpositive weighted area; also a `ValueError`. |
| `OutOfRangeError` | A result is outside the floating point range; also an `ArithmeticError`. |
| `LibraryNotFoundError` | An `OSError` raised when the shared library cannot be loaded; its message gives the attempted path. |

Every `SectionsError` subclass carries `status` (the decoded kind), `status_name`, `name`
(the core field), `reason` and `count` (the observed count when present, otherwise 0).
Missing name or reason text is an empty string. `LibraryNotFoundError` uses the standard
`OSError` interface. Ordinary Python argument errors can also raise `TypeError` or `ValueError`.
The package's `__version__` is the C library version.

Not in the binding: the three Rust functions `ZShape::warping_constant`, `Channel::warping_constant` and `IShape::warping_constant` (the warping constant `Cw`) have no binding function; call them from Rust.

### Root fillets and tapered flanges

`channel_filleted` and `channel_filleted_f32`: `depth flange_width flange_thickness web_thickness root_radius`; returns `Section`.

`tee_filleted` and `tee_filleted_f32`: `depth flange_width flange_thickness web_thickness root_radius`; returns `Section`.

`angle_filleted` and `angle_filleted_f32`: `leg_x leg_y thickness root_radius`; returns `Section`.

`i_shape_symmetric_tapered` and `i_shape_symmetric_tapered_f32`: `depth flange_width flange_thickness web_thickness slope`; returns `Section`.

`channel_tapered` and `channel_tapered_f32`: `depth flange_width flange_thickness web_thickness slope`; returns `Section`.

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

## Numbers with an uncertainty

Plain calls do not change. A caller who has measured numbers can pass any object with the
attributes `nominal` and `std_dev` (for example `pyrmathuncertain.Uncertain`) to
`torsion_circle`, `torsion_hollow_circle`, `torsion_ellipse`, `torsion_equilateral_triangle`,
`torsion_rectangle`, `shift` and `rotate` (and the `_f32` forms), mixed with plain numbers.

```text
plain call:      sections.torsion_circle(50.0)
uncertain call:  sections.torsion_circle(Uncertain(50.0, 0.5))
```

The package does not import an uncertainty library. The result is `value + sum g[i] * (x[i] -
x[i].nominal)`, made with the operators of your objects, so correlations are kept (also between
two calls whose results you subtract). The gradient g, the warnings and the jumps come from the C
function with the ending `_propagate`. If your type has a `covariance(other)` method, the call
gives the C function the correlation of two linked inputs. `NearLimitWarning` (a `UserWarning`)
names an input within 2 standard deviations of its limit. `shift` and `rotate` return an
`UncertainMoments`; an unavailable field is `None` and `unavailable` gives the reason.

## Threads

The C library has no state. A failure returns `kind + 256 * (position + 1)` when it identifies
an argument position, or the kind alone otherwise. Decode the kind with
`rm_sections_error_kind(code)` (`code & 255`) and the position with `(code >> 8) - 1`; a
negative position means absent. A code can be decoded on any thread after other calls.

Each Python call allocates its own output and `rm_sections_error_detail` struct. Exceptions
retain diagnostics from their own call; no call uses stored error data. ctypes releases the
Python lock during the C call through `CDLL`, so native calculations can run concurrently.
Callers must avoid mutating input sequences while a call copies them.

`python/tests/test_threads.py` runs all fixture arguments four times with eight workers and
compares every result bit and each error's class, status and name with a serial run. It also
covers all three transforms in both precisions, and decodes a saved error code on a second
thread after that thread has made a different failing call. The thread replay must finish
in under 20 seconds.

## Equal bits

`python/tests/test_replay.py` reads the Rust fixture replay's `R` lines from
`RICEMATH_SECTIONS_RESULTS`. It checks all 1338 rows (669 per precision), covering 29 fixture
items, with every available result field compared bit for bit against the Rust core. Missing
plastic moduli must become `None`; error rows must have the expected class, status and core
field name. This proves agreement with the core for these inputs; the oracle and property
checks of the core establish numerical accuracy. The three transforms have no fixture rows;
the Python geometry tests check their identities, and the thread tests compare their bits.

## Example

Run `PYTHONPATH=python python3 python/examples/example.py` after building the shared library.
The program computes a pipe, an f32 I section, a polygon, a rectangle with a rectangular hole,
a torsion constant and principal moments, then catches an invalid width. It uses 17 significant
digits for f64 and nine for f32. `python/tests/test_example.py` runs it in a subprocess and
checks the output against this block and the [C example's block](c-api.md#example).

<!-- expected output of python/examples/example.py -->
```text
pipe: area=1492.2565104551518 ixx=1688115.1774523905 zx_top=33762.303549047814 zpx=45166.666666666664
i_shape f32: area=16 ixx=265.333313 zpx=62
polygon: area=24 cx=2 cy=3 zpx=none
composite: area=20 cy=3 ixx=70.666666666666671
torsion rectangle: j=75.172112208208901
principal: i1=4.08113883008419 i2=0.91886116991581024 theta=-0.16087527719832109
bad rectangle: status=1 invalid_input name=width reason=must be finite and greater than 0
```
