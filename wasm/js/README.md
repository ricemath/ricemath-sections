# @ricemath/sections

This package calculates the geometric properties of cross sections: area, centroid, second moments, section moduli and more. Every number comes from the packaged `sections.wasm` file. The JavaScript wrapper only moves numbers in and out. It computes nothing.

## Install

```sh
npm install @ricemath/sections
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, SectionsError } from "@ricemath/sections";

const m = await load(); // no argument: loads the packaged sections.wasm
const s = m.f64.rectangle(4, 6);
console.log(s.area, s.cx, s.ixx); // 24 2 72
console.log(m.f64.torsionRectangle(4, 6) > 0); // true
try {
  m.f64.rectangle(-1, 6);
} catch (error) {
  if (error instanceof SectionsError) console.log(error.code); // invalid_input
}
```

## Example (browser)

`load()` with no argument finds `sections.wasm` next to `sections.js`. In a browser it uses `fetch`.
A bundler can move the .wasm file. In that case, pass the bytes or a compiled `WebAssembly.Module` to `load()`.

```js
import { load } from "@ricemath/sections";

const bytes = await (await fetch("/assets/sections.wasm")).arrayBuffer();
const m = await load(bytes); // or: await load(await WebAssembly.compile(bytes))
console.log(m.f64.circle(10).area);
```

## Functions

Both `m.f64` and `m.f32` have the same members. A shape function returns a frozen `Section` object.

| Function or group | What it does |
|---|---|
| `call(name, args)` | Calls a function by name with a flat list of numbers. Returns a `Float64Array`. |
| `rectangle`, `circle`, `hollowCircle`, `hollowRectangle`, `ellipse`, `hollowEllipse` | Solid and hollow round and rectangular shapes. |
| `triangle`, `trapezoid`, `regularPolygon`, `semicircle`, `circularSector`, `circularSegment` | Other basic shapes. |
| `iShape`, `iShapeSymmetric`, `channel`, `tee`, `angle`, `angleEqual`, `zShape` | Rolled and built-up profiles. |
| `polygon(vertices)` | Section of a closed polygon. |
| `composite(parts)` | Section of parts with offset, angle and weight. A negative weight makes a hole. |
| `torsionCircle`, `torsionHollowCircle`, `torsionEllipse`, `torsionEquilateralTriangle`, `torsionRectangle` | Torsion constant of a shape. |
| `torsionThinWallClosed`, `torsionThinWallOpenApprox` | Torsion constant of thin walls. |
| `polygonPlastic(vertices)` | Plastic moduli and neutral axis of a polygon. |
| `shift`, `rotate`, `principal` | Move or turn second moments, and find the principal values. |

The `load()` result also has `version`, `exports` and `functionNames`.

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

## Numbers and accuracy

Each number is a JavaScript number. The `f64` object uses 64-bit floats. The `f32` object rounds each argument to f32 in the module and gives f32 values as JavaScript numbers.
There is one length unit, as in the Rust crate. Angles are in radians.
`zpx` and `zpy` are `null` where the crate has no closed form.
The package replays 1338 recorded fixture rows (669 for `f64`, 669 for `f32`) with equal bits.
The functions give geometry only, not a design. Use one instance per thread.

## Documentation

The full API is in [docs/wasm.md](https://github.com/ricemath/ricemath-sections/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
