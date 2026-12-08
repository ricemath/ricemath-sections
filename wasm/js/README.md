# @ricemath/sections

Geometric cross-section properties (area, centroid, second moments, section moduli and more) from the
ricemath-sections Rust crate, compiled to one WebAssembly module with a small JavaScript wrapper. The
module imports nothing; the wrapper only moves numbers in and out and computes nothing.

## Install

```sh
npm install @ricemath/sections
```

Node 22 or later. In a browser, `load()` fetches `sections.wasm` next to `sections.js`.

## Example (Node)

```js
import { load, SectionsError } from "@ricemath/sections";

const m = await load(); // no argument: loads the packaged sections.wasm
const s = m.f64.rectangle(4, 6);
console.log(s.area, s.cx, s.ixx); // 24 2 72
try {
  m.f64.rectangle(-1, 6);
} catch (error) {
  if (error instanceof SectionsError) console.log(error.code);
}
```

`load(bytes)` still accepts module bytes or a compiled `WebAssembly.Module` that you built yourself.

The full API, the error records and the f32 functions are described in
[docs/wasm.md](https://github.com/ricemath/ricemath-sections-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
