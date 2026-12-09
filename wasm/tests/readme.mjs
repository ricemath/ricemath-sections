// Checks wasm/js/README.md: the Node example runs on the built module and prints what its comments say,
// the sections are in order, every link is absolute https, and no line names the old repository.
// Run: node --test wasm/tests/readme.mjs (after the gate has built target/wasm/ricemath_sections_wasm.wasm).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const readme = readFileSync(join(root, 'wasm', 'js', 'README.md'), 'utf8');
const lines = readme.split('\n');
const sections = ['# @ricemath/sections', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

test('sections are in the order of the row', () => {
  let fence = false;
  const found = [];
  for (const l of lines) {
    if (l.startsWith('```')) fence = !fence;
    else if (!fence && /^#{1,2} /.test(l)) found.push(l);
  }
  assert.deepEqual(found, sections);
});

test('every link starts with https:// and no line names ricemath-sections-rust', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-sections-rust'), `line ${i + 1} names ricemath-sections-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://'), `line ${i + 1}: link ${m[1]} does not start with https://`);
    }
    for (const m of line.matchAll(/<(\w+:\/\/[^>]*)>/g)) {
      assert.ok(m[1].startsWith('https://'), `line ${i + 1}: link ${m[1]} does not start with https://`);
    }
  });
});

test('first Node example prints the output of its comments', () => {
  const start = lines.indexOf('## Example (Node)');
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  const close = lines.findIndex((l, i) => i > open && l === '```');
  assert.ok(open > start && close > open, 'no js block in "## Example (Node)"');
  const code = lines.slice(open + 1, close);
  // Expected output: the comment after each console.log call.
  const expected = code.filter((l) => l.includes('console.log(') && /\/\/ \S/.test(l))
    .map((l) => l.slice(l.lastIndexOf('// ') + 3));
  assert.ok(expected.length >= 2, 'the example needs expected output in comments');

  const built = join(root, 'target', 'wasm', 'ricemath_sections_wasm.wasm');
  if (!existsSync(built)) execFileSync('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline', '--quiet'], { cwd: root });
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-readme-'));
  try {
    copyFileSync(join(root, 'wasm', 'js', 'sections.js'), join(tmp, 'sections.js'));
    copyFileSync(existsSync(built) ? built : join(root, 'wasm', 'js', 'sections.wasm'), join(tmp, 'sections.wasm'));
    const source = code.join('\n');
    const program = source.replace('"@ricemath/sections"', JSON.stringify(pathToFileURL(join(tmp, 'sections.js')).href));
    assert.notEqual(program, source, 'the example must import "@ricemath/sections"');
    writeFileSync(join(tmp, 'example.mjs'), program);
    const out = execFileSync('node', [join(tmp, 'example.mjs')], { encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
