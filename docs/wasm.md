# WebAssembly module and JavaScript wrapper

`wasm/` is a thin layer over the public section functions: one numbered call export for `f64` and one for `f32`, and no import. The crate is not published.

## Status

| Part | Work | Status |
|---|---|---|
| 1 | Workspace member `wasm/` with the plain C ABI | done |
| 2 | JavaScript wrapper `wasm/js/` with types | planned |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 4 | Document, Node example, README | planned |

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
| `rm_sections_wasm_function_count()` | `32` |
| `rm_sections_wasm_function_name(function: u32)` | name address, or `0` above 31 |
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
