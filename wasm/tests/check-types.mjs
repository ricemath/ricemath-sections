// Check the hand-written declarations against the live wrapper.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/sections.js';

const js = await readFile(new URL('../js/sections.js', import.meta.url), 'utf8');
const types = await readFile(new URL('../js/sections.d.ts', import.meta.url), 'utf8');
assert.doesNotMatch(js, /^export\s+(?:\{|default\b)/m);
const values = [...js.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)]
  .map((m) => m[1]).sort();
assert.deepEqual(values, Object.keys(wrapper).sort());
const declarations = [...types.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
assert.deepEqual(declarations.filter((m) => ['function', 'const', 'let', 'class'].includes(m[1]))
  .map((m) => m[2]).sort(), values);
const m = await wrapper.load(await readFile(process.argv[2]));
const members = (name) => {
  const body = types.match(new RegExp(`export interface ${name} \\{([^}]+)\\}`));
  assert.ok(body, `missing interface ${name}`);
  return [...body[1].matchAll(/^\s*([A-Za-z_$][\w$]*)\s*[:(]/gm)].map((v) => v[1]).filter((v, i, a) => a.indexOf(v) === i).sort();
};
const functions = members('Functions');
assert.deepEqual(functions, Object.keys(m.f64).sort());
assert.deepEqual(functions, Object.keys(m.f32).sort());
const sections = members('Sections');
assert.deepEqual(sections, Object.keys(m).sort());
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.equal(Object.hasOwn(pkg, 'private'), false);
assert.equal(pkg.name, '@ricemath/sections');
assert.equal(pkg.type, 'module');
assert.equal(Object.hasOwn(pkg, 'dependencies'), false);
console.log(`types check: ${values.length} exports, ${declarations.length} declarations, ${functions.length * 2 + sections.length} members match`);
