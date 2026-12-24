import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sections.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const close = (a: number, b: number): boolean => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));
type Fn = (...args: number[]) => unknown[][];
const ids = ["ixx", "iyy", "ixy"];

function evaluate(name: string, output: string, x: number[], u: number[]): unknown[] {
  if (name === "shift") {
    const out = f.shift_u(
      [x.slice(0, 3)],
      x[3] ?? 0,
      x[4] ?? 0,
      x[5] ?? 0,
      [u.slice(0, 3)],
      u[3] ?? 0,
      u[4] ?? 0,
      u[5] ?? 0,
    );
    return out[ids.indexOf(output)] ?? [];
  }
  if (name === "rotate") {
    const out = f.rotate_u([x.slice(0, 3)], x[3] ?? 0, [u.slice(0, 3)], u[3] ?? 0);
    return out[ids.indexOf(output)] ?? [];
  }
  const fn = (f as unknown as Record<string, Fn | undefined>)[`${name}_u`];
  assert.ok(fn, `${name}_u exists`);
  return fn(...x, ...u)[0] ?? [];
}

function checkRows(rows: string[]): number {
  let checked = 0;
  for (const row of rows) {
    const [name, output, inputs, gradient] = row.split("\t");
    const x = (inputs ?? "").split(",").map(Number);
    const g = (gradient ?? "").split(",").map(Number);
    const u = x.map((v) => Math.abs(v) * 0.01);
    const variance = g.reduce((s, gi, i) => s + (gi * (u[i] ?? 0)) ** 2, 0);
    const cells = evaluate(name ?? "", output ?? "", x, u);
    assert.equal(cells.length, 3);
    assert.ok(close(cells[1] as number, Math.sqrt(variance)), `${row}: std_dev`);
    assert.equal(typeof cells[0], "number");
    assert.equal(cells[2], "");
    checked++;
  }
  return checked;
}

async function setup(): Promise<void> {
  const wasm = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(wasm, "RICEMATH_SECTIONS_WASM must be set");
  setEngine(await load(await readFile(wasm)));
}

const first = (rows: unknown[][]): unknown[] => {
  const row = rows[0];
  assert.ok(row, "result has a first row");
  return row;
};

await setup();

await test("Given the reference table, when the _U functions run, then value and std_dev agree", async (): Promise<void> => {
  const url = new URL("../../tests/data/uncertain_reference.tsv", import.meta.url);
  const text = await readFile(url, "utf8");
  const rows = text.split("\n").filter((l) => l && !l.startsWith("#"));
  assert.ok(checkRows(rows) > 20);
});

await test("the value has the bits of the plain function", (): void => {
  assert.ok(Object.is(first(f.torsion_circle_u(10, 0.1))[0], f.torsion_circle(10)));
  assert.deepEqual(first(f.torsion_circle_u(10, 0)).slice(1, 3), [0, ""]);
});

await test("an empty standard deviation cell counts as 0", (): void => {
  assert.equal(first(f.torsion_circle_u(10, null as never))[1], 0);
  assert.equal(first(f.torsion_rectangle_u(3, 4, "" as never, undefined as never))[1], 0);
});

await test("near_limit gives the warning text in the note cell", (): void => {
  const row = first(f.torsion_circle_u(0.1, 0.06));
  assert.equal(typeof row[0], "number");
  assert.match(String(row[2]), /near_limit: diameter/);
});

await test("a refused call names std_dev and a bad value is an error", (): void => {
  assert.throws(() => f.torsion_circle_u(10, -1), /std_dev/);
  assert.throws(() => f.torsion_circle_u(10, NaN), /std_dev/);
  assert.throws(() => f.torsion_circle_u(-1, 0.1), /#NUM!/);
});
