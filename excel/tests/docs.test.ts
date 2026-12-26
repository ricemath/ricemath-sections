import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { formatCell } from "../examples/example.ts";
import { load } from "../../wasm/js/sections.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const guide = new URL("../../docs/excel.md", import.meta.url);
const example = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

await test("Given scalar and spilled cells, when formatted, then each number has twelve significant digits", (): void => {
  assert.equal(formatCell(0), "0.00000000000");
  assert.equal(
    formatCell([
      [1, -2],
      [1e20, 1e-20],
    ]),
    "1.00000000000, -2.00000000000; 1.00000000000e+20, 1.00000000000e-20",
  );
});

function outputBlock(document: string): { text: string; line: number } {
  const start = document.indexOf(marker);
  assert.notEqual(start, -1, "example output marker exists");
  const match =
    /^<!-- expected output of excel\/examples\/example\.ts -->\s*```text\n([\s\S]*?)\n```/m.exec(
      document.slice(start),
    );
  assert.ok(match?.[1], "text block follows the output marker");
  const offset = start + match[0].indexOf(match[1]);
  return { text: match[1] + "\n", line: document.slice(0, offset).split("\n").length };
}

function compareOutput(document: string, actual: string): void {
  const expected = outputBlock(document);
  const lines = expected.text.split("\n");
  const values = actual.split("\n");
  for (let i = 0; i < Math.max(lines.length, values.length); i++) {
    assert.equal(values[i], lines[i], `docs/excel.md line ${String(expected.line + i)}`);
  }
}

await test("Given the guide, when the example runs over wasm, then every output line matches", async (): Promise<void> => {
  const document = await readFile(guide, "utf8");
  const wasm = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(wasm, "RICEMATH_SECTIONS_WASM must be set");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", example.pathname, wasm],
    {
      encoding: "utf8",
      timeout: 10_000,
    },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
});

await test("Given one changed output line, when compared, then the guide line is named", async (): Promise<void> => {
  const document = await readFile(guide, "utf8");
  const block = outputBlock(document);
  const lines = block.text.trimEnd().split("\n");
  for (let i = 0; i < lines.length; i++) {
    const changed = [...lines];
    changed[i] = `${changed[i] ?? ""} changed`;
    const altered = document.replace(block.text, changed.join("\n") + "\n");
    assert.throws(
      (): void => {
        compareOutput(altered, block.text);
      },
      {
        message: new RegExp(`docs/excel\\.md line ${String(block.line + i)}\\b`),
      },
    );
  }
  assert.throws((): void => {
    compareOutput(document, "");
  }, /docs\/excel\.md line/);
  assert.throws((): void => {
    compareOutput(document, block.text + "extra\n");
  }, /docs\/excel\.md line/);
});

await test("Given the example source, when documented, then the TypeScript block is exact", async (): Promise<void> => {
  const document = await readFile(guide, "utf8");
  const blocks = [...document.matchAll(/^```ts\n([\s\S]*?)\n```/gm)];
  assert.equal(blocks.length, 1, "one complete TypeScript example");
  const source = blocks[0]?.[1];
  assert.ok(source, "TypeScript source is present");
  assert.equal(source + "\n", await readFile(example, "utf8"));
});

await test("Given function metadata, when reading the guide, then every ID and required section exists", async (): Promise<void> => {
  const document = await readFile(guide, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const names = [...document.matchAll(/^\| `SECTIONS\.([A-Z0-9_]+)` \|/gm)].map(
    (match: RegExpMatchArray): string | undefined => match[1],
  );
  assert.deepEqual(
    names.sort(),
    metadata.functions.map((fn: { id: string }): string => fn.id).sort(),
  );
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`\n## ${section}\n`), `section ${section}`);
  }
  assert.doesNotMatch(document, /\bTODO\b/);
  assert.match(document, /Do these steps by hand on your computer/);
  assert.match(document, /nothing (?:is )?published/i);
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  assert.ok(
    readme.includes(
      "[Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md)",
    ),
    "README links to the Excel guide",
  );
});

function cellText(value: number | (number | string)[][]): string {
  return typeof value === "number"
    ? value.toPrecision(12)
    : value
        .map((row: (number | string)[]): string =>
          row
            .map((n: number | string): string => (typeof n === "number" ? n.toPrecision(12) : n))
            .join(", "),
        )
        .join("; ");
}

await test("Given each formula on the page, when replayed through the add-in code, then the cell text matches", async (): Promise<void> => {
  const document = await readFile(guide, "utf8");
  const wasm = process.env.RICEMATH_SECTIONS_WASM;
  assert.ok(wasm, "RICEMATH_SECTIONS_WASM must be set");
  setEngine(await load(await readFile(wasm)));
  const table = functions as unknown as Record<
    string,
    (...args: unknown[]) => number | (number | string)[][]
  >;
  let count = 0;
  for (const block of document.matchAll(/^```text\n([\s\S]*?)\n```/gm)) {
    for (const line of (block[1] ?? "").split("\n")) {
      const match = /^=SECTIONS\.([A-Z_]+)\((.*)\) \| (.*)$/.exec(line);
      if (!match) continue;
      const [, name, text, shown] = match;
      const args = JSON.parse(
        "[" + (text ?? "").replaceAll("{", "[[").replaceAll("}", "]]").replaceAll(";", "],[") + "]",
      ) as unknown[];
      let cell: string;
      try {
        cell = cellText(table[(name ?? "").toLowerCase()]?.(...args) ?? []);
      } catch (error: unknown) {
        if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
        cell = error.message;
      }
      assert.equal(cell, shown, `docs/excel.md formula ${line.split(" | ")[0] ?? ""}`);
      count++;
    }
  }
  assert.ok(count >= 12 + 7, "every function and the error cases have a replayed formula");
});

await test("Given six shape functions, when reading the guide, then inputs are in call order with units", async (): Promise<void> => {
  const document = await readFile(guide, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string; parameters: { name: string }[] }[] };
  for (const id of [
    "CIRCULAR_SECTOR",
    "CIRCULAR_SEGMENT",
    "HOLLOW_RECTANGLE",
    "I_SHAPE",
    "SEMICIRCLE",
    "TEE",
  ]) {
    const fn = metadata.functions.find((entry): boolean => entry.id === id);
    assert.ok(fn, id);
    const body = document.split(`### \`${id}\`\n`)[1]?.split("\n### ")[0];
    assert.ok(body, `${id} section`);
    assert.ok(
      body.includes(`=SECTIONS.${id}(${fn.parameters.map((p): string => p.name).join(", ")})`),
      `${id} call order`,
    );
    for (const { name } of fn.parameters) {
      const unit = name === "half_angle" ? "radians" : "L";
      assert.ok(body.includes(`| \`${name}\` | ${unit} |`), `${id} ${name} unit`);
    }
    assert.match(body, /one row of 24 cells/);
    assert.match(body, /#NUM!/);
  }
});
