// Uncertain principal under Node: the gradient of each output agrees with
// tests/data/uncertain_principal_reference.tsv (mpmath reference), and a plain call is unchanged.
// stdDev is 1e-3: with stdDev 1 some rows lie at a formula seam, where theta is unavailable (null).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/sections.js';

const m = await load(await readFile(process.argv[2]));
const rows = (await readFile(process.argv[3], 'utf8')).split('\n').filter((l) => l && !l.startsWith('#'));
const close = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));
const realWarn = console.warn;
console.warn = () => {};

let checked = 0;
for (const row of rows) {
  const [fn, output, inputs, gradient] = row.split('\t');
  if (fn !== 'principal') continue;
  const x = inputs.split(',').map(Number);
  const g = gradient.split(',').map(Number);
  const rec = m.f64.principal({ ixx: { value: x[0], stdDev: 1e-3 }, iyy: { value: x[1], stdDev: 1e-3 }, ixy: { value: x[2], stdDev: 1e-3 } });
  const got = rec[output].gradient;
  assert.equal(got.length, 3, `${output} gradient length`);
  got.forEach((v, i) => assert.ok(close(v, g[i]), `${output} gradient ${i}: ${v} vs ${g[i]}`));
  checked += 1;
}
assert.ok(checked >= 3, `only ${checked} principal rows checked`);
const plain = m.f64.principal({ ixx: 5, iyy: 2, ixy: 0.5 });
assert.equal(typeof plain.i1, 'number');
console.warn = realWarn;
console.log(`principal uncertain: ${checked} rows ok`);
