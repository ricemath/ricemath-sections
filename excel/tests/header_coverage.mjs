// Coverage: every function of the C header capi/include/ricemath_sections.h is an exported function of
// excel/src/functions.ts, or is named in exceptions with its reason. Run: node header_coverage.mjs <repo root>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const root = process.argv[2] ?? join(import.meta.dirname, "..", "..");
const header = await readFile(join(root, "capi/include/ricemath_sections.h"), "utf8");
const src = await readFile(join(root, "excel/src/functions.ts"), "utf8");

// C names without the prefix and the _f32 suffix that Excel does not offer as a function.
const exceptions = new Map([
  ["version", "the add-in shows its version in the task pane, not as a worksheet function"],
  ["error_kind", "errors reach the cell as #VALUE! or as a message; there is no worksheet call"],
  [
    "error_kind_name",
    "errors reach the cell as #VALUE! or as a message; there is no worksheet call",
  ],
  ["status_name", "errors reach the cell as #VALUE! or as a message; there is no worksheet call"],
]);

// Pending: the 13 shape constructors. The task SECTIONS-SHAPE-FUNCTIONS-IN-ADA-EXCEL-XLL adds them and empties this list.
const pending = new Set(
  [
    "angle",
    "channel",
    "circle",
    "composite",
    "ellipse",
    "hollow_circle",
    "hollow_ellipse",
    "i_shape_symmetric",
    "rectangle",
    "regular_polygon",
    "trapezoid",
    "triangle",
    "z_shape",
  ].map((n) => n),
);

const names = new Set(
  [...header.matchAll(/rm_sections_([a-z0-9_]+)\(/g)].map((m) => m[1].replace(/_f32$/, "")),
);
const missing = [];
for (const n of [...names].sort()) {
  if (exceptions.has(n) || pending.has(n)) continue;
  const re = new RegExp(`export\\s+(function|const)\\s+${n}\\b`);
  if (!re.test(src)) missing.push(n);
}
assert.deepEqual(
  missing,
  [],
  `functions of the C header missing from excel/src/functions.ts: ${missing.join(", ")}`,
);
console.log(`header coverage OK: ${names.size} names, ${exceptions.size} exceptions`);
