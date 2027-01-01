// Checks wasm/js/README.md: the Quick start programs run on the built module and print what their comments say,
// each function example prints the text block after it, the sections are in order, every link is absolute
// https (or a # link inside the page), and no line names the old repository.
// Run: node --test wasm/tests/readme.mjs (after the gate has built target/wasm/ricemath_sections_wasm.wasm).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { format } from 'node:util';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const readme = readFileSync(join(root, 'wasm', 'js', 'README.md'), 'utf8');
const lines = readme.split('\n');
const sections = ['# @ricemath/sections, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
const built = join(root, 'target', 'wasm', 'ricemath_sections_wasm.wasm');

function wasmFile() {
  if (!existsSync(built) && !existsSync(join(root, 'wasm', 'js', 'sections.wasm'))) {
    execFileSync('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline', '--quiet'], { cwd: root });
  }
  return existsSync(built) ? built : join(root, 'wasm', 'js', 'sections.wasm');
}

test('sections are in the order of the row', () => {
  let fence = false;
  const found = [];
  for (const l of lines) {
    if (l.trimStart().startsWith('```')) fence = !fence;
    else if (!fence && /^#{1,2} /.test(l)) found.push(l);
  }
  assert.deepEqual(found, sections);
});

test('every link is absolute https or a # link in the page, and no line names ricemath-sections-rust', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-sections-rust'), `line ${i + 1} names ricemath-sections-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]} is not absolute`);
    }
    for (const m of line.matchAll(/<(\w+:\/\/[^>]*)>/g)) {
      assert.ok(m[1].startsWith('https://'), `line ${i + 1}: link ${m[1]} does not start with https://`);
    }
  });
});

test('every # link points to a header of the page', () => {
  const anchors = new Set(lines.filter((l) => /^#{1,6} /.test(l)).map((l) => l.replace(/^#+ /, '')
    .replace(/`/g, '').toLowerCase().replace(/[^a-z0-9 _-]/g, '').replace(/ /g, '-')));
  for (const l of lines) {
    for (const m of l.matchAll(/\]\(#([^)]*)\)/g)) assert.ok(anchors.has(m[1]), `no header for #${m[1]}`);
  }
});

test('each Node block of the Quick start prints the output of its comments', () => {
  const start = lines.indexOf('## Quick start');
  const end = lines.indexOf('## Functions');
  const blocks = [];
  for (let i = start; i < end; i++) {
    if (lines[i] !== '```js') continue;
    const close = lines.findIndex((l, j) => j > i && l === '```');
    blocks.push(lines.slice(i + 1, close));
    i = close;
  }
  const node = blocks.filter((code) => !code.some((l) => l.includes('fetch(')));
  assert.ok(node.length >= 2, 'the Quick start needs a result block and an error block');
  assert.ok(blocks.length > node.length, 'the Quick start needs a browser block');

  const wasm = wasmFile();
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-readme-'));
  try {
    copyFileSync(join(root, 'wasm', 'js', 'sections.js'), join(tmp, 'sections.js'));
    copyFileSync(wasm, join(tmp, 'sections.wasm'));
    node.forEach((code, n) => {
      // Expected output: the comment after each console.log call.
      const expected = code.filter((l) => l.includes('console.log(') && /\/\/ \S/.test(l))
        .map((l) => l.slice(l.lastIndexOf('// ') + 3));
      assert.ok(expected.length >= 2, 'the example needs expected output in comments');
      const source = code.join('\n');
      const program = source.replace('"@ricemath/sections"', JSON.stringify(pathToFileURL(join(tmp, 'sections.js')).href));
      assert.notEqual(program, source, 'the example must import "@ricemath/sections"');
      writeFileSync(join(tmp, `example${n}.mjs`), program);
      const out = execFileSync('node', [join(tmp, `example${n}.mjs`)], { encoding: 'utf8' });
      assert.deepEqual(out.trimEnd().split('\n'), expected);
    });
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

// Each function section has "- **Example:**", a js block and a text block (indented by 2 spaces).
const examples = [];
let name = null;
lines.forEach((line, i) => {
  const heading = /^### (.*)$/.exec(line);
  if (heading) name = heading[1];
  if (line !== '- **Example:**') return;
  const open = i + 2;
  assert.equal(lines[open], '  ```js', `${name}: no js block after Example`);
  const close = lines.findIndex((l, j) => j > open && l === '  ```');
  const code = lines.slice(open + 1, close).map((l) => l.slice(2)).join('\n');
  assert.equal(lines[close + 2], '  ```text', `${name}: no text block after the example`);
  const stop = lines.findIndex((l, j) => j > close + 2 && l === '  ```');
  examples.push({ name, code, expected: lines.slice(close + 3, stop).map((l) => l.slice(2)).join('\n') });
});

test('every public function has an example', () => {
  const names = examples.map((e) => e.name);
  const declared = readFileSync(join(root, 'wasm', 'js', 'sections.d.ts'), 'utf8')
    .split('export interface Functions {')[1].split('\n}\n')[0]
    .split('\n').map((l) => /^ {2}(\w+)\(/.exec(l)).filter(Boolean).map((m) => m[1]);
  assert.ok(declared.length >= 30, 'the type declarations list the functions');
  for (const fn of declared) {
    // Generated forms share the Number types examples; each plain function keeps its own example.
    if (/(F32|Ratio|I64)$/.test(fn)) {
      assert.ok(readme.includes('## Number types') && readme.includes('name' + fn.match(/(F32|Ratio|I64)$/)[1]));
      continue;
    }
    const heading = fn === 'composite'  ? 'Parts: `composite`' : `\`${fn}\``;
    assert.ok(names.includes(heading), `no example for ${fn}`);
  }
  assert.ok(names.includes('`load`'), 'no example for load');
});

for (const { name: title, code, expected } of examples) {
  test(`example of ${title} prints the block after it`, async () => {
    const { load } = await import(pathToFileURL(join(root, 'wasm', 'js', 'sections.js')).href);
    const m = await load(readFileSync(wasmFile()));
    const out = [];
    const saved = console.log;
    console.log = (...args) => out.push(format(...args));
    try {
      await new Function('m', `return (async () => {\n${code}\n})();`)(m);
    } finally {
      console.log = saved;
    }
    assert.equal(out.join('\n'), expected);
  });
}

// Generated forms share one Number types section instead of duplicating each function section.
test('Given Number types, when its examples run, then every printed output matches', async () => {
  const { load } = await import('../js/sections.js');
  const m = await load(readFileSync(wasmFile()));
  const body = readme.split('## Number types')[1].split('## Accuracy')[0];
  const code = body.split('```js\n')[1].split('```')[0];
  const expected = code.trim().split('\n').map((line) => line.split('// ')[1]);
  const out = [];
  new Function('m', 'console', code)(m, { log: (...args) => out.push(format(...args)) });
  assert.deepEqual(out, expected);
});

test('Given existing examples, when every generated F32 wrapper runs, then it matches the f32 namespace', async () => {
  const { load } = await import('../js/sections.js');
  const m = await load(readFileSync(wasmFile()));
  const seen = new Set();
  for (const { code } of examples) {
    let calls = 0;
    const aliasCode = code.replace(/m\.f64\.(\w+)\(/g, (match, name) => {
      if (typeof m.f64[name + 'F32'] !== 'function') return match;
      seen.add(name + 'F32');
      calls++;
      return `m.f64.${name}F32(`;
    });
    if (!calls) continue;
    const expectedCode = code.replace(/m\.f64\.(\w+)\(/g, (match, name) =>
      typeof m.f64[name + 'F32'] === 'function' ? `m.f32.${name}(` : match);
    const run = async (source) => {
      const out = [];
      // Examples may contain asynchronous code; retain the existing example execution convention.
      await new Function('m', 'console', `return (async () => {\n${source}\n})();`)(m,
        { log: (...args) => out.push(format(...args)) });
      return out;
    };
    assert.deepEqual(await run(aliasCode), await run(expectedCode));
  }
  assert.deepEqual([...seen].sort(), Object.keys(m.f64).filter((name) => name.endsWith('F32')).sort());
});
