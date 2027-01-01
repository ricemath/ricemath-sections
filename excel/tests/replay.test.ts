import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sections.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtureRows, numbers, results, type ResultRow } from "./lib/fixtures.ts";

type CustomFunction = (...args: never[]) => number | (number | string | Error)[][];
const bindings: Record<string, CustomFunction> = functions;
// Plain wrapper members have custom functions. Generated forms have the reasons below.
const later: string[] = [];
// These range-input custom functions expose f64 only, with no cell argument to select precision.
const f32RangeForms = new Set([
  "femTorsionConstantF32",
  "femWarpingConstantF32",
  "femShearCentreF32",
  "femShearAreasPilkeyF32",
  "femShearAreasCowperF32",
  "polygonF32",
]);
const snake = (member: string): string =>
  member.replace(/[A-Z]/g, (c: string): string => `_${c.toLowerCase()}`);

function invoke(item: string, args: number[], suffix = ""): number | (number | string | Error)[][] {
  const fn = bindings[item + suffix];
  assert.ok(fn, `missing custom function for ${item}${suffix}`);
  let inputs: unknown[] = args;
  if (["polygon", "polygon_plastic", "torsion_thin_wall_open_approx"].includes(item)) {
    inputs = [pairs(args)];
  } else if (item === "composite") {
    // One row for each part: shape, six parameters, dx, dy, angle, weight.
    inputs = [
      Array.from({ length: args.length / 11 }, (_, i: number): number[] =>
        args.slice(11 * i, 11 * i + 11),
      ),
    ];
  } else if (item === "torsion_thin_wall_closed") {
    inputs = [args[0], pairs(args.slice(1))];
  } else if (["shift", "rotate", "principal"].includes(item)) {
    inputs = [[args.slice(0, 3)], ...args.slice(3)];
  }
  return fn(...(inputs as never[]));
}

function pairs(values: number[]): number[][] {
  assert.equal(values.length % 2, 0);
  return Array.from({ length: values.length / 2 }, (_, i: number): number[] =>
    values.slice(2 * i, 2 * i + 2),
  );
}

await test("Given native results, when replayed through Excel, then every bound f64 row has equal bits or the mapped error", async (): Promise<void> => {
  const rows = await results();
  assert.ok(rows.length > 0);
  const path = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(path, "RICEMATH_SECTIONS_WASM must be set");
  setEngine(await load(await readFile(path)));
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const row of rows) {
    if (!bindings[row.item]) {
      unbound.set(row.item, (unbound.get(row.item) ?? 0) + 1);
      continue;
    }
    const label = `${row.item} ${row.caseName}`;
    if (row.status !== 0) {
      assert.throws(
        () => invoke(row.item, row.args),
        row.status === 1 ? /#NUM!/ : /#VALUE!/,
        label,
      );
    } else {
      const value = invoke(row.item, row.args);
      const actual = typeof value === "number" ? [value] : value.flat();
      assert.equal(actual.length, row.expected.length, label);
      row.expected.forEach((expected: number, i: number): void => {
        if (Number.isNaN(expected)) assert.equal(actual[i], "", label);
        else assert.equal(bits(Number(actual[i])), bits(expected), `${label} field ${String(i)}`);
      });
    }
    replayed++;
  }
  console.log(
    `Excel replay: ${String(replayed)} f64 rows; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});

function checkCoverage(members: string[], bound: Record<string, CustomFunction>): void {
  const unbound: string[] = [];
  for (const member of members.filter((key: string): boolean => key !== "call")) {
    // Excel exposes F32 as custom functions; JavaScript suffixes are aliases of that namespace.
    if (member.endsWith("F32")) {
      const base = snake(member.slice(0, -3));
      assert.equal(typeof bound[base], "function", `missing custom function for ${member}`);
      if (!f32RangeForms.has(member))
        assert.equal(
          typeof bound[base + "_f32"],
          "function",
          `missing custom function for ${member}`,
        );
      continue;
    }
    // Office custom functions cannot carry bigint; ratio and integer forms use bigint inputs.
    if (/(Ratio|I64)$/.test(member)) {
      const base = member.replace(/(Ratio|I64)$/, "");
      assert.equal(typeof bound[snake(base)], "function", `missing custom function for ${base}`);
      continue;
    }
    if (later.includes(member) && !bound[snake(member)]) unbound.push(member);
    else
      assert.equal(
        typeof bound[snake(member)],
        "function",
        `missing custom function for ${member}`,
      );
  }
  assert.deepEqual(unbound.sort(), [...later].sort(), "later wrapper members changed");
}

await test("Given the wrapper, when coverage is checked, then every member is bound", async (): Promise<void> => {
  const path = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(path, "RICEMATH_SECTIONS_WASM must be set");
  const wasm = await load(await readFile(path));
  const members = Object.keys(wasm.f64);
  checkCoverage(members, bindings);
  const missing = { ...bindings };
  delete missing.torsion_rectangle;
  assert.throws((): void => {
    checkCoverage(members, missing);
  }, /missing custom function for torsionRectangle/);
  assert.throws((): void => {
    checkCoverage([...members, "newMember"], bindings);
  }, /missing custom function for newMember/);
  const noRectangle = { ...bindings };
  delete noRectangle.rectangle;
  assert.throws((): void => {
    checkCoverage(members, noRectangle);
  }, /missing custom function for rectangle/);
});

await test("Given generated fixtures, when read, then every f64 fixture row occurs in the native stream", async (): Promise<void> => {
  const rows = await results();
  const keys = new Set(rows.map((row): string => `${row.item}\t${row.caseName}`));
  assert.equal(keys.size, rows.length);
  let count = 0;
  for (const [file, expected] of [
    ["sections", 544],
    ["torsion", 110],
    ["plastic", 15],
  ] as const) {
    for (const suffix of ["", "_f32"]) {
      const data = (
        await fixtureRows(
          new URL(`../../tests/fixtures/${file}${suffix}.tsv`, import.meta.url).pathname,
        )
      ).slice(1);
      assert.equal(data.length, expected);
      if (suffix === "")
        for (const fields of data) {
          assert.ok(fields[0] && fields[1]);
          assert.ok(keys.has(`${fields[0]}\t${fields[1]}`));
          count++;
        }
    }
  }
  assert.equal(rows.length, count);
  assert.deepEqual(numbers("-"), []);
  assert.equal(bits(numbers("8000000000000000")[0] ?? NaN), "8000000000000000");
});

await test("Given the eight new bindings, when inspected, then each custom function exists", (): void => {
  for (const name of [
    "torsion_rectangle",
    "torsion_thin_wall_closed",
    "torsion_thin_wall_open_approx",
    "shift",
    "rotate",
    "principal",
    "polygon_plastic",
    "polygon",
  ]) {
    assert.equal(typeof bindings[name], "function", `missing custom function for ${name}`);
  }
});

await test("Given transform inputs and malformed ranges, when called, then bits and mapped errors are preserved", async (): Promise<void> => {
  const path = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(path);
  const wasm = await load(await readFile(path));
  setEngine(wasm);
  for (const values of [
    [72, 32, 0],
    [1, 4, -0],
    [5, 2, 1.5],
    [1e-300, 1e300, -0],
  ]) {
    const [ixx = 0, iyy = 0, ixy = 0] = values;
    const m = { ixx, iyy, ixy };
    const cases: [string, number[], object][] = [
      ["shift", [...values, 24, 2, 3], wasm.f64.shift(m, 24, 2, 3)],
      ["rotate", [...values, 0], wasm.f64.rotate(m, 0)],
      ["rotate", [...values, 0.3], wasm.f64.rotate(m, 0.3)],
      ["principal", values, wasm.f64.principal(m)],
    ];
    for (const [name, args, expected] of cases) {
      const result = invoke(name, args);
      assert.ok(Array.isArray(result));
      assert.deepEqual(
        result.flat().map((v): string => bits(Number(v))),
        Object.values(expected).map((v: number): string => bits(v)),
      );
    }
  }
  for (const name of ["polygon", "polygon_plastic", "torsion_thin_wall_open_approx"]) {
    const fn = bindings[name];
    assert.ok(fn);
    for (const range of [[[1]], [[1, 2, 3]]])
      assert.throws(() => fn(...([range] as never[])), /#VALUE!/);
  }
  for (const name of ["shift", "rotate", "principal"]) {
    const fn = bindings[name];
    assert.ok(fn);
    assert.throws(() => fn(...([[[1, 2]], 1, 2, 3] as never[])), /#VALUE!/);
  }
});

await test("Given six shape fixtures, when Excel calls wasm, then all 24 cells preserve bits and blanks", async (): Promise<void> => {
  const path = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(path);
  const wasm = await load(await readFile(path));
  setEngine(wasm);
  const shapes: Record<string, (...args: never[]) => object> = {
    circular_sector: wasm.f64.circularSector.bind(wasm.f64),
    circular_segment: wasm.f64.circularSegment.bind(wasm.f64),
    hollow_rectangle: wasm.f64.hollowRectangle.bind(wasm.f64),
    i_shape: wasm.f64.iShape.bind(wasm.f64),
    semicircle: wasm.f64.semicircle.bind(wasm.f64),
    tee: wasm.f64.tee.bind(wasm.f64),
  };
  const counts = new Map<string, number>();
  for (const row of await results()) {
    const shape = shapes[row.item];
    if (!shape || row.status !== 0) continue;
    const expected = Object.values(shape(...(row.args as never[]))) as (number | null)[];
    const actual = invoke(row.item, row.args);
    assert.ok(Array.isArray(actual));
    assert.equal(actual.length, 1);
    assert.equal(actual[0]?.length, 24);
    assert.equal(expected.length, 24);
    expected.forEach((value: number | null, i: number): void => {
      const cell = actual[0]?.[i];
      const label = `${row.item} ${row.caseName} cell ${String(i)}`;
      if (value === null) assert.equal(cell, "", label);
      else {
        assert.equal(typeof cell, "number", label);
        assert.equal(bits(Number(cell)), bits(value), label);
      }
    });
    counts.set(row.item, (counts.get(row.item) ?? 0) + 1);
  }
  for (const name of Object.keys(shapes)) assert.ok((counts.get(name) ?? 0) > 0, name);
});

await test("Given formed references, when called through Excel, then all five constructors agree and reject invalid input", async (): Promise<void> => {
  const path = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(path, "RICEMATH_SECTIONS_WASM must be set");
  setEngine(await load(await readFile(path)));
  let rows = 0;
  for (const file of ["fillets", "tapered"]) {
    const text = await readFile(new URL(`../../tests/data/${file}.tsv`, import.meta.url), "utf8");
    for (const line of text.split("\n").filter((s): boolean => s.startsWith("f64"))) {
      const [, shape, id, ...rest] = line.split(/\s+/);
      assert.ok(shape !== undefined && id !== undefined);
      const v = rest.map(Number);
      const param = (i: number): number => {
        const n = v[i];
        assert.ok(n !== undefined);
        return n;
      };
      const name =
        file === "fillets"
          ? `${shape}_filleted`
          : shape === "i"
            ? "i_shape_symmetric_tapered"
            : "channel_tapered";
      const args = shape === "angle" ? [param(1), param(0), param(2), param(4)] : v.slice(0, 5);
      const value = invoke(name, args);
      assert.ok(Array.isArray(value));
      const got = value.flat().map(Number);
      assert.ok(got[0] !== undefined);
      if (id === "1") {
        const doc = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
        const body = doc.split("### `" + name.toUpperCase() + "`\n")[1]?.split("\n### ")[0];
        assert.ok(body?.includes("`" + got[0].toFixed(6) + "`"), `${name} documented output`);
      }
      v.slice(5).forEach((want, i): void => {
        const actual = got[i];
        const polar = got[6];
        assert.ok(actual !== undefined && polar !== undefined);
        const scale = i === 5 ? polar : Math.abs(want);
        assert.ok(
          Math.abs(actual - want) <= 128 * 2 ** -52 * scale,
          `${file} ${shape} ${id} ${String(i)}`,
        );
      });
      rows++;
    }
  }
  assert.equal(rows, 35);
  for (const name of [
    "channel_filleted",
    "tee_filleted",
    "i_shape_symmetric_tapered",
    "channel_tapered",
  ]) {
    assert.throws(() => invoke(name, [10, 6, 1, 0.5, -1]), /#NUM!/);
  }
  assert.throws(() => invoke("angle_filleted", [6, 10, 0.5, -1]), /#NUM!/);
});

const f32Names = [
  "rectangle",
  "circle",
  "hollow_circle",
  "ellipse",
  "hollow_ellipse",
  "triangle",
  "trapezoid",
  "regular_polygon",
  "i_shape_symmetric",
  "channel",
  "angle",
  "z_shape",
  "composite",
  "circular_sector",
  "circular_segment",
  "hollow_rectangle",
  "i_shape",
  "semicircle",
  "tee",
  "polygon_plastic",
  "torsion_circle",
  "torsion_ellipse",
  "torsion_equilateral_triangle",
  "torsion_hollow_circle",
  "torsion_rectangle",
  "torsion_thin_wall_closed",
  "torsion_thin_wall_open_approx",
];

async function f32Results(): Promise<ResultRow[]> {
  const path = process.env.RICEMATH_SECTIONS_RESULTS;
  assert.ok(path, "RICEMATH_SECTIONS_RESULTS must be set");
  const rows = (await fixtureRows(path)).filter(
    (f: string[]): boolean => f[0] === "R" && f[1] === "f32",
  );
  return rows.map((f: string[]): ResultRow => {
    assert.equal(f.length, 8);
    const [, , item, caseName, args, status, expected] = f;
    assert.ok(item && caseName && args && status && expected);
    return {
      item,
      caseName,
      args: numbers(args),
      status: Number(status),
      expected: numbers(expected),
    };
  });
}

await test("Given native f32 results, when replayed through the _F32 functions, then every row has equal bits or the mapped error", async (): Promise<void> => {
  const rows = await f32Results();
  const path = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(path, "RICEMATH_SECTIONS_WASM must be set");
  setEngine(await load(await readFile(path)));
  const seen = new Set<string>();
  for (const row of rows) {
    if (!f32Names.includes(row.item)) continue;
    seen.add(row.item);
    const label = `${row.item}_f32 ${row.caseName}`;
    if (row.status !== 0) {
      assert.throws(
        () => invoke(row.item, row.args, "_f32"),
        row.status === 1 ? /#NUM!/ : /#VALUE!/,
        label,
      );
      continue;
    }
    const value = invoke(row.item, row.args, "_f32");
    const actual = typeof value === "number" ? [value] : value.flat();
    assert.equal(actual.length, row.expected.length, label);
    row.expected.forEach((expected: number, i: number): void => {
      if (Number.isNaN(expected)) assert.equal(actual[i], "", label);
      else assert.equal(bits(Number(actual[i])), bits(expected), `${label} field ${String(i)}`);
    });
  }
  assert.deepEqual([...seen].sort(), [...f32Names].sort());
});
