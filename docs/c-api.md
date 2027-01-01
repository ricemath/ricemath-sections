# C library of ricemath-sections, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sections/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sections/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sections/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sections/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

The C library in `capi/` gives the same results as the Rust library, bit for bit. It has one header, `capi/include/ricemath_sections.h`. The header also works in C++.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout of the repository with Cargo:

```sh
cargo build --release -p ricemath-sections-capi
```

- This makes the static library `target/release/libricemath_sections_capi.a` and the shared library (on Linux `target/release/libricemath_sections_capi.so`).
- The build needs a Rust toolchain (version 1.85 or later) and a C compiler. The examples use C99. The tests run on Linux.
- The include line is `#include "ricemath_sections.h"`. Add `-I capi/include` to the compiler command.

Link the static library on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm
```

Or link the shared library, then run the program with `LD_LIBRARY_PATH`:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_sections_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

The shared library names itself `libricemath_sections_capi.so` (Linux) or `@rpath/libricemath_sections_capi.dylib` (macOS), not its build folder. A program finds it through the library path of the system, or through an rpath that the linker adds, so `LD_LIBRARY_PATH` is needed only when the library is not in a standard folder.

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-sections/releases).
Each archive contains the C99 header in `include/` and the libraries in `lib/`.
It also contains `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

The name is `ricemath-sections-capi-<version>-<target>.tar.gz`.
Windows archives use `ricemath-sections-capi-<version>-<target>.zip`.
Select a target from this table.

| Target | Shared library | Static library or import library |
|---|---|---|
| `x86_64-unknown-linux-gnu` | `.so` | `.a` |
| `aarch64-unknown-linux-gnu` | `.so` | `.a` |
| `x86_64-apple-darwin` | `.dylib` | `.a` |
| `aarch64-apple-darwin` | `.dylib` | `.a` |
| `x86_64-pc-windows-msvc` | `.dll` | `.lib` and `.dll.lib` |
| `aarch64-pc-windows-msvc` | `.dll` | `.lib` and `.dll.lib` |

The archives above are the normal ones. They run on every processor of their target, and they are the recommended choice.
For Linux and Windows on x86-64 there are also archives for a fixed processor level.
Their name ends with the level: `ricemath-sections-capi-<version>-<target>-<level>`.

| Archive | Level | Use |
|---|---|---|
| `x86_64-unknown-linux-gnu` | baseline | normal, recommended |
| `x86_64-pc-windows-msvc` | baseline | normal, recommended |
| `x86_64-unknown-linux-gnu-x86-64-v3` | x86-64-v3 | processors with AVX2 (about 2015 and later) |
| `x86_64-unknown-linux-gnu-x86-64-v4` | x86-64-v4 | processors with AVX-512 |
| `x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 | processors with AVX2 |
| `x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 | processors with AVX-512 |

The level builds do not use fused multiply-add, so results equal the normal archive bit for bit.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end shows `x86-64-v3` or `x86-64-v4` when the processor supports it.
A program stops on a processor below the level of its archive. Use the normal archive when you are not sure.

Download `SHA256SUMS.txt` from the same release.
Put it in the directory with the archives.
Run this command to verify all archives before you extract them:

```sh
sha256sum -c SHA256SUMS.txt
```

Download all ten archives to check the full list.
To check one archive, select its line from `SHA256SUMS.txt`.
Pass that line to `sha256sum -c -`.
Each checked archive must report `OK`.

Tags `v<version>` and `c-v<version>` start archive builds and release uploads.
The tag version must equal the version in `Cargo.toml` and `capi/Cargo.toml`.
A manual workflow run builds archives as workflow artifacts.
It does not create a release or upload release assets.

## Quick start

### Get a result

This program makes a rectangle of width 100 and height 200 and prints three numbers. Use one length unit for all inputs.

```c
#include <stdio.h>
#include "ricemath_sections.h"

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_rectangle(100.0, 200.0, &s, NULL); /* width 100, height 200 */
    if (status != 0) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("area=%.10g\n", s.area);
    printf("ixx=%.10g\n", s.ixx);
    printf("zpx=%.10g\n", s.zpx);
    return 0;
}
```

The program prints:

```text
area=20000
ixx=66666666.67
zpx=1000000
```

### Show an error

A width of 0 is not valid. The function returns an error code, and `detail` says which input is wrong.

```c
#include <stdio.h>
#include "ricemath_sections.h"

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail detail;
    int32_t code = rm_sections_rectangle(0.0, 200.0, &s, &detail); /* a width of 0 is not valid */
    printf("code=%d\n", (int)code);
    printf("kind=%s\n", rm_sections_error_kind_name(code));
    printf("argument=%d\n", (code >> 8) - 1);
    printf("field=%s\n", detail.field);
    printf("reason=%s\n", detail.reason);
    return 0;
}
```

The program prints:

```text
code=257
kind=invalid_input
argument=0
field=width
reason=must be finite and greater than 0
```

### A longer program

The program `capi/examples/example.c` ([link](https://github.com/ricemath/ricemath-sections/blob/main/capi/examples/example.c)) uses several shapes. It is built with the static and the shared library, both are run, and each output is compared with this block.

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

## Functions

The f64 function is `rm_sections_<function>`. The f32 function has the ending `_f32` and takes `float` values and the `_f32` structs. Each calculation takes its inputs in the order of the Rust function, then `out`, then `rm_sections_error_detail *detail`. Each returns an `int32_t` status: 0 for success, otherwise an error code. A calculation writes `*out` only when it returns 0. In the examples below, the header and `stdio.h` are included and the code is inside a function.

| Function | What it does |
|---|---|
| [`rm_sections_rectangle`](#rectangle-rm_sections_rectangle) | Makes a solid rectangle. |
| [`rm_sections_circle`](#circle-rm_sections_circle) | Makes a solid round bar. |
| [`rm_sections_hollow_circle`](#hollow_circle-rm_sections_hollow_circle) | Makes a round pipe. |
| [`rm_sections_hollow_rectangle`](#hollow_rectangle-rm_sections_hollow_rectangle) | Makes a rectangular tube with sharp corners. |
| [`rm_sections_hollow_rectangle_rounded`](#hollow_rectangle_rounded-rm_sections_hollow_rectangle_rounded) | Makes a rectangular tube with rounded outer corners. |
| [`rm_sections_ellipse`](#ellipse-rm_sections_ellipse) | Makes a solid oval. |
| [`rm_sections_hollow_ellipse`](#hollow_ellipse-rm_sections_hollow_ellipse) | Makes an oval tube. |
| [`rm_sections_triangle`](#triangle-rm_sections_triangle) | Makes a triangle. |
| [`rm_sections_trapezoid`](#trapezoid-rm_sections_trapezoid) | Makes a trapezoid with two parallel edges. |
| [`rm_sections_regular_polygon`](#regular_polygon-rm_sections_regular_polygon) | Makes a shape with equal sides and equal angles, such as a hexagon. |
| [`rm_sections_circular_sector`](#circular_sector-rm_sections_circular_sector) | Makes a pie slice of a disc. |
| [`rm_sections_circular_segment`](#circular_segment-rm_sections_circular_segment) | Makes the cap of a disc that a straight cut leaves. |
| [`rm_sections_semicircle`](#semicircle-rm_sections_semicircle) | Makes a half disc. |
| [`rm_sections_i_shape`](#i_shape-rm_sections_i_shape) | Makes an I beam whose top and bottom flanges can differ. |
| [`rm_sections_i_shape_symmetric`](#i_shape_symmetric-rm_sections_i_shape_symmetric) | Makes an I beam with two equal flanges. |
| [`rm_sections_i_shape_symmetric_filleted`](#i_shape_symmetric_filleted-rm_sections_i_shape_symmetric_filleted) | Makes an I beam with two equal flanges and root fillets. |
| [`rm_sections_channel`](#channel-rm_sections_channel) | Makes a C-shaped channel with two flanges on one side of the web. |
| [`rm_sections_tee`](#tee-rm_sections_tee) | Makes a T shape: one flange on top of a stem. |
| [`rm_sections_angle`](#angle-rm_sections_angle) | Makes an L-shaped angle with two legs that can differ. |
| [`rm_sections_angle_equal`](#angle_equal-rm_sections_angle_equal) | Makes an L-shaped angle with two equal legs. |
| [`rm_sections_z_shape`](#z_shape-rm_sections_z_shape) | Makes a Z shape: two flanges that point to opposite sides of the web. |
| [`rm_sections_polygon`](#polygon-rm_sections_polygon) | Gives the section numbers of any flat shape that you describe by its corner points. |
| [`rm_sections_polygon_plastic`](#polygon_plastic-rm_sections_polygon_plastic) | Gives the plastic section moduli and the two lines that split the area into equal halves. |
| [`rm_sections_composite`](#parts-composite-rm_sections_composite) | Gives the section numbers of all parts together. |
| [`rm_sections_torsion_circle`](#torsion_circle-rm_sections_torsion_circle) | Tells you how well a solid round bar resists twisting. |
| [`rm_sections_torsion_hollow_circle`](#torsion_hollow_circle-rm_sections_torsion_hollow_circle) | Tells you how well a round pipe resists twisting. |
| [`rm_sections_torsion_ellipse`](#torsion_ellipse-rm_sections_torsion_ellipse) | Tells you how well a solid oval bar resists twisting. |
| [`rm_sections_torsion_equilateral_triangle`](#torsion_equilateral_triangle-rm_sections_torsion_equilateral_triangle) | Tells you how well a bar with an equal-sided triangle section resists twisting. |
| [`rm_sections_torsion_rectangle`](#torsion_rectangle-rm_sections_torsion_rectangle) | Tells you how well a solid rectangular bar resists twisting. |
| [`rm_sections_torsion_thin_wall_closed`](#torsion_thin_wall_closed-rm_sections_torsion_thin_wall_closed) | Tells you how well a thin closed tube of any shape resists twisting. |
| [`rm_sections_torsion_thin_wall_open_approx`](#torsion_thin_wall_open_approx-rm_sections_torsion_thin_wall_open_approx) | Gives a close value for how well a thin open section resists twisting. |
| [`rm_sections_shift`](#shift-rm_sections_shift) | Moves second moments from the centroid to a parallel axis. |
| [`rm_sections_rotate`](#rotate-rm_sections_rotate) | Turns the axes by an angle and gives the new second moments. |
| [`rm_sections_principal`](#principal-rm_sections_principal) | Finds the largest and smallest second moments and the angle of the largest. |
| [`rm_sections_error_kind`](#error_kind-rm_sections_error_kind) | Gives the kind (1 to 7) that is in an error code. |
| [`rm_sections_error_kind_name`](#error_kind_name-rm_sections_error_kind_name) | Gives the name of the kind that is in an error code. |
| [`rm_sections_status_name`](#status_name-rm_sections_status_name) | Gives the name of a status kind. |
| [`rm_sections_version`](#version-rm_sections_version) | Gives the version of the library as text. |

Some items of the Rust library have no C function. The list is in the Technical notes at the end of the page.

### `rectangle` (`rm_sections_rectangle`)

- **In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

- **Call:**

  ```c
  int32_t rm_sections_rectangle(double width, double height, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_rectangle_f32(float width, float height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | double | length | the size along x | a length. It must be a finite number greater than 0 |
  | `height` | double | length | the size along y | a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: width, height). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_rectangle(100.0, 200.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=20000 ixx=66666666.67 zx_top=666666.6667
  ```

- **Method:** It checks the inputs and stores them.

### `circle` (`rm_sections_circle`)

- **In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

- **Call:**

  ```c
  int32_t rm_sections_circle(double diameter, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_circle_f32(float diameter, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | double | length | the width of the circle | a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: diameter). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_circle(100.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=7853.981634 ixx=4908738.521 zx_top=98174.77042
  ```

- **Method:** It checks the input and stores it.

### `hollow_circle` (`rm_sections_hollow_circle`)

- **In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

- **Call:**

  ```c
  int32_t rm_sections_hollow_circle(double diameter, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_hollow_circle_f32(float diameter, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | double | length | the outer width | a length. It must be a finite number greater than 0 |
  | `thickness` | double | length | the wall | a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_hollow_circle(100.0, 5.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=1492.25651 ixx=1688115.177 zx_top=33762.30355
  ```

- **Method:** It checks the inputs and stores them.

### `hollow_rectangle` (`rm_sections_hollow_rectangle`)

- **In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

- **Call:**

  ```c
  int32_t rm_sections_hollow_rectangle(double width, double height, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_hollow_rectangle_f32(float width, float height, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | double | length | the outer size along x | a length. It must be a finite number greater than 0 |
  | `height` | double | length | the outer size along y | a length. It must be a finite number greater than 0 |
  | `thickness` | double | length | the wall | a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_hollow_rectangle(100.0, 200.0, 10.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=5600 ixx=27786666.67 zx_top=277866.6667
  ```

- **Method:** It checks the inputs and stores them.

### `hollow_rectangle_rounded` (`rm_sections_hollow_rectangle_rounded`)

- **In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

- **Call:**

  ```c
  int32_t rm_sections_hollow_rectangle_rounded(double width, double height, double thickness, double outer_radius, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_hollow_rectangle_rounded_f32(float width, float height, float thickness, float outer_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | double | length | the outer size along x | a length. It must be a finite number greater than 0 |
  | `height` | double | length | the outer size along y | a length. It must be a finite number greater than 0 |
  | `thickness` | double | length | the wall | less than `outer_radius`; a length. It must be a finite number greater than 0 |
  | `outer_radius` | double | length | the outer corner radius | at most half of `width` and of `height`; a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`). Also fails when `thickness` is not less than `outer_radius`, or when `outer_radius` is more than half of `width` or of `height`. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_hollow_rectangle_rounded(100.0, 200.0, 10.0, 20.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g\n", (int)status, s.area, s.ixx);
  ```

  ```text
  status=0 area=5342.477796 ixx=25309667.62
  ```

- **Method:** It checks the inputs and stores them.

### `ellipse` (`rm_sections_ellipse`)

- **In plain words:** Makes a solid oval. Use it for an oval bar.

- **Call:**

  ```c
  int32_t rm_sections_ellipse(double width, double height, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_ellipse_f32(float width, float height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | double | length | the full size along x | a length. It must be a finite number greater than 0 |
  | `height` | double | length | the full size along y | a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: width, height). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_ellipse(100.0, 60.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=4712.38898 ixx=1060287.521 zx_top=35342.91735
  ```

- **Method:** It checks the inputs and stores them.

### `hollow_ellipse` (`rm_sections_hollow_ellipse`)

- **In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

- **Call:**

  ```c
  int32_t rm_sections_hollow_ellipse(double width, double height, double inner_width, double inner_height, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_hollow_ellipse_f32(float width, float height, float inner_width, float inner_height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | double | length | the outer size along x | a length. It must be a finite number greater than 0 |
  | `height` | double | length | the outer size along y | a length. It must be a finite number greater than 0 |
  | `inner_width` | double | length | the inner size along x | less than `width`; a length. It must be a finite number greater than 0 |
  | `inner_height` | double | length | the inner size along y | less than `height`; a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_hollow_ellipse(100.0, 60.0, 80.0, 40.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=2199.114858 ixx=808960.1083 zx_top=26965.33694
  ```

- **Method:** It checks the inputs and stores them.

### `triangle` (`rm_sections_triangle`)

- **In plain words:** Makes a triangle. Use it for a gusset or a wedge.

- **Call:**

  ```c
  int32_t rm_sections_triangle(double base, double height, double apex_offset, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_triangle_f32(float base, float height, float apex_offset, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `base` | double | length | the bottom edge | a length. It must be a finite number greater than 0 |
  | `height` | double | length | the height | a length. It must be a finite number greater than 0 |
  | `apex_offset` | double | none | the sideways position of the top point | any finite number |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_triangle(60.0, 80.0, 10.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=2400 ixx=853333.3333 zx_top=16000
  ```

- **Method:** It checks the inputs and stores them.

### `trapezoid` (`rm_sections_trapezoid`)

- **In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

- **Call:**

  ```c
  int32_t rm_sections_trapezoid(double bottom_width, double top_width, double height, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_trapezoid_f32(float bottom_width, float top_width, float height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bottom_width` | double | length | the bottom edge | a length. It must be a finite number greater than 0 |
  | `top_width` | double | length | the top edge | a length. It must be a finite number greater than 0 |
  | `height` | double | length | the height | a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: bottom_width, top_width, height). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_trapezoid(100.0, 60.0, 50.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=4000 ixx=815972.2222 zx_top=30128.20513
  ```

- **Method:** It checks the inputs and stores them.

### `regular_polygon` (`rm_sections_regular_polygon`)

- **In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

- **Call:**

  ```c
  int32_t rm_sections_regular_polygon(uint32_t sides, double circumradius, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_regular_polygon_f32(uint32_t sides, float circumradius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sides` | uint32_t | none | the number of sides, a whole number of 3 or more | none stated |
  | `circumradius` | double | length | the distance from the middle to a corner | a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_regular_polygon(6, 50.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=6495.190528 ixx=3382911.734 zx_top=78125
  ```

- **Method:** It checks the inputs and stores them. For a large side count it uses closed forms.

### `circular_sector` (`rm_sections_circular_sector`)

- **In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

- **Call:**

  ```c
  int32_t rm_sections_circular_sector(double radius, double half_angle, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_circular_sector_f32(float radius, float half_angle, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | double | length | the radius | a length. It must be a finite number greater than 0 |
  | `half_angle` | double | radians | half of the opening angle, in radians | greater than 0 and not more than pi |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_circular_sector(50.0, 0.5, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=1250 ixx=161711.1676 zx_top=8964.879767
  ```

- **Method:** It checks the inputs and stores them.

### `circular_segment` (`rm_sections_circular_segment`)

- **In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

- **Call:**

  ```c
  int32_t rm_sections_circular_segment(double radius, double half_angle, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_circular_segment_f32(float radius, float half_angle, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | double | length | the radius | a length. It must be a finite number greater than 0 |
  | `half_angle` | double | radians | half of the angle that the cut spans, in radians | greater than 0 and not more than pi |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_circular_segment(50.0, 0.5, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=198.161269 ixx=510.4672442 zx_top=139.5022004
  ```

- **Method:** It checks the inputs and stores them. The section step uses strip quadrature.

### `semicircle` (`rm_sections_semicircle`)

- **In plain words:** Makes a half disc. Use it for half of a round bar.

- **Call:**

  ```c
  int32_t rm_sections_semicircle(double diameter, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_semicircle_f32(float diameter, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | double | length | the width of the full circle | a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: diameter). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_semicircle(100.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=3926.990817 ixx=685981.004 zx_top=23835.88304
  ```

- **Method:** It checks the input and stores it.

### `i_shape` (`rm_sections_i_shape`)

- **In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

- **Call:**

  ```c
  int32_t rm_sections_i_shape(double depth, double top_width, double top_thickness, double bottom_width, double bottom_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_i_shape_f32(float depth, float top_width, float top_thickness, float bottom_width, float bottom_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | double | length | the total height | a length. It must be a finite number greater than 0 |
  | `top_width` | double | length | the top flange width | a length. It must be a finite number greater than 0 |
  | `top_thickness` | double | length | the top flange thickness | a length. It must be a finite number greater than 0 |
  | `bottom_width` | double | length | the bottom flange width | a length. It must be a finite number greater than 0 |
  | `bottom_thickness` | double | length | the bottom flange thickness | a length. It must be a finite number greater than 0 |
  | `web_thickness` | double | length | the web thickness | a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_i_shape(300.0, 150.0, 15.0, 100.0, 10.0, 8.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=5450 ixx=75332363.34 zx_top=634194.061
  ```

- **Method:** It checks the inputs and stores them.

### `i_shape_symmetric` (`rm_sections_i_shape_symmetric`)

- **In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

- **Call:**

  ```c
  int32_t rm_sections_i_shape_symmetric(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_i_shape_symmetric_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | double | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | `flange_width` | double | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | `flange_thickness` | double | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | `web_thickness` | double | length | the thickness of the web | less than `flange_width`; a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_i_shape_symmetric(300.0, 150.0, 15.0, 8.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=6660 ixx=104584500 zx_top=697230
  ```

- **Method:** It checks the inputs and stores them.

### `i_shape_symmetric_filleted` (`rm_sections_i_shape_symmetric_filleted`)

- **In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

- **Call:**

  ```c
  int32_t rm_sections_i_shape_symmetric_filleted(double depth, double flange_width, double flange_thickness, double web_thickness, double root_radius, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_i_shape_symmetric_filleted_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float root_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | double | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | `flange_width` | double | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | `flange_thickness` | double | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | `web_thickness` | double | length | the thickness of the web | less than `flange_width`; a length. It must be a finite number greater than 0 |
  | `root_radius` | double | length | the fillet radius at each root | a length. It must be a finite number greater than 0. It is at most `depth` minus twice `flange_thickness`, and at most `flange_width` minus `web_thickness` |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness, root_radius). Also fails when `flange_thickness` is not less than half of `depth`, when `web_thickness` is not less than `flange_width`, or when `root_radius` is too large for the flange or the web. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_i_shape_symmetric_filleted(300.0, 150.0, 15.0, 8.0, 12.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g\n", (int)status, s.area, s.ixx);
  ```

  ```text
  status=0 area=6783.610658 ixx=106749359.6
  ```

- **Method:** It checks the inputs and stores them.

### `channel` (`rm_sections_channel`)

- **In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

- **Call:**

  ```c
  int32_t rm_sections_channel(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_channel_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | double | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | `flange_width` | double | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | `flange_thickness` | double | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | `web_thickness` | double | length | the thickness of the web | less than `flange_width`; a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_channel(200.0, 80.0, 12.0, 7.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=3152 ixx=20168362.67 zx_top=201683.6267
  ```

- **Method:** It checks the inputs and stores them.

### `tee` (`rm_sections_tee`)

- **In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

- **Call:**

  ```c
  int32_t rm_sections_tee(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_tee_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | double | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | `flange_width` | double | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | `flange_thickness` | double | length | the thickness of a flange | less than `depth`; a length. It must be a finite number greater than 0 |
  | `web_thickness` | double | length | the thickness of the web | less than `flange_width`; a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_tee(200.0, 80.0, 12.0, 7.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=2276 ixx=9438369.528 zx_top=147888.7553
  ```

- **Method:** It checks the inputs and stores them. The depth includes the flange.

### `angle` (`rm_sections_angle`)

- **In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

- **Call:**

  ```c
  int32_t rm_sections_angle(double leg_x, double leg_y, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_angle_f32(float leg_x, float leg_y, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg_x` | double | length | the length of the leg along x, with the corner | a length. It must be a finite number greater than 0 |
  | `leg_y` | double | length | the length of the leg along y, with the corner | a length. It must be a finite number greater than 0 |
  | `thickness` | double | length | the thickness of both legs | less than both legs; a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_angle(100.0, 75.0, 8.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=1336 ixx=656122.6387 zx_top=11725.87947
  ```

- **Method:** It checks the inputs and stores them.

### `angle_equal` (`rm_sections_angle_equal`)

- **In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:**

  ```c
  int32_t rm_sections_angle_equal(double leg, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_angle_equal_f32(float leg, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg` | double | length | the length of each leg, with the corner | a length. It must be a finite number greater than 0 |
  | `thickness` | double | length | the thickness | less than `leg`; a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_angle_equal(80.0, 8.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=1216 ixx=737297.9649 zx_top=12923.11931
  ```

- **Method:** It checks the inputs and stores them.

### `z_shape` (`rm_sections_z_shape`)

- **In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

- **Call:**

  ```c
  int32_t rm_sections_z_shape(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_z_shape_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | double | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | `flange_width` | double | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | `flange_thickness` | double | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | `web_thickness` | double | length | the thickness of the web | less than `flange_width`; a length. It must be a finite number greater than 0 |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_z_shape(200.0, 80.0, 12.0, 7.0, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=3152 ixx=20168362.67 zx_top=201683.6267
  ```

- **Method:** It checks the inputs and stores them.

### `polygon` (`rm_sections_polygon`)

- **In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:**

  ```c
  int32_t rm_sections_polygon(const double *xy, size_t count, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_polygon_f32(const float *xy, size_t count, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xy` | const double * | length | The corner points as `x, y` pairs: `2 * count` values. The caller owns the array. | Not NULL. Each value finite. The last point joins the first by itself |
  | `count` | size_t | none | The number of points, pairs or parts in the array. | At least 3 for points; at least 1 for parts and segments |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

  A NULL pointer in an input or in `out` gives `RM_SECTIONS_NULL_POINTER`, also when `count` is 0.

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** There are fewer than 3 points (`RM_SECTIONS_TOO_FEW_VERTICES`), a coordinate is NaN or infinite (`RM_SECTIONS_INVALID_INPUT`), the area is 0 (`RM_SECTIONS_ZERO_AREA`), or a result is out of range (`RM_SECTIONS_OUT_OF_RANGE`). The library does not check that the edges cross. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  const double xy[] = {0.0, 0.0, 4.0, 0.0, 4.0, 6.0, 0.0, 6.0};
  rm_sections_section s;
  int32_t status = rm_sections_polygon(xy, 4, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=24 ixx=72 zx_top=24
  ```

- **Method:** It applies Green's theorem to the edges.

### `polygon_plastic` (`rm_sections_polygon_plastic`)

- **In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:**

  ```c
  int32_t rm_sections_polygon_plastic(const double *xy, size_t count, rm_sections_plastic *out, rm_sections_error_detail *detail);
  int32_t rm_sections_polygon_plastic_f32(const float *xy, size_t count, rm_sections_plastic_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xy` | const double * | length | The corner points as `x, y` pairs: `2 * count` values. The caller owns the array. | Not NULL. Each value finite. The last point joins the first by itself |
  | `count` | size_t | none | The number of points, pairs or parts in the array. | At least 3 for points; at least 1 for parts and segments |
  | `out` | rm_sections_plastic * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

  A NULL pointer in an input or in `out` gives `RM_SECTIONS_NULL_POINTER`, also when `count` is 0.

- **Result:** The `int32_t` status. On success `*out` is a `rm_sections_plastic` with `zpx` and `zpy` (plastic section moduli, length^3) and `x_pna` and `y_pna` (the plastic neutral axis, length).

- **Errors:** There are fewer than 3 points (`RM_SECTIONS_TOO_FEW_VERTICES`), a coordinate is NaN or infinite (`RM_SECTIONS_INVALID_INPUT`), the area is 0 (`RM_SECTIONS_ZERO_AREA`), or a result is out of range (`RM_SECTIONS_OUT_OF_RANGE`). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  const double xy[] = {0.0, 0.0, 4.0, 0.0, 4.0, 6.0, 0.0, 6.0};
  rm_sections_plastic p;
  int32_t status = rm_sections_polygon_plastic(xy, 4, &p, NULL);
  printf("status=%d zpx=%.10g zpy=%.10g x_pna=%.10g y_pna=%.10g\n", (int)status, p.zpx, p.zpy, p.x_pna, p.y_pna);
  ```

  ```text
  status=0 zpx=36 zpy=24 x_pna=2 y_pna=3
  ```

- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### Parts: `composite` (`rm_sections_composite`)

- **In plain words:** Gives the section numbers of all parts together.

- **Call:**

  ```c
  int32_t rm_sections_composite(const rm_sections_part *parts, size_t count, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_composite_f32(const rm_sections_part_f32 *parts, size_t count, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `parts` | const rm_sections_part * | see Number types | The parts, as `count` structs. The caller owns the array. | Not NULL. `weight` finite and not 0; a negative weight is a hole |
  | `count` | size_t | none | The number of points, pairs or parts in the array. | At least 3 for points; at least 1 for parts and segments |
  | `out` | rm_sections_section * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

  A NULL pointer in an input or in `out` gives `RM_SECTIONS_NULL_POINTER`, also when `count` is 0.

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `rm_sections_section` with the `double` fields `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are NaN where the library has no closed form; test them with `isnan`.

- **Errors:** There is no part, or the weighted area is not greater than 0 (`RM_SECTIONS_ZERO_AREA`); or a result is out of range, or the centroid is outside the box of the parts (`RM_SECTIONS_OUT_OF_RANGE`). A part with a `dx`, `dy` or `angle` that is NaN or infinite, or a `weight` that is NaN, infinite or 0, gives `RM_SECTIONS_INVALID_INPUT`. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_part parts[2] = {
      {RM_SECTIONS_SHAPE_RECTANGLE, {100.0, 10.0}, 0.0, 0.0, 0.0, 1.0},
      {RM_SECTIONS_SHAPE_CIRCLE, {4.0}, 50.0, 5.0, 0.0, -1.0},
  };
  rm_sections_section s;
  int32_t status = rm_sections_composite(parts, 2, &s, NULL);
  printf("status=%d area=%.10g ixx=%.10g zx_top=%.10g\n", (int)status, s.area, s.ixx, s.zx_top);
  ```

  ```text
  status=0 area=987.4336294 ixx=8269.861787 zx_top=1645.595425
  ```

- **Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

### `torsion_circle` (`rm_sections_torsion_circle`)

- **In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:**

  ```c
  int32_t rm_sections_torsion_circle(double diameter, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_torsion_circle_f32(float diameter, float *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | double | length | the width of the bar | a length. It must be a finite number greater than 0 |
  | `out` | double * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `double`: the torsion constant, in length^4.

- **Errors:** `diameter` is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`), or the result is out of range (`RM_SECTIONS_OUT_OF_RANGE`). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  double j;
  int32_t status = rm_sections_torsion_circle(100.0, &j, NULL);
  printf("status=%d j=%.10g\n", (int)status, j);
  ```

  ```text
  status=0 j=9817477.042
  ```

- **Method:** It uses the exact formula for a circle.

### `torsion_hollow_circle` (`rm_sections_torsion_hollow_circle`)

- **In plain words:** Tells you how well a round pipe resists twisting.

- **Call:**

  ```c
  int32_t rm_sections_torsion_hollow_circle(double diameter, double thickness, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_torsion_hollow_circle_f32(float diameter, float thickness, float *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | double | length | the outer width | a length. It must be a finite number greater than 0 |
  | `thickness` | double | length | the wall | less than half of `diameter`; a length. It must be a finite number greater than 0 |
  | `out` | double * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `double`: the torsion constant, in length^4.

- **Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`RM_SECTIONS_INVALID_INPUT`), or the result is out of range (`RM_SECTIONS_OUT_OF_RANGE`). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  double j;
  int32_t status = rm_sections_torsion_hollow_circle(100.0, 5.0, &j, NULL);
  printf("status=%d j=%.10g\n", (int)status, j);
  ```

  ```text
  status=0 j=3376230.355
  ```

- **Method:** It uses the exact formula for a ring.

### `torsion_ellipse` (`rm_sections_torsion_ellipse`)

- **In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:**

  ```c
  int32_t rm_sections_torsion_ellipse(double width, double height, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_torsion_ellipse_f32(float width, float height, float *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | double | length | the full size along x | a length. It must be a finite number greater than 0 |
  | `height` | double | length | the full size along y | a length. It must be a finite number greater than 0 |
  | `out` | double * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `double`: the torsion constant, in length^4.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`), or the result is out of range (`RM_SECTIONS_OUT_OF_RANGE`). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  double j;
  int32_t status = rm_sections_torsion_ellipse(100.0, 60.0, &j, NULL);
  printf("status=%d j=%.10g\n", (int)status, j);
  ```

  ```text
  status=0 j=3118492.708
  ```

- **Method:** It uses the exact formula for an ellipse.

### `torsion_equilateral_triangle` (`rm_sections_torsion_equilateral_triangle`)

- **In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:**

  ```c
  int32_t rm_sections_torsion_equilateral_triangle(double side, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_torsion_equilateral_triangle_f32(float side, float *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `side` | double | length | the length of one side | a length. It must be a finite number greater than 0 |
  | `out` | double * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `double`: the torsion constant, in length^4.

- **Errors:** `side` is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`), or the result is out of range (`RM_SECTIONS_OUT_OF_RANGE`). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  double j;
  int32_t status = rm_sections_torsion_equilateral_triangle(60.0, &j, NULL);
  printf("status=%d j=%.10g\n", (int)status, j);
  ```

  ```text
  status=0 j=280592.2308
  ```

- **Method:** It uses the exact formula for an equilateral triangle.

### `torsion_rectangle` (`rm_sections_torsion_rectangle`)

- **In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:**

  ```c
  int32_t rm_sections_torsion_rectangle(double width, double height, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_torsion_rectangle_f32(float width, float height, float *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | double | length | one side | a length. It must be a finite number greater than 0 |
  | `height` | double | length | the other side | a length. It must be a finite number greater than 0 |
  | `out` | double * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `double`: the torsion constant, in length^4.

- **Errors:** An input is not a finite number greater than 0 (`RM_SECTIONS_INVALID_INPUT`), or the result is out of range (`RM_SECTIONS_OUT_OF_RANGE`). A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  double j;
  int32_t status = rm_sections_torsion_rectangle(100.0, 20.0, &j, NULL);
  printf("status=%d j=%.10g\n", (int)status, j);
  ```

  ```text
  status=0 j=233053.4034
  ```

- **Method:** It sums an exact series.

### `torsion_thin_wall_closed` (`rm_sections_torsion_thin_wall_closed`)

- **In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:**

  ```c
  int32_t rm_sections_torsion_thin_wall_closed(double enclosed_area, const double *segments, size_t count, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_torsion_thin_wall_closed_f32(float enclosed_area, const float *segments, size_t count, float *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enclosed_area` | double | length^2 | the area inside the wall midline, in unit^2 | finite and greater than 0 |
  | `segments` | const double * | length | Pairs `length, thickness`: `2 * count` values. The caller owns the array. | Not NULL. The list must not be empty. Each number is finite and greater than 0 |
  | `count` | size_t | none | The number of points, pairs or parts in the array. | At least 3 for points; at least 1 for parts and segments |
  | `out` | double * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

  A NULL pointer in an input or in `out` gives `RM_SECTIONS_NULL_POINTER`, also when `count` is 0.

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `double`: the torsion constant, in length^4.

- **Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`RM_SECTIONS_INVALID_INPUT`), or the result is not finite or is 0 (`RM_SECTIONS_OUT_OF_RANGE`). The library does not check that the wall is thin or closed. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  const double segments[] = {400.0, 5.0};
  double j;
  int32_t status = rm_sections_torsion_thin_wall_closed(10000.0, segments, 1, &j, NULL);
  printf("status=%d j=%.10g\n", (int)status, j);
  ```

  ```text
  status=0 j=5000000
  ```

- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `torsion_thin_wall_open_approx` (`rm_sections_torsion_thin_wall_open_approx`)

- **In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:**

  ```c
  int32_t rm_sections_torsion_thin_wall_open_approx(const double *segments, size_t count, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_torsion_thin_wall_open_approx_f32(const float *segments, size_t count, float *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | const double * | length | Pairs `length, thickness`: `2 * count` values. The caller owns the array. | Not NULL. The list must not be empty. Each number is finite and greater than 0 |
  | `count` | size_t | none | The number of points, pairs or parts in the array. | At least 3 for points; at least 1 for parts and segments |
  | `out` | double * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

  A NULL pointer in an input or in `out` gives `RM_SECTIONS_NULL_POINTER`, also when `count` is 0.

- **Result:** The `int32_t` status: 0 for success, otherwise an error code. On success `*out` is a `double`: the torsion constant, in length^4.

- **Errors:** `segments` is empty or holds a bad number (`RM_SECTIONS_INVALID_INPUT`), or the result is not finite or is 0 (`RM_SECTIONS_OUT_OF_RANGE`). The library does not check that the strips are thin. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  const double segments[] = {100.0, 5.0, 50.0, 5.0};
  double j;
  int32_t status = rm_sections_torsion_thin_wall_open_approx(segments, 2, &j, NULL);
  printf("status=%d j=%.10g\n", (int)status, j);
  ```

  ```text
  status=0 j=6250
  ```

- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

### `shift` (`rm_sections_shift`)

- **In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:**

  ```c
  int32_t rm_sections_shift(double ixx, double iyy, double ixy, double area, double dx, double dy, rm_sections_moments *out, rm_sections_error_detail *detail);
  int32_t rm_sections_shift_f32(float ixx, float iyy, float ixy, float area, float dx, float dy, rm_sections_moments_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ixx` | double | length^4 | The second moment about the x axis. | Finite; not checked |
  | `iyy` | double | length^4 | The second moment about the y axis. | Finite; not checked |
  | `ixy` | double | length^4 | The second moment about the axes (product of inertia). | Finite; not checked |
  | `area` | double | length^2 | the area of the shape, in unit^2 | none stated |
  | `dx` | double | length | the distance between the new axes and the centroid, in your length unit | none stated |
  | `dy` | double | length | the distance between the new axes and the centroid, in your length unit | none stated |
  | `out` | rm_sections_moments * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status. On success `*out` is a `rm_sections_moments` with `ixx`, `iyy` and `ixy`, in length^4.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_moments r;
  int32_t status = rm_sections_shift(1000.0, 2000.0, 300.0, 100.0, 3.0, 4.0, &r, NULL);
  printf("status=%d ixx=%.10g iyy=%.10g ixy=%.10g\n", (int)status, r.ixx, r.iyy, r.ixy);
  ```

  ```text
  status=0 ixx=2600 iyy=2900 ixy=1500
  ```

- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `rotate` (`rm_sections_rotate`)

- **In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:**

  ```c
  int32_t rm_sections_rotate(double ixx, double iyy, double ixy, double angle, rm_sections_moments *out, rm_sections_error_detail *detail);
  int32_t rm_sections_rotate_f32(float ixx, float iyy, float ixy, float angle, rm_sections_moments_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ixx` | double | length^4 | The second moment about the x axis. | Finite; not checked |
  | `iyy` | double | length^4 | The second moment about the y axis. | Finite; not checked |
  | `ixy` | double | length^4 | The second moment about the axes (product of inertia). | Finite; not checked |
  | `angle` | double | radians | the turn of the axes, in radians, counterclockwise | none stated |
  | `out` | rm_sections_moments * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status. On success `*out` is a `rm_sections_moments` with `ixx`, `iyy` and `ixy`, in length^4.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  rm_sections_moments r;
  int32_t status = rm_sections_rotate(1000.0, 2000.0, 300.0, 0.5, &r, NULL);
  printf("status=%d ixx=%.10g iyy=%.10g ixy=%.10g\n", (int)status, r.ixx, r.iyy, r.ixy);
  ```

  ```text
  status=0 ixx=977.4075516 iyy=2022.592448 ixy=-258.6448006
  ```

- **Method:** It applies the tensor rotation formulas.

### `principal` (`rm_sections_principal`)

- **In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:**

  ```c
  int32_t rm_sections_principal(double ixx, double iyy, double ixy, struct rm_sections_principal *out, rm_sections_error_detail *detail);
  int32_t rm_sections_principal_f32(float ixx, float iyy, float ixy, struct rm_sections_principal_f32 *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values and the `_f32` struct. It is the same in all other ways.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ixx` | double | length^4 | The second moment about the x axis. | Finite; not checked |
  | `iyy` | double | length^4 | The second moment about the y axis. | Finite; not checked |
  | `ixy` | double | length^4 | The second moment about the axes (product of inertia). | Finite; not checked |
  | `out` | struct rm_sections_principal * | see Result | The result. Not NULL. You own the memory. Written only when the status is 0. | Must not overlap an input array |
  | `detail` | rm_sections_error_detail * | none | The error record. The caller owns it. The library writes all of it once. | May be NULL |

- **Result:** The `int32_t` status. On success `*out` is a `struct rm_sections_principal` with `i1` and `i2` (principal second moments, length^4) and `theta` (the angle of the axis of `i1`, radians). Write the word `struct`, because a function has the same name.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A fault inside the library gives `RM_SECTIONS_PANIC`. The function returns `kind + 256 * (position + 1)`, so decode it with `rm_sections_error_kind`. Correct the input that `detail->field` names. `*out` does not change.

- **Example:**

  ```c
  struct rm_sections_principal r;
  int32_t status = rm_sections_principal(1000.0, 2000.0, 300.0, &r, NULL);
  printf("status=%d i1=%.10g i2=%.10g theta=%.10g\n", (int)status, r.i1, r.i2, r.theta);
  ```

  ```text
  status=0 i1=2083.095189 i2=916.9048105 theta=-1.300586577
  ```

- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

### `fem_torsion_constant` (`rm_sections_fem_torsion_constant`)

- **In plain words:** Finds the torsion constant J of any section that you describe with a mesh of triangles.

- **Call:**

  ```c
  int32_t rm_sections_fem_torsion_constant(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_fem_torsion_constant_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float *out, rm_sections_error_detail *detail);
  ```

  The `_f32` form takes `float` values. It is the same in all other ways.

- **Inputs:** `nodes` holds `node_count` pairs x, y. `triangles` holds `triangle_count` triples of node indices, in either orientation. The other finite-element functions take the same mesh.

- **Result:** The `int32_t` status. On success `*out` is J, length^4. A finer mesh gives a more accurate value.

- **Errors:** A NULL pointer gives `RM_SECTIONS_NULL_POINTER`. A bad mesh gives the status of the Rust error. `*out` does not change.

- **Example:**

  ```c
  const double nodes[] = {0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.5, 0.5};
  const size_t tris[] = {0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4};
  double j = 0.0;
  int32_t status = rm_sections_fem_torsion_constant(nodes, 5, tris, 4, &j, NULL);
  printf("status=%d j=%.6g\n", (int)status, j);
  ```

  ```text
  status=0 j=0.166667
  ```

- **Method:** Linear triangle finite elements for the warping function. See `docs/expansion/x40-fem-torsion-constant-warping.md`.

### `fem_warping_constant` (`rm_sections_fem_warping_constant`)

- **In plain words:** Finds the warping constant Cw of a meshed section.

- **Call:**

  ```c
  int32_t rm_sections_fem_warping_constant(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_fem_warping_constant_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float *out, rm_sections_error_detail *detail);
  ```

- **Inputs:** The mesh, as for `rm_sections_fem_torsion_constant`.

- **Result:** The `int32_t` status. On success `*out` is Cw, length^6.

- **Errors:** As for `rm_sections_fem_torsion_constant`.

- **Example:**

  ```c
  const double nodes[] = {0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.5, 0.5};
  const size_t tris[] = {0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4};
  double cw = 0.0;
  int32_t status = rm_sections_fem_warping_constant(nodes, 5, tris, 4, &cw, NULL);
  printf("status=%d cw=%.6g\n", (int)status, cw);
  ```

  ```text
  status=0 cw=0
  ```

  This mesh is too coarse to show warping, so Cw is 0. Use a finer mesh for a real section.

- **Method:** It integrates the square of the warping function about the shear centre.

### `fem_shear_centre` (`rm_sections_fem_shear_centre`)

- **In plain words:** Finds the shear centre (Trefftz) of a meshed section.

- **Call:**

  ```c
  int32_t rm_sections_fem_shear_centre(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double *out, rm_sections_error_detail *detail);
  int32_t rm_sections_fem_shear_centre_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float *out, rm_sections_error_detail *detail);
  ```

- **Inputs:** The mesh, as for `rm_sections_fem_torsion_constant`.

- **Result:** The `int32_t` status. On success `out` holds 2 values: x, then y.

- **Errors:** As for `rm_sections_fem_torsion_constant`.

- **Example:**

  ```c
  const double nodes[] = {0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.5, 0.5};
  const size_t tris[] = {0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4};
  double c[2] = {0.0, 0.0};
  int32_t status = rm_sections_fem_shear_centre(nodes, 5, tris, 4, c, NULL);
  printf("status=%d x=%.6g y=%.6g\n", (int)status, c[0], c[1]);
  ```

  ```text
  status=0 x=0.5 y=0.5
  ```

- **Method:** Trefftz's definition, from the warping function.

### `fem_shear_areas_pilkey` (`rm_sections_fem_shear_areas_pilkey`)

- **In plain words:** Finds the shear areas and shear coefficients of a meshed section by the energy method.

- **Call:**

  ```c
  int32_t rm_sections_fem_shear_areas_pilkey(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double poisson_ratio, rm_sections_shear_areas *out, rm_sections_error_detail *detail);
  int32_t rm_sections_fem_shear_areas_pilkey_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float poisson_ratio, rm_sections_shear_areas_f32 *out, rm_sections_error_detail *detail);
  ```

- **Inputs:** The mesh, as for `rm_sections_fem_torsion_constant`, and Poisson's ratio, above -1 and at most 0.5.

- **Result:** The `int32_t` status. On success `*out` has `asy`, `asz` (areas) and `ky`, `kz` (each shear area divided by the area).

- **Errors:** As for `rm_sections_fem_torsion_constant`. A bad Poisson's ratio gives `RM_SECTIONS_INVALID_INPUT`.

- **Example:**

  ```c
  const double nodes[] = {0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.5, 0.5};
  const size_t tris[] = {0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4};
  rm_sections_shear_areas s;
  int32_t status = rm_sections_fem_shear_areas_pilkey(nodes, 5, tris, 4, 0.3, &s, NULL);
  printf("status=%d asy=%.6g asz=%.6g ky=%.6g kz=%.6g\n", (int)status, s.asy, s.asz, s.ky, s.kz);
  ```

  ```text
  status=0 asy=0.989461 asz=0.989461 ky=0.989461 kz=0.989461
  ```

- **Method:** The energy method (Pilkey), as the expansion note defines it.

### `fem_shear_areas_cowper` (`rm_sections_fem_shear_areas_cowper`)

- **In plain words:** Finds the shear areas and shear coefficients of a meshed section by Cowper's definition.

- **Call:**

  ```c
  int32_t rm_sections_fem_shear_areas_cowper(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double poisson_ratio, rm_sections_shear_areas *out, rm_sections_error_detail *detail);
  int32_t rm_sections_fem_shear_areas_cowper_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float poisson_ratio, rm_sections_shear_areas_f32 *out, rm_sections_error_detail *detail);
  ```

- **Inputs:** As for `rm_sections_fem_shear_areas_pilkey`.

- **Result:** As for `rm_sections_fem_shear_areas_pilkey`.

- **Errors:** As for `rm_sections_fem_shear_areas_pilkey`.

- **Example:**

  ```c
  const double nodes[] = {0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.5, 0.5};
  const size_t tris[] = {0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4};
  rm_sections_shear_areas s;
  int32_t status = rm_sections_fem_shear_areas_cowper(nodes, 5, tris, 4, 0.3, &s, NULL);
  printf("status=%d asy=%.6g asz=%.6g ky=%.6g kz=%.6g\n", (int)status, s.asy, s.asz, s.ky, s.kz);
  ```

  ```text
  status=0 asy=1 asz=1 ky=1 kz=1
  ```

- **Method:** Cowper (1966), as the expansion note defines it.

### `error_kind` (`rm_sections_error_kind`)

- **In plain words:** Gives the kind (1 to 7) that is in an error code.

- **Call:**

  ```c
  int32_t rm_sections_error_kind(int32_t code);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | `int32_t` | none | An error code that a calculation returned. | Any value |

- **Result:** the kind, that is `code & 255`. It is 0 for a code of 0.

- **Errors:** It never fails. It takes no `detail` and never gives an error code.

- **Example:**

  ```c
  printf("%d\n", rm_sections_error_kind(257));
  ```

  ```text
  1
  ```

- **Method:** It masks the low 8 bits of the code.

### `error_kind_name` (`rm_sections_error_kind_name`)

- **In plain words:** Gives the name of the kind that is in an error code.

- **Call:**

  ```c
  const char *rm_sections_error_kind_name(int32_t code);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | `int32_t` | none | An error code that a calculation returned. | Any value |

- **Result:** a static, zero-terminated string such as `invalid_input`. The library owns it. Do not free it.

- **Errors:** It never fails. A number with no name gives `unknown`. It takes no `detail` and never gives an error code.

- **Example:**

  ```c
  printf("%s\n", rm_sections_error_kind_name(257));
  ```

  ```text
  invalid_input
  ```

- **Method:** It reads the kind from the code, then looks up its name.

### `status_name` (`rm_sections_status_name`)

- **In plain words:** Gives the name of a status kind.

- **Call:**

  ```c
  const char *rm_sections_status_name(int32_t status);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `status` | `int32_t` | none | A kind from 0 to 7. It is not an encoded code. | Any value |

- **Result:** a static, zero-terminated string such as `out_of_range`. The library owns it. Do not free it.

- **Errors:** It never fails. A number with no name gives `unknown`. It takes no `detail` and never gives an error code.

- **Example:**

  ```c
  printf("%s\n", rm_sections_status_name(RM_SECTIONS_OUT_OF_RANGE));
  ```

  ```text
  out_of_range
  ```

- **Method:** It looks the number up in a fixed table.

### `version` (`rm_sections_version`)

- **In plain words:** Gives the version of the library as text.

- **Call:**

  ```c
  const char *rm_sections_version(void);
  ```

- **Inputs:**

  None.

- **Result:** a static, zero-terminated string. The library owns it. Do not free it.

- **Errors:** It never fails. It takes no `detail` and never gives an error code.

- **Example:**

  ```c
  printf("%s\n", rm_sections_version());
  ```

  ```text
  0.1.2
  ```

- **Method:** It returns the version of the crate at build time.

## Errors

Every calculation returns 0 on success. On failure it returns `kind + 256 * (position + 1)`. The kinds are:

| Kind | Constant | Name | Cause |
|---|---|---|---|
| 1 | `RM_SECTIONS_INVALID_INPUT` | `invalid_input` | An input is NaN, infinite, not positive or out of its limits. |
| 2 | `RM_SECTIONS_TOO_FEW_VERTICES` | `too_few_vertices` | A polygon has fewer than 3 points. |
| 3 | `RM_SECTIONS_ZERO_AREA` | `zero_area` | The area is 0, or a composite has no area. |
| 4 | `RM_SECTIONS_OUT_OF_RANGE` | `out_of_range` | A result is not finite, or too small for the number type. |
| 5 | `RM_SECTIONS_NULL_POINTER` | `null_pointer` | An input or output pointer is NULL (not `detail`). |
| 6 | `RM_SECTIONS_PANIC` | `panic` | A panic in the Rust code. The C boundary catches it. |
| 7 | `RM_SECTIONS_UNKNOWN_ERROR` | `unknown_error` | An error that has no name. |

For another number the name is `unknown`. The kind 0 is `RM_SECTIONS_OK`.

- Read the kind with `rm_sections_error_kind(code)` (that is `code & 255`) and its name with `rm_sections_error_kind_name(code)`.
- The position of the wrong argument is `(code >> 8) - 1`. It counts all C arguments, including `out`. A negative number means that the error has no position. The kinds `out_of_range`, `too_few_vertices`, `zero_area`, panic and unknown have no position.
- There is no stored error state. You can keep a code and decode it later, on any thread.
- A null pointer gives kind 5, also when `count` is 0. The library checks `out` before the input arrays.
- Calls can run at the same time with separate outputs.

### The error detail

The last argument of each calculation is `rm_sections_error_detail *detail`. You own it. It may be NULL: then the return code and `*out` are the same. A non-NULL `detail` must be aligned, valid for one write and must not overlap another argument. Use one struct for each call in progress. The library never reads it. It writes all of it once: all zero on success, the fault on failure. The layout is the same on 32-bit and 64-bit targets (208 bytes).

| Field | C type | Byte offset | Meaning |
|---|---|---|---|
| `code` | `int32_t` | 0 | The same code that the function returned. |
| `set` | `uint32_t` | 4 | Bits that say which number fields are valid. |
| `expected` | `uint64_t` | 8 | The expected count. Valid when the `EXPECTED` bit is set. |
| `found` | `uint64_t` | 16 | The count that was found. Valid with `FOUND`. A vertex count of 0 still sets it. |
| `index` | `uint64_t` | 24 | The index of the item that is wrong. Valid with `INDEX`. |
| `expected_value` | `double` | 32 | The expected value. Valid with `EXPECTED_VALUE`. |
| `found_value` | `double` | 40 | The value that was found. Valid with `FOUND_VALUE`. |
| `field` | `char[32]` | 48 | The name of the wrong input, for example `width`, `vertices`, `dx` or a result name such as `ixx`. |
| `reason` | `char[128]` | 80 | The text that says what is wrong. |

The `RM_SECTIONS_DETAIL_` bits are `EXPECTED` = 1, `FOUND` = 2, `INDEX` = 4, `EXPECTED_VALUE` = 8 and `FOUND_VALUE` = 16. Test a bit before you read the field. A number field is 0 when its bit is not set. The two texts are UTF-8, cut at a character boundary to at most 31 (`field`) or 127 (`reason`) bytes, and always end with a zero byte. An empty text means none. The library copies the reason from the core error and does not invent a text.

The four query functions do not take `detail`. A panic in a calculation is caught at the C boundary and gives kind 6. The three functions `shift`, `rotate` and `principal` do not check their input values.

## Number types

The forms in [the shared index](number-forms.tsv) drive the generated C declarations.
The [C coverage table](c-number-forms.tsv) accounts for every row, including functions
without a plain C binding. No shape constructor gains a ratio form from an absent index row.

`_ratio` accepts `rm_ratio { int64_t num; int64_t den; }`. A denominator of zero is an
invalid input. The current C ratio forms are marked `rounded` in the index: each fraction
is converted once to `double`, and the result is a `double` (or a moments record of doubles).
An integer that cannot be represented exactly as `double`, including 2^53 + 1, is an error.
There are no C bindings for an index row with an exact ratio result at present.

`_i64` takes `int64_t` directly and returns the same type as `_ratio`. It is necessary
because C silently converts an `int64_t` to `double`, including integers above 2^53.
Every `int32_t` fits in `_i64` without loss. Invalid conversion leaves the output unchanged;
null checks happen before conversion, and the optional error detail follows the usual rules.

For example, these calls all return status 0 and give about `1.5707963267948966`:

```c
float single;
double ratio, integer;
rm_sections_torsion_circle_f32(2.0f, &single, NULL); /* about 1.5707964 */
rm_sections_torsion_circle_ratio((rm_ratio){2, 1}, &ratio, NULL);
rm_sections_torsion_circle_i64(INT64_C(2), &integer, NULL);
```

Array and structure inputs keep their existing float forms. In particular, `polygon`,
`polygon_plastic`, `composite`, the FEM calls and the thin-wall torsion calls have no
ratio or integer form: converting their caller arrays needs additional buffers, and the
library allocates nothing. `principal` has no ratio or integer form in the shared index.
Other Rust APIs without a plain C binding are named with their reason in the C coverage table.


- Use `double` for the f64 functions and `float` for the `_f32` functions. The f32 functions use the structs with the ending `_f32`.
- Use one length unit. Areas are in unit^2, moduli in unit^3, second moments and torsion constants in unit^4. Angles are in radians.
- Output pointers: you own the memory. Arrays (`xy`, `segments`, `parts`) are yours too: the library reads them during the call and keeps nothing. Pointers must be aligned and valid. Only `detail` may be NULL.
- `xy` holds `count` pairs `x, y` (`2 * count` values). `segments` holds `count` pairs `length, thickness`. `parts` holds `count` structs.
- `rm_sections_section` has 24 `double` fields in this order: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `polar` is `ixx + iyy`; it is not the torsion constant. `i2 <= i1`. `zpx` and `zpy` are NaN where the library has no closed form.
- `rm_sections_plastic` holds `zpx, zpy, x_pna, y_pna`. `rm_sections_moments` holds `ixx, iyy, ixy`. `struct rm_sections_principal` holds `i1, i2, theta`.
- `rm_sections_part` is `uint32_t shape; double params[6]; double dx, dy, angle, weight;`. The part is turned by `angle` about its own origin, then moved by `(dx, dy)`. `params` holds the arguments of the shape function in their order. The other slots are not used. For `REGULAR_POLYGON`, `params[0]` is the number of sides and must be a whole number.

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
| 9 | `CIRCULAR_SECTOR` |  |  |

## Accuracy

The results were compared with reference values that were calculated with 60 digits. The comparison has 669 rows for `f64` and 669 rows for `f32`, in 29 sets. The largest error is 0.1788 of the allowed error for `f64` and 0.2115 for `f32`. An error of 1 would be at the limit.

Each C result has the same bits as the Rust result. The library gives geometry only, not a design. You are responsible for the use of a result.

## Numbers with an uncertainty

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

This section is optional. The calls above do not change. Include a second header to use a number with an uncertainty:

```text
#include "ricemath_sections_uncertain.h"
```

The header includes the plain header. It is in the release archive, in `include/`. These functions have an uncertain form: `torsion_circle`, `torsion_hollow_circle`, `torsion_ellipse`, `torsion_equilateral_triangle`, `torsion_rectangle`, `shift` and `rotate`. Each has a name with the ending `_u` (for `f32`, `_f32_u`).

Each real input is one `rm_measured` (value, std_dev), in the order of the plain call. The output is one `rm_measured_out` (`shift` and `rotate`: `rm_sections_moments_u`, with one for each field). The error detail is last, as in the plain call.

| Plain call | Call with an uncertainty |
|---|---|
| `rm_sections_torsion_rectangle(6.0, 4.0, &j, &detail)` | `rm_sections_torsion_rectangle_u(w, h, &ju, &detail)` with `rm_measured w = {6.0, 0.1}, h = {4.0, 0.1};` |

The value `ju.value` has the same bits as `j`. `ju.std_dev` has the unit of the value. A `std_dev` of 0 is an exact input. The `std_dev` of the output is `sqrt(sum g[i] g[j] u[i] u[j] r[i][j])`: g is the partial derivative, u the standard deviation, r the correlation matrix (identity for independent inputs).

### How to read note

Always read `note` of each output. A call with a warning returns status 0.

| note | Meaning |
|---|---|
| 0 | Nothing to report. |
| 1 + 256 * p | near_limit: the result is valid. Input p (counted from 1) is within 2 standard deviations of its limit, or a formula seam is that near (a corner). |
| 2 | unavailable: value and std_dev are NaN. Only this output; the others are normal. |

`rm_sections_note_text(note)` gives a static text. A std_dev that is negative, infinite or NaN gives status 8 (`RM_SECTIONS_BAD_STD_DEV`) and names the input. A bad correlation matrix gives 9, and a result with no available output gives 10. A nominal value that the plain call refuses gives the status of the plain call. An error writes nothing to the outputs.

### Linked inputs: the `_propagate` form

For inputs that are correlated, and for other languages, use the name with the ending `_propagate` (`_f32_propagate`): `value`, `std_dev` (one element for each input), `corr` (n x n, row-major, `NULL` for independent inputs), then `out_value`, `out_std_dev`, `out_note` (one element for each output), `out_grad` (outputs x inputs, row-major, may be `NULL`) and the error detail. `out_grad` holds the full partial derivative of every input, also of an exact input.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

The C library has no release of its own yet. It is in this repository and in no package registry. It gives the shapes, polygon and composite sections, torsion constants and the transform functions of the Rust library, and no change to its functions is listed in the changelog.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

### `channel_filleted` (`rm_sections_channel_filleted`)

- **In plain words:** Makes a channel with two rounded inside corners.

- **Call:**

  ```c
  int32_t rm_sections_channel_filleted(double depth, double flange_width, double flange_thickness, double web_thickness, double root_radius, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_channel_filleted_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float root_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

- **Inputs:** `depth, flange_width, flange_thickness, web_thickness, root_radius` in that order. Lengths use one caller unit. Slope is dimensionless. Radius or slope may be zero. Flange thickness is measured at the free edge for a tapered flange. `out` must point to a writable section. `detail` may be NULL.

- **Result:** Status 0 writes all 24 section fields. Area is in length squared, centroid and fibre distances in length, moments in length to the fourth power, moduli in length cubed and angles in radians. Positive radius or slope has NaN plastic moduli. Zero uses the sharp section.

- **Errors:** Nonfinite inputs, nonpositive dimensions, a negative radius or slope, roots that reach an adjacent edge, or a root flange thickness at least half the depth. An out-of-range result also fails. A failure leaves `out` unchanged and writes caller-owned error detail.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_channel_filleted(10.0, 6.0, 1.0, 0.5, 0.25, &s, NULL);
  printf("status=%d area=%.10g\n", (int)status, s.area);
  ```

  ```text
  status=0 area=16.02682523
  ```

- **Method:** Exact area and moment integration of the root pieces or straight outline.

### `tee_filleted` (`rm_sections_tee_filleted`)

- **In plain words:** Makes a tee with two rounded corners below the flange.

- **Call:**

  ```c
  int32_t rm_sections_tee_filleted(double depth, double flange_width, double flange_thickness, double web_thickness, double root_radius, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_tee_filleted_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float root_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

- **Inputs:** `depth, flange_width, flange_thickness, web_thickness, root_radius` in that order. Lengths use one caller unit. Slope is dimensionless. Radius or slope may be zero. Flange thickness is measured at the free edge for a tapered flange. `out` must point to a writable section. `detail` may be NULL.

- **Result:** Status 0 writes all 24 section fields. Area is in length squared, centroid and fibre distances in length, moments in length to the fourth power, moduli in length cubed and angles in radians. Positive radius or slope has NaN plastic moduli. Zero uses the sharp section.

- **Errors:** Nonfinite inputs, nonpositive dimensions, a negative radius or slope, roots that reach an adjacent edge, or a root flange thickness at least half the depth. An out-of-range result also fails. A failure leaves `out` unchanged and writes caller-owned error detail.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_tee_filleted(10.0, 6.0, 1.0, 0.5, 0.25, &s, NULL);
  printf("status=%d area=%.10g\n", (int)status, s.area);
  ```

  ```text
  status=0 area=10.52682523
  ```

- **Method:** Exact area and moment integration of the root pieces or straight outline.

### `angle_filleted` (`rm_sections_angle_filleted`)

- **In plain words:** Makes an angle with one rounded inside corner.

- **Call:**

  ```c
  int32_t rm_sections_angle_filleted(double leg_x, double leg_y, double thickness, double root_radius, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_angle_filleted_f32(float leg_x, float leg_y, float thickness, float root_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

- **Inputs:** `leg_x, leg_y, thickness, root_radius` in that order. Lengths use one caller unit. Slope is dimensionless. Radius or slope may be zero. Flange thickness is measured at the free edge for a tapered flange. `out` must point to a writable section. `detail` may be NULL.

- **Result:** Status 0 writes all 24 section fields. Area is in length squared, centroid and fibre distances in length, moments in length to the fourth power, moduli in length cubed and angles in radians. Positive radius or slope has NaN plastic moduli. Zero uses the sharp section.

- **Errors:** Nonfinite inputs, nonpositive dimensions, a negative radius or slope, roots that reach an adjacent edge, or a root flange thickness at least half the depth. An out-of-range result also fails. A failure leaves `out` unchanged and writes caller-owned error detail.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_angle_filleted(6.0, 10.0, 1.0, 0.25, &s, NULL);
  printf("status=%d area=%.10g\n", (int)status, s.area);
  ```

  ```text
  status=0 area=15.01341261
  ```

- **Method:** Exact area and moment integration of the root pieces or straight outline.

### `i_shape_symmetric_tapered` (`rm_sections_i_shape_symmetric_tapered`)

- **In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

- **Call:**

  ```c
  int32_t rm_sections_i_shape_symmetric_tapered(double depth, double flange_width, double flange_thickness, double web_thickness, double slope, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_i_shape_symmetric_tapered_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float slope, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

- **Inputs:** `depth, flange_width, flange_thickness, web_thickness, slope` in that order. Lengths use one caller unit. Slope is dimensionless. Radius or slope may be zero. Flange thickness is measured at the free edge for a tapered flange. `out` must point to a writable section. `detail` may be NULL.

- **Result:** Status 0 writes all 24 section fields. Area is in length squared, centroid and fibre distances in length, moments in length to the fourth power, moduli in length cubed and angles in radians. Positive radius or slope has NaN plastic moduli. Zero uses the sharp section.

- **Errors:** Nonfinite inputs, nonpositive dimensions, a negative radius or slope, roots that reach an adjacent edge, or a root flange thickness at least half the depth. An out-of-range result also fails. A failure leaves `out` unchanged and writes caller-owned error detail.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_i_shape_symmetric_tapered(10.0, 6.0, 1.0, 0.5, 0.1, &s, NULL);
  printf("status=%d area=%.10g\n", (int)status, s.area);
  ```

  ```text
  status=0 area=17.5125
  ```

- **Method:** Exact area and moment integration of the root pieces or straight outline.

### `channel_tapered` (`rm_sections_channel_tapered`)

- **In plain words:** Makes a channel with flanges that thicken toward the web.

- **Call:**

  ```c
  int32_t rm_sections_channel_tapered(double depth, double flange_width, double flange_thickness, double web_thickness, double slope, rm_sections_section *out, rm_sections_error_detail *detail);
  int32_t rm_sections_channel_tapered_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float slope, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
  ```

- **Inputs:** `depth, flange_width, flange_thickness, web_thickness, slope` in that order. Lengths use one caller unit. Slope is dimensionless. Radius or slope may be zero. Flange thickness is measured at the free edge for a tapered flange. `out` must point to a writable section. `detail` may be NULL.

- **Result:** Status 0 writes all 24 section fields. Area is in length squared, centroid and fibre distances in length, moments in length to the fourth power, moduli in length cubed and angles in radians. Positive radius or slope has NaN plastic moduli. Zero uses the sharp section.

- **Errors:** Nonfinite inputs, nonpositive dimensions, a negative radius or slope, roots that reach an adjacent edge, or a root flange thickness at least half the depth. An out-of-range result also fails. A failure leaves `out` unchanged and writes caller-owned error detail.

- **Example:**

  ```c
  rm_sections_section s;
  int32_t status = rm_sections_channel_tapered(10.0, 6.0, 1.0, 0.5, 0.1, &s, NULL);
  printf("status=%d area=%.10g\n", (int)status, s.area);
  ```

  ```text
  status=0 area=19.025
  ```

- **Method:** Exact area and moment integration of the root pieces or straight outline.

## Technical notes

- The C library is a thin layer over the Rust crate. It has no formula of its own. A `no_std` C library for microcontrollers is not made yet.
- Not in the binding: the three Rust functions `ZShape::warping_constant`, `Channel::warping_constant` and `IShape::warping_constant` (the warping constant `Cw`). Call them from Rust.
- Python exceptions that come from this library keep their class, `status` (the kind), `status_name`, the core field `name`, `reason` and `count`.
- Argument positions (counted from 0, including `out`):

| Function group | Positions |
|---|---|
| Shapes and scalar torsion | The arguments in the declaration, then `out` |
| `polygon`, `polygon_plastic` | `xy`, `count`, `out`; the core name `vertices` stands for `xy` |
| `composite` | `parts`, `count`, `out`; every part field stands for `parts` |
| `torsion_thin_wall_closed` | `enclosed_area`, `segments`, `count`, `out` |
| `torsion_thin_wall_open_approx` | `segments`, `count`, `out` |
| `shift` | `ixx`, `iyy`, `ixy`, `area`, `dx`, `dy`, `out` |
| `rotate` | `ixx`, `iyy`, `ixy`, `angle`, `out` |
| `principal` | `ixx`, `iyy`, `ixy`, `out` |

The `_f32` functions have the same positions. The code leaves out the bad part field, the vertex count, the result name of `out_of_range` and the reason text; they are in `detail`.
Not in this language: Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::new, Composite::add, Composite::section, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
