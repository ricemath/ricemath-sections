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
