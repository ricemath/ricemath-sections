# C library

The C library in `capi/` is a thin layer over the Rust crate. It has no formula of its own: each result has
the bits of the Rust result. The header is `capi/include/ricemath_sections.h`. The library is not published.

The results are geometry only. There is no design code check, and a result is not a design. The user is
responsible for the use of a result. A `no_std` C library for microcontrollers is not made yet.

## Build

```sh
cargo build --release -p ricemath-sections-capi
```

This makes the static library `target/release/libricemath_sections_capi.a` and the shared library (on Linux
`target/release/libricemath_sections_capi.so`).

## Compile and link on Linux

Static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm
```

Shared library, then run the program with `LD_LIBRARY_PATH`:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_sections_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

## Names

The f64 function is `rm_sections_<function>`. The f32 function has the ending `_f32`. The arguments are in the
order of the Rust function, then `out`, then `rm_sections_error_detail *detail`. The f32 function takes `float` values and the `_f32` structs.

## Functions

The 32 functions, by module. The table gives the f64 form. Each has an f32 form. Each returns an `int32_t`
status. "section" is `rm_sections_section *out`. Every row ends with `rm_sections_error_detail *detail`.

| Module | Function (`rm_sections_` +) | C arguments |
|---|---|---|
| `basic` | `rectangle` | `double width, double height`, section |
| `basic` | `circle` | `double diameter`, section |
| `basic` | `hollow_circle` | `double diameter, double thickness`, section |
| `hollow_box_ellipse` | `hollow_rectangle` | `double width, double height, double thickness`, section |
| `hollow_box_ellipse` | `ellipse` | `double width, double height`, section |
| `hollow_box_ellipse` | `hollow_ellipse` | `double width, double height, double inner_width, double inner_height`, section |
| `straight` | `triangle` | `double base, double height, double apex_offset`, section |
| `straight` | `trapezoid` | `double bottom_width, double top_width, double height`, section |
| `straight` | `regular_polygon` | `uint32_t sides, double circumradius`, section |
| `circular` | `circular_sector` | `double radius, double half_angle`, section |
| `segment` | `circular_segment` | `double radius, double half_angle`, section |
| `circular` | `semicircle` | `double diameter`, section |
| `i_shape` | `i_shape` | `double depth, double top_width, double top_thickness, double bottom_width, double bottom_thickness, double web_thickness`, section |
| `i_shape` | `i_shape_symmetric` | `double depth, double flange_width, double flange_thickness, double web_thickness`, section |
| `channel_tee` | `channel` | `double depth, double flange_width, double flange_thickness, double web_thickness`, section |
| `channel_tee` | `tee` | `double depth, double flange_width, double flange_thickness, double web_thickness`, section |
| `angle_z` | `angle` | `double leg_x, double leg_y, double thickness`, section |
| `angle_z` | `angle_equal` | `double leg, double thickness`, section |
| `angle_z` | `z_shape` | `double depth, double flange_width, double flange_thickness, double web_thickness`, section |
| `polygon` | `polygon` | `const double *xy, size_t count`, section |
| `plastic` | `polygon_plastic` | `const double *xy, size_t count, rm_sections_plastic *out` |
| `composite` | `composite` | `const rm_sections_part *parts, size_t count`, section |
| `torsion` | `torsion_circle` | `double diameter, double *out` |
| `torsion` | `torsion_hollow_circle` | `double diameter, double thickness, double *out` |
| `torsion` | `torsion_ellipse` | `double width, double height, double *out` |
| `torsion` | `torsion_equilateral_triangle` | `double side, double *out` |
| `torsion` | `torsion_rectangle` | `double width, double height, double *out` |
| `torsion` | `torsion_thin_wall_closed` | `double enclosed_area, const double *segments, size_t count, double *out` |
| `torsion` | `torsion_thin_wall_open_approx` | `const double *segments, size_t count, double *out` |
| `transform` | `shift` | `double ixx, double iyy, double ixy, double area, double dx, double dy, rm_sections_moments *out` |
| `transform` | `rotate` | `double ixx, double iyy, double ixy, double angle, rm_sections_moments *out` |
| `transform` | `principal` | `double ixx, double iyy, double ixy, struct rm_sections_principal *out` |

`rm_sections_plastic` holds `zpx, zpy, x_pna, y_pna`. `rm_sections_moments` holds `ixx, iyy, ixy`.
`struct rm_sections_principal` holds `i1, i2, theta`. Write the `struct` keyword for it, because a function
has the same name. As in the crate, the three `transform` functions do not check their input values.

Four more functions are not calculations:

- `int32_t rm_sections_error_kind(int32_t code)`
- `const char *rm_sections_error_kind_name(int32_t code)`
- `const char *rm_sections_status_name(int32_t status)`
- `const char *rm_sections_version(void)`

The returned strings are static. Do not free them.

Not in the binding: the three Rust functions `ZShape::warping_constant`, `Channel::warping_constant` and `IShape::warping_constant` (the warping constant `Cw`) have no binding function; call them from Rust.

## The section struct

`rm_sections_section` (and `rm_sections_section_f32`) has 24 fields, in this order:

| Fields | Content |
|---|---|
| `area` | Area |
| `cx`, `cy` | Centroid, in the frame of the input |
| `ixx`, `iyy`, `ixy` | Second moments and product of inertia about the centroidal axes |
| `polar` | `ixx + iyy` (not the torsion constant) |
| `i1`, `i2`, `theta` | Principal second moments (`i2 <= i1`) and the angle of the axis of `i1` |
| `rx`, `ry`, `r1`, `r2` | Radii of gyration about the x, y and principal axes |
| `c_left`, `c_right`, `c_bottom`, `c_top` | Distances from the centroid to the edges of the bounding box |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | Elastic section moduli |
| `zpx`, `zpy` | Plastic section moduli |

`zpx` and `zpy` are NaN where the crate has no closed form (`None` in Rust). Test them with `isnan`.

## Shapes and parts

`rm_sections_part` (and `rm_sections_part_f32`) is one part of a composite section:
`uint32_t shape; double params[6]; double dx, dy, angle, weight;`. The part is turned by `angle` about its own
origin, then moved by `(dx, dy)`. `weight` is finite and not 0; a negative weight is a hole. `params` holds the
arguments of the shape function in their order. The other slots are not used.

| Number | `RM_SECTIONS_SHAPE_` + | Number | `RM_SECTIONS_SHAPE_` + |
|---|---|---|---|
| 0 | `RECTANGLE` | 10 | `CIRCULAR_SEGMENT` |
| 1 | `CIRCLE` | 11 | `SEMICIRCLE` |
| 2 | `HOLLOW_CIRCLE` | 12 | `I_SHAPE` |
| 3 | `HOLLOW_RECTANGLE` | 13 | `I_SHAPE_SYMMETRIC` |
| 4 | `ELLIPSE` | 14 | `CHANNEL` |
| 5 | `HOLLOW_ELLIPSE` | 15 | `TEE` |
| 6 | `TRIANGLE` | 16 | `ANGLE` |
| 7 | `TRAPEZOID` | 17 | `ANGLE_EQUAL` |
| 8 | `REGULAR_POLYGON` | 18 | `Z_SHAPE` |
| 9 | `CIRCULAR_SECTOR` | | |

For `REGULAR_POLYGON`, `params[0]` is the number of sides and must be a whole number.

## Arrays

`xy` holds `count` pairs `x, y`, so `2 * count` values. `segments` holds `count` pairs `length, thickness`,
so `2 * count` values. `parts` holds `count` structs. Pointers must be aligned and valid for the call.

## Status

| Value | Constant (`RM_SECTIONS_` +) | `rm_sections_status_name` |
|---|---|---|
| 0 | `OK` | `ok` |
| 1 | `INVALID_INPUT` | `invalid_input` |
| 2 | `TOO_FEW_VERTICES` | `too_few_vertices` |
| 3 | `ZERO_AREA` | `zero_area` |
| 4 | `OUT_OF_RANGE` | `out_of_range` |
| 5 | `NULL_POINTER` | `null_pointer` |
| 6 | `PANIC` | `panic` |
| 7 | `UNKNOWN_ERROR` | `unknown_error` |

For another number the name is `unknown`.

## Output, null pointers and panics

- Output: a calculation writes `*out` only when it returns 0. With another status, `*out` does not change.
  `out` must not overlap an input array, and no other thread may use it during the call.
- Null: a null input or output pointer gives kind 5 with its argument position, also when `count` is 0.
- Panic: a panic in a calculation is caught at the C boundary and gives status 6.

## Error codes and threads

A calculation returns 0 on success, otherwise `kind + 256 * (position + 1)`. The kind numbers
above are unchanged. `position` is the zero-based place among **all** C arguments, including output
pointers. Without an applicable argument, the position part is zero and the code is the kind alone.
`out_of_range`, `too_few_vertices`, `zero_area`, panic and unknown core errors have no position.
Null checks retain their order: `out` is checked before input arrays, even for an empty array.

| Function group | Argument positions (starting at 0) and aliases |
|---|---|
| Shapes and scalar torsion | Constructor arguments in the Functions table, then `out` |
| `polygon`, `polygon_plastic` | `xy`, `count`, `out`; core `vertices` aliases `xy` |
| `composite` | `parts`, `count`, `out`; all item fields (shape, sides, dimensions, dx, dy, angle, weight) alias `parts` |
| `torsion_thin_wall_closed` | `enclosed_area`, `segments`, `count`, `out` |
| `torsion_thin_wall_open_approx` | `segments`, `count`, `out` |
| `shift` | `ixx`, `iyy`, `ixy`, `area`, `dx`, `dy`, `out` |
| `rotate` | `ixx`, `iyy`, `ixy`, `angle`, `out` |
| `principal` | `ixx`, `iyy`, `ixy`, `out` |

The `_f32` functions have the same table. Any other unmatched name has no position.

Decode a code with `rm_sections_error_kind(code)` (`code & 255`),
`rm_sections_error_kind_name(code)` and `(code >> 8) - 1` for the position (negative means absent).
`rm_sections_status_name` still takes a kind, rather than an encoded code.
There is no stored error state. A code can be saved and decoded on any thread, including after
another calculation or after the original thread ends. Calls can run concurrently with separate outputs.

The code omits the bad `parts` item field, vertex `count` (supplied by the caller), result name of `out_of_range`, and reason text.
Python exceptions retain their class, `status` (kind), `status_name`, core field `name`, `reason`,
and `count` (the observed count when present, otherwise 0).

## Error details

The caller owns `rm_sections_error_detail`; f64 and f32 use the same 208-byte layout
on 32-bit and 64-bit targets. Every computing function takes `rm_sections_error_detail *detail`
as its last argument. NULL is allowed and changes neither the return code nor output rules.
The four query functions listed above do not take it.

A non-null `detail` must be aligned and valid for one write, with no overlap with another argument.
Use one struct per call in progress. The library never reads it and stores no error state.
After null checks, conversions and the core call, success writes `out`; then the library writes
all of `detail` once, all zero on success or the fault on failure, and returns the code.
`field` is the core name (`vertices`, a part field, or an `out_of_range` result), while the code
identifies the C argument. Text is zero-terminated, with every remaining byte zero.

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

A numeric field is valid only when its `set` bit is set; otherwise it is zero.
The `RM_SECTIONS_DETAIL_` bits are `EXPECTED` = 1, `FOUND` = 2, `INDEX` = 4,
`EXPECTED_VALUE` = 8 and `FOUND_VALUE` = 16. A vertex count of zero still sets `FOUND`.
Texts are UTF-8, cut at a character boundary to at most 31 (`field`) or 127 (`reason`)
bytes, with zero in every remaining byte and always at the end. Empty means none.
`field` is the core name: `vertices`, a part field such as `dx`, `width` or `shape`,
or the result name of `out_of_range` such as `ixx`. The code identifies the C argument.
The reason is copied from the core error; no reason text is invented.

## Units

Use one length unit for all inputs. The area is in unit^2, the moduli in unit^3, the second moments and the
torsion constants in unit^4. Angles are in radians.

## Example

The path of the program is `capi/examples/example.c`. The gate builds it with the static and the shared
library, runs both, and compares each output with this block.

<!-- expected output of capi/examples/example.c -->
```text
pipe: area=1492.2565104551518 ixx=1688115.1774523905 zx_top=33762.303549047814 zpx=45166.666666666664
i_shape f32: area=16 ixx=265.333313 zpx=62
polygon: area=24 cx=2 cy=3 zpx=none
composite: area=20 cy=3 ixx=70.666666666666671
torsion rectangle: j=75.172112208208901
principal: i1=4.08113883008419 i2=0.91886116991581024 theta=-0.16087527719832109
bad rectangle: status=1 invalid_input name=width reason=must be finite and greater than 0
```
