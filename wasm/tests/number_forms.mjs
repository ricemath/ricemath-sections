// Number forms use the shared inventory, independently of the generated wrapper.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load } from '../js/sections.js';

const module = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_sections_wasm.wasm'));
const rows = (await readFile('docs/number-forms.tsv', 'utf8')).trim().split('\n');
const columns = rows.shift().split('\t');
const inventory = rows.map((line) => Object.fromEntries(line.split('\t').map((value, i) => [columns[i], value])));
const camel = (name) => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const renamed = { torsion_constant_fem: 'femTorsionConstant', warping_constant_fem: 'femWarpingConstant',
  shear_centre_trefftz: 'femShearCentre', shear_areas_pilkey: 'femShearAreasPilkey', shear_areas_cowper: 'femShearAreasCowper' };

const page = await readFile('wasm/js/README.md', 'utf8');
const omissionBlock = page.split('<!-- number-forms:begin -->')[1].split('<!-- number-forms:end -->')[0];
function checkCoverage(api) {
  for (const row of inventory) {
    const name = renamed[row.function] ?? camel(row.function);
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      if (row[column] === '-') {
        assert.equal(api[name + suffix], undefined, `${name + suffix}: index forbids this form`);
        continue;
      }
      const omitted = typeof api[name] !== 'function' || (name === 'torsionThinWallClosed' && column !== 'f32');
      if (omitted) {
        assert.match(omissionBlock, new RegExp('`' + row.function + '`' + ': [^\\n]+'));
      } else {
        assert.equal(typeof api[name + suffix], 'function', `${name + suffix}: missing form`);
      }
    }
  }
}

test('Given the index, when coverage runs, then every form exists or has a page reason', () => {
  checkCoverage(module.f64);
  checkCoverage(module.f32);
  const missing = { ...module.f64 };
  delete missing.torsionCircleRatio;
  assert.throws(() => checkCoverage(missing), /torsionCircleRatio: missing form/);
});

test('Given rounded ratio forms, when integer precision or range is lost, then calls fail', () => {
  assert.throws(() => module.f64.torsionCircleRatio(2n ** 53n + 1n), RangeError);
  assert.throws(() => module.f64.torsionCircleRatio({ num: 1n, den: 0n }), RangeError);
  assert.throws(() => module.f64.torsionCircleRatio(2n ** 63n), RangeError);
  assert.throws(() => module.f64.torsionCircleF32(1e40));
});

// Parse the numeric Rust example syntax in the trusted repository inventory.
function example(row) {
  if (!row.example) return null; // Mesh and vertex forms use the existing fixture replay.
  let source = row.example.replace(/_f64/g, '').replace(/&/g, '').replace(/Moments /g, '');
  if (row.module === 'fem') source = source.slice(0, source.lastIndexOf(', mut'));
  return new Function(`return [${source}];`)();
}
function map(value, leaf) {
  if (Array.isArray(value)) return value.map((x) => map(x, leaf));
  if (value !== null && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).map(([k, x]) => [k, map(x, leaf)]));
  }
  return leaf(value);
}
function decimalRatio(value) {
  if (Number.isInteger(value)) return BigInt(value);
  const text = String(value);
  const digits = text.split('.')[1].length;
  return { num: BigInt(text.replace('.', '')), den: 10n ** BigInt(digits) };
}
for (const row of inventory) {
  const name = renamed[row.function] ?? camel(row.function);
  if (typeof module.f64[name] !== 'function' || !row.example) continue;
  test(`Given ${row.function} index example, when forms run, then they match plain calls`, () => {
    const args = example(row);
    if (module.f64[name + 'F32']) {
      const expected = module.f32[name](...map(args, Math.fround));
      assert.deepEqual(module.f64[name + 'F32'](...args), expected);
      assert.deepEqual(module.f32[name + 'F32'](...args), expected);
    }
    if (module.f64[name + 'Ratio']) {
      const expected = module.f64[name](...args);
      assert.deepEqual(module.f64[name + 'Ratio'](...map(args, decimalRatio)), expected);
      assert.deepEqual(module.f32[name + 'Ratio'](...map(args, decimalRatio)), expected);
      // Scale each real input of the inventory example to an integer of the same sign.
      const integerArgs = map(args, (x) => Math.round(x * 120));
      const integers = map(integerArgs, BigInt);
      assert.deepEqual(module.f64[name + 'I64'](...integers), module.f64[name](...integerArgs));
      assert.deepEqual(module.f32[name + 'I64'](...integers), module.f64[name](...integerArgs));
      let leaves = 0;
      map(args, () => { leaves++; return 0; });
      for (let at = 0; at < leaves; at++) {
        for (const bad of [2n ** 53n + 1n, { num: 1n, den: 0n }, 2n ** 63n]) {
          let index = 0;
          const invalid = map(args, (x) => index++ === at ? bad : decimalRatio(x));
          assert.throws(() => module.f64[name + 'Ratio'](...invalid), RangeError);
        }
        let index = 0;
        const invalid = map(integerArgs, (x) => index++ === at ? 2n ** 53n + 1n : BigInt(x));
        assert.throws(() => module.f64[name + 'I64'](...invalid), RangeError);
      }
    }
  });
}

test('Given mixed and boundary ratios, when rounded once, then the expected numbers are used', () => {
  assert.deepEqual(module.f64.shiftRatio({ ixx: 2n, iyy: { num: 3n, den: 2n }, ixy: 0n }, 2n, 0n, 3n),
    module.f64.shift({ ixx: 2, iyy: 1.5, ixy: 0 }, 2, 0, 3));
  for (const value of [2n ** 53n + 1n, -(2n ** 53n + 1n)]) {
    assert.throws(() => module.f64.torsionCircleRatio({ num: value, den: 1n }), RangeError);
    assert.throws(() => module.f64.torsionCircleI64(value), RangeError);
  }
  assert.equal(module.f64.torsionCircleRatio(2n ** 53n), module.f64.torsionCircle(2 ** 53));
  assert.equal(module.f64.torsionCircleRatio({ num: -2n, den: -1n }), module.f64.torsionCircle(2));
  assert.throws(() => module.f64.torsionCircleRatio({ num: 1, den: 2n }), TypeError);
  assert.throws(() => module.f64.torsionCircleRatio({ num: 1n, den: 2n ** 63n }), RangeError);
  // Exactly halfway between adjacent doubles: lower even significand, then upper even.
  for (const [num, den, expected] of [
    [2n ** 53n + 1n, 2n ** 53n, 1],
    [2n ** 53n + 3n, 2n ** 53n, 1 + 2 ** -51],
  ]) assert.equal(module.f64.torsionCircleRatio({ num, den }), module.f64.torsionCircle(expected));
});
