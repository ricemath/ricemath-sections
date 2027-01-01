// Number forms use the shared inventory, independently of the generated wrapper.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load } from '../js/sections.js';

const module = await load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_sections_wasm.wasm'));
const rows = (await readFile('docs/number-forms.tsv', 'utf8')).trim().split('\n');
const columns = rows.shift().split('\t');
const inventory = rows.map((line) => Object.fromEntries(line.split('\t').map((value, i) => [columns[i], value])));
const camel = (name) => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const renamed = { torsion_constant_fem: 'femTorsionConstant', warping_constant_fem: 'femWarpingConstant',
  shear_centre_trefftz: 'femShearCentre', shear_areas_pilkey: 'femShearAreasPilkey', shear_areas_cowper: 'femShearAreasCowper' };

test('Given the index, when coverage runs, then every form exists or has a page reason', async () => {
  const page = await readFile('wasm/js/README.md', 'utf8');
  for (const row of inventory) {
    const name = renamed[row.function] ?? camel(row.function);
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      if (row[column] === '-') continue;
      if (typeof module.f64[name + suffix] !== 'function') {
        assert.ok(page.includes(`\`${row.function}\``), `${name + suffix}: no binding or reason`);
      }
    }
  }
});

test('Given rounded ratio forms, when integer precision or range is lost, then calls fail', () => {
  assert.throws(() => module.f64.torsionCircleRatio(2n ** 53n + 1n), RangeError);
  assert.throws(() => module.f64.torsionCircleRatio({ num: 1n, den: 0n }), RangeError);
  assert.throws(() => module.f64.torsionCircleRatio(2n ** 63n), RangeError);
  assert.throws(() => module.f64.torsionCircleF32(1e40));
});
