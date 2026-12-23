import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import type { TestContext } from "node:test";
import { load, SectionsError, STATUS } from "../../wasm/js/sections.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import type { ExcelErrorCode } from "../src/engine.ts";
import {
  torsion_circle,
  torsion_hollow_circle,
  torsion_ellipse,
  torsion_equilateral_triangle,
} from "../src/functions.ts";

await test("Given wasm, when dispatching, then Excel preserves f64 results and errors", async (t: TestContext): Promise<void> => {
  assert.throws(() => engine(), /engine.*not.*set/i);
  const path = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(path, "RICEMATH_SECTIONS_WASM must be set");
  const wasm = await load(await readFile(path));
  setEngine(wasm);
  assert.equal(engine(), wasm);

  await t.test("the four functions preserve result bits", (): void => {
    for (const size of [0.125, 2, 17.25]) {
      assert.equal(torsion_circle(size), wasm.f64.torsionCircle(size));
      assert.equal(
        torsion_hollow_circle(size, size / 10),
        wasm.f64.torsionHollowCircle(size, size / 10),
      );
      assert.equal(torsion_ellipse(size, size / 2), wasm.f64.torsionEllipse(size, size / 2));
      assert.equal(torsion_equilateral_triangle(size), wasm.f64.torsionEquilateralTriangle(size));
    }
  });
  await t.test("invalid dimensions map to NUM with the input name", (): void => {
    for (const value of [0, -1, NaN, Infinity]) {
      assert.throws(() => torsion_circle(value), /#NUM!.*diameter/);
    }
    assert.throws(() => torsion_hollow_circle(2, 1), /#NUM!.*thickness/);
    assert.throws(() => torsion_ellipse(2, 0), /#NUM!.*height/);
    assert.throws(() => torsion_equilateral_triangle(0), /#NUM!.*side/);
  });
  await t.test("other faults map to VALUE and unrelated exceptions pass through", (): void => {
    assert.throws(
      () =>
        call(() => {
          throw new SectionsError(STATUS.BAD_CALL, "bad_call");
        }),
      /#VALUE!/,
    );
    assert.throws(
      () =>
        call(() => {
          throw new SectionsError(STATUS.OUT_OF_RANGE, "no_value", "j");
        }),
      /#NUM!.*j/,
    );
    const original = new Error("original");
    assert.throws(
      () =>
        call(() => {
          throw original;
        }),
      (error: unknown): boolean => error === original,
    );
  });
  await t.test("the Office error factory receives the code and message", (): void => {
    setErrorFactory(
      (code: ExcelErrorCode, message: string): Error => new TypeError(`${code}: ${message}`),
    );
    assert.throws(
      () => torsion_circle(0),
      (error: unknown): boolean =>
        error instanceof TypeError && /#NUM!.*diameter/.test(error.message),
    );
  });
});

await test("Given Excel gate steps, when tools are absent, then required-tool failures are explicit and files stay unchanged", async (): Promise<void> => {
  const { spawnSync } = await import("node:child_process");
  const { readdir } = await import("node:fs/promises");
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const steps = gate.slice(gate.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:'));
  assert.ok(steps.startsWith("JS_TOOLS="));
  const files = ["package.json", "tsconfig.json", "eslint.config.mjs"];
  for (const dir of ["src", "tests"]) {
    for (const entry of await readdir(new URL(`../${dir}/`, import.meta.url), {
      withFileTypes: true,
    }))
      if (entry.isFile()) files.push(`${dir}/${entry.name}`);
  }
  const before = await Promise.all(
    files.map(async (file: string): Promise<string> =>
      readFile(new URL(`../${file}`, import.meta.url), "utf8"),
    ),
  );
  for (const name of ["tsc", "eslint", "prettier", "node"]) {
    const prelude = `set -euo pipefail; command() { if [ "$1" = -v ] && [ "$2" = "${name}" ]; then return 1; fi; builtin command "$@"; };\n`;
    const result = spawnSync("bash", ["-c", prelude + steps], {
      encoding: "utf8",
      cwd: new URL("../../", import.meta.url),
    });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(`gate: ERROR: required tool ${name} is not installed`));
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  }
  const after = await Promise.all(
    files.map(async (file: string): Promise<string> =>
      readFile(new URL(`../${file}`, import.meta.url), "utf8"),
    ),
  );
  assert.deepEqual(after, before);

  const checker = /perl -ne '([^']*)' \$\(find excel/.exec(steps)?.[1];
  assert.ok(checker);
  for (const comment of [
    "// eslint" + "-disable-next-line",
    "// eslint" + "-disable-next-line rule",
  ]) {
    const rejected = spawnSync("perl", ["-ne", checker], {
      input: `${comment}\n`,
      encoding: "utf8",
    });
    assert.notEqual(rejected.status, 0);
    assert.match(rejected.stderr, /:1: lint exception requires a named rule and -- reason/);
  }
  const accepted = spawnSync("perl", ["-ne", checker], {
    input: "// eslint" + "-disable-next-line rule -- explanation\n",
    encoding: "utf8",
  });
  assert.equal(accepted.status, 0, accepted.stderr);
});

await test("Given six shape functions, when inputs are invalid, then NUM names the input", async (): Promise<void> => {
  const functions = await import("../src/functions.ts");
  const bindings: Record<string, (...args: never[]) => unknown> = functions;
  const path = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(path);
  setEngine(await load(await readFile(path)));
  const cases: [string, number[], string[]][] = [
    ["circular_sector", [2, 1], ["radius", "half_angle"]],
    ["circular_segment", [2, 1], ["radius", "half_angle"]],
    ["hollow_rectangle", [4, 6, 0.5], ["width", "height", "thickness"]],
    [
      "i_shape",
      [10, 6, 1, 4, 2, 0.5],
      ["depth", "top_width", "top_thickness", "bottom_width", "bottom_thickness", "web_thickness"],
    ],
    ["semicircle", [2], ["diameter"]],
    ["tee", [10, 6, 1, 0.5], ["depth", "flange_width", "flange_thickness", "web_thickness"]],
  ];
  for (const [name, args, inputs] of cases) {
    const fn = bindings[name];
    assert.ok(fn, `missing custom function for ${name}`);
    for (const [index, input] of inputs.entries()) {
      for (const value of [0, -1, NaN, Infinity]) {
        const invalid = [...args];
        invalid[index] = value;
        assert.throws(() => fn(...(invalid as never[])), new RegExp(`#NUM!.*${input}`), name);
      }
    }
  }
  for (const [name, args, input] of [
    ["circular_sector", [2, Math.PI + 0.1], "half_angle"],
    ["circular_segment", [2, Math.PI + 0.1], "half_angle"],
    ["hollow_rectangle", [4, 6, 2], "thickness"],
    ["i_shape", [3, 6, 1, 4, 2, 0.5], "top_thickness"],
    ["tee", [10, 6, 10, 0.5], "flange_thickness"],
  ] as const) {
    const fn = bindings[name];
    assert.ok(fn);
    assert.throws(() => fn(...([...args] as never[])), new RegExp(`#NUM!.*${input}`), name);
  }
});

type F32Case = [string, unknown[], unknown, string | null];

function f32Cases(wasm: Awaited<ReturnType<typeof load>>): F32Case[] {
  const f = Math.fround;
  const row = (section: object): unknown[][] => [
    Object.values(section).map((v: number | null): number | string => v ?? ""),
  ];
  const moments = { ixx: 72, iyy: 32, ixy: f(1.1) };
  const range = [[72, 32, 1.1]];
  const wall = [
    [2.1, 0.1],
    [3.1, 0.2],
  ];
  const rounded = (rows: number[][]): [number, number][] =>
    rows.map(([a = 0, b = 0]): [number, number] => [f(a), f(b)]);
  const wallF = rounded(wall);
  const box = [
    [0, 0],
    [4.1, 0],
    [4.1, 6.1],
    [0, 6.1],
  ];
  // 2.1 and 1.1 are not exact in f32: a missing or a second rounding changes the bits.
  // Each case: name, cell arguments, expected value, name of the first input (null: a range).
  const cases: F32Case[] = [
    ["circular_sector_f32", [2.1, 1.1], row(wasm.f32.circularSector(f(2.1), f(1.1))), "radius"],
    ["circular_segment_f32", [2.1, 1.1], row(wasm.f32.circularSegment(f(2.1), f(1.1))), "radius"],
    [
      "hollow_rectangle_f32",
      [4.1, 6.1, 0.3],
      row(wasm.f32.hollowRectangle(f(4.1), f(6.1), f(0.3))),
      "width",
    ],
    [
      "i_shape_f32",
      [10.1, 6.1, 1.1, 4.1, 2.1, 0.5],
      row(wasm.f32.iShape(f(10.1), f(6.1), f(1.1), f(4.1), f(2.1), f(0.5))),
      "depth",
    ],
    ["semicircle_f32", [2.1], row(wasm.f32.semicircle(f(2.1))), "diameter"],
    ["tee_f32", [10.1, 6.1, 1.1, 0.5], row(wasm.f32.tee(f(10.1), f(6.1), f(1.1), f(0.5))), "depth"],
    ["polygon_plastic_f32", [box], row(wasm.f32.polygonPlastic(rounded(box))), null],
    ["principal_f32", [range], row(wasm.f32.principal(moments)), null],
    ["rotate_f32", [range, 0.3], row(wasm.f32.rotate(moments, f(0.3))), null],
    [
      "shift_f32",
      [range, 24.1, 2.1, 3.1],
      row(wasm.f32.shift(moments, f(24.1), f(2.1), f(3.1))),
      null,
    ],
    ["torsion_circle_f32", [2.1], wasm.f32.torsionCircle(f(2.1)), "diameter"],
    ["torsion_ellipse_f32", [2.1, 1.1], wasm.f32.torsionEllipse(f(2.1), f(1.1)), "width"],
    [
      "torsion_equilateral_triangle_f32",
      [2.1],
      wasm.f32.torsionEquilateralTriangle(f(2.1)),
      "side",
    ],
    [
      "torsion_hollow_circle_f32",
      [2.1, 0.3],
      wasm.f32.torsionHollowCircle(f(2.1), f(0.3)),
      "diameter",
    ],
    ["torsion_rectangle_f32", [2.1, 1.1], wasm.f32.torsionRectangle(f(2.1), f(1.1)), "width"],
    [
      "torsion_thin_wall_closed_f32",
      [5.1, wall],
      wasm.f32.torsionThinWallClosed(f(5.1), wallF),
      "enclosed_area",
    ],
    ["torsion_thin_wall_open_approx_f32", [wall], wasm.f32.torsionThinWallOpenApprox(wallF), null],
  ];
  return cases;
}

await test("Given the _F32 functions, when called, then each matches the f32 library function bit for bit and a bad input gives NUM", async (): Promise<void> => {
  const functions = await import("../src/functions.ts");
  const bindings: Record<string, (...args: never[]) => unknown> = functions;
  const path = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(path);
  const wasm = await load(await readFile(path));
  setEngine(wasm);
  const cases = f32Cases(wasm);
  assert.equal(cases.length, 17);
  const flat = (v: unknown): unknown[] => (Array.isArray(v) ? v.flat() : [v]);
  for (const [name, args, expected, first] of cases) {
    const fn = bindings[name];
    assert.ok(fn, name);
    const actual = flat(fn(...(args as never[])));
    const wanted = flat(expected);
    assert.equal(actual.length, wanted.length, name);
    actual.forEach((v: unknown, i: number): void => {
      assert.ok(Object.is(v, wanted[i]), `${name} cell ${String(i)}`);
    });
    if (first) {
      const invalid = [...args];
      invalid[0] = -1;
      assert.throws(() => fn(...(invalid as never[])), new RegExp(`#NUM!.*${first}`), name);
    }
  }
  const bad = bindings.polygon_plastic_f32;
  assert.ok(bad);
  assert.throws(() => bad([[0, 0]] as never), /#NUM!|#VALUE!/);
  const open = bindings.torsion_thin_wall_open_approx_f32;
  assert.ok(open);
  assert.throws(() => open([[1, -1]] as never), /#NUM!/);
});
