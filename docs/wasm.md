# WebAssembly module and JavaScript wrapper

`wasm/` is a thin layer over the public section functions: one numbered call export for `f64` and one for `f32`, and no import. The crate is not published.

### channelFilleted

**Call:** `m.f64.channelFilleted(10, 6, 1, 0.5, 0.4)`. Use `m.f32` for single precision.

**In plain words:** Makes a channel with two rounded inside corners.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < width - web and 2*r < depth - 2*flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A Section object; area L², moments L⁴, moduli L³. Plastic fields are null for positive radius or slope.

**It fails when:** Base dimensions are invalid, then when root_radius is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction. The wrapper throws SectionsError.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Example:** The call above gives `area = 16.068673` (six decimal places).

### teeFilleted

**Call:** `m.f64.teeFilleted(10, 6, 1, 0.5, 0.4)`. Use `m.f32` for single precision.

**In plain words:** Makes a tee with two rounded corners below the flange.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; 2*r < width - web and r < depth - flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A Section object; area L², moments L⁴, moduli L³. Plastic fields are null for positive radius or slope.

**It fails when:** Base dimensions are invalid, then when root_radius is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction. The wrapper throws SectionsError.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Example:** The call above gives `area = 10.568673` (six decimal places).

### angleFilleted

**Call:** `m.f64.angleFilleted(6, 10, 1, 0.4)`. Use `m.f32` for single precision.

**In plain words:** Makes an angle with one rounded inside corner.

**Inputs:** `leg_x`, `leg_y`, `thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < leg_x - thickness and r < leg_y - thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A Section object; area L², moments L⁴, moduli L³. Plastic fields are null for positive radius or slope.

**It fails when:** Base dimensions are invalid, then when root_radius is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction. The wrapper throws SectionsError.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Example:** The call above gives `area = 15.034336` (six decimal places).

### iShapeSymmetricTapered

**Call:** `m.f64.iShapeSymmetricTapered(10, 6, 1, 0.5, 0.1)`. Use `m.f32` for single precision.

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A Section object; area L², moments L⁴, moduli L³. Plastic fields are null for positive radius or slope.

**It fails when:** Base dimensions are invalid, then when slope is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction. The wrapper throws SectionsError.

**Method:** Exact straight outline integrated by the polygon method. No table of shapes is used.

**Example:** The call above gives `area = 17.512500` (six decimal places).

### channelTapered

**Call:** `m.f64.channelTapered(10, 6, 1, 0.5, 0.1)`. Use `m.f32` for single precision.

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A Section object; area L², moments L⁴, moduli L³. Plastic fields are null for positive radius or slope.

**It fails when:** Base dimensions are invalid, then when slope is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction. The wrapper throws SectionsError.

**Method:** Exact straight outline integrated by the polygon method. No table of shapes is used.

**Example:** The call above gives `area = 19.025000` (six decimal places).

## Status

| Part | Work | Status |
|---|---|---|
| 1 | Workspace member `wasm/` with the plain C ABI | done |
| 2 | JavaScript wrapper `wasm/js/` with types | done |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 4 | Document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/sections
```

Use Node 22 or later. The npm page is <https://www.npmjs.com/package/@ricemath/sections>.
The repository is <https://github.com/ricemath/ricemath-sections>.

## Build

Owner step, the gate does not install it:

```sh
rustup target add wasm32-unknown-unknown
```

Then build the module. There is no wasm-bindgen and no wasm-pack.

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-sections-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_sections_wasm.wasm`.

### npm package

`wasm/js/` is the npm package `@ricemath/sections`. `bash wasm/build-npm.sh` builds the module and copies
it to `wasm/js/sections.wasm`, with `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` (all git-ignored). In the
package, `await load()` with no argument loads that `sections.wasm` (Node: `node:fs`; browser: `fetch`).
`node --test wasm/tests/package.mjs` packs, installs and loads the package offline. The workflow
`.github/workflows/npm.yml` publishes it on a tag `npm-v*` with npm trusted publishing (OIDC, no token).

## Module ABI

One instance per thread. A panic is a trap. An address is `ptr as usize as u32`.

Call order: `rm_sections_wasm_args(count)` returns `count` zero `f64` slots; the host writes the arguments; `rm_sections_wasm_call` (`f64`) or `rm_sections_wasm_call_f32` runs that function number. Status `0` stores the result at `rm_sections_wasm_result_ptr` for `rm_sections_wasm_result_len` values and a zero error record. Any other status leaves the result list empty. The record is at `rm_sections_wasm_error_ptr`.

| Export | Returns |
|---|---|
| `rm_sections_wasm_args(count: u32)` | argument address |
| `rm_sections_wasm_call(function: u32)` | status (`f64`) |
| `rm_sections_wasm_call_f32(function: u32)` | status (`f32`) |
| `rm_sections_wasm_result_ptr()` | result address |
| `rm_sections_wasm_result_len()` | result length |
| `rm_sections_wasm_error_ptr()` | `RmSectionsError` address |
| `rm_sections_wasm_function_count()` | `44` |
| `rm_sections_wasm_function_name(function: u32)` | name address, or `0` above 43 |
| `rm_sections_wasm_status_name(status: i32)` | name address (`bad_call` for 100; otherwise `rm_sections_status_name`) |
| `rm_sections_wasm_version()` | core version address |

`RmSectionsError` is 120 bytes, `repr(C)`: `count` (`u64`) at 0, `status` (`i32`) at 8, `name` (28 bytes) at 12, `reason` (80 bytes) at 40. Texts end with a zero byte.

| Status | Name |
|---|---|
| 0 | ok |
| 1 | invalid_input |
| 2 | too_few_vertices |
| 3 | zero_area |
| 4 | out_of_range |
| 5 | null_pointer |
| 6 | panic |
| 7 | unknown_error |
| 100 | bad_call |

Status 100 is an unknown function number, a wrong argument count, an odd pair list, a bad `sides` or part shape, or a list above 16777216 values. The fault text is in `reason`. A core error keeps status 1 to 4. Each float argument is `T::from_f64` (the `f32` call rounds it to `f32`). `sides` and a composite part shape are whole numbers; `sides` runs from 0 to 4294967295, then `as u32`. A `None` plastic modulus is NaN.

A section result is the 24 fields of `section_to_c`, in order: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`.

Composite parts are 11 values: `shape`, six dimensions in the constructor order of shapes 0 to 18 (unused tail ignored), then `dx`, `dy`, `angle`, `weight`. A count that is not a multiple of 11 is a bad call. A part shape above 18 is a bad call.

| n | Function | Arguments | Result |
|---|---|---|---|
| 0 | rectangle | width, height | 24 section fields |
| 1 | circle | diameter | 24 section fields |
| 2 | hollow_circle | diameter, thickness | 24 section fields |
| 3 | hollow_rectangle | width, height, thickness | 24 section fields |
| 4 | ellipse | width, height | 24 section fields |
| 5 | hollow_ellipse | width, height, inner_width, inner_height | 24 section fields |
| 6 | triangle | base, height, apex_offset | 24 section fields |
| 7 | trapezoid | bottom_width, top_width, height | 24 section fields |
| 8 | regular_polygon | sides, circumradius | 24 section fields |
| 9 | circular_sector | radius, half_angle | 24 section fields |
| 10 | circular_segment | radius, half_angle | 24 section fields |
| 11 | semicircle | diameter | 24 section fields |
| 12 | i_shape | depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness | 24 section fields |
| 13 | i_shape_symmetric | depth, flange_width, flange_thickness, web_thickness | 24 section fields |
| 14 | channel | depth, flange_width, flange_thickness, web_thickness | 24 section fields |
| 15 | tee | depth, flange_width, flange_thickness, web_thickness | 24 section fields |
| 16 | angle | leg_x, leg_y, thickness | 24 section fields |
| 17 | angle_equal | leg, thickness | 24 section fields |
| 18 | z_shape | depth, flange_width, flange_thickness, web_thickness | 24 section fields |
| 19 | polygon | x, y pairs | 24 section fields |
| 20 | composite | 11 values per part | 24 section fields |
| 21 | torsion_circle | diameter | j |
| 22 | torsion_hollow_circle | diameter, thickness | j |
| 23 | torsion_ellipse | width, height | j |
| 24 | torsion_equilateral_triangle | side | j |
| 25 | torsion_rectangle | width, height | j |
| 26 | torsion_thin_wall_closed | enclosed_area, then length, thickness pairs | j |
| 27 | torsion_thin_wall_open_approx | length, thickness pairs | j |
| 28 | polygon_plastic | x, y pairs | zpx, zpy, x_pna, y_pna |
| 29 | shift | ixx, iyy, ixy, area, dx, dy | ixx, iyy, ixy |
| 30 | rotate | ixx, iyy, ixy, angle | ixx, iyy, ixy |
| 31 | principal | ixx, iyy, ixy | i1, i2, theta |
| 39 | channel_filleted | depth, flange_width, flange_thickness, web_thickness, root_radius | 24 section fields |
| 40 | tee_filleted | depth, flange_width, flange_thickness, web_thickness, root_radius | 24 section fields |
| 41 | angle_filleted | leg_x, leg_y, thickness, root_radius | 24 section fields |
| 42 | i_shape_symmetric_tapered | depth, flange_width, flange_thickness, web_thickness, slope | 24 section fields |
| 43 | channel_tapered | depth, flange_width, flange_thickness, web_thickness, slope | 24 section fields |

Not in the binding: the three Rust functions `ZShape::warping_constant`, `Channel::warping_constant` and `IShape::warping_constant` (the warping constant `Cw`) have no binding function; call them from Rust.

## JavaScript wrapper

`wasm/js/sections.js` is an ES module for Node 22 and browsers, with hand-written
types in `sections.d.ts`. It exports `STATUS` (frozen status constants),
`SectionsError`, and `load`. It imports nothing and performs no network requests.
The private package `@ricemath/sections` contains no `.wasm` file.

`await load(source)` accepts an `ArrayBuffer`, a typed array, or a compiled
`WebAssembly.Module`. It instantiates with `{}` and returns exactly `version`,
`exports` (the instance exports), `functionNames` (a frozen array read from the
module), `f64`, and `f32`. Function numbers are found by name in that array.

Both `f64` and `f32` have the following 33 members. `Section` is a frozen object
with the 24 fields listed above. A missing plastic modulus (`zpx` or `zpy`, NaN
in the ABI) becomes `null`. Raw `call` results retain NaN and are independent
`Float64Array` copies. The `f32` object rounds float arguments to f32 in the module;
its results are f32 values represented as JavaScript numbers, including raw results.

| Member | Arguments | Result |
|---|---|---|
| `call` | ABI name from `functionNames`, number array or numeric typed array | `Float64Array` |
| `rectangle` | width, height | `Section` |
| `circle` | diameter | `Section` |
| `hollowCircle` | diameter, thickness | `Section` |
| `hollowRectangle` | width, height, thickness | `Section` |
| `ellipse` | width, height | `Section` |
| `hollowEllipse` | width, height, innerWidth, innerHeight | `Section` |
| `triangle` | base, height, apexOffset | `Section` |
| `trapezoid` | bottomWidth, topWidth, height | `Section` |
| `regularPolygon` | sides, circumradius | `Section` |
| `circularSector` | radius, halfAngle | `Section` |
| `circularSegment` | radius, halfAngle | `Section` |
| `semicircle` | diameter | `Section` |
| `iShape` | depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness | `Section` |
| `iShapeSymmetric` | depth, flangeWidth, flangeThickness, webThickness | `Section` |
| `channel` | depth, flangeWidth, flangeThickness, webThickness | `Section` |
| `tee` | depth, flangeWidth, flangeThickness, webThickness | `Section` |
| `zShape` | depth, flangeWidth, flangeThickness, webThickness | `Section` |
| `angle` | legX, legY, thickness | `Section` |
| `angleEqual` | leg, thickness | `Section` |
| `polygon` | vertices: array of `[x, y]` | `Section` |
| `composite` | parts: array of `{ shape, params, dx, dy, angle, weight }` | `Section` |
| `torsionCircle` | diameter | number |
| `torsionHollowCircle` | diameter, thickness | number |
| `torsionEllipse` | width, height | number |
| `torsionEquilateralTriangle` | side | number |
| `torsionRectangle` | width, height | number |
| `torsionThinWallClosed` | enclosedArea, segments: array of `[length, thickness]` | number |
| `torsionThinWallOpenApprox` | segments: array of `[length, thickness]` | number |
| `polygonPlastic` | vertices: array of `[x, y]` | `{ zpx, zpy, xPna, yPna }` |
| `shift` | `{ ixx, iyy, ixy }`, area, dx, dy | `{ ixx, iyy, ixy }` |
| `rotate` | `{ ixx, iyy, ixy }`, angle | `{ ixx, iyy, ixy }` |
| `principal` | `{ ixx, iyy, ixy }` | `{ i1, i2, theta }` |

A composite part's `shape` is one of the 19 standard shape member names (or its
ABI name); `params` holds up to six constructor arguments, padded with zeros.
Offsets, angle and weight are explicit. Unknown function or shape names throw
status 100 before a numerical call. Other failures throw `SectionsError`, with
`status`, `code` (the module's status name), `input`, `reason`, and numeric `count`.
Its message is `code (status N)`, followed by `: input reason` when either text
is present. Module panics remain WebAssembly traps.

```js
import { load } from './wasm/js/sections.js';
// bytes is an ArrayBuffer or typed array supplied by the application.
const sections = await load(bytes);
console.log(sections.f64.rectangle(4, 6).area); // 24
```

## Tests and proof of equal bits

After the C library checks, `tools/gate.sh` builds the release module for
`wasm32-unknown-unknown`, copies it to `target/wasm/ricemath_sections_wasm.wasm`,
and runs these three programs:

- `wasm/tests/check-types.mjs` compares the JavaScript value exports and live
  member names with `sections.d.ts`, and checks the private package metadata.
- `wasm/examples/fixture_results.rs` calls the native ABI for all six generated
  fixture files. It checks success or the expected core error, including the
  input name for `InvalidInput`, and emits native argument and result bits.
- `wasm/tests/replay.mjs` checks that the module imports nothing, replays the
  native calls under Node, and compares statuses, error input names, result
  lengths and every result bit, including NaN bits. It also checks named wrappers
  and the version against the root `Cargo.toml`.

The native stream has eight tab-separated fields per row:
`R`, float type (`f64` or `f32`), item, case, arguments, status, results, error
input name. Argument and result lists contain comma-separated, 16-digit
hexadecimal `f64::to_bits` values. An empty list, an error result, or an absent
input name is `-`. The final line is `END 1338`. Each type has 669 rows:
544 section rows, 110 torsion rows and 15 plastic rows. Composite rectangle
parts expand from six fixture parameters to the eleven ABI parameters.

The named-wrapper checks use these flat argument lists for both float types:

| Wrapper | ABI name | Flat arguments |
|---|---|---|
| `iShape` | `i_shape` | `[10, 6, 1, 4, 1, 1]` |
| `torsionThinWallClosed` | `torsion_thin_wall_closed` | `[12, 4, 0.2, 3, 0.2]` |
| `polygonPlastic` | `polygon_plastic` | `[0, 0, 4, 0, 4, 6, 0, 6]` |
| `shift` | `shift` | `[72, 32, 0, 24, 2, 3]` |
| `principal` | `principal` | `[72, 32, 0]` |

A successful run prints:

```text
types check: 3 exports, 10 declarations, 71 members match
wasm replay: 1338 fixture rows with equal bits (f64 669, f32 669), 17 wrapper checks
```

The gate prints `SKIPPED: node is not installed; WebAssembly checks` when Node
is absent, or `SKIPPED: rust target wasm32-unknown-unknown is not installed;
WebAssembly checks` when the target is absent. These skips permit the remaining
gate checks to finish; they do not establish proof of equal WebAssembly bits.

## Use from Node

```js
import { readFileSync } from "node:fs";
import { load } from "./wasm/js/sections.js";

const m = await load(readFileSync("target/wasm/ricemath_sections_wasm.wasm"));
console.log(m.f64.rectangle(4, 6).area);
```

## Rules

- Use one instance per thread. The module has no import.
- The `f32` object rounds each float argument to f32 and gives f32 values.
- `sides` must be a whole number from 0 to 4294967295.
- One call takes at most 16777216 values.
- One length unit, and radians, as in the Rust crate.
- `zpx` and `zpy` are `null` where the crate has no closed form.
- A Rust panic is a `WebAssembly.RuntimeError`.
- The functions give geometry only, not a design.
- `@ricemath/sections` is the public npm package of `wasm/js/package.json`.
- A browser example page is not made yet.

## Numbers with an uncertainty

Plain calls do not change. The calculation is exported from `wasm/` for the JavaScript wrapper, and `sections.d.ts` lists the plain signature first and the overload for `{ value, stdDev }` records second.

```js
const plain = m.f64.torsionCircle(10);
const measured = m.f64.torsionCircle({ value: 10, stdDev: 0.1 });
```

The inputs count as independent; use `gradient` for linked inputs. `wasm/tests/uncertain.mjs` compares value, `stdDev` and `gradient` with `tests/data/uncertain_reference.tsv`.

## Example

The example is `wasm/js/example.mjs`. Run it with:

```sh
node wasm/js/example.mjs target/wasm/ricemath_sections_wasm.wasm
```

The gate runs it and compares the output with this block.

<!-- expected output of wasm/js/example.mjs -->

```text
hollowCircle f64: area=1492.2565104551518 ixx=1688115.1774523905 zx_top=33762.303549047814 zpx=45166.666666666664
iShapeSymmetric f32: area=16.0000000 ixx=265.333313 zpx=62.0000000
polygon: area=24 cx=2 cy=3 zpx=null
composite: area=20 cy=3 ixx=70.66666666666667
torsionRectangle: 75.1721122082089
principal: i1=4.08113883008419 i2=0.9188611699158102 theta=-0.1608752771983211
error: status=1 code=invalid_input input=width reason=must be finite and greater than 0
```
