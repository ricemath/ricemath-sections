// Uncertain calls under Node: plain call unchanged, records accepted, same value bits,
// gradient and std_dev agree with tests/data/uncertain_reference.tsv (also with std_dev 0).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, SectionsError } from '../js/sections.js';

const m = await load(await readFile(process.argv[2]));
const rows = (await readFile(process.argv[3], 'utf8')).split('\n').filter((l) => l && !l.startsWith('#'));
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const close = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));
const warned = [];
const realWarn = console.warn;
console.warn = (w) => warned.push(w);

let checked = 0;
for (const row of rows) {
  const [fn, output, inputs, gradient] = row.split('\t');
  const x = inputs.split(',').map(Number);
  const g = gradient.split(',').map(Number);
  const moments = fn === 'shift' || fn === 'rotate';
  const plainArgs = fn === 'shift' ? [{ ixx: x[0], iyy: x[1], ixy: x[2] }, x[3], x[4], x[5]]
    : fn === 'rotate' ? [{ ixx: x[0], iyy: x[1], ixy: x[2] }, x[3]] : x;
  const plain = m.f64[camel(fn)](...plainArgs);
  // std_dev 0 for every input: exact; the value has the same bits as the plain result.
  const exact = moments
    ? m.f64[camel(fn)](...plainArgs.map((a) => (typeof a === 'number' ? { value: a, stdDev: 0 } : a)))
    : m.f64[camel(fn)](...x.map((v) => ({ value: v, stdDev: 0 })));
  const want = typeof plain === 'number' ? plain : plain[output];
  const rec = typeof plain === 'number' ? exact : exact[output];
  assert.equal(Object.is(rec.value, want), true, `${fn} ${output} value bits`);
  assert.equal(rec.stdDev, 0, `${fn} ${output} exact`);
  assert.equal(rec.gradient.length, g.length);
  rec.gradient.forEach((v, i) => assert.ok(close(v, g[i]), `${fn} ${output} gradient ${i}: ${v} vs ${g[i]}`));
  checked++;
}
assert.ok(checked > 20);

// One input with a standard deviation: std_dev = |g| u.
const r = m.f64.torsionCircle({ value: 10, stdDev: 0.1 });
assert.ok(close(r.stdDev, 392.6990816987241548 * 0.1));
assert.deepEqual(r.warnings, []);
// Mixed plain number and record.
const h = m.f64.torsionHollowCircle(10, { value: 1, stdDev: 0.01 });
assert.ok(close(h.stdDev, 402.1238596594935345 * 0.01));
// Plain call: unchanged type.
assert.equal(typeof m.f64.torsionCircle(10), 'number');
// near_limit: a diameter within 2 std_dev of zero warns and still gives the result.
const near = m.f64.torsionCircle({ value: 0.1, stdDev: 0.06 });
assert.equal(near.warnings.length, 1);
assert.match(near.warnings[0], /near_limit: diameter/);
assert.equal(warned.length, 1);
console.warn = realWarn;
// Errors name std_dev.
assert.throws(() => m.f64.torsionCircle({ value: 10, stdDev: -1 }), (e) => e instanceof SectionsError && /std_dev/.test(e.message));
assert.throws(() => m.f64.torsionCircle({ value: 10, stdDev: NaN }), (e) => e instanceof SectionsError && /std_dev/.test(e.message));
// A value outside the range is an error, as in the plain call.
assert.throws(() => m.f64.torsionCircle({ value: -1, stdDev: 0.1 }), SectionsError);
// An Uncertain object of the RiceMath uncertain library is refused.
class Uncertain { constructor() { this.value = 1; this.stdDev = 0; } }
assert.throws(() => m.f64.torsionCircle(new Uncertain()), /correlations would be lost/);
// f32 forms.
assert.ok(m.f32.torsionCircle({ value: 10, stdDev: 0.1 }).stdDev > 0);
console.log(`uncertain: ok (${checked} reference rows)`);
