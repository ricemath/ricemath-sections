import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

function sandbox(check: (root: string) => void): void {
  const root = mkdtempSync(join(tmpdir(), "sections-addin-"));
  try {
    cpSync(new URL("../", import.meta.url), join(root, "excel"), { recursive: true });
    check(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(root, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
}
await test("Given JSDoc, when metadata is checked, then twelve functions match", (): void => {
  const result = run(new URL("../../", import.meta.url).pathname, "functions-json", "--check");
  assert.equal(result.status, 0, String(result.stderr));
  const data = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as {
    functions: { id: string; parameters: { dimensionality: string }[]; result: { type: string } }[];
  };
  assert.equal(data.functions.length, 12);
  assert.equal(data.functions.find((f) => f.id === "POLYGON")?.result.type, "any");
  assert.equal(
    data.functions.find((f) => f.id === "SHIFT")?.parameters[0]?.dimensionality,
    "matrix",
  );
});
await test("Given changed or missing documentation, when checked, then the function is named", (): void => {
  sandbox((root): void => {
    const path = join(root, "excel/src/functions.ts");
    const source = readFileSync(path, "utf8");
    const metadataPath = join(root, "excel/generated/functions.json");
    const original = readFileSync(metadataPath, "utf8");
    for (const replacement of ["@param diameter Changed text.", "@param diameter"]) {
      writeFileSync(path, source.replace(/@param diameter[^\n]*/, replacement));
      const result = run(root, "functions-json", "--check");
      assert.notEqual(result.status, 0);
      assert.match(String(result.stderr), /TORSION_CIRCLE/);
      assert.equal(readFileSync(metadataPath, "utf8"), original);
    }
    writeFileSync(path, source.replace(" * Torsion constant of a solid circular shaft.\n", ""));
    assert.match(String(run(root, "functions-json").stderr), /TORSION_CIRCLE/);
  });
});
await test("Given a manifest, when validated, then namespace, resources and XML are checked", (): void => {
  sandbox((root): void => {
    assert.equal(run(root, "check-manifest").status, 0);
    const path = join(root, "excel/manifest.xml");
    const source = readFileSync(path, "utf8");
    for (const changed of [
      source.replace('DefaultValue="SECTIONS"', 'DefaultValue="WRONG"'),
      source.replace("/excel/src/functions.html", "/missing.html"),
      source.replace("</Resources>", "</Wrong>"),
      source.replace("</Resources>", "<!-- invalid -- comment --></Resources>"),
      source.replace("ricemath</ProviderName>", "rice\u0001math</ProviderName>"),
      source.replace(/<bt:Url id="Metadata.Url"[^>]+\/>/, ""),
      source.replace("0.1.1.0", "0.2.0.0"),
    ]) {
      writeFileSync(path, changed);
      assert.notEqual(run(root, "check-manifest").status, 0);
      assert.notEqual(run(root, "build", join(root, "dist")).status, 0);
    }
  });
});
await test("Given metadata, when registering, then the map has exactly its IDs", (): void => {
  const data = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const source = readFileSync(new URL("../src/register.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_]+): functions\./gm)].map((m) => m[1]);
  assert.deepEqual(ids.sort(), data.functions.map((f) => f.id).sort());
});
await test(
  "Given wasm and Office, when ready, then every function is associated after loading",
  { skip: !process.env.RICEMATH_SECTIONS_WASM },
  async (): Promise<void> => {
    const bytes = readFileSync(process.env.RICEMATH_SECTIONS_WASM ?? "");
    const previousFetch = globalThis.fetch;
    const associated = new Map<string, unknown>();
    let ready = Promise.resolve();
    Object.assign(globalThis, {
      Office: { onReady: (callback: () => Promise<void>): Promise<void> => (ready = callback()) },
      CustomFunctions: {
        associate: (id: string, fn: unknown): void => {
          associated.set(id, fn);
        },
        Error: TypeError,
        ErrorCode: { invalidNumber: "NUM", notAvailable: "NA", invalidValue: "VALUE" },
      },
    });
    globalThis.fetch = (input): Promise<Response> => {
      assert.ok(input instanceof URL);
      assert.match(input.href, /\/excel\/src\/ricemath_sections_wasm\.wasm$/);
      assert.equal(associated.size, 0);
      return Promise.resolve(new Response(new Uint8Array(bytes)));
    };
    try {
      await import("../src/register.ts");
      await ready;
      const functions = await import("../src/functions.ts");
      assert.equal(associated.size, 12);
      assert.equal(associated.get("TORSION_CIRCLE"), functions.torsion_circle);
      assert.ok(functions.torsion_circle(2) > 0);
      assert.throws(() => functions.torsion_circle(0), TypeError);
    } finally {
      globalThis.fetch = previousFetch;
      Reflect.deleteProperty(globalThis, "Office");
      Reflect.deleteProperty(globalThis, "CustomFunctions");
    }
  },
);
