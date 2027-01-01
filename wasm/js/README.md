# @ricemath/sections, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sections/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sections/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sections/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sections/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

The package `@ricemath/sections` runs the library as a WebAssembly module (a small program that runs in Node and in the browser). It has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/sections
```

- Use Node 22 or later, or a browser that runs WebAssembly. The package works on every platform that runs these.
- The package is an ES module only. It has no runtime dependency.
- The import line is:

```js
import { load, SectionsError } from "@ricemath/sections";
```

## Quick start

### Get a result (Node)

This program makes a rectangle of width 100 and height 200 and prints three numbers. Use one length unit for all inputs.

```js
import { load } from "@ricemath/sections";

const m = await load(); // no argument: loads the packaged sections.wasm
const s = m.f64.rectangle(100, 200); // width 100, height 200
console.log(s.area); // 20000
console.log(s.ixx); // 66666666.666666664
console.log(s.zpx); // 1000000
```

### Show an error (Node)

A width of 0 is not valid. The call throws a `SectionsError`.

```js
import { load, SectionsError } from "@ricemath/sections";

const m = await load();
try {
  m.f64.rectangle(0, 200); // a width of 0 is not allowed
} catch (error) {
  if (!(error instanceof SectionsError)) throw error;
  console.log(error.code); // invalid_input
  console.log(error.input); // width
  console.log(error.reason); // must be finite and greater than 0
}
```

### In a browser

`load()` with no argument finds `sections.wasm` next to `sections.js`. In a browser it uses `fetch`. A bundler can move the .wasm file. Then pass the bytes or a compiled `WebAssembly.Module` to `load()`.

```js
import { load } from "@ricemath/sections";

const bytes = await (await fetch("/assets/sections.wasm")).arrayBuffer();
const m = await load(bytes); // or: await load(await WebAssembly.compile(bytes))
console.log(m.f64.circle(10).area);
```

## Functions

`load()` gives an object with `f64` (64-bit numbers) and `f32` (the module rounds each argument to 32 bits). Both have the same functions. In the examples below, `m` is the result of `await load()`. Lengths use one unit that you choose. Angles are in radians.

| Function | What it does |
|---|---|
| [`load`](#load) | Loads the WebAssembly module and gives the object with `f64` and `f32`. |
| [`call`](#call) | Calls a function by its module name with a flat list of numbers. |
| [`rectangle`](#rectangle) | Makes a solid rectangle. |
| [`circle`](#circle) | Makes a solid round bar. |
| [`hollowCircle`](#hollowcircle) | Makes a round pipe. |
| [`hollowRectangle`](#hollowrectangle) | Makes a rectangular tube with sharp corners. |
| [`hollowRectangleRounded`](#hollowrectanglerounded) | Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill. |
| [`ellipse`](#ellipse) | Makes a solid oval. |
| [`hollowEllipse`](#hollowellipse) | Makes an oval tube. |
| [`triangle`](#triangle) | Makes a triangle. |
| [`trapezoid`](#trapezoid) | Makes a trapezoid with two parallel edges. |
| [`regularPolygon`](#regularpolygon) | Makes a shape with equal sides and equal angles, such as a hexagon. |
| [`circularSector`](#circularsector) | Makes a pie slice of a disc. |
| [`circularSegment`](#circularsegment) | Makes the cap of a disc that a straight cut leaves. |
| [`semicircle`](#semicircle) | Makes a half disc. |
| [`iShape`](#ishape) | Makes an I beam whose top and bottom flanges can differ. |
| [`iShapeSymmetric`](#ishapesymmetric) | Makes an I beam with two equal flanges. |
| [`iShapeSymmetricFilleted`](#ishapesymmetricfilleted) | Makes an I beam with two equal flanges and root fillets. |
| [`iShapeSymmetricTapered`](#ishapesymmetrictapered) | Makes an equal-flange I beam whose flanges get thicker toward the web. |
| [`channel`](#channel) | Makes a C-shaped channel with two flanges on one side of the web. |
| [`channelFilleted`](#channelfilleted) | Makes a channel with rounded inside corners. |
| [`channelTapered`](#channeltapered) | Makes a channel whose flanges get thicker toward the web. |
| [`tee`](#tee) | Makes a T shape: one flange on top of a stem. |
| [`teeFilleted`](#teefilleted) | Makes a T shape with rounded inside corners. |
| [`angle`](#angle) | Makes an L-shaped angle with two legs that can differ. |
| [`angleFilleted`](#anglefilleted) | Makes an L-shaped angle with a rounded inside corner. |
| [`angleEqual`](#angleequal) | Makes an L-shaped angle with two equal legs. |
| [`zShape`](#zshape) | Makes a Z shape: two flanges that point to opposite sides of the web. |
| [`polygon`](#polygon) | Gives the section numbers of any flat shape that you describe by its corner points. |
| [`composite`](#parts-composite) | Gives the section numbers of all parts together. |
| [`torsionCircle`](#torsioncircle) | Tells you how well a solid round bar resists twisting. |
| [`torsionHollowCircle`](#torsionhollowcircle) | Tells you how well a round pipe resists twisting. |
| [`torsionEllipse`](#torsionellipse) | Tells you how well a solid oval bar resists twisting. |
| [`torsionEquilateralTriangle`](#torsionequilateraltriangle) | Tells you how well a bar with an equal-sided triangle section resists twisting. |
| [`torsionRectangle`](#torsionrectangle) | Tells you how well a solid rectangular bar resists twisting. |
| [`torsionThinWallClosed`](#torsionthinwallclosed) | Tells you how well a thin closed tube of any shape resists twisting. |
| [`torsionThinWallOpenApprox`](#torsionthinwallopenapprox) | Gives a close value for how well a thin open section resists twisting. |
| [`polygonPlastic`](#polygonplastic) | Gives the plastic section moduli and the two lines that split the area into equal halves. |
| [`femTorsionConstant`](#femtorsionconstant) | Finds the torsion constant of a meshed section. |
| [`femWarpingConstant`](#femwarpingconstant) | Finds the warping constant of a meshed section. |
| [`femShearCentre`](#femshearcentre) | Finds the shear centre of a meshed section. |
| [`femShearAreasPilkey`](#femshearareaspilkey) | Finds shear areas by the energy method. |
| [`femShearAreasCowper`](#femshearareascowper) | Finds shear areas by Cowper's definition. |
| [`shift`](#shift) | Moves second moments from the centroid to a parallel axis. |
| [`rotate`](#rotate) | Turns the axes by an angle and gives the new second moments. |
| [`principal`](#principal) | Finds the largest and smallest second moments and the angle of the largest. |

Some items of the Rust library have no function here, for example the getters of a shape and the batch functions. The list is in the Technical notes at the end of the page.

### `load`

- **In plain words:** Loads the module that does the work. Call it once, then keep the result.

- **Call:** `load(source?: BufferSource | WebAssembly.Module): Promise<Sections>`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | source | BufferSource or WebAssembly.Module, optional | none | The bytes or the compiled module of `sections.wasm`. | With no value, the packaged `sections.wasm` is loaded |

- **Result:** a promise of a `Sections` object with `version` (string, the library version), `exports` (the raw `WebAssembly.Exports`), `functionNames` (the names that `call` accepts), `f64` and `f32`.

- **Errors:** It rejects with the usual `WebAssembly` or `fetch` error when the bytes are not a valid module or the file is missing. Give valid bytes or the right path.

- **Example:**

  ```js
  console.log(m.version);
  console.log(m.functionNames.includes("rectangle"));
  ```

  ```text
  0.1.2
  true
  ```

- **Method:** It makes one instance of the module and wraps its numbered calls.

### `call`

- **In plain words:** Calls any function by its module name. Use it when you want raw numbers without a `Section` object.

- **Call:** `call(name: string, args: ArrayLike<number>): Float64Array`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | name | string | none | A name from `m.functionNames`, for example `"torsion_rectangle"`. | Must be a known name |
  | args | ArrayLike<number> | as the function | The arguments as one flat list, in the order of the function. A list of points is flat: `x1, y1, x2, y2, ...`. | At most 16777216 values |

- **Result:** a `Float64Array` with the result values. A shape gives its 24 section fields in the order of the field list above.

- **Errors:** It throws a `SectionsError` with code `bad_call` for an unknown name, a wrong number of arguments, an odd pair list or a list that is too long. It also throws the code of the function that fails, for example `invalid_input`. Correct the call.

- **Example:**

  ```js
  console.log(m.f64.call("torsion_rectangle", [100, 20])[0]);
  ```

  ```text
  233053.40335039108
  ```

- **Method:** It writes the arguments into the module, runs the numbered call and reads the result.

### `rectangle`

- **In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

- **Call:** `m.f64.rectangle(width: number, height: number): Section`. `m.f32.rectangle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | width | number | length | the size along x | a length. It must be a finite number greater than 0 |
  | height | number | length | the size along y | a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.rectangle(100, 200);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  20000 66666666.666666664 666666.6666666666
  ```

- **Method:** It checks the inputs and stores them.

### `circle`

- **In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

- **Call:** `m.f64.circle(diameter: number): Section`. `m.f32.circle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | diameter | number | length | the width of the circle | a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: diameter). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.circle(100);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  7853.981633974483 4908738.521234052 98174.77042468105
  ```

- **Method:** It checks the input and stores it.

### `hollowCircle`

- **In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

- **Call:** `m.f64.hollowCircle(diameter: number, thickness: number): Section`. `m.f32.hollowCircle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | diameter | number | length | the outer width | a length. It must be a finite number greater than 0 |
  | thickness | number | length | the wall | a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.hollowCircle(100, 5);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  1492.2565104551518 1688115.1774523905 33762.303549047814
  ```

- **Method:** It checks the inputs and stores them.

### `hollowRectangle`

- **In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

- **Call:** `m.f64.hollowRectangle(width: number, height: number, thickness: number): Section`. `m.f32.hollowRectangle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | width | number | length | the outer size along x | a length. It must be a finite number greater than 0 |
  | height | number | length | the outer size along y | a length. It must be a finite number greater than 0 |
  | thickness | number | length | the wall | a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.hollowRectangle(100, 200, 10);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  5600 27786666.666666668 277866.6666666667
  ```

- **Method:** It checks the inputs and stores them.

### `hollowRectangleRounded`

- **In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

- **Call:** `m.f64.hollowRectangleRounded(width: number, height: number, thickness: number, outerRadius: number): Section`. `m.f32.hollowRectangleRounded` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | width | number | length | the outer size along x | a length. It must be a finite number greater than 0 |
  | height | number | length | the outer size along y | a length. It must be a finite number greater than 0 |
  | thickness | number | length | the wall | less than `outerRadius`; a length. It must be a finite number greater than 0 |
  | outerRadius | number | length | the outer corner radius | at most half of `width` and of `height`; a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height, thickness, outerRadius). Also fails when the wall is not less than `outerRadius`, or when `outerRadius` is more than half of the width or of the height. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.hollowRectangleRounded(100, 200, 10, 20);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  5342.477796076938 25309667.619402017 253096.67619402017
  ```

- **Method:** It checks the inputs and stores them.

### `ellipse`

- **In plain words:** Makes a solid oval. Use it for an oval bar.

- **Call:** `m.f64.ellipse(width: number, height: number): Section`. `m.f32.ellipse` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | width | number | length | the full size along x | a length. It must be a finite number greater than 0 |
  | height | number | length | the full size along y | a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.ellipse(100, 60);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  4712.38898038469 1060287.5205865554 35342.917352885175
  ```

- **Method:** It checks the inputs and stores them.

### `hollowEllipse`

- **In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

- **Call:** `m.f64.hollowEllipse(width: number, height: number, innerWidth: number, innerHeight: number): Section`. `m.f32.hollowEllipse` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | width | number | length | the outer size along x | a length. It must be a finite number greater than 0 |
  | height | number | length | the outer size along y | a length. It must be a finite number greater than 0 |
  | innerWidth | number | length | the inner size along x | less than `width`; a length. It must be a finite number greater than 0 |
  | innerHeight | number | length | the inner size along y | less than `height`; a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.hollowEllipse(100, 60, 80, 40);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  2199.114857512855 808960.1082993717 26965.336943312388
  ```

- **Method:** It checks the inputs and stores them.

### `triangle`

- **In plain words:** Makes a triangle. Use it for a gusset or a wedge.

- **Call:** `m.f64.triangle(base: number, height: number, apexOffset: number): Section`. `m.f32.triangle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | base | number | length | the bottom edge | a length. It must be a finite number greater than 0 |
  | height | number | length | the height | a length. It must be a finite number greater than 0 |
  | apexOffset | number | none | the sideways position of the top point | any finite number |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.triangle(60, 80, 10);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  2400 853333.3333333334 16000.000000000002
  ```

- **Method:** It checks the inputs and stores them.

### `trapezoid`

- **In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

- **Call:** `m.f64.trapezoid(bottomWidth: number, topWidth: number, height: number): Section`. `m.f32.trapezoid` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | bottomWidth | number | length | the bottom edge | a length. It must be a finite number greater than 0 |
  | topWidth | number | length | the top edge | a length. It must be a finite number greater than 0 |
  | height | number | length | the height | a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: bottom_width, top_width, height). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.trapezoid(100, 60, 50);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  4000 815972.2222222222 30128.20512820513
  ```

- **Method:** It checks the inputs and stores them.

### `regularPolygon`

- **In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

- **Call:** `m.f64.regularPolygon(sides: number, circumradius: number): Section`. `m.f32.regularPolygon` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | sides | number | none | the number of sides, a whole number of 3 or more | none stated |
  | circumradius | number | length | the distance from the middle to a corner | a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.regularPolygon(6, 50);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  6495.190528383289 3382911.7335329633 78124.99999999999
  ```

- **Method:** It checks the inputs and stores them. For a large side count it uses closed forms.

### `circularSector`

- **In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

- **Call:** `m.f64.circularSector(radius: number, halfAngle: number): Section`. `m.f32.circularSector` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | radius | number | length | the radius | a length. It must be a finite number greater than 0 |
  | halfAngle | number | radians | half of the opening angle, in radians | greater than 0 and not more than pi |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.circularSector(50, 0.5);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  1250 161711.1676260014 8964.87976683708
  ```

- **Method:** It checks the inputs and stores them.

### `circularSegment`

- **In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

- **Call:** `m.f64.circularSegment(radius: number, halfAngle: number): Section`. `m.f32.circularSegment` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | radius | number | length | the radius | a length. It must be a finite number greater than 0 |
  | halfAngle | number | radians | half of the angle that the cut spans, in radians | greater than 0 and not more than pi |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.circularSegment(50, 0.5);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  198.1612689901294 510.46724415875633 139.50220043214313
  ```

- **Method:** It checks the inputs and stores them. The section step uses strip quadrature.

### `semicircle`

- **In plain words:** Makes a half disc. Use it for half of a round bar.

- **Call:** `m.f64.semicircle(diameter: number): Section`. `m.f32.semicircle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | diameter | number | length | the width of the full circle | a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: diameter). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.semicircle(100);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  3926.9908169872415 685981.0040404109 23835.883035734692
  ```

- **Method:** It checks the input and stores it.

### `iShape`

- **In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

- **Call:** `m.f64.iShape(depth: number, topWidth: number, topThickness: number, bottomWidth: number, bottomThickness: number, webThickness: number): Section`. `m.f32.iShape` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height | a length. It must be a finite number greater than 0 |
  | topWidth | number | length | the top flange width | a length. It must be a finite number greater than 0 |
  | topThickness | number | length | the top flange thickness | a length. It must be a finite number greater than 0 |
  | bottomWidth | number | length | the bottom flange width | a length. It must be a finite number greater than 0 |
  | bottomThickness | number | length | the bottom flange thickness | a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the web thickness | a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.iShape(300, 150, 15, 100, 10, 8);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  5450 75332363.3409786 634194.0609512775
  ```

- **Method:** It checks the inputs and stores them.

### `iShapeSymmetric`

- **In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

- **Call:** `m.f64.iShapeSymmetric(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number): Section`. `m.f32.iShapeSymmetric` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | flangeWidth | number | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | flangeThickness | number | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the thickness of the web | less than `flange_width`; a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.iShapeSymmetric(300, 150, 15, 8);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  6660 104584500 697230
  ```

- **Method:** It checks the inputs and stores them.

### `iShapeSymmetricFilleted`

- **Example:**

  ```js
  const s = m.f64.iShapeSymmetricFilleted(10, 6, 1, 0.5, 0.75);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  16.48285413235574 272.43497521870336 54.48699504374067
  ```

- **In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

- **Call:** `m.f64.iShapeSymmetricFilleted(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, rootRadius: number): Section`. `m.f32.iShapeSymmetricFilleted` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | flangeWidth | number | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | flangeThickness | number | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the thickness of the web | less than `flangeWidth`; a length. It must be a finite number greater than 0 |
  | rootRadius | number | length | the fillet radius at each root | a length. It must be a finite number greater than 0. It is at most `depth` minus twice `flangeThickness`, and at most `flangeWidth` minus `webThickness` |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flangeWidth, flangeThickness, webThickness, rootRadius). Also fails when `flangeThickness` is not less than half of `depth`, when `webThickness` is not less than `flangeWidth`, or when `rootRadius` is too large for the flange or the web. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.iShapeSymmetricFilleted(300, 150, 15, 8, 12);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  6783.6106578830695 106749359.62679675 711662.3975119784
  ```

- **Method:** It checks the inputs and stores them.

### `iShapeSymmetricTapered`

- **Example:**

  ```js
  const s = m.f64.iShapeSymmetricTapered(10, 6, 1, 0.5, 0.1);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  17.512500000000003 288.4432304687502 57.68864609375003
  ```

- **In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

- **Call:** `m.f64.iShapeSymmetricTapered(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, slope: number): Section`. `m.f32.iShapeSymmetricTapered` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | flangeWidth | number | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | flangeThickness | number | length | the thickness of a flange | less than half of `depth` (the thickness at the free edge); a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the thickness of the web | a length. It must be a finite number greater than 0 |
  | slope | number | none | how fast a flange thickens toward the web | a ratio. It must be a finite number of 0 or more. 0 gives the sharp shape |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flangeWidth, flangeThickness, webThickness, slope). Also fails when `slope` is not a finite number of 0 or more, or when twice the thickness at the root is not less than `depth`. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Method:** It checks the inputs and stores them.

### `channel`

- **In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

- **Call:** `m.f64.channel(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number): Section`. `m.f32.channel` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | flangeWidth | number | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | flangeThickness | number | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the thickness of the web | less than `flange_width`; a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.channel(200, 80, 12, 7);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  3152 20168362.666666668 201683.62666666668
  ```

- **Method:** It checks the inputs and stores them.

### `channelFilleted`

- **Example:**

  ```js
  const s = m.f64.channelFilleted(10, 6, 1, 0.5, 0.4);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  16.06867258771282 266.3839436402665 53.276788728053305
  ```

- **In plain words:** Makes a channel with two rounded inside corners.

- **Call:** `m.f64.channelFilleted(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, rootRadius: number): Section`. `m.f32.channelFilleted` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | flangeWidth | number | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | flangeThickness | number | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the thickness of the web | a length. It must be a finite number greater than 0 |
  | rootRadius | number | length | the fillet radius at each root | a length. It must be a finite number greater than 0. It must fit inside the clear flange overhang and the clear web height |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flangeWidth, flangeThickness, webThickness, rootRadius). Also fails when `rootRadius` is too large for the flange or the web. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Method:** It checks the inputs and stores them.

### `channelTapered`

- **Example:**

  ```js
  const s = m.f64.channelTapered(10, 6, 1, 0.5, 0.1);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  19.025000000000002 309.4491770833334 61.88983541666666
  ```

- **In plain words:** Makes a channel with flanges that thicken toward the web.

- **Call:** `m.f64.channelTapered(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, slope: number): Section`. `m.f32.channelTapered` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | flangeWidth | number | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | flangeThickness | number | length | the thickness of a flange | less than half of `depth` (the thickness at the free edge); a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the thickness of the web | a length. It must be a finite number greater than 0 |
  | slope | number | none | how fast a flange thickens toward the web | a ratio. It must be a finite number of 0 or more. 0 gives the sharp shape |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flangeWidth, flangeThickness, webThickness, slope). Also fails when `slope` is not a finite number of 0 or more, or when twice the thickness at the root is not less than `depth`. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Method:** It checks the inputs and stores them.

### `tee`

- **In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

- **Call:** `m.f64.tee(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number): Section`. `m.f32.tee` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | flangeWidth | number | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | flangeThickness | number | length | the thickness of a flange | less than `depth`; a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the thickness of the web | less than `flange_width`; a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.tee(200, 80, 12, 7);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  2276 9438369.527826596 147888.75533770263
  ```

- **Method:** It checks the inputs and stores them. The depth includes the flange.

### `teeFilleted`

- **Example:**

  ```js
  const s = m.f64.teeFilleted(10, 6, 1, 0.5, 0.4);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  10.568672587712818 95.32575765536345 36.20749912647753
  ```

- **In plain words:** Makes a tee with two rounded corners below the flange.

- **Call:** `m.f64.teeFilleted(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, rootRadius: number): Section`. `m.f32.teeFilleted` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | flangeWidth | number | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | flangeThickness | number | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the thickness of the web | a length. It must be a finite number greater than 0 |
  | rootRadius | number | length | the fillet radius at each root | a length. It must be a finite number greater than 0. It must fit inside the clear flange overhang and the clear stem height |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flangeWidth, flangeThickness, webThickness, rootRadius). Also fails when `rootRadius` is too large for the flange or the stem. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Method:** It checks the inputs and stores them.

### `angle`

- **In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

- **Call:** `m.f64.angle(legX: number, legY: number, thickness: number): Section`. `m.f32.angle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | legX | number | length | the length of the leg along x, with the corner | a length. It must be a finite number greater than 0 |
  | legY | number | length | the length of the leg along y, with the corner | a length. It must be a finite number greater than 0 |
  | thickness | number | length | the thickness of both legs | less than both legs; a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.angle(100, 75, 8);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  1336 656122.6387225548 11725.879465639324
  ```

- **Method:** It checks the inputs and stores them.

### `angleFilleted`

- **Example:**

  ```js
  const s = m.f64.angleFilleted(6, 10, 0.5, 0.4);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  7.784336293856408 82.00826869184138 12.244600858058146
  ```

- **In plain words:** Makes an angle with one rounded inside corner.

- **Call:** `m.f64.angleFilleted(legX: number, legY: number, thickness: number, rootRadius: number): Section`. `m.f32.angleFilleted` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | legX | number | length | the length of the leg along x | a length. It must be a finite number greater than 0 |
  | legY | number | length | the length of the leg along y | a length. It must be a finite number greater than 0 |
  | thickness | number | length | the thickness of both legs | a length. It must be a finite number greater than 0 |
  | rootRadius | number | length | the fillet radius at each root | a length. It must be a finite number greater than 0. It must fit inside the clear length of each leg |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: legX, legY, thickness, rootRadius). Also fails when `rootRadius` is too large for a leg. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Method:** It checks the inputs and stores them.

### `angleEqual`

- **In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:** `m.f64.angleEqual(leg: number, thickness: number): Section`. `m.f32.angleEqual` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | leg | number | length | the length of each leg, with the corner | a length. It must be a finite number greater than 0 |
  | thickness | number | length | the thickness | less than `leg`; a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.angleEqual(80, 8);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  1216 737297.9649122807 12923.119311193112
  ```

- **Method:** It checks the inputs and stores them.

### `zShape`

- **In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

- **Call:** `m.f64.zShape(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number): Section`. `m.f32.zShape` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | depth | number | length | the total height, with both flanges | a length. It must be a finite number greater than 0 |
  | flangeWidth | number | length | the width of the flange, with the web | a length. It must be a finite number greater than 0 |
  | flangeThickness | number | length | the thickness of a flange | less than half of `depth`; a length. It must be a finite number greater than 0 |
  | webThickness | number | length | the thickness of the web | less than `flange_width`; a length. It must be a finite number greater than 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.zShape(200, 80, 12, 7);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  3152 20168362.666666664 201683.62666666665
  ```

- **Method:** It checks the inputs and stores them.

### `polygon`

- **In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:** `m.f64.polygon(vertices: [number, number][]): Section`. `m.f32.polygon` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | vertices | [number, number][] | length | a list of at least 3 corner points `[x, y]`, in one length unit | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** There are fewer than 3 points (`too_few_vertices`), a coordinate is NaN or infinite (`invalid_input`), the area is 0 (`zero_area`), or a result is out of range (`out_of_range`). The library does not check that the edges cross. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.polygon([[0, 0], [4, 0], [4, 6], [0, 6]]);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  24 72 24
  ```

- **Method:** It applies Green's theorem to the edges.

### Parts: `composite`

- **In plain words:** Gives the section numbers of all parts together.

- **Call:** `m.f64.composite(parts: Part[]): Section`. `m.f32.composite` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | parts | Part[] | none | The parts of the section, at least one. | Each part is an object with the fields below |

    The fields of a `Part`:

    | Field | Type | Unit | Meaning | Limits |
    |---|---|---|---|---|
    | `shape` | string | none | The name of a shape function, for example `"rectangle"` or `"i_shape"`. | One of the 19 shape names |
    | `params` | number[] | length | The arguments of that shape function, in their order. | At most 6 values |
    | `dx`, `dy` | number | length | How far the part moves along x and y. | Finite |
    | `angle` | number | radians | The turn of the part, counterclockwise. | Finite |
    | `weight` | number | none | 1 for solid, -1 for a hole, or a ratio for another material. | Finite and not 0 |

- **Result:** a frozen `Section` object of `number` fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`, `theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`, `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`. `area` is in length^2. `cx` and `cy` are lengths. `ixx`, `iyy`, `ixy`, `polar`, `i1` and `i2` are in length^4. `theta` is in radians. `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom` and `c_top` are lengths. `zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx` and `zpy` are in length^3. `zpx` and `zpy` are `null` where the library has no closed form.

- **Errors:** There is no part, or the weighted area is not greater than 0 (`zero_area`); or a result is out of range, or the centroid is outside the box of the parts (`out_of_range`). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const s = m.f64.composite([
    { shape: "rectangle", params: [100, 10], dx: 0, dy: 0, angle: 0, weight: 1 },
    { shape: "circle", params: [4], dx: 50, dy: 5, angle: 0, weight: -1 },
  ]);
  console.log(s.area, s.ixx, s.zx_top);
  ```

  ```text
  987.4336293856409 8269.86178695672 1645.595424957243
  ```

- **Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

### `torsionCircle`

- **In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:** `m.f64.torsionCircle(diameter: number): number`. `m.f32.torsionCircle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | diameter | number | length | the width of the bar | a length. It must be a finite number greater than 0 |

- **Result:** a `number`: the torsion constant, in length^4.

- **Errors:** `diameter` is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  console.log(m.f64.torsionCircle(100));
  ```

  ```text
  9817477.042468105
  ```

- **Method:** It uses the exact formula for a circle.

### `torsionHollowCircle`

- **In plain words:** Tells you how well a round pipe resists twisting.

- **Call:** `m.f64.torsionHollowCircle(diameter: number, thickness: number): number`. `m.f32.torsionHollowCircle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | diameter | number | length | the outer width | a length. It must be a finite number greater than 0 |
  | thickness | number | length | the wall | less than half of `diameter`; a length. It must be a finite number greater than 0 |

- **Result:** a `number`: the torsion constant, in length^4.

- **Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`invalid_input`), or the result is out of range (`out_of_range`). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  console.log(m.f64.torsionHollowCircle(100, 5));
  ```

  ```text
  3376230.354904781
  ```

- **Method:** It uses the exact formula for a ring.

### `torsionEllipse`

- **In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:** `m.f64.torsionEllipse(width: number, height: number): number`. `m.f32.torsionEllipse` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | width | number | length | the full size along x | a length. It must be a finite number greater than 0 |
  | height | number | length | the full size along y | a length. It must be a finite number greater than 0 |

- **Result:** a `number`: the torsion constant, in length^4.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  console.log(m.f64.torsionEllipse(100, 60));
  ```

  ```text
  3118492.707607515
  ```

- **Method:** It uses the exact formula for an ellipse.

### `torsionEquilateralTriangle`

- **In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:** `m.f64.torsionEquilateralTriangle(side: number): number`. `m.f32.torsionEquilateralTriangle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | side | number | length | the length of one side | a length. It must be a finite number greater than 0 |

- **Result:** a `number`: the torsion constant, in length^4.

- **Errors:** `side` is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  console.log(m.f64.torsionEquilateralTriangle(60));
  ```

  ```text
  280592.2308261581
  ```

- **Method:** It uses the exact formula for an equilateral triangle.

### `torsionRectangle`

- **In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:** `m.f64.torsionRectangle(width: number, height: number): number`. `m.f32.torsionRectangle` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | width | number | length | one side | a length. It must be a finite number greater than 0 |
  | height | number | length | the other side | a length. It must be a finite number greater than 0 |

- **Result:** a `number`: the torsion constant, in length^4.

- **Errors:** An input is not a finite number greater than 0 (`invalid_input`), or the result is out of range (`out_of_range`). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  console.log(m.f64.torsionRectangle(100, 20));
  ```

  ```text
  233053.40335039108
  ```

- **Method:** It sums an exact series.

### `torsionThinWallClosed`

- **In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:** `m.f64.torsionThinWallClosed(enclosedArea: number, segments: [number, number][]): number`. `m.f32.torsionThinWallClosed` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | enclosedArea | number | length^2 | the area inside the wall midline, in unit^2 | finite and greater than 0 |
  | segments | [number, number][] | length | a list of `[length, thickness]` pairs for the wall pieces, in your length unit | The list must not be empty. Each number is finite and greater than 0 |

- **Result:** a `number`: the torsion constant, in length^4.

- **Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`invalid_input`), or the result is not finite or is 0 (`out_of_range`). The library does not check that the wall is thin or closed. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  console.log(m.f64.torsionThinWallClosed(10000, [[400, 5]]));
  ```

  ```text
  5000000
  ```

- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `torsionThinWallOpenApprox`

- **In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:** `m.f64.torsionThinWallOpenApprox(segments: [number, number][]): number`. `m.f32.torsionThinWallOpenApprox` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | segments | [number, number][] | length | a list of `[length, thickness]` pairs for the strips, in your length unit | The list must not be empty. Each number is finite and greater than 0 |

- **Result:** a `number`: the torsion constant, in length^4.

- **Errors:** `segments` is empty or holds a bad number (`invalid_input`), or the result is not finite or is 0 (`out_of_range`). The library does not check that the strips are thin. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  console.log(m.f64.torsionThinWallOpenApprox([[100, 5], [50, 5]]));
  ```

  ```text
  6250
  ```

- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

### `polygonPlastic`

- **In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:** `m.f64.polygonPlastic(vertices: [number, number][]): Plastic`. `m.f32.polygonPlastic` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | vertices | [number, number][] | length | a list of at least 3 corner points `[x, y]`, in one length unit | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite |

- **Result:** a `Plastic` object with the fields `zpx` and `zpy` (plastic section moduli, length^3) and `xPna` and `yPna` (the position of the plastic neutral axis, length).

- **Errors:** There are fewer than 3 points (`too_few_vertices`), a coordinate is NaN or infinite (`invalid_input`), the area is 0 (`zero_area`), or a result is out of range (`out_of_range`). The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const p = m.f64.polygonPlastic([[0, 0], [4, 0], [4, 6], [0, 6]]);
  console.log(p.zpx, p.zpy, p.xPna, p.yPna);
  ```

  ```text
  36 24 2 3
  ```

- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `femTorsionConstant`

- **In plain words:** Finds the torsion constant of any section that you describe with a mesh of triangles.

- **Call:** `m.f64.femTorsionConstant(nodes: [number, number][], triangles: [number, number, number][]): number`. `m.f32` has the same call.

- **Inputs:** `nodes` is a list of points `[x, y]`. `triangles` is a list of triples of node indices.

- **Result:** a `number`: the torsion constant J, in length^4. A finer mesh gives a more accurate value.

- **Errors:** A bad mesh throws a `SectionsError`.

- **Example:**

  ```js
  const nodes = [[0, 0], [1, 0], [1, 1], [0, 1], [0.5, 0.5]];
  const triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
  console.log(m.f64.femTorsionConstant(nodes, triangles).toFixed(6));
  ```

  ```text
  0.166667
  ```

- **Method:** Linear triangle finite elements for the warping function.

### `femWarpingConstant`

- **In plain words:** Finds the warping constant of a meshed section.

- **Call:** `m.f64.femWarpingConstant(nodes: [number, number][], triangles: [number, number, number][]): number`. `m.f32` has the same call.

- **Inputs:** The mesh, as for `femTorsionConstant`.

- **Result:** a `number`: the warping constant Cw, in length^6.

- **Errors:** A bad mesh throws a `SectionsError`.

This mesh is too coarse to show warping, so the value is 0.

- **Example:**

  ```js
  const nodes = [[0, 0], [1, 0], [1, 1], [0, 1], [0.5, 0.5]];
  const triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
  console.log(m.f64.femWarpingConstant(nodes, triangles).toFixed(6));
  ```

  ```text
  0.000000
  ```

- **Method:** It integrates the square of the warping function about the shear centre.

### `femShearCentre`

- **In plain words:** Finds the shear centre of a meshed section.

- **Call:** `m.f64.femShearCentre(nodes: [number, number][], triangles: [number, number, number][]): ShearCentre`. `m.f32` has the same call.

- **Inputs:** The mesh, as for `femTorsionConstant`.

- **Result:** a `ShearCentre` object with the two coordinates of the point.

- **Errors:** A bad mesh throws a `SectionsError`.

- **Example:**

  ```js
  const nodes = [[0, 0], [1, 0], [1, 1], [0, 1], [0.5, 0.5]];
  const triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
  console.log(Object.values(m.f64.femShearCentre(nodes, triangles)).map((v) => v.toFixed(6)).join(" "));
  ```

  ```text
  0.500000 0.500000
  ```

- **Method:** Trefftz's definition, from the warping function.

### `femShearAreasPilkey`

- **In plain words:** Finds the shear areas of a meshed section by the energy method.

- **Call:** `m.f64.femShearAreasPilkey(nodes: [number, number][], triangles: [number, number, number][], poissonRatio: number): ShearAreas`. `m.f32` has the same call.

- **Inputs:** The mesh, as for `femTorsionConstant`, and Poisson's ratio, above -1 and at most 0.5.

- **Result:** a `ShearAreas` object with the fields `asy`, `asz`, `ky` and `kz`.

- **Errors:** A bad mesh or Poisson's ratio throws a `SectionsError`.

- **Example:**

  ```js
  const nodes = [[0, 0], [1, 0], [1, 1], [0, 1], [0.5, 0.5]];
  const triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
  console.log(Object.values(m.f64.femShearAreasPilkey(nodes, triangles, 0.3)).map((v) => v.toFixed(6)).join(" "));
  ```

  ```text
  0.989461 0.989461 0.989461 0.989461
  ```

- **Method:** The energy method (Pilkey).

### `femShearAreasCowper`

- **In plain words:** Finds the shear areas of a meshed section by Cowper's definition.

- **Call:** `m.f64.femShearAreasCowper(nodes: [number, number][], triangles: [number, number, number][], poissonRatio: number): ShearAreas`. `m.f32` has the same call.

- **Inputs:** As for `femShearAreasPilkey`.

- **Result:** As for `femShearAreasPilkey`.

- **Errors:** As for `femShearAreasPilkey`.

- **Example:**

  ```js
  const nodes = [[0, 0], [1, 0], [1, 1], [0, 1], [0.5, 0.5]];
  const triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
  console.log(Object.values(m.f64.femShearAreasCowper(nodes, triangles, 0.3)).map((v) => v.toFixed(6)).join(" "));
  ```

  ```text
  1.000000 1.000000 1.000000 1.000000
  ```

- **Method:** Cowper (1966).

### `shift`

- **In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:** `m.f64.shift(moments: Moments, area: number, dx: number, dy: number): Moments`. `m.f32.shift` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | moments | Moments | length^4 | The second moments `ixx`, `iyy` and `ixy`, as an object. | Finite numbers (not checked) |
  | area | number | length^2 | the area of the shape, in unit^2 | none stated |
  | dx | number | length | the distance between the new axes and the centroid, in your length unit | none stated |
  | dy | number | length | the distance between the new axes and the centroid, in your length unit | none stated |

- **Result:** a `Moments` object with the fields `ixx`, `iyy` and `ixy`, in length^4.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const r = m.f64.shift({ ixx: 1000, iyy: 2000, ixy: 300 }, 100, 3, 4);
  console.log(r.ixx, r.iyy, r.ixy);
  ```

  ```text
  2600 2900 1500
  ```

- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `rotate`

- **In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:** `m.f64.rotate(moments: Moments, angle: number): Moments`. `m.f32.rotate` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | moments | Moments | length^4 | The second moments `ixx`, `iyy` and `ixy`, as an object. | Finite numbers (not checked) |
  | angle | number | radians | the turn of the axes, in radians, counterclockwise | none stated |

- **Result:** a `Moments` object with the fields `ixx`, `iyy` and `ixy`, in length^4.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const r = m.f64.rotate({ ixx: 1000, iyy: 2000, ixy: 300 }, 0.5);
  console.log(r.ixx, r.iyy, r.ixy);
  ```

  ```text
  977.4075516235612 2022.5924483764388 -258.6448006435063
  ```

- **Method:** It applies the tensor rotation formulas.

### `principal`

- **In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:** `m.f64.principal(moments: Moments): Principal`. `m.f32.principal` takes the same arguments, rounds each one to single precision (f32) and gives f32 values as JavaScript numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | moments | Moments | length^4 | The second moments `ixx`, `iyy` and `ixy`, as an object. | Finite numbers (not checked) |

- **Result:** a `Principal` object with the fields `i1` and `i2` (the principal second moments, length^4) and `theta` (the angle of the axis of `i1`, in radians).

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. The call throws a `SectionsError`; read its `code`, `input` and `reason`. Correct the input that `input` names.

- **Example:**

  ```js
  const r = m.f64.principal({ ixx: 1000, iyy: 2000, ixy: 300 });
  console.log(r.i1, r.i2, r.theta);
  ```

  ```text
  2083.0951894845302 916.90481051547 -1.3005865766596045
  ```

- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

## Errors

A failed call throws a `SectionsError`. It is a subclass of `Error`. It has these fields:

- `status`: a number, see the table.
- `code`: the name of the status, a string.
- `input`: the name of the input that is wrong, or an empty string.
- `reason`: the text that says what is wrong.
- `count`: the number of values that the call found, or 0.

| Status | Code | Cause |
|---|---|---|
| 1 | `invalid_input` | An input is NaN, infinite, not positive or out of its limits. |
| 2 | `too_few_vertices` | A polygon has fewer than 3 points. |
| 3 | `zero_area` | The area is 0, or a composite has no area. |
| 4 | `out_of_range` | A result is not finite, or too small for the number type. |
| 5 | `null_pointer` | The module found a null pointer. A user of this package does not see it. |
| 6 | `panic` | The module stopped on an internal fault. |
| 7 | `unknown_error` | The module gave an error that has no name. |
| 100 | `bad_call` | An unknown function, a wrong argument count, an odd pair list, a bad `sides` value or part shape, or a list above 16777216 values. |

The constants are in the exported object `STATUS` of the module, for example `STATUS.INVALID_INPUT`. A Rust panic is a `WebAssembly.RuntimeError`, not a `SectionsError`. Check an error with `error instanceof SectionsError`.

## Number types

Plain calls in `m.f64` take JavaScript numbers. Existing `m.f32` calls keep their names.
Generated `nameF32` calls in either namespace round each real input with `Math.fround`
and run the single precision calculation. Results are JavaScript numbers with single
precision values. A finite input above the single precision range throws `RangeError`.

`nameRatio` accepts a `bigint` or `{ num, den }` with `bigint` parts for each real input.
You can mix these inputs, including the fields of a moments record. Each part must fit
in a signed 64-bit integer. A zero denominator throws `RangeError`. A bare integer
that cannot be held exactly by a JavaScript number, such as `2n ** 53n + 1n`, also
throws `RangeError`. A fraction is rounded once to a number before the calculation.
All ratio results in the current inventory are rounded numbers or records of numbers;
there are no exact-result forms in this inventory. `nameI64` accepts only `bigint`
inputs and applies the same range and precision checks. These forms always use the
64-bit calculation, including when called through `m.f32`.

```js
console.log(m.f64.torsionCircle(2)); // 1.5707963267948966
console.log(m.f64.torsionCircleF32(2)); // 1.5707963705062866
console.log(m.f64.torsionCircleRatio({ num: 2n, den: 1n })); // 1.5707963267948966
console.log(m.f64.torsionCircleI64(2n)); // 1.5707963267948966
```

The existing shape constructors have their existing `m.f32` form. They have no ratio
or integer suffix because the shared inventory has no constructor rows. For indexed
functions whose ratio or integer column is `-`, that form does not exist here:
`polygon`, `polygon_plastic`, `torsion_thin_wall_open_approx`, the five `fem` functions,
and `principal`. Their input records, meshes or work buffers have no such form in the
shared inventory. The following indexed forms also have no wrapper:

<!-- number-forms:begin -->
- `polygon_batch`: no existing JavaScript binding; its Rust API uses slices and output buffers.
- `rectangle_batch`: no existing JavaScript binding; its Rust API uses slices and output buffers.
- `torsion_thin_wall_closed`: ratio and integer forms are absent because input arrays need conversion buffers; this binding retains its existing float forms.
<!-- number-forms:end -->

## Accuracy

The results were compared with reference values that were calculated with 60 digits. The comparison has 669 rows for `f64` and 669 rows for `f32`, in 29 sets. The largest error is 0.1788 of the allowed error for `f64` and 0.2115 for `f32`. An error of 1 would be at the limit.

The package also runs the same 1338 rows through the WebAssembly module. Each result has the same bits as the Rust result. The functions give geometry only. They do not check a design.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

### JavaScript 0.1.1 - 2026-12-11

- The JavaScript and TypeScript package is `@ricemath/sections` on npm. It runs the library as a WebAssembly module.
- The results have the same bits as the Rust build on the same inputs.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Technical notes

- Every number comes from the packaged `sections.wasm` file. The JavaScript wrapper only moves numbers in and out. It computes nothing.
- The full binding document is [docs/wasm.md](https://github.com/ricemath/ricemath-sections/blob/main/docs/wasm.md). It describes the exports and the call order.
- Each page example is run by `wasm/tests/readme.mjs` and `wasm/tests/readme_examples.mjs`. They compare the printed result with the block after the example.
- The gate replays the recorded rows with `wasm/tests/replay.mjs`.
Not in this language: Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::new, Composite::add, Composite::section, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel

### Numbers with an uncertainty

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

Plain calls do not change. Use this part only when you have a measured number with a standard deviation.

A plain call and an uncertain call, side by side. The uncertain call takes one `{ value, stdDev }` record for each input, in the same order. The result has the same value bits, a `stdDev`, a `gradient` and a `warnings` array. A plain number and a record can be mixed.

```js
const plain = m.f64.torsionCircle(10); // a number
const measured = m.f64.torsionCircle({ value: 10, stdDev: 0.1 }); // { value, stdDev, gradient, warnings, unavailable }
```

The inputs count as independent. If they are linked, use `gradient` (the partial derivatives, one for each input) with your own correlation matrix: variance = sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. A `stdDev` of 0 is an exact input. A `stdDev` that is negative, infinite or NaN throws an error that names `stdDev`.

When an input is within 2 standard deviations of its limit, the result is complete, `warnings` names the input and `console.warn` prints it. An output that has no correct `stdDev` is `null`, and `unavailable` maps its name to the reason. An `Uncertain` object of the RiceMath uncertain library gives an error, because its correlations would be lost.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
