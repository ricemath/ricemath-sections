import * as fs from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repo = resolve(excel, "..");
const read = (path) => fs.readFileSync(resolve(excel, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: type.includes("string") ? "any" : "number",
  dimensionality: type.includes("[][]") ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of fs
    .readdirSync(resolve(excel, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\): ([^{]+)\{/g,
    )) {
      const doc = match[1].split("\n").map((s) => s.replace(/^\s*\* ?/, "").trim());
      const id = doc.find((s) => s.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const firstTag = doc.findIndex((line) => line.startsWith("@"));
      const description = doc.slice(0, firstTag).join(" ").trim();
      for (const line of doc.filter((line) => line.startsWith("@param"))) {
        if (!/^@param \w+ \S/.test(line)) fail(`${id}: missing @param text`);
      }
      if (!description) fail(`${id}: missing description`);
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      const parameters = match[3]
        .split(",")
        .filter((s) => s.trim())
        .map((parameter) => {
          const [name, type] = parameter.trim().split(/:\s*/);
          const description = doc
            .find((s) => s.startsWith(`@param ${name} `))
            ?.slice(name.length + 8)
            .trim();
          if (!description) fail(`${id}: missing @param ${name} text`);
          return { name, description, ...shape(type) };
        });
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const content = JSON.stringify(data, null, 2) + "\n";
  const path = resolve(excel, "generated/functions.json");
  if (check) {
    const before = fs.existsSync(path) ? fs.readFileSync(path, "utf8").split("\n") : [];
    const after = content.split("\n");
    const line = after.findIndex((s, i) => s !== before[i]);
    if (line !== -1 || before.length !== after.length) {
      const index = line === -1 ? after.length : line;
      const id = [...after.slice(0, index + 1)].reverse().find((s) => s.includes('"id":'));
      fail(`functions.json line ${index + 1} differs (${id?.trim() ?? data.functions[0].id})`);
    }
  } else {
    fs.mkdirSync(dirname(path), { recursive: true });
    fs.writeFileSync(path, content);
  }
}
// Parse the manifest's XML subset; reject declarations, entities and malformed markup.
function xml(source) {
  if (/[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]/.test(source))
    fail("Invalid XML character");
  const stack = [];
  const nodes = [];
  let roots = 0;
  const tokens = source.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== source) fail("Malformed XML");
  for (const token of tokens) {
    if (token.startsWith("<!--")) {
      if (token.slice(4, -3).includes("--") || token.endsWith("--->")) fail("Invalid XML comment");
      continue;
    }
    if (token.startsWith("<?xml ")) continue;
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token)
      )
        fail("Invalid XML text");
      continue;
    }
    const close = /^<\/([\w:.-]+)\s*>$/.exec(token);
    if (close) {
      if (stack.pop() !== close[1]) fail("Mismatched XML tag");
      continue;
    }
    const open = /^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<&]*"|'[^'<&]*'))*)\s*(\/?)>$/.exec(
      token,
    );
    if (!open) fail("Malformed XML tag");
    if (!stack.length && ++roots !== 1) fail("Multiple XML roots");
    const attrs = {};
    for (const a of open[2].matchAll(/([\w:.-]+)\s*=\s*["']([^"']*)["']/g)) {
      if (Object.hasOwn(attrs, a[1])) fail("Duplicate XML attribute");
      attrs[a[1]] = a[2];
    }
    nodes.push({ name: open[1], attrs });
    if (!open[3]) stack.push(open[1]);
  }
  if (stack.length || roots !== 1 || source.endsWith("<")) fail("Incomplete XML");
  return nodes;
}
const assets = [
  "excel/src/functions.html",
  "excel/generated/functions.json",
  "excel/src/register.js",
];
function checkManifest() {
  const source = read("manifest.xml");
  const nodes = xml(source);
  if (!/<Id>[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}<\/Id>/i.test(source))
    fail("Invalid manifest GUID");
  const version = JSON.parse(read("package.json")).version + ".0";
  if (!source.includes(`<Version>${version}</Version>`))
    fail("Manifest Version differs from package.json");
  const namespace = nodes.find((n) => n.name === "Namespace")?.attrs.resid;
  if (
    !nodes.some(
      (n) =>
        n.name === "bt:String" && n.attrs.id === namespace && n.attrs.DefaultValue === "SECTIONS",
    )
  )
    fail("Manifest namespace must be SECTIONS");
  const urls = nodes.filter((n) => n.name === "bt:Url");
  for (const node of nodes.filter((n) => n.attrs.resid)) {
    if (!nodes.some((n) => n.attrs.id === node.attrs.resid))
      fail(`Missing resource ${node.attrs.resid}`);
  }
  for (const url of [
    ...urls.map((n) => n.attrs.DefaultValue),
    ...nodes
      .filter((n) => n.name === "SourceLocation")
      .map((n) => n.attrs.DefaultValue)
      .filter(Boolean),
  ]) {
    const path = url?.replace("https://localhost:3000/", "");
    if (!assets.includes(path)) fail(`Manifest resource is not built: ${url}`);
    const sourcePath = path.endsWith("register.js") ? path.replace(/\.js$/, ".ts") : path;
    if (!fs.existsSync(resolve(repo, sourcePath))) fail(`Missing manifest file: ${sourcePath}`);
  }
}
function build(out) {
  checkManifest();
  const dest = resolve(out);
  execFileSync(
    "tsc",
    ["-p", resolve(excel, "tsconfig.json"), "--rootDir", repo, "--outDir", dest],
    { stdio: "inherit" },
  );
  for (const path of [
    ...assets.filter((p) => !p.endsWith(".js")),
    "excel/manifest.xml",
    "wasm/js/sections.js",
  ]) {
    fs.mkdirSync(dirname(resolve(dest, path)), { recursive: true });
    fs.copyFileSync(resolve(repo, path), resolve(dest, path));
  }
  const wasm = resolve(repo, "target/wasm/ricemath_sections_wasm.wasm");
  if (fs.existsSync(wasm))
    fs.copyFileSync(wasm, resolve(dest, "excel/src/ricemath_sections_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, argument, ...rest] = process.argv.slice(2);
  if (rest.length) fail("Unexpected arguments");
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build" && argument) build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
