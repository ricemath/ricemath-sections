# @ricemath/sections, for JavaScript and TypeScript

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

```sh
npm install @ricemath/sections
```

Use Node 22 or later. The package is an ES module only. TypeScript declarations come with the package.
A browser must support WebAssembly and ES modules. The same wasm file works across these platforms.
Import with `import { load, SectionsError } from "@ricemath/sections";`.

## Quick start

Save this Node program as `example.mjs`, then run `node example.mjs`.

```js
import { load, SectionsError } from "@ricemath/sections";
const m = await load();
const s = m.f64.rectangle(4, 6);
console.log(s.area, s.cx, s.ixx);
console.log(m.f64.torsionRectangle(4, 6) > 0);
```

```text
24 2 72
true
```

This complete Node program shows an input error.

```js
import { load, SectionsError } from "@ricemath/sections";
const m = await load();
try {
  m.f64.rectangle(-1, 6);
} catch (error) {
  if (error instanceof SectionsError) console.log(error.code);
  else throw error;
}
```

```text
invalid_input
```

For a browser, use a module script with an import map or a bundler that resolves the package name.
Serve the wasm file at `/assets/sections.wasm`. A bundler can move this file.
Pass its bytes when it is not next to `sections.js`.

```js
import { load } from "@ricemath/sections";
const bytes = await (await fetch("/assets/sections.wasm")).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.circle(10).area);
```

```text
78.53981633974483
```

## Functions

Both `m.f64` and `m.f32` have the same members. The examples below use `m` from `await load()`.

| Function | Result |
|---|---|
| [load](#load) | Promise of the module |
| [SectionsError](#sectionserror) | Error object |
| [call](#call) | Flat result array |
| [rectangle](#rectangle) | `Section` |
| [circle](#circle) | `Section` |
| [hollowCircle](#hollowcircle) | `Section` |
| [hollowRectangle](#hollowrectangle) | `Section` |
| [ellipse](#ellipse) | `Section` |
| [hollowEllipse](#hollowellipse) | `Section` |
| [triangle](#triangle) | `Section` |
| [trapezoid](#trapezoid) | `Section` |
| [regularPolygon](#regularpolygon) | `Section` |
| [circularSector](#circularsector) | `Section` |
| [circularSegment](#circularsegment) | `Section` |
| [semicircle](#semicircle) | `Section` |
| [iShape](#ishape) | `Section` |
| [iShapeSymmetric](#ishapesymmetric) | `Section` |
| [channel](#channel) | `Section` |
| [tee](#tee) | `Section` |
| [angle](#angle) | `Section` |
| [angleEqual](#angleequal) | `Section` |
| [zShape](#zshape) | `Section` |
| [polygon](#polygon) | `Section` |
| [composite](#mf64composite) | `Section` |
| [torsionCircle](#torsioncircle) | `number` |
| [torsionHollowCircle](#torsionhollowcircle) | `number` |
| [torsionEllipse](#torsionellipse) | `number` |
| [torsionEquilateralTriangle](#torsionequilateraltriangle) | `number` |
| [torsionRectangle](#torsionrectangle) | `number` |
| [torsionThinWallClosed](#torsionthinwallclosed) | `number` |
| [torsionThinWallOpenApprox](#torsionthinwallopenapprox) | `number` |
| [polygonPlastic](#polygonplastic) | `Plastic` |
| [shift](#shift) | `Moments` |
| [rotate](#rotate) | `Moments` |
| [principal](#principal) | `Principal` |

### load

**In plain words:** Loads the library so that you can call its functions.

**Call:** `await load(source?)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source` | `BufferSource` or `WebAssembly.Module`, optional | 1 | Module bytes or a compiled module. | Must be the sections module. Omit to load the packaged file. |

**Result:** `Promise<Sections>`. Fields: `version` is a string; `exports` is `WebAssembly.Exports`; `functionNames` is a readonly array of snake_case strings; `f64` and `f32` are the calculation objects.

**Errors:** File or network errors reject the promise. Invalid module bytes give a WebAssembly compile or link error. Supply the packaged module and a valid path.

**Example:**

```js
const module = await load();
console.log(module.functionNames.length);
```

```text
32
```

**Method:** It instantiates WebAssembly bytes or a compiled module without imports.

### SectionsError

**In plain words:** Holds the reason why a calculation failed.

**Call:** `new SectionsError(status, code, input?, reason?, count?)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `status` | `number` | 1 | Numeric status. | Use the status table. |
| `code` | `string` | 1 | Status name. | Use the status table. |
| `input`, `reason` | `string`, optional | 1 | Input name and explanation. | Default: empty strings. |
| `count` | `number`, optional | 1 | Observed vertex count. | Default: 0. |

**Result:** An Error object with `name` equal to `SectionsError`, `message`, and the five input fields.

**Errors:** The constructor does not validate these fields. Calculations throw this class on failure.

**Example:**

```js
const error = new SectionsError(1, "invalid_input", "width");
console.log(error.name, error.code, error.input);
```

```text
SectionsError invalid_input width
```

**Method:** It copies the diagnostic fields and builds the message.

### call

**In plain words:** Calls a calculation by its name with a flat list of numbers.

**Call:** `m.f64.call(name, args)`; also `m.f32.call(name, args)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | 1 | A snake_case name from `m.functionNames`. | Must exist. |
| `args` | `ArrayLike<number>` | As in the named function | Flat inputs in call order. | At most 16777216 values; correct count and values for the calculation. |

Polygon inputs are flat x, y pairs. Wall inputs are flat length, thickness pairs.
For a closed wall, put the enclosed area before the pairs.
Each composite part uses 11 numbers: shape number, six parameters, dx, dy, angle, weight.
The shape numbers are the order of the first 19 shape functions in the index, starting at 0.
Unused parameter slots are ignored.
For shift, rotate and principal, put ixx, iyy, ixy first.

**Result:** A copied `Float64Array`. A Section has the 24 fields in the order of the result tables below.
Plastic has zpx, zpy, xPna, yPna. Moments has ixx, iyy, ixy. Principal has i1, i2, theta.
Torsion has one value. Units are those of the named function. Missing plastic values are NaN.

**Errors:** `SectionsError` with `bad_call` for an unknown name, incorrect count, invalid integer or malformed pair list.
The named calculation can give its own input or range error. Correct that calculation input.
A panic is a `WebAssembly.RuntimeError`.

**Example:**

```js
console.log(m.f64.call("rectangle", [4, 6])[0]);
```

```text
24
```

**Method:** It passes the flat input list to the named WebAssembly calculation.

### rectangle

<!-- shared: Rectangle::new -->

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

**Call:** `m.f64.rectangle(width, height)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | L | the size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `number` | L | the size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.rectangle(40, 60);
console.log(s.area);
```

```text
2400
```

**Method:** It uses the rectangle area and moment formulas.

### circle

<!-- shared: Circle::new -->

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

**Call:** `m.f64.circle(diameter)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `number` | L | the width of the circle; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: diameter). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.circle(100);
console.log(s.area);
```

```text
7853.981633974483
```

**Method:** It uses the circle area and moment formulas.

### hollowCircle

<!-- shared: HollowCircle::new -->

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

**Call:** `m.f64.hollowCircle(diameter, thickness)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `number` | L | the outer width; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `number` | L | the wall; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

`thickness` must be less than half of `diameter`.

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.hollowCircle(100, 5);
console.log(s.area);
```

```text
1492.2565104551518
```

**Method:** It uses factored differences for the ring.

### hollowRectangle

<!-- shared: HollowRectangle::new -->

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

**Call:** `m.f64.hollowRectangle(width, height, thickness)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | L | the outer size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `number` | L | the outer size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `number` | L | the wall; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

`thickness` must be less than half of `width` and less than half of `height`.

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.hollowRectangle(100, 60, 5);
console.log(s.area);
```

```text
1500
```

**Method:** It sums the four rectangular walls.

### ellipse

<!-- shared: Ellipse::new -->

**In plain words:** Makes a solid oval. Use it for an oval bar.

**Call:** `m.f64.ellipse(width, height)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | L | the full size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `number` | L | the full size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.ellipse(40, 60);
console.log(s.area);
```

```text
1884.9555921538758
```

**Method:** It uses the ellipse area and moment formulas.

### hollowEllipse

<!-- shared: HollowEllipse::new -->

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

**Call:** `m.f64.hollowEllipse(width, height, innerWidth, innerHeight)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | L | the outer size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `number` | L | the outer size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `innerWidth` | `number` | L | the inner size along x; less than `width`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `innerHeight` | `number` | L | the inner size along y; less than `height`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.hollowEllipse(100, 60, 90, 50);
console.log(s.area);
```

```text
1178.0972450961724
```

**Method:** It uses factored differences of two ellipses.

### triangle

<!-- shared: Triangle::new -->

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

**Call:** `m.f64.triangle(base, height, apexOffset)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `base` | `number` | L | the bottom edge; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `number` | L | the height; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `apexOffset` | `number` | L | the sideways position of the top point; any finite number. | Finite; can be negative. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.triangle(40, 60, 10);
console.log(s.area);
```

```text
1200
```

**Method:** It uses the triangle area and moment formulas.

### trapezoid

<!-- shared: Trapezoid::new -->

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

**Call:** `m.f64.trapezoid(bottomWidth, topWidth, height)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bottomWidth` | `number` | L | the bottom edge; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `topWidth` | `number` | L | the top edge; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `number` | L | the height; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: bottom_width, top_width, height). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.trapezoid(60, 40, 30);
console.log(s.area);
```

```text
1500
```

**Method:** It uses the trapezoid area and moment formulas.

### regularPolygon

<!-- shared: RegularPolygon::new -->

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

**Call:** `m.f64.regularPolygon(sides, circumradius)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sides` | `number` | 1 | the number of sides, a whole number of 3 or more. | Whole number; 3 to 4294967295. |
| `circumradius` | `number` | L | the distance from the middle to a corner; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.regularPolygon(6, 25);
console.log(s.area);
```

```text
1623.7976320958223
```

**Method:** It uses regular-polygon trigonometric sums.

### circularSector

<!-- shared: CircularSector::new -->

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

**Call:** `m.f64.circularSector(radius, halfAngle)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `number` | L | the radius; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `halfAngle` | `number` | rad | half of the opening angle, in radians; greater than 0 and not more than pi. | Finite; 0 < half angle ≤ pi. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: radius, half_angle). Also fails when `halfAngle` is not greater than 0 or is greater than pi. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.circularSector(25, 1);
console.log(s.area);
```

```text
625
```

**Method:** It uses the circular-sector formulas.

### circularSegment

<!-- shared: CircularSegment::new -->

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

**Call:** `m.f64.circularSegment(radius, halfAngle)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `number` | L | the radius; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `halfAngle` | `number` | rad | half of the angle that the cut spans, in radians; greater than 0 and not more than pi. | Finite; 0 < half angle ≤ pi. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: radius, half_angle). Also fails when `halfAngle` is not greater than 0 or is greater than pi. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.circularSegment(25, 1);
console.log(s.area);
```

```text
340.84455411697445
```

**Method:** It integrates strips with Gauss-Legendre quadrature.

### semicircle

<!-- shared: Semicircle::new -->

**In plain words:** Makes a half disc. Use it for half of a round bar.

**Call:** `m.f64.semicircle(diameter)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `number` | L | the width of the full circle; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: diameter). out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.semicircle(100);
console.log(s.area);
```

```text
3926.9908169872415
```

**Method:** It uses the half-disc formulas.

### iShape

<!-- shared: IShape::new -->

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

**Call:** `m.f64.iShape(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `number` | L | the total height; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `topWidth` | `number` | L | the top flange width; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `topThickness` | `number` | L | the top flange thickness; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `bottomWidth` | `number` | L | the bottom flange width; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `bottomThickness` | `number` | L | the bottom flange thickness; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `webThickness` | `number` | L | the web thickness; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

The two flange thicknesses together must be less than `depth`, and `webThickness` must be less than each flange width.

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `webThickness` is not less than a flange width. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.iShape(100, 60, 10, 40, 8, 5);
console.log(s.area);
```

```text
1330
```

**Method:** It sums rectangles about their common centroid.

### iShapeSymmetric

<!-- shared: IShape::symmetric -->

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

**Call:** `m.f64.iShapeSymmetric(depth, flangeWidth, flangeThickness, webThickness)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `number` | L | the total height, with both flanges; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flangeWidth` | `number` | L | the width of the flange, with the web; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flangeThickness` | `number` | L | the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `webThickness` | `number` | L | the thickness of the web; less than `flangeWidth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flangeThickness` is not less than half of `depth`, or when `webThickness` is not less than `flangeWidth`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.iShapeSymmetric(100, 60, 10, 5);
console.log(s.area);
```

```text
1600
```

**Method:** It sums rectangles about their common centroid.

### channel

<!-- shared: Channel::new -->

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

**Call:** `m.f64.channel(depth, flangeWidth, flangeThickness, webThickness)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `number` | L | the total height, with both flanges; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flangeWidth` | `number` | L | the width of the flange, with the web; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flangeThickness` | `number` | L | the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `webThickness` | `number` | L | the thickness of the web; less than `flangeWidth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flangeThickness` is not less than half of `depth`, or when `webThickness` is not less than `flangeWidth`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.channel(100, 60, 10, 5);
console.log(s.area);
```

```text
1600
```

**Method:** It sums rectangles about their common centroid.

### tee

<!-- shared: Tee::new -->

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

**Call:** `m.f64.tee(depth, flangeWidth, flangeThickness, webThickness)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `number` | L | the total height, including the top flange; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flangeWidth` | `number` | L | the width of the flange, with the web; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flangeThickness` | `number` | L | the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `webThickness` | `number` | L | the thickness of the web; less than `flangeWidth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flangeThickness` is not less than `depth`, or when `webThickness` is not less than `flangeWidth`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.tee(100, 60, 10, 5);
console.log(s.area);
```

```text
1050
```

**Method:** It sums rectangles about their common centroid.

### angle

<!-- shared: Angle::new -->

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

**Call:** `m.f64.angle(legX, legY, thickness)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `legX` | `number` | L | the length of the leg along x, with the corner; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `legY` | `number` | L | the length of the leg along y, with the corner; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `number` | L | the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.angle(60, 40, 5);
console.log(s.area);
```

```text
475
```

**Method:** It sums rectangles about their common centroid.

### angleEqual

<!-- shared: Angle::equal -->

**In plain words:** Makes an L-shaped angle with two equal legs.

**Call:** `m.f64.angleEqual(leg, thickness)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leg` | `number` | L | the length of each leg, with the corner; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `number` | L | the thickness; less than `leg`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.angleEqual(60, 5);
console.log(s.area);
```

```text
575
```

**Method:** It sums rectangles about their common centroid.

### zShape

<!-- shared: ZShape::new -->

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

**Call:** `m.f64.zShape(depth, flangeWidth, flangeThickness, webThickness)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `depth` | `number` | L | the total height, with both flanges; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flangeWidth` | `number` | L | the width of the flange, with the web; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `flangeThickness` | `number` | L | the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `webThickness` | `number` | L | the thickness of the web; less than `flangeWidth`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flangeThickness` is not less than half of `depth`, or when `webThickness` is not less than `flangeWidth`. out_of_range: a result cannot fit the number type; change the scale or use double precision. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.zShape(100, 60, 10, 5);
console.log(s.area);
```

```text
1600
```

**Method:** It sums rectangles about their common centroid.

### polygon

<!-- shared: polygon -->

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

**Call:** `m.f64.polygon(vertices)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `[number, number][]` | L | Corner pairs [x, y], in edge order. Either direction is accepted. The closing edge is automatic. | At least 3 pairs; finite coordinates; nonzero area. Self-intersection is not checked. |

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** There are fewer than 3 points (`too_few_vertices`), a coordinate is NaN or infinite (`invalid_input`), the area is 0 (`zero_area`), or a result is out of range (`out_of_range`). The library does not check that the edges cross. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.polygon([[0, 0], [40, 0], [40, 60], [0, 60]]);
console.log(s.area);
```

```text
2400
```

**Method:** It applies Green's theorem to the edges.

### m.f64.composite

<!-- shared: Composite::section -->

**In plain words:** Gives the section numbers of all parts together.

**Call:** `m.f64.composite(parts)` returns `Section`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `parts` | `Part[]` | mixed | Each part has shape, params, dx, dy, angle and weight. See the part fields below. | Nonempty; finite nonzero weight; positive total weighted area. Each shape must meet its own limits. |

None. You call it on a `Composite`.

A `Part` has these fields:

| Field | Type | Unit | Meaning and limits |
|---|---|---|---|
| `shape` | `string` | 1 | A standard shape name from the index; camelCase or snake_case. |
| `params` | `number[]` | L, except sides and angles | Shape inputs in the listed order; at most 6. Missing slots become 0. Supply all required inputs. |
| `dx`, `dy` | `number` | L | Finite translation after the turn. |
| `angle` | `number` | rad | Finite counterclockwise turn about the part origin. |
| `weight` | `number` | 1 | Finite and nonzero. Use 1 for solid, -1 for a hole, or a material ratio. |

Parts can overlap. The library sums them with their weights. It does not compute their geometric union.

**Result:** A frozen `Section` object. Each field is `number`.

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

Unavailable plastic moduli are `null` (`number | null` in TypeScript).

**Errors:** A part with a bad dimension, offset, angle or weight gives `invalid_input`; correct that part.  There is no part, or the weighted area is not greater than 0 (`zero_area`); or a result is out of range, or the centroid is outside the box of the parts (`out_of_range`). Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.composite([{ shape: "rectangle", params: [40, 60], dx: 0, dy: 0, angle: 0, weight: 1 }]);
console.log(s.area);
```

```text
2400
```

**Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

### torsionCircle

<!-- shared: torsion_circle -->

**In plain words:** Tells you how well a solid round bar resists twisting.

**Call:** `m.f64.torsionCircle(diameter)` returns `number`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `number` | L | the width of the bar; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** `number` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.

**Errors:** `diameter` is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.torsionCircle(100);
console.log(s);
```

```text
9817477.042468105
```

**Method:** It uses the exact formula for a circle.

### torsionHollowCircle

<!-- shared: torsion_hollow_circle -->

**In plain words:** Tells you how well a round pipe resists twisting.

**Call:** `m.f64.torsionHollowCircle(diameter, thickness)` returns `number`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `number` | L | the outer width; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `thickness` | `number` | L | the wall; less than half of `diameter`; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** `number` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.

**Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.torsionHollowCircle(100, 5);
console.log(s);
```

```text
3376230.354904781
```

**Method:** It uses the exact formula for a ring.

### torsionEllipse

<!-- shared: torsion_ellipse -->

**In plain words:** Tells you how well a solid oval bar resists twisting.

**Call:** `m.f64.torsionEllipse(width, height)` returns `number`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | L | the full size along x; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `number` | L | the full size along y; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** `number` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.torsionEllipse(40, 60);
console.log(s);
```

```text
521987.70244261174
```

**Method:** It uses the exact formula for an ellipse.

### torsionEquilateralTriangle

<!-- shared: torsion_equilateral_triangle -->

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

**Call:** `m.f64.torsionEquilateralTriangle(side)` returns `number`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `side` | `number` | L | the length of one side; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** `number` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.

**Errors:** `side` is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.torsionEquilateralTriangle(40);
console.log(s);
```

```text
55425.62584220407
```

**Method:** It uses the exact formula for an equilateral triangle.

### torsionRectangle

<!-- shared: torsion_rectangle -->

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

**Call:** `m.f64.torsionRectangle(width, height)` returns `number`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | L | one side; a length. It must be a finite number greater than 0. | Finite and greater than 0. |
| `height` | `number` | L | the other side; a length. It must be a finite number greater than 0. | Finite and greater than 0. |

**Result:** `number` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.

**Errors:** An input is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.torsionRectangle(40, 60);
console.log(s);
```

```text
751721.122082089
```

**Method:** It sums an exact series.

### torsionThinWallClosed

<!-- shared: torsion_thin_wall_closed -->

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

**Call:** `m.f64.torsionThinWallClosed(enclosedArea, segments)` returns `number`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enclosedArea` | `number` | L² | the area inside the wall midline, in unit^2; finite and greater than 0. | Finite and greater than 0. |
| `segments` | `[number, number][]` | L | Pairs [length, thickness] along the wall midline. | Nonempty; every value finite and greater than 0. Use thin walls. |

**Result:** `number` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.

**Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`invalid_input`), or the result is not finite or is 0 (`out_of_range`). The library does not check that the wall is thin or closed. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.torsionThinWallClosed(1200, [[40, 2], [30, 2], [40, 2], [30, 2]]);
console.log(s);
```

```text
82285.71428571429
```

**Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### torsionThinWallOpenApprox

<!-- shared: torsion_thin_wall_open_approx -->

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

**Call:** `m.f64.torsionThinWallOpenApprox(segments)` returns `number`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | `[number, number][]` | L | Pairs [length, thickness] along the wall midline. | Nonempty; every value finite and greater than 0. Use thin walls. |

**Result:** `number` in L⁴: the St. Venant torsion constant, which measures resistance to twisting.

**Errors:** `segments` is empty or holds a bad number (`invalid_input`), or the result is not finite or is 0 (`out_of_range`). The library does not check that the strips are thin. Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.torsionThinWallOpenApprox([[40, 2], [30, 2]]);
console.log(s);
```

```text
186.66666666666666
```

**Method:** It sums length times thickness cubed over all strips, then divides by 3.

### polygonPlastic

<!-- shared: polygon_plastic -->

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

**Call:** `m.f64.polygonPlastic(vertices)` returns `Plastic`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `[number, number][]` | L | Corner pairs [x, y], in edge order. Either direction is accepted. The closing edge is automatic. | At least 3 pairs; finite coordinates; nonzero area. Self-intersection is not checked. |

**Result:** `Plastic`. Every field is `number`.

| Field | Unit | Meaning |
|---|---|---|
| `zpx`, `zpy` | L³ | Plastic section moduli. |
| `xPna`, `yPna` | L | Locations of the equal-area axes. |

**Errors:** There are fewer than 3 points (`too_few_vertices`), a coordinate is NaN or infinite (`invalid_input`), the area is 0 (`zero_area`), or a result is out of range (`out_of_range`). Correct the named input and retry. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.polygonPlastic([[0, 0], [40, 0], [40, 60], [0, 60]]);
console.log(s.zpx);
```

```text
36000
```

**Method:** It finds the equal-area lines, then takes the moment of each half about them.

### shift

<!-- shared: shift -->

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

**Call:** `m.f64.shift(moments, area, dx, dy)` returns `Moments`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `moments` | `Moments` | L⁴ | Fields ixx, iyy, ixy: second moments and product of inertia. | No value check; use finite physical moments. |
| `area` | `number` | L² | the area of the shape, in unit^2. | No value check; use a finite nonnegative area. |
| `dx` | `number` | L | dx. | Finite; can be negative. |
| `dy` | `number` | L | dy. | Finite; can be negative. |

`dx`, `dy`: the distance between the new axes and the centroid, in your length unit.

**Result:** `Moments`: `number` fields `ixx`, `iyy`, `ixy`, in L⁴. These are the second moments and product of inertia about the requested axes.

**Errors:** No input value check. Nonfinite values can produce nonfinite results; supply finite physical moments. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.shift({ ixx: 72, iyy: 32, ixy: 0 }, 24, 2, 3);
console.log(s.ixx);
```

```text
288
```

**Method:** It applies the parallel-axis rule: add area times the distance squared.

### rotate

<!-- shared: rotate -->

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

**Call:** `m.f64.rotate(moments, angle)` returns `Moments`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `moments` | `Moments` | L⁴ | Fields ixx, iyy, ixy: second moments and product of inertia. | No value check; use finite physical moments. |
| `angle` | `number` | rad | the turn of the axes, in radians, counterclockwise. | Finite. |

**Result:** `Moments`: `number` fields `ixx`, `iyy`, `ixy`, in L⁴. These are the second moments and product of inertia about the requested axes.

**Errors:** No input value check. Nonfinite values can produce nonfinite results; supply finite physical moments. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.rotate({ ixx: 72, iyy: 32, ixy: 0 }, 0.5);
console.log(s.ixx);
```

```text
62.8060461173628
```

**Method:** It applies the tensor rotation formulas.

### principal

<!-- shared: principal -->

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

**Call:** `m.f64.principal(moments)` returns `Principal`.
Use the same call on `m.f32` for single precision. All returned numeric values are JavaScript numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `moments` | `Moments` | L⁴ | Fields ixx, iyy, ixy: second moments and product of inertia. | No value check; use finite physical moments. |

**Result:** `Principal`: `number` fields `i1`, `i2` in L⁴ (largest and smallest moments), and `theta` in radians (angle of the axis of `i1`).

**Errors:** No input value check. Nonfinite values can produce nonfinite results; supply finite physical moments. The wrapper throws `SectionsError`. A malformed call can give `bad_call` or a native `TypeError`; use the stated argument types and count. A trap gives `WebAssembly.RuntimeError`; report the call.

**Example:**

```js
const s = m.f64.principal({ ixx: 72, iyy: 32, ixy: 0 });
console.log(s.i1);
```

```text
72
```

**Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

## Errors

A failed call throws `SectionsError`. It has the fields `status`, `code`, `input`, `reason` and `count`.

| Status | Code |
|---|---|
| 1 | `invalid_input` |
| 2 | `too_few_vertices` |
| 3 | `zero_area` |
| 4 | `out_of_range` |
| 5 | `null_pointer` |
| 6 | `panic` |
| 7 | `unknown_error` |
| 100 | `bad_call` |

Status 100 means an unknown function, a wrong argument count, an odd pair list, a bad `sides` value or part shape, or a list above 16777216 values. The `reason` field has the fault text. A Rust panic is a `WebAssembly.RuntimeError`.


Correct `input` using `reason`. `count` holds the observed count when available.
Use the imported `SectionsError` class in a catch block.
A malformed JavaScript object can also cause a native `TypeError`; use the stated types.

## Number types

Each number is a JavaScript `number`. `m.f64` uses 64-bit floating point.
`m.f32` rounds each float input to 32-bit inside the module and returns 32-bit values as JavaScript numbers.
Use `f64` when small differences matter. `sides` remains a whole number.
Use one length unit throughout: L means your chosen length unit.
L² is area, L³ is modulus, L⁴ is moment or torsion constant. Angles use radians.

## Accuracy

All 1338 recorded calls (669 for each precision) match the native Rust results bit for bit.
The largest difference in this comparison is 0 bits. This checks the binding, not exact real arithmetic.
The core is compared with independent 60-digit calculations. The largest recorded ratio is 0.2115
of its allowed error, for a polygon in single precision. Each case has a scale and an error limit.
See the [validation report](https://github.com/ricemath/ricemath-sections/blob/main/docs/validation-report.json).

## Release notes

### 0.1.1 — 2026-12-11

- `@ricemath/sections` is available on npm for JavaScript and TypeScript.
- It runs the calculations as WebAssembly.
- Results have the same bits as the Rust build for the same inputs.

See the [full release notes](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Technical notes

Not in this language: Composite::new, Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::add, Composite::section, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel

These Rust-only methods are not exposed by this binding. Shape calculations return their section directly.

Every calculation runs in `sections.wasm`. The wrapper moves numbers in and out; it uses no FFI.
Use one instance per thread. The type declarations are in `sections.d.ts`.
The raw `exports` field is for advanced use.
The [module notes](https://github.com/ricemath/ricemath-sections/blob/main/docs/wasm.md) describe the ABI, build and replay checks.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
