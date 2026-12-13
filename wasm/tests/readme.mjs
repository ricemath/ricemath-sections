// Given both user pages, check their contract and run every displayed example through its binding.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load, SectionsError } from '../js/sections.js';
import { checkCExamples } from '../../capi/tests/user-page.mjs';

const root = fileURLToPath(new URL('../..', import.meta.url));
const page = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');
const cpage = readFileSync(new URL('../../docs/c-api.md', import.meta.url), 'utf8');
const words = readFileSync(new URL('../../docs/pages/functions.md', import.meta.url), 'utf8');
const bytes = readFileSync(new URL('../../target/wasm/ricemath_sections_wasm.wasm', import.meta.url));
const declarations = readFileSync(new URL('../js/sections.d.ts', import.meta.url), 'utf8');

function body(text, name) {
  const header = text.split("\n").find((line) => line === `### ${name}` || line === `### m.f64.${name}` || line.endsWith(`(${name})`));
  const start = header ? text.indexOf(header) : -1;
  assert.ok(start >= 0, `missing function ${name}`);
  return text.slice(start).split(/\n#{1,3} /)[0];
}

test('Given the language APIs, every function has a complete section', () => {
  const functions = declarations.split('export interface Functions {')[1].split('\n}')[0];
  const names = [...functions.matchAll(/^  (\w+)\(/gm)].map((m) => m[1]);
  for (const name of ['load', 'SectionsError', ...names]) {
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(body(page, name).includes(`**${label}:**`), `${name}: ${label}`);
    }
  }
  const header = readFileSync(new URL('../../capi/include/ricemath_sections.h', import.meta.url), 'utf8');
  const cNames = [...header.matchAll(/\b(rm_sections_\w+)\(/g)].map((m) => m[1]).filter((n) => !n.endsWith('_f32'));
  for (const declaration of header.split('\n').filter((line) => /^(int32_t|const char \*)/.test(line))) {
    assert.ok(cpage.includes(declaration), `missing declaration: ${declaration}`);
  }
  for (const name of new Set(cNames)) {
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(body(cpage, name).includes(`**${label}:**`), `${name}: ${label}`);
    }
  }
  const shared = new Map([...words.matchAll(/^### (.+)\n[\s\S]*?\*\*In plain words:\*\* ([^\n]+)/gm)]
    .map((m) => [m[1], m[2]]));
  for (const text of [page, cpage]) {
    for (const match of text.matchAll(/<!-- shared: ([^ ]+) -->\n\n\*\*In plain words:\*\* ([^\n]+)/g)) {
      assert.equal(match[2], shared.get(match[1]), `changed shared text: ${match[1]}`);
    }
  }
});

test('Given each page, install, errors, releases, help and the footer are present in order', () => {
  for (const text of [page, cpage]) {
    const headings = ['**Languages:**', '## Install', '## Quick start', '## Functions', '## Errors',
      '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
    const positions = headings.map((h) => text.indexOf(h));
    assert.ok(positions.every((p) => p >= 0));
    assert.deepEqual(positions, [...positions].sort((a, b) => a - b));
    assert.ok(text.trimEnd().endsWith('<!-- user-page -->'));
    for (const m of text.matchAll(/\]\(([^)]*)\)/g)) assert.match(m[1], /^(https:\/\/|#)/);
    assert.ok(text.includes('https://github.com/ricemath/ricemath-sections/issues'));
    const anchors = new Set([...text.matchAll(/<a id="([^"]+)">/g)].map((m) => m[1]));
    for (const match of text.matchAll(/^#{1,6} (.+)$/gm)) {
      anchors.add(match[1].replace(/[^\w -]/g, '').replaceAll(' ', '-').toLowerCase());
    }
    for (const match of text.matchAll(/\]\(#([^)]*)\)/g)) {
      assert.ok(anchors.has(match[1]), `broken function link: ${match[1]}`);
    }
  }
});

test('Given JavaScript examples, each printed result matches the following block', async () => {
  const examples = [...page.matchAll(/```js\n([\s\S]*?)```\s*```text\n([\s\S]*?)```/g)];
  assert.ok(examples.length >= 36);
  assert.equal((page.match(/^```js$/gm) || []).length, examples.length);
  for (const [i, example] of examples.entries()) {
    const output = [];
    const console = { log: (...args) => output.push(args.join(' ')) };
    const source = example[1].replace(/^import .* from "@ricemath\/sections";\n/gm, '');
    const run = new Function('m', 'load', 'SectionsError', 'console', 'fetch', `return (async () => {${source}})();`);
    // Replay the browser program with the same module bytes. No network is needed.
    await run(await load(bytes), () => load(bytes), SectionsError, console,
      async (url) => {
        assert.equal(url, '/assets/sections.wasm');
        return { arrayBuffer: async () => bytes };
      });
    assert.equal(`${output.join('\n')}\n`, example[2], `example ${i + 1}`);
  }
});

test('Given C examples, their compiled output matches the following blocks', () => {
  checkCExamples(root);
});
