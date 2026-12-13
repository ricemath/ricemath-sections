# ricemath-sections, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

- **Cross section:** the flat face that you see when you cut an object straight across.
- **Centroid:** the balance point of a cross section. It is the middle of the area.
- **Second moment of area:** a number that tells how well a shape resists bending. A tall shape has a larger number than a flat shape of the same area. People also call it the moment of inertia.
- **Product of inertia:** a number that tells how lopsided a shape is. It is 0 for a shape that is symmetric about the axes.
- **Principal axes:** the two perpendicular directions in which the second moment is largest and smallest.
- **Radius of gyration:** a length that tells how far the area is spread from an axis.
- **Section modulus (elastic):** the second moment divided by the distance to the outer edge. It tells how much bending the shape can take before the outer edge reaches a given stress.
- **Plastic section modulus:** a section modulus for a beam that has yielded all the way through.
- **Plastic neutral axis:** the line that splits the area into two equal halves.
- **Torsion constant:** a number that tells how well a shape resists twisting. It is not the polar moment.
- **Shear centre:** the point where a sideways load causes no twist.
- **Warping constant:** a number that tells how much a thin open shape bends out of its plane when it twists.
- **Thin-wall:** a shape whose wall is much thinner than the other sizes. Thin-wall formulas are only close for such shapes.
- **Flange and web:** in an I, channel or T shape, the flanges are the wide plates. The web is the plate that joins them.
- **Fillet:** a rounded inside corner.
- **Radian:** a unit of angle. 180 degrees is about 3.14159 radians.
- **Composite section:** a shape made of several parts, for example a steel beam with a concrete slab.
- **f32 and f64:** two number types of the computer. `f64` is more exact. `f32` is smaller.
- **Unit:** the library has no units. Use one length unit for all inputs. Then the area is in unit^2, the moduli are in unit^3 and the second moments are in unit^4. Angles are in radians.

## Install

The C library is supplied in this repository. It has no registry package.
Build from a checkout with Rust 1.85 or later and a C99 compiler.
The header also works in C++. Linux link commands are shown below.
The shared library suffix depends on the platform (`.so`, `.dylib` or `.dll`).
A C library for microcontrollers without the standard library is not supplied.

```sh
git clone https://github.com/ricemath/ricemath-sections.git
cd ricemath-sections
cargo build --release -p ricemath-sections-capi
cc -std=c99 -I capi/include prog.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o prog
./prog
```

Include `#include "ricemath_sections.h"` in `prog.c`.
For a shared library on Linux:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_sections_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Quick start

Save this complete program as `prog.c`. The install commands build and run it.

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_rectangle(4, 6, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g %.17g %.17g\n", s.area, s.cx, s.ixx);
    return 0;
}
```

```text
24 2 72
```

This complete program reads the error detail.

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    rm_sections_error_detail detail;
    int32_t code = rm_sections_rectangle(-1, 6, &s, &detail);
    printf("%s %s: %s\n", rm_sections_error_kind_name(code), detail.field, detail.reason);
    return 0;
}
```

```text
invalid_input width: must be finite and greater than 0
```

## Functions

The table links to each double-precision function. Each calculation also has an `_f32` form.
The `_f32` declaration is shown in the same section.

| Function | Result |
|---|---|
| [rm_sections_rectangle](#rectangle) | `rm_sections_section` |
| [rm_sections_circle](#circle) | `rm_sections_section` |
| [rm_sections_hollow_circle](#hollow_circle) | `rm_sections_section` |
| [rm_sections_hollow_rectangle](#hollow_rectangle) | `rm_sections_section` |
| [rm_sections_ellipse](#ellipse) | `rm_sections_section` |
| [rm_sections_hollow_ellipse](#hollow_ellipse) | `rm_sections_section` |
| [rm_sections_triangle](#triangle) | `rm_sections_section` |
| [rm_sections_trapezoid](#trapezoid) | `rm_sections_section` |
| [rm_sections_regular_polygon](#regular_polygon) | `rm_sections_section` |
| [rm_sections_circular_sector](#circular_sector) | `rm_sections_section` |
| [rm_sections_circular_segment](#circular_segment) | `rm_sections_section` |
| [rm_sections_semicircle](#semicircle) | `rm_sections_section` |
| [rm_sections_i_shape](#i_shape) | `rm_sections_section` |
| [rm_sections_i_shape_symmetric](#i_shape_symmetric) | `rm_sections_section` |
| [rm_sections_channel](#channel) | `rm_sections_section` |
| [rm_sections_tee](#tee) | `rm_sections_section` |
| [rm_sections_angle](#angle) | `rm_sections_section` |
| [rm_sections_angle_equal](#angle_equal) | `rm_sections_section` |
| [rm_sections_z_shape](#z_shape) | `rm_sections_section` |
| [rm_sections_polygon](#polygon) | `rm_sections_section` |
| [rm_sections_composite](#rm_sections_composite) | `rm_sections_section` |
| [rm_sections_torsion_circle](#torsion_circle) | `double` |
| [rm_sections_torsion_hollow_circle](#torsion_hollow_circle) | `double` |
| [rm_sections_torsion_ellipse](#torsion_ellipse) | `double` |
| [rm_sections_torsion_equilateral_triangle](#torsion_equilateral_triangle) | `double` |
| [rm_sections_torsion_rectangle](#torsion_rectangle) | `double` |
| [rm_sections_torsion_thin_wall_closed](#torsion_thin_wall_closed) | `double` |
| [rm_sections_torsion_thin_wall_open_approx](#torsion_thin_wall_open_approx) | `double` |
| [rm_sections_polygon_plastic](#polygon_plastic) | `rm_sections_plastic` |
| [rm_sections_shift](#shift) | `rm_sections_moments` |
| [rm_sections_rotate](#rotate) | `rm_sections_moments` |
| [rm_sections_principal](#principal) | `struct rm_sections_principal` |
| [rm_sections_error_kind](#rm_sections_error_kind) | Kind number |
| [rm_sections_error_kind_name](#rm_sections_error_kind_name) | Static string |
| [rm_sections_status_name](#rm_sections_status_name) | Static string |
| [rm_sections_version](#rm_sections_version) | Static string |

<a id="rectangle"></a>

### rectangle (rm_sections_rectangle)

<!-- shared: Rectangle::new -->

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

**Call:**

```c-declaration
int32_t rm_sections_rectangle(double width, double height, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_rectangle_f32(float width, float height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | L | the size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `double` | L | the size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_rectangle(40, 60, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
2400
```

**Method:** It uses the rectangle area and moment formulas.

<a id="circle"></a>

### circle (rm_sections_circle)

<!-- shared: Circle::new -->

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

**Call:**

```c-declaration
int32_t rm_sections_circle(double diameter, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_circle_f32(float diameter, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` | L | the width of the circle; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: diameter). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_circle(100, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
7853.981633974483
```

**Method:** It uses the circle area and moment formulas.

<a id="hollow_circle"></a>

### hollow_circle (rm_sections_hollow_circle)

<!-- shared: HollowCircle::new -->

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

**Call:**

```c-declaration
int32_t rm_sections_hollow_circle(double diameter, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_circle_f32(float diameter, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` | L | the outer width; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `double` | L | the wall; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

`thickness` must be less than half of `diameter`.

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_hollow_circle(100, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1492.2565104551518
```

**Method:** It uses factored differences for the ring.

<a id="hollow_rectangle"></a>

### hollow_rectangle (rm_sections_hollow_rectangle)

<!-- shared: HollowRectangle::new -->

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

**Call:**

```c-declaration
int32_t rm_sections_hollow_rectangle(double width, double height, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_rectangle_f32(float width, float height, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | L | the outer size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `double` | L | the outer size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `double` | L | the wall; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

`thickness` must be less than half of `width` and less than half of `height`.

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_hollow_rectangle(100, 60, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1500
```

**Method:** It sums the four rectangular walls.

<a id="ellipse"></a>

### ellipse (rm_sections_ellipse)

<!-- shared: Ellipse::new -->

**In plain words:** Makes a solid oval. Use it for an oval bar.

**Call:**

```c-declaration
int32_t rm_sections_ellipse(double width, double height, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_ellipse_f32(float width, float height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | L | the full size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `double` | L | the full size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_ellipse(40, 60, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1884.9555921538758
```

**Method:** It uses the ellipse area and moment formulas.

<a id="hollow_ellipse"></a>

### hollow_ellipse (rm_sections_hollow_ellipse)

<!-- shared: HollowEllipse::new -->

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

**Call:**

```c-declaration
int32_t rm_sections_hollow_ellipse(double width, double height, double inner_width, double inner_height, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_ellipse_f32(float width, float height, float inner_width, float inner_height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | L | the outer size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `double` | L | the outer size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `inner_width` | `double` | L | the inner size along x; less than `width`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `inner_height` | `double` | L | the inner size along y; less than `height`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_hollow_ellipse(100, 60, 90, 50, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1178.0972450961724
```

**Method:** It uses factored differences of two ellipses.

<a id="triangle"></a>

### triangle (rm_sections_triangle)

<!-- shared: Triangle::new -->

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

**Call:**

```c-declaration
int32_t rm_sections_triangle(double base, double height, double apex_offset, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_triangle_f32(float base, float height, float apex_offset, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `base` | `double` | L | the bottom edge; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `double` | L | the height; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `apex_offset` | `double` | L | the sideways position of the top point; any finite number. | Finite; can be negative. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_triangle(40, 60, 10, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1200
```

**Method:** It uses the triangle area and moment formulas.

<a id="trapezoid"></a>

### trapezoid (rm_sections_trapezoid)

<!-- shared: Trapezoid::new -->

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

**Call:**

```c-declaration
int32_t rm_sections_trapezoid(double bottom_width, double top_width, double height, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_trapezoid_f32(float bottom_width, float top_width, float height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bottom_width` | `double` | L | the bottom edge; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `top_width` | `double` | L | the top edge; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `double` | L | the height; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: bottom_width, top_width, height). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_trapezoid(60, 40, 30, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1500
```

**Method:** It uses the trapezoid area and moment formulas.

<a id="regular_polygon"></a>

### regular_polygon (rm_sections_regular_polygon)

<!-- shared: RegularPolygon::new -->

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

**Call:**

```c-declaration
int32_t rm_sections_regular_polygon(uint32_t sides, double circumradius, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_regular_polygon_f32(uint32_t sides, float circumradius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sides` | `uint32_t` | 1 | the number of sides, a whole number of 3 or more. | Whole number; 3 to 4294967295. |
| `circumradius` | `double` | L | the distance from the middle to a corner; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_regular_polygon(6, 25, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1623.7976320958223
```

**Method:** It uses regular-polygon trigonometric sums.

<a id="circular_sector"></a>

### circular_sector (rm_sections_circular_sector)

<!-- shared: CircularSector::new -->

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

**Call:**

```c-declaration
int32_t rm_sections_circular_sector(double radius, double half_angle, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_circular_sector_f32(float radius, float half_angle, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `double` | L | the radius; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `half_angle` | `double` | rad | half of the opening angle, in radians; greater than 0 and not more than pi. | Finite; 0 < half angle ≤ pi. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_circular_sector(25, 1, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
625
```

**Method:** It uses the circular-sector formulas.

<a id="circular_segment"></a>

### circular_segment (rm_sections_circular_segment)

<!-- shared: CircularSegment::new -->

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

**Call:**

```c-declaration
int32_t rm_sections_circular_segment(double radius, double half_angle, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_circular_segment_f32(float radius, float half_angle, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `double` | L | the radius; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `half_angle` | `double` | rad | half of the angle that the cut spans, in radians; greater than 0 and not more than pi. | Finite; 0 < half angle ≤ pi. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_circular_segment(25, 1, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
340.84455411697445
```

**Method:** It integrates strips with Gauss-Legendre quadrature.

<a id="semicircle"></a>

### semicircle (rm_sections_semicircle)

<!-- shared: Semicircle::new -->

**In plain words:** Makes a half disc. Use it for half of a round bar.

**Call:**

```c-declaration
int32_t rm_sections_semicircle(double diameter, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_semicircle_f32(float diameter, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` | L | the width of the full circle; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: diameter). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_semicircle(100, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
3926.9908169872415
```

**Method:** It uses the half-disc formulas.

<a id="i_shape"></a>

### i_shape (rm_sections_i_shape)

<!-- shared: IShape::new -->

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

**Call:**

```c-declaration
int32_t rm_sections_i_shape(double depth, double top_width, double top_thickness, double bottom_width, double bottom_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape_f32(float depth, float top_width, float top_thickness, float bottom_width, float bottom_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `double` | L | the total height; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `top_width` | `double` | L | the top flange width; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `top_thickness` | `double` | L | the top flange thickness; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `bottom_width` | `double` | L | the bottom flange width; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `bottom_thickness` | `double` | L | the bottom flange thickness; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `web_thickness` | `double` | L | the web thickness; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width.

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_i_shape(100, 60, 10, 40, 8, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1330
```

**Method:** It sums rectangles about their common centroid.

<a id="i_shape_symmetric"></a>

### i_shape_symmetric (rm_sections_i_shape_symmetric)

<!-- shared: IShape::symmetric -->

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

**Call:**

```c-declaration
int32_t rm_sections_i_shape_symmetric(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape_symmetric_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `double` | L | the total height, with both flanges; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flange_width` | `double` | L | the width of the flange, with the web; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flange_thickness` | `double` | L | the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `web_thickness` | `double` | L | the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_i_shape_symmetric(100, 60, 10, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1600
```

**Method:** It sums rectangles about their common centroid.

<a id="channel"></a>

### channel (rm_sections_channel)

<!-- shared: Channel::new -->

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

**Call:**

```c-declaration
int32_t rm_sections_channel(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_channel_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `double` | L | the total height, with both flanges; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flange_width` | `double` | L | the width of the flange, with the web; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flange_thickness` | `double` | L | the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `web_thickness` | `double` | L | the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_channel(100, 60, 10, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1600
```

**Method:** It sums rectangles about their common centroid.

<a id="tee"></a>

### tee (rm_sections_tee)

<!-- shared: Tee::new -->

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

**Call:**

```c-declaration
int32_t rm_sections_tee(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_tee_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `double` | L | the total height, including the top flange; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flange_width` | `double` | L | the width of the flange, with the web; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flange_thickness` | `double` | L | the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `web_thickness` | `double` | L | the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_tee(100, 60, 10, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1050
```

**Method:** It sums rectangles about their common centroid.

<a id="angle"></a>

### angle (rm_sections_angle)

<!-- shared: Angle::new -->

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

**Call:**

```c-declaration
int32_t rm_sections_angle(double leg_x, double leg_y, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_angle_f32(float leg_x, float leg_y, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leg_x` | `double` | L | the length of the leg along x, with the corner; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `leg_y` | `double` | L | the length of the leg along y, with the corner; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `double` | L | the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_angle(60, 40, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
475
```

**Method:** It sums rectangles about their common centroid.

<a id="angle_equal"></a>

### angle_equal (rm_sections_angle_equal)

<!-- shared: Angle::equal -->

**In plain words:** Makes an L-shaped angle with two equal legs.

**Call:**

```c-declaration
int32_t rm_sections_angle_equal(double leg, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_angle_equal_f32(float leg, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leg` | `double` | L | the length of each leg, with the corner; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `double` | L | the thickness; less than `leg`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_angle_equal(60, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
575
```

**Method:** It sums rectangles about their common centroid.

<a id="z_shape"></a>

### z_shape (rm_sections_z_shape)

<!-- shared: ZShape::new -->

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

**Call:**

```c-declaration
int32_t rm_sections_z_shape(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_z_shape_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `double` | L | the total height, with both flanges; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flange_width` | `double` | L | the width of the flange, with the web; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flange_thickness` | `double` | L | the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `web_thickness` | `double` | L | the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t code = rm_sections_z_shape(100, 60, 10, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
1600
```

**Method:** It sums rectangles about their common centroid.

<a id="polygon"></a>

### polygon (rm_sections_polygon)

<!-- shared: polygon -->

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

**Call:**

```c-declaration
int32_t rm_sections_polygon(const double *xy, size_t count, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_polygon_f32(const float *xy, size_t count, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xy` | `const double *` | L | Corner pairs [x, y], in edge order. Either direction is accepted. The closing edge is automatic. | At least 3 pairs; finite coordinates; nonzero area. Self-intersection is not checked. Pointer must be non-null, aligned and valid for the call. Caller owns the array. |
| `count` | `size_t` | 1 | Number of pairs, or number of part structs. | Array contains count parts or 2 * count numbers. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** There are fewer than 3 points (`too_few_vertices`), a coordinate is NaN or infinite (`invalid_input`), the area is 0 (`zero_area`), or a result is out of range (`out_of_range`). The library does not check that the edges cross. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    const double xy[] = {0, 0, 40, 0, 40, 60, 0, 60};
    rm_sections_section s;
    int32_t code = rm_sections_polygon(xy, 4, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
2400
```

**Method:** It applies Green's theorem to the edges.

### rm_sections_composite

<!-- shared: Composite::section -->

**In plain words:** Gives the section numbers of all parts together.

**Call:**

```c-declaration
int32_t rm_sections_composite(const rm_sections_part *parts, size_t count, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_composite_f32(const rm_sections_part_f32 *parts, size_t count, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `parts` | `const rm_sections_part *` | mixed | Each part has shape, params, dx, dy, angle and weight. See the part fields below. | Nonempty; finite nonzero weight; positive total weighted area. Each shape must meet its own limits. Pointer must be non-null, aligned and valid for the call. Caller owns the array. |
| `count` | `size_t` | 1 | Number of pairs, or number of part structs. | Array contains count parts or 2 * count numbers. |
| `out` | `rm_sections_section *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

None. You call it on a `Composite`.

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


**Result:** `int32_t` return code; 0 means success. `rm_sections_section` in `*out`. Each field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `area` | L² | Area. |
| `cx`, `cy` | L | Centroid in the input frame. |
| `ixx`, `iyy`, `ixy` | L⁴ | Centroidal second moments and product of inertia. |
| `polar` | L⁴ | `ixx + iyy`; this is not the torsion constant. |
| `i1`, `i2` | L⁴ | Largest and smallest principal second moments. |
| `theta` | rad | Angle of the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | L | Radii of gyration about x, y and the principal axes. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | L | Distances from the centroid to the bounding edges. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ | Elastic section moduli at each edge. |
| `zpx`, `zpy` | L³ | Plastic section moduli about x and y. |

Unavailable plastic moduli are NaN; test with `isnan`.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** A part with a bad dimension, offset, angle or weight gives `invalid_input`; correct that part.  There is no part, or the weighted area is not greater than 0 (`zero_area`); or a result is out of range, or the centroid is outside the box of the parts (`out_of_range`). Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    const rm_sections_part parts[] = {{RM_SECTIONS_SHAPE_RECTANGLE, {40, 60}, 0, 0, 0, 1}};
    rm_sections_section s;
    int32_t code = rm_sections_composite(parts, 1, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.area);
    return 0;
}
```

```text
2400
```

**Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

<a id="torsion_circle"></a>

### torsion_circle (rm_sections_torsion_circle)

<!-- shared: torsion_circle -->

**In plain words:** Tells you how well a solid round bar resists twisting.

**Call:**

```c-declaration
int32_t rm_sections_torsion_circle(double diameter, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_circle_f32(float diameter, float *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` | L | the width of the bar; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `double *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `double` in `*out` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** `diameter` is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    double s;
    int32_t code = rm_sections_torsion_circle(100, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s);
    return 0;
}
```

```text
9817477.0424681045
```

**Method:** It uses the exact formula for a circle.

<a id="torsion_hollow_circle"></a>

### torsion_hollow_circle (rm_sections_torsion_hollow_circle)

<!-- shared: torsion_hollow_circle -->

**In plain words:** Tells you how well a round pipe resists twisting.

**Call:**

```c-declaration
int32_t rm_sections_torsion_hollow_circle(double diameter, double thickness, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_hollow_circle_f32(float diameter, float thickness, float *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` | L | the outer width; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `double` | L | the wall; less than half of `diameter`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `double *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `double` in `*out` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    double s;
    int32_t code = rm_sections_torsion_hollow_circle(100, 5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s);
    return 0;
}
```

```text
3376230.3549047811
```

**Method:** It uses the exact formula for a ring.

<a id="torsion_ellipse"></a>

### torsion_ellipse (rm_sections_torsion_ellipse)

<!-- shared: torsion_ellipse -->

**In plain words:** Tells you how well a solid oval bar resists twisting.

**Call:**

```c-declaration
int32_t rm_sections_torsion_ellipse(double width, double height, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_ellipse_f32(float width, float height, float *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | L | the full size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `double` | L | the full size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `double *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `double` in `*out` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    double s;
    int32_t code = rm_sections_torsion_ellipse(40, 60, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s);
    return 0;
}
```

```text
521987.70244261174
```

**Method:** It uses the exact formula for an ellipse.

<a id="torsion_equilateral_triangle"></a>

### torsion_equilateral_triangle (rm_sections_torsion_equilateral_triangle)

<!-- shared: torsion_equilateral_triangle -->

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

**Call:**

```c-declaration
int32_t rm_sections_torsion_equilateral_triangle(double side, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_equilateral_triangle_f32(float side, float *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `side` | `double` | L | the length of one side; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `double *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `double` in `*out` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** `side` is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    double s;
    int32_t code = rm_sections_torsion_equilateral_triangle(40, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s);
    return 0;
}
```

```text
55425.62584220407
```

**Method:** It uses the exact formula for an equilateral triangle.

<a id="torsion_rectangle"></a>

### torsion_rectangle (rm_sections_torsion_rectangle)

<!-- shared: torsion_rectangle -->

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

**Call:**

```c-declaration
int32_t rm_sections_torsion_rectangle(double width, double height, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_rectangle_f32(float width, float height, float *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | L | one side; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `double` | L | the other side; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `out` | `double *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `double` in `*out` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    double s;
    int32_t code = rm_sections_torsion_rectangle(40, 60, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s);
    return 0;
}
```

```text
751721.12208208896
```

**Method:** It sums an exact series.

<a id="torsion_thin_wall_closed"></a>

### torsion_thin_wall_closed (rm_sections_torsion_thin_wall_closed)

<!-- shared: torsion_thin_wall_closed -->

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

**Call:**

```c-declaration
int32_t rm_sections_torsion_thin_wall_closed(double enclosed_area, const double *segments, size_t count, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_thin_wall_closed_f32(float enclosed_area, const float *segments, size_t count, float *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enclosed_area` | `double` | L² | the area inside the wall midline, in unit^2; finite and greater than 0. | Finite and greater than 0. |
| `segments` | `const double *` | L | Pairs [length, thickness] along the wall midline. | Nonempty; every value finite and greater than 0. Use thin walls. Pointer must be non-null, aligned and valid for the call. Caller owns the array. |
| `count` | `size_t` | 1 | Number of pairs, or number of part structs. | Array contains count parts or 2 * count numbers. |
| `out` | `double *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `double` in `*out` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`invalid_input`), or the result is not finite or is 0 (`out_of_range`). The library does not check that the wall is thin or closed. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    const double segments[] = {40, 2, 30, 2, 40, 2, 30, 2};
    double s;
    int32_t code = rm_sections_torsion_thin_wall_closed(1200, segments, 4, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s);
    return 0;
}
```

```text
82285.71428571429
```

**Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

<a id="torsion_thin_wall_open_approx"></a>

### torsion_thin_wall_open_approx (rm_sections_torsion_thin_wall_open_approx)

<!-- shared: torsion_thin_wall_open_approx -->

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

**Call:**

```c-declaration
int32_t rm_sections_torsion_thin_wall_open_approx(const double *segments, size_t count, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_thin_wall_open_approx_f32(const float *segments, size_t count, float *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | `const double *` | L | Pairs [length, thickness] along the wall midline. | Nonempty; every value finite and greater than 0. Use thin walls. Pointer must be non-null, aligned and valid for the call. Caller owns the array. |
| `count` | `size_t` | 1 | Number of pairs, or number of part structs. | Array contains count parts or 2 * count numbers. |
| `out` | `double *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `double` in `*out` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** `segments` is empty or holds a bad number (`invalid_input`), or the result is not finite or is 0 (`out_of_range`). The library does not check that the strips are thin. Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    const double segments[] = {40, 2, 30, 2};
    double s;
    int32_t code = rm_sections_torsion_thin_wall_open_approx(segments, 2, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s);
    return 0;
}
```

```text
186.66666666666666
```

**Method:** It sums length times thickness cubed over all strips, then divides by 3.

<a id="polygon_plastic"></a>

### polygon_plastic (rm_sections_polygon_plastic)

<!-- shared: polygon_plastic -->

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

**Call:**

```c-declaration
int32_t rm_sections_polygon_plastic(const double *xy, size_t count, rm_sections_plastic *out, rm_sections_error_detail *detail);
int32_t rm_sections_polygon_plastic_f32(const float *xy, size_t count, rm_sections_plastic_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xy` | `const double *` | L | Corner pairs [x, y], in edge order. Either direction is accepted. The closing edge is automatic. | At least 3 pairs; finite coordinates; nonzero area. Self-intersection is not checked. Pointer must be non-null, aligned and valid for the call. Caller owns the array. |
| `count` | `size_t` | 1 | Number of pairs, or number of part structs. | Array contains count parts or 2 * count numbers. |
| `out` | `rm_sections_plastic *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_plastic` in `*out`. Every field is `double`.

| Field | Unit | Meaning |
|---|---|---|
| `zpx`, `zpy` | L³ | Plastic section moduli. |
| `x_pna`, `y_pna` | L | Locations of the equal-area axes. |
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** There are fewer than 3 points (`too_few_vertices`), a coordinate is NaN or infinite (`invalid_input`), the area is 0 (`zero_area`), or a result is out of range (`out_of_range`). Correct the named input and retry. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    const double xy[] = {0, 0, 40, 0, 40, 60, 0, 60};
    rm_sections_plastic s;
    int32_t code = rm_sections_polygon_plastic(xy, 4, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.zpx);
    return 0;
}
```

```text
36000
```

**Method:** It finds the equal-area lines, then takes the moment of each half about them.

<a id="shift"></a>

### shift (rm_sections_shift)

<!-- shared: shift -->

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

**Call:**

```c-declaration
int32_t rm_sections_shift(double ixx, double iyy, double ixy, double area, double dx, double dy, rm_sections_moments *out, rm_sections_error_detail *detail);
int32_t rm_sections_shift_f32(float ixx, float iyy, float ixy, float area, float dx, float dy, rm_sections_moments_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ixx` | `double` | L⁴ | ixx. | No value check; use finite physical moments. |
| `iyy` | `double` | L⁴ | iyy. | No value check; use finite physical moments. |
| `ixy` | `double` | L⁴ | ixy. | No value check; use finite physical moments. |
| `area` | `double` | L² | the area of the shape, in unit^2. | No value check; use a finite nonnegative area. |
| `dx` | `double` | L | dx. | Finite; can be negative. |
| `dy` | `double` | L | dy. | Finite; can be negative. |
| `out` | `rm_sections_moments *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

`dx`, `dy`: the distance between the new axes and the centroid, in your length unit.

**Result:** `int32_t` return code; 0 means success. `rm_sections_moments` in `*out`: `double` fields `ixx`, `iyy`, `ixy`, in L⁴. These are the second moments and product of inertia about the requested axes.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** No input value check. Nonfinite values can produce nonfinite results; supply finite physical moments. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_moments s;
    int32_t code = rm_sections_shift(72, 32, 0, 24, 2, 3, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.ixx);
    return 0;
}
```

```text
288
```

**Method:** It applies the parallel-axis rule: add area times the distance squared.

<a id="rotate"></a>

### rotate (rm_sections_rotate)

<!-- shared: rotate -->

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

**Call:**

```c-declaration
int32_t rm_sections_rotate(double ixx, double iyy, double ixy, double angle, rm_sections_moments *out, rm_sections_error_detail *detail);
int32_t rm_sections_rotate_f32(float ixx, float iyy, float ixy, float angle, rm_sections_moments_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ixx` | `double` | L⁴ | ixx. | No value check; use finite physical moments. |
| `iyy` | `double` | L⁴ | iyy. | No value check; use finite physical moments. |
| `ixy` | `double` | L⁴ | ixy. | No value check; use finite physical moments. |
| `angle` | `double` | rad | the turn of the axes, in radians, counterclockwise. | Finite. |
| `out` | `rm_sections_moments *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `rm_sections_moments` in `*out`: `double` fields `ixx`, `iyy`, `ixy`, in L⁴. These are the second moments and product of inertia about the requested axes.
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** No input value check. Nonfinite values can produce nonfinite results; supply finite physical moments. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_moments s;
    int32_t code = rm_sections_rotate(72, 32, 0, 0.5, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.ixx);
    return 0;
}
```

```text
62.806046117362797
```

**Method:** It applies the tensor rotation formulas.

<a id="principal"></a>

### principal (rm_sections_principal)

<!-- shared: principal -->

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

**Call:**

```c-declaration
int32_t rm_sections_principal(double ixx, double iyy, double ixy, struct rm_sections_principal *out, rm_sections_error_detail *detail);
int32_t rm_sections_principal_f32(float ixx, float iyy, float ixy, struct rm_sections_principal_f32 *out, rm_sections_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ixx` | `double` | L⁴ | ixx. | No value check; use finite physical moments. |
| `iyy` | `double` | L⁴ | iyy. | No value check; use finite physical moments. |
| `ixy` | `double` | L⁴ | ixy. | No value check; use finite physical moments. |
| `out` | `struct rm_sections_principal *` | as below | Caller-owned result memory. | Required; aligned, writable, disjoint; unchanged on failure. |
| `detail` | `rm_sections_error_detail *` | 1 | Caller-owned error detail. | NULL allowed; otherwise aligned, writable, disjoint; one per call. |

**Result:** `int32_t` return code; 0 means success. `struct rm_sections_principal` in `*out`: `double` fields `i1`, `i2` in L⁴ (largest and smallest moments), and `theta` in radians (angle of the axis of `i1`).
In the `_f32` form, each `double` input and result becomes `float`. Use the `_f32` structs.
`uint32_t`, `size_t` and the error-detail struct stay the same. Units and meanings stay the same.

**Errors:** No input value check. Nonfinite values can produce nonfinite results; supply finite physical moments. A null required pointer gives `null_pointer`; supply valid memory. A caught panic gives `panic`; report the call. A future unknown core error gives `unknown_error`; report it. Decode the return code as described in Errors.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    struct rm_sections_principal s;
    int32_t code = rm_sections_principal(72, 32, 0, &s, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", s.i1);
    return 0;
}
```

```text
72
```

**Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

### rm_sections_error_kind

**In plain words:** Gets the kind of a calculation error.

**Call:**

```c-declaration
int32_t rm_sections_error_kind(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | 1 | Encoded return code. | None. |

**Result:** Integer kind, from 0 to 7 for the current library. 

**Errors:** Never fails. Unknown codes give their low byte.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    printf("%d\n", (int)rm_sections_error_kind(257));
    return 0;
}
```

```text
1
```

**Method:** It returns the low byte of the code.

### rm_sections_error_kind_name

**In plain words:** Gets the name of a calculation error.

**Call:**

```c-declaration
const char *rm_sections_error_kind_name(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | 1 | Encoded return code. | None. |

**Result:** Static UTF-8 name of its kind. Do not free or change the string.

**Errors:** Never fails. Unknown codes give `unknown`.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    printf("%s\n", rm_sections_error_kind_name(257));
    return 0;
}
```

```text
invalid_input
```

**Method:** It selects a static string.

### rm_sections_status_name

**In plain words:** Gets the name of a status number.

**Call:**

```c-declaration
const char *rm_sections_status_name(int32_t status);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `status` | `int32_t` | 1 | Kind number, not an encoded return code. | None. |

**Result:** Static UTF-8 name; unknown for an unknown kind. Do not free or change the string.

**Errors:** Never fails. Unknown codes give `unknown`.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    printf("%s\n", rm_sections_status_name(1));
    return 0;
}
```

```text
invalid_input
```

**Method:** It selects a static string.

### rm_sections_version

**In plain words:** Tells you the version of the library.

**Call:**

```c-declaration
const char *rm_sections_version(void);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| None | `void` | 1 | No input. | None. |

**Result:** Static UTF-8 core version string. Do not free or change the string.

**Errors:** Never fails. It has no inputs.

**Example:**

```c
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    printf("%s\n", rm_sections_version());
    return 0;
}
```

```text
0.1.1
```

**Method:** It selects a static string.

## Errors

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

### Output, null pointers and panics

- Output: a calculation writes `*out` only when it returns 0. With another status, `*out` does not change.
  `out` must not overlap an input array, and no other thread may use it during the call.
- Null: a null input or output pointer gives kind 5 with its argument position, also when `count` is 0.
- Panic: a panic in a calculation is caught at the C boundary and gives status 6.

### Error codes and threads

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
Read `detail` for the result field, reason and count that the encoded code omits.

### Error details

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

## Number types

Use `double` with the normal functions. Use `float` and `_f32` structs with the `_f32` functions.
Both forms use the same error-detail struct. No calculation allocates caller memory.
The caller owns every input array, part, result and detail struct for the full call.
Returned query strings belong to the library and must not be freed.
Use one length unit throughout. L means that length unit.
Area uses L², moduli use L³, moments and torsion use L⁴, and angles use radians.
Plastic fields with no closed form contain NaN.

## Accuracy

The C replay tests compare each result field with the native Rust result for the same inputs.
The largest difference is 0 bits, for both single and double precision.
The core is compared with independent 60-digit calculations. The largest recorded ratio is 0.2115
of the allowed error, for a polygon in single precision. This is a scaled error check, not a fixed relative bound.
See the [validation report](https://github.com/ricemath/ricemath-sections/blob/main/docs/validation-report.json).

## Release notes

### Core 0.1.1 — 2026-12-08

- Closed-form shapes calculate in the selected number type.
- Function names and inputs did not change.

### Core 0.1.0 — 2026-12-08

- Shapes, polygons, composite sections, transforms and torsion constants.
- Single and double precision.

The C library is supplied from this repository; these dates describe the core releases.
See the [full release notes](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Technical notes

Not in this language: Composite::new, Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::add, Composite::section, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel

These Rust-only methods are not exposed by this binding. Shape calculations return their section directly.

The C library is a thin layer over the Rust crate. It has no formula of its own.
The header is [ricemath_sections.h](https://github.com/ricemath/ricemath-sections/blob/main/capi/include/ricemath_sections.h).
Each result has the bits of the native core result. The error-detail layout has fixed offsets.

The extended example at `capi/examples/example.c` also checks static and shared linking.
Its recorded output is retained here.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
