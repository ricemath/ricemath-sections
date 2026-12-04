# Excel Office.js add-in

## Status

Nothing is published: no AppSource listing or npm release. The Office.js add-in, metadata, shared runtime, build, and checked Node example are present. The native XLL chain follows separately. Node checks need no Excel host and do not prove installation or operation inside Excel.

## Functions

Use the `SECTIONS` namespace, for example `=SECTIONS.TORSION_CIRCLE(2)`. Calculations use double precision (`f64`) only, through the same Rust geometry as the [WebAssembly wrapper](wasm.md). There is no runtime npm dependency. Standard shape constructors and composites are deferred.

Give all lengths in one unit `L`: areas use L², moduli L³, second moments and torsion constants L⁴, and angles radians. No unit conversion occurs. Unless stated otherwise, dimensions must be finite and positive. Ranges are numeric matrices; array constants below use commas for columns and semicolons for rows. Formula separators depend on locale.

| Excel name / ID | Arguments, units, and ranges | Rust function |
|---|---|---|
| `SECTIONS.TORSION_CIRCLE` | `diameter` (L), positive; returns J (L⁴). | `torsion::torsion_circle` |
| `SECTIONS.TORSION_HOLLOW_CIRCLE` | `diameter`, `thickness` (L), positive; `thickness < diameter/2`; returns J (L⁴). | `torsion::torsion_hollow_circle` |
| `SECTIONS.TORSION_ELLIPSE` | `width`, `height` (L), positive full axes; returns J (L⁴). | `torsion::torsion_ellipse` |
| `SECTIONS.TORSION_EQUILATERAL_TRIANGLE` | `side` (L), positive; returns J (L⁴). | `torsion::torsion_equilateral_triangle` |
| `SECTIONS.TORSION_RECTANGLE` | `width`, `height` (L), positive; exact series, returns J (L⁴). | `torsion::torsion_rectangle` |
| `SECTIONS.TORSION_THIN_WALL_CLOSED` | `enclosed_area` (L²), positive wall mid-line area; `segments`, nonempty two-column rows `[length, thickness]` (L), finite and positive; returns J (L⁴). Thinness and closure are assumed. | `torsion::torsion_thin_wall_closed` |
| `SECTIONS.TORSION_THIN_WALL_OPEN_APPROX` | `segments`, nonempty two-column rows `[length, thickness]` (L), finite and positive; returns approximate J (L⁴). Thinness is assumed. | `torsion::torsion_thin_wall_open_approx` |
| `SECTIONS.SHIFT` | `m`, exactly one row `[ixx, iyy, ixy]` (L⁴); `area` (L²), positive recommended; signed `dx`, `dy` (L). Finite values recommended; numerical ranges unchecked. Returns one row `[ixx, iyy, ixy]` (L⁴). | `transform::shift` |
| `SECTIONS.ROTATE` | `m`, exactly one row `[ixx, iyy, ixy]` (L⁴); `angle` (rad), counterclockwise axis turn. Finite values recommended; numerical ranges unchecked. Returns one row `[ixx, iyy, ixy]` (L⁴). | `transform::rotate` |
| `SECTIONS.PRINCIPAL` | `m`, exactly one row `[ixx, iyy, ixy]` (L⁴). Finite values recommended; numerical ranges unchecked. Returns one row `[i1, i2, theta]`: moments (L⁴) and angle (rad), `theta` in (-pi/2, pi/2]. | `transform::principal` |
| `SECTIONS.POLYGON_PLASTIC` | `vertices`, at least three finite two-column `[x, y]` rows (L), a simple boundary with nonzero area; either winding. Returns one row `[zpx, zpy, x_pna, y_pna]`: moduli (L³), equal-area axes (L). | `plastic::polygon_plastic` |
| `SECTIONS.POLYGON` | `vertices`, at least three finite two-column `[x, y]` rows (L), a simple boundary with nonzero area; either winding. Returns the 24-field row below. | `polygon::polygon` |


Polygon closing edges are implied; either winding is accepted and self-intersection is unchecked. Array results spill horizontally. `POLYGON` returns these 24 fields in order:

| Fields | Unit |
|---|---|
| `area` | L² |
| `cx`, `cy` | L |
| `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` | L⁴ |
| `theta` | rad |
| `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top` | L |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ |
| `zpx`, `zpy` | blank strings; use `POLYGON_PLASTIC` for plastic moduli |

`polar` is `ixx + iyy`, not the torsion constant. Results give geometry only: no shape catalogue, material data, or design check.

## Errors

The adapter maps wasm `SectionsError` to an Office.js cell error. Hover over the cell for its message, which retains status, input name, and reason when available. A negative diameter gives `#NUM!` with a message naming `diameter`; the Node example prints the code and message together.

| Wrapper fault | Excel cell |
|---|---|
| `invalid_input` (status 1): invalid dimension or relation | `#NUM!` |
| Code `no_value`: requested numeric value unavailable | `#NUM!` |
| `too_few_vertices`, `zero_area`, `out_of_range` | `#VALUE!` |
| `bad_call`, including wrong matrix column count | `#VALUE!` |
| Any other `SectionsError` | `#VALUE!` |

The adapter defines `#N/A`, but dispatch currently selects only `#NUM!` and `#VALUE!`. Unrelated JavaScript exceptions and wasm traps pass through. Transform matrix dimensions are checked; Rust leaves transform numerical inputs unchecked.

## How it works

`excel/manifest.xml` declares namespace `SECTIONS` and the long-lived shared runtime page `excel/src/functions.html`. The page loads Office.js and `register.js`. On Office readiness, registration fetches wasm, loads the JavaScript wrapper, calls `setEngine`, installs the Office.js error factory, and associates every metadata ID with its TypeScript function.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from `@customfunction`, `@param`, and result declarations in `excel/src/functions.ts`. The manifest points to this metadata, the script, and the shared page. The build checks metadata and manifest, compiles erasable TypeScript, and copies runtime assets and wrapper. It copies wasm when already built; otherwise it prints an explicit skip, so build wasm before sideloading.

Calls use `engine().f64` in `wasm/js/sections.js`, then the plain wasm ABI in `wasm/`, the C boundary in `capi/`, and Rust geometry in `src/`. See the [wasm guide](wasm.md) for ABI and native-versus-wasm bit checks.

## Build and sideload

Owner steps, not run by the gate as an Excel installation procedure. Use a host supporting custom functions and shared runtimes. Run commands from the repository root. The gate checks the local build but never serves HTTPS, opens Excel, uploads manifests, or runs the online validator.

1. Install the wasm target and host tools if needed:

   ```sh
   rustup target add wasm32-unknown-unknown
   npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   ```

2. Build and stage wasm, then build the add-in:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-sections-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_sections_wasm.wasm target/wasm/ricemath_sections_wasm.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using your own server and a certificate trusted by Excel. Verify `https://localhost:3000/excel/src/functions.html` and its adjacent wasm and JavaScript modules load. Manifest URLs are placeholders for local sideloading, not a deployed service.
4. In Excel, use **Insert > Add-ins > Upload My Add-in**, selecting `target/excel/dist/excel/manifest.xml`. If the menu differs, use that host's supported sideload procedure. Allow runtime initialization, then enter `=SECTIONS.TORSION_CIRCLE(2)`.
5. Separately, run the online `office-addin-manifest validate` command on `target/excel/dist/excel/manifest.xml` when installed. This owner check differs from the gate's offline manifest check.

## Lint and tests

`nice -n 10 tools/gate.sh` installs no npm packages. Install host tools with `npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node`. `RICEMATH_JS_TOOLS` overrides this prefix; the gate adds its `node_modules/.bin` to `PATH`.

The Excel gate steps are:

- `node excel/tools/addin.mjs functions-json --check`: metadata matches JSDoc.
- `tsc -p excel/tsconfig.json --noEmit`, then strict test type checks using host `@types/node`, including example imports.
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests` and `prettier --config excel/package.json --check excel`, plus lint exception syntax checks.
- `node excel/tools/addin.mjs check-manifest`: offline XML, namespace, version, and resource checks.
- `node --experimental-strip-types --test excel/tests/*.test.ts` with `RICEMATH_SECTIONS_WASM` set to staged wasm and `RICEMATH_SECTIONS_RESULTS` to the native fixture-results stream.
- `node excel/tools/addin.mjs build target/excel/dist`: local build.

Lint exceptions use `// eslint-disable-next-line <rule> -- <reason>` with a named rule and reason. Never edit generated metadata by hand; regenerate with `node excel/tools/addin.mjs functions-json` after declaration changes, then run `--check`.

Node tests cover dispatch, errors, registration, metadata and manifest rejection, and f64 fixture replay against native results. Documentation tests compare output line by line with line diagnostics, require exact example source, and check every metadata ID. Missing host tools or wasm target produce explicit `SKIPPED` messages; skips do not prove omitted checks. A full successful gate ends with `GATE GREEN`.

## Example

After staging wasm, run without Excel:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_sections_wasm.wasm
```

Numbers have 12 significant digits. Comma-separated results represent adjacent spilled cells. Error messages appear beside their codes here and on hover in Excel.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Result (12 significant digits)
=SECTIONS.TORSION_CIRCLE(2) | 1.57079632679
=SECTIONS.TORSION_RECTANGLE(4,6) | 75.1721122082
=SECTIONS.SHIFT({72,32,0},24,2,3) | 288.000000000, 128.000000000, 144.000000000
=SECTIONS.PRINCIPAL({72,32,0}) | 72.0000000000, 32.0000000000, 0.00000000000
=SECTIONS.POLYGON_PLASTIC({0,0;4,0;4,6;0,6}) | 36.0000000000, 24.0000000000, 2.00000000000, 3.00000000000
=SECTIONS.TORSION_CIRCLE(-1) | #NUM!: invalid_input (status 1): diameter must be finite and greater than 0
=SECTIONS.POLYGON_PLASTIC({0,0;1,0}) | #VALUE!: too_few_vertices (status 2)
```

The complete source of `excel/examples/example.ts` is:

```ts
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/sections.js";
import { setEngine } from "../src/engine.ts";
import {
  polygon_plastic,
  principal,
  shift,
  torsion_circle,
  torsion_rectangle,
} from "../src/functions.ts";

export function formatCell(value: number | number[][]): string {
  return typeof value === "number"
    ? value.toPrecision(12)
    : value
        .map((row: number[]): string =>
          row.map((n: number): string => n.toPrecision(12)).join(", "),
        )
        .join("; ");
}

function printCell(formula: string, calculate: () => number | number[][]): void {
  let cell: string;
  try {
    cell = formatCell(calculate());
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    cell = error.message;
  }
  console.log(`${formula} | ${cell}`);
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path)
    throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
  setEngine(await load(await readFile(path)));
  console.log("Formula | Result (12 significant digits)");
  printCell("=SECTIONS.TORSION_CIRCLE(2)", (): number => torsion_circle(2));
  printCell("=SECTIONS.TORSION_RECTANGLE(4,6)", (): number => torsion_rectangle(4, 6));
  printCell("=SECTIONS.SHIFT({72,32,0},24,2,3)", (): number[][] => shift([[72, 32, 0]], 24, 2, 3));
  printCell("=SECTIONS.PRINCIPAL({72,32,0})", (): number[][] => principal([[72, 32, 0]]));
  printCell("=SECTIONS.POLYGON_PLASTIC({0,0;4,0;4,6;0,6})", (): number[][] =>
    polygon_plastic([
      [0, 0],
      [4, 0],
      [4, 6],
      [0, 6],
    ]),
  );
  printCell("=SECTIONS.TORSION_CIRCLE(-1)", (): number => torsion_circle(-1));
  printCell("=SECTIONS.POLYGON_PLASTIC({0,0;1,0})", (): number[][] =>
    polygon_plastic([
      [0, 0],
      [1, 0],
    ]),
  );
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
```
