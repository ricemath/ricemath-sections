# Excel Office.js add-in

The Excel add-in exposes geometric section calculations through custom functions
in the `SECTIONS` namespace. It uses the same Rust calculations as the
[WebAssembly wrapper](wasm.md). All calculations use double precision (`f64`);
there is no Excel `f32` mode. The add-in has no runtime npm dependency.

## Status

Nothing is published: no AppSource listing and no npm release. The Office.js
function dispatch, metadata, manifest, shared runtime, build, Node tests, and this
checked example are present. The native XLL chain follows as separate work; this
guide describes the Office.js add-in only. No Excel host is needed for the gate.
The Node checks do not prove installation or operation inside Excel.

## Functions

Use names such as `=SECTIONS.TORSION_CIRCLE(2)`. These twelve IDs are the complete
current contents of `excel/generated/functions.json`. Standard shape section
constructors and composite sections are deferred; they are not Excel functions.

Give all lengths in one unit `L`. Areas use L², section moduli L³, second moments
and torsion constants L⁴, and angles radians. No unit conversion is performed.
Unless a row says otherwise, scalar dimensions must be finite and greater than
zero. An Excel range is a numeric matrix; array constants below use commas for
columns and semicolons for rows. Formula separators depend on the Excel locale.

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

The polygon closing edge is implied; self-intersection is not checked. Array
results spill horizontally, so leave room for all result cells. `POLYGON` returns
these fields in order:

| Fields | Unit |
|---|---|
| `area` | L² |
| `cx`, `cy` | L |
| `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` | L⁴ |
| `theta` | rad |
| `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top` | L |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | L³ |
| `zpx`, `zpy` | blank strings: unavailable for `POLYGON` |

The last two cells are blank strings, not errors. Use `POLYGON_PLASTIC` for the
plastic moduli. `polar` is `ixx + iyy`, not the torsion constant. These functions
give geometry only, without shape catalogues, material data, or design checks.

## Errors

The dispatch adapter maps `SectionsError` from the wasm wrapper to an Office.js
custom-function error. The cell shows the code. Hover over the error cell to see
the wrapper message, which retains the status, input name, and reason when
available. For example, a negative diameter gives `#NUM!` with a message naming
`diameter`. The Node example prints both the code and message on one line.

| Wrapper fault | Excel cell |
|---|---|
| `invalid_input` (status 1): invalid dimension or relation | `#NUM!` |
| Code `no_value`: a requested numeric value is unavailable | `#NUM!` |
| `too_few_vertices`, `zero_area`, `out_of_range` | `#VALUE!` |
| `bad_call`, including a matrix with the wrong number of columns | `#VALUE!` |
| Any other `SectionsError` | `#VALUE!` |

The adapter has an Office.js `#N/A` code entry, but current dispatch selects only
`#NUM!` and `#VALUE!`. Unrelated JavaScript exceptions and wasm traps pass through;
they are not converted by this mapping. Transform matrix dimensions are checked,
but transform numerical inputs are unchecked by the Rust API.

## How it works

`excel/manifest.xml` declares namespace `SECTIONS`, the custom-functions runtime,
and a long-lived shared runtime page, `excel/src/functions.html`. The page loads
Office.js and `register.js`. On Office readiness, registration fetches the wasm
module, loads the JavaScript wrapper, calls `setEngine`, installs the Office.js
error factory, and associates every metadata ID with its TypeScript function.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the
`@customfunction`, `@param`, and result declarations in `excel/src/functions.ts`.
The manifest points Excel to that metadata, the script, and the shared page.
The build checks metadata and the manifest, compiles erasable TypeScript to
JavaScript, and copies the runtime assets and wrapper. It copies the wasm module
when already built; a missing module produces an explicit skip message, so build
it before sideloading.

Calls use `engine().f64` in `wasm/js/sections.js`, then the plain wasm ABI in
`wasm/`, the C boundary in `capi/`, and the Rust geometry in `src/`. No generated
JavaScript numerical implementation replaces the Rust calculations. See the
[wasm guide](wasm.md) for the ABI and native-versus-wasm bit checks.

## Build and sideload

Owner steps, not run by the gate as an Excel installation procedure. Use an Excel
host that supports custom functions and shared runtimes. Run commands from the
repository root. The gate performs the local build checks but never serves HTTPS,
opens Excel, uploads a manifest, or runs the online manifest validator.

1. Install the wasm target and host JavaScript tools if needed:

   ```sh
   rustup target add wasm32-unknown-unknown
   npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   ```

2. Build and stage the Rust module, then build the add-in:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-sections-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_sections_wasm.wasm target/wasm/ricemath_sections_wasm.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the HTTPS document root on `localhost:3000`, with
   a certificate trusted by the Excel host. Supply your own local HTTPS server;
   the repository does not start one. Verify that the page is reachable at
   `https://localhost:3000/excel/src/functions.html` and that its adjacent wasm
   file and JavaScript modules load. The manifest URLs are placeholders for local
   sideloading; they are not a deployed service.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** where that host offers
   manifest upload, and select `target/excel/dist/excel/manifest.xml`. Use the
   host's supported sideload procedure if its menu differs. Allow the shared
   runtime to initialize, then enter `=SECTIONS.TORSION_CIRCLE(2)`.
5. As a separate owner check, use the online `office-addin-manifest validate`
   command on `target/excel/dist/excel/manifest.xml` when that tool is installed.
   This is not the gate's offline manifest check and is not run by the gate.

## Lint and tests

`nice -n 10 tools/gate.sh` is the project gate. It installs no npm package. Host
tools live outside the repository; the installation command is:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

`RICEMATH_JS_TOOLS` can override that prefix. The gate adds its `node_modules/.bin`
to `PATH` and performs these Excel steps:

- `node excel/tools/addin.mjs functions-json --check`: metadata equals JSDoc.
- `tsc -p excel/tsconfig.json --noEmit`, then strict test type checks with the
  host `@types/node`, including imports from the example.
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests`:
  typescript-eslint strict checks. `prettier --config excel/package.json --check excel`
  covers the Excel tree. The gate also checks lint exception syntax.
- `node excel/tools/addin.mjs check-manifest`: offline XML, namespace, version,
  and resource checks.
- `node --experimental-strip-types --test excel/tests/*.test.ts`, with
  `RICEMATH_SECTIONS_WASM` set to the staged module and
  `RICEMATH_SECTIONS_RESULTS` to the native fixture-results stream.
- `node excel/tools/addin.mjs build target/excel/dist`: local add-in build.

Lint exceptions must use `// eslint-disable-next-line <rule> -- <reason>` with
a named rule and a reason. Do not edit generated metadata by hand. After a
function declaration change, regenerate with
`node excel/tools/addin.mjs functions-json`, then run its `--check` form.

Node tests cover dispatch, error conversion, registration, metadata and manifest
rejections, and f64 fixture replay against native results. The documentation
tests compare every example output line, report the guide line on drift, compare
the source block exactly, and require every metadata ID in the function table.
Missing host tools or the wasm target produce explicit `SKIPPED` messages; a skip
does not establish that the omitted check passed. A full successful gate ends
with `GATE GREEN`.

## Example

Run the checked example without Excel after staging the wasm module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_sections_wasm.wasm
```

Each result number has 12 significant digits. Multiple comma-separated results
represent adjacent cells in the spilled row. Error messages are shown beside
their cell codes; Excel displays those messages on hover.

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
