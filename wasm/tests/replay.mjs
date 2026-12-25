// Replay native result bits through the WebAssembly wrapper.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { load, SectionsError } from '../js/sections.js';

const module = await WebAssembly.compile(await readFile(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const m = await load(module);
const buffer = new DataView(new ArrayBuffer(8));
const fromBits = (hex) => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  buffer.setBigUint64(0, BigInt(`0x${hex}`));
  return buffer.getFloat64(0);
};
const toBits = (value) => {
  buffer.setFloat64(0, value);
  return buffer.getBigUint64(0).toString(16).padStart(16, '0');
};
const decode = (text) => text === '-' ? [] : text.split(',').map(fromBits);
const failures = [];
const counts = { f64: 0, f32: 0 };
const seen = new Set();
let end;
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined, 'duplicate END');
    assert.match(line, /^END \d+$/);
    end = Number(line.slice(4));
    continue;
  }
  assert.equal(end, undefined, 'row after END');
  const fields = line.split('\t');
  assert.equal(fields.length, 8, 'R column count');
  const [tag, kind, item, testCase, args, status, results, name] = fields;
  assert.equal(tag, 'R');
  assert.ok(Object.hasOwn(counts, kind), 'float type');
  assert.match(status, /^(0|1|2|3|4)$/);
  assert.ok(m.functionNames.includes(item), `unknown item ${item}`);
  counts[kind]++;
  seen.add(`${kind}:${item}`);
  try {
    let actualStatus = 0;
    let actualName = '-';
    let actual = '-';
    try {
      actual = Array.from(m[kind].call(item, decode(args)), toBits).join(',') || '-';
    } catch (error) {
      assert.ok(error instanceof SectionsError);
      actualStatus = error.status;
      actualName = error.input || '-';
    }
    assert.equal(actualStatus, Number(status), 'status');
    if (actualStatus === 0) assert.equal(actual, results, 'result count and bits');
    else {
      assert.equal(actualName, name, 'error input');
      assert.equal(results, '-', 'error result');
    }
  } catch (error) {
    failures.push(`${kind} ${item} ${testCase}: ${error.message}`);
  }
}
const n = counts.f64 + counts.f32;
assert.equal(n, end, 'END count');
assert.equal(n, 1338, 'fixture count');
assert.equal(counts.f64, 669);
assert.equal(counts.f32, 669);
for (const kind of ['f64', 'f32']) {
  for (const item of m.functionNames.slice(0, 29)) assert.ok(seen.has(`${kind}:${item}`), `missing ${kind} ${item}`);
}
if (failures.length) {
  console.error(failures.slice(0, 20).join('\n'));
  console.error(`${failures.length} fixture rows differ`);
  process.exit(1);
}
let checks = 0;
const equal = (actual, expected) => { assert.deepEqual(actual, expected); checks++; };
const rectangle = m.f64.rectangle(4, 6);
equal(rectangle.area, 24);
equal(rectangle.cx, 2);
equal(rectangle.ixx, 72);
const vertices = [[0, 0], [4, 0], [4, 6], [0, 6]];
equal(m.f64.polygon(vertices).zpx, null);
equal(m.f64.composite([{ shape: 'rectangle', params: [2, 1], dx: 4, dy: 0, angle: 0, weight: 1 }]).cx, 5);
for (const kind of ['f64', 'f32']) {
  const f = m[kind];
  const section = f.iShape(10, 6, 1, 4, 1, 1);
  equal(Object.values(section).map((v) => v === null ? toBits(NaN) : toBits(v)),
    Array.from(f.call('i_shape', [10, 6, 1, 4, 1, 1]), toBits));
  equal(f.torsionThinWallClosed(12, [[4, 0.2], [3, 0.2]]),
    f.call('torsion_thin_wall_closed', [12, 4, 0.2, 3, 0.2])[0]);
  const meshNodes = [];
  const meshTriangles = [];
  for (let j = 0; j <= 8; j++) for (let i = 0; i <= 16; i++) meshNodes.push([i / 8, j / 8]);
  for (let j = 0; j < 8; j++) {
    for (let i = 0; i < 16; i++) {
      const a = j * 17 + i;
      meshTriangles.push([a, a + 1, a + 18], [a, a + 18, a + 17]);
    }
  }
  const meshArgs = [meshNodes.length, ...meshNodes.flat(), ...meshTriangles.flat()];
  equal(f.femTorsionConstant(meshNodes, meshTriangles), f.call('fem_torsion_constant', meshArgs)[0]);
  equal(f.femWarpingConstant(meshNodes, meshTriangles), f.call('fem_warping_constant', meshArgs)[0]);
  equal(Object.values(f.femShearCentre(meshNodes, meshTriangles)), Array.from(f.call('fem_shear_centre', meshArgs)));
  equal(Object.values(f.femShearAreasCowper(meshNodes, meshTriangles, 0.3)),
    Array.from(f.call('fem_shear_areas_cowper', [0.3, ...meshArgs])));
  equal(Object.values(f.femShearAreasPilkey(meshNodes, meshTriangles, 0.3)),
    Array.from(f.call('fem_shear_areas_pilkey', [0.3, ...meshArgs])));
  assert.ok(Math.abs(f.femTorsionConstant(meshNodes, meshTriangles) / f.torsionRectangle(2, 1) - 1) < 0.03);
  equal(Object.values(f.polygonPlastic(vertices)), Array.from(f.call('polygon_plastic', vertices.flat())));
  const moments = { ixx: 72, iyy: 32, ixy: 0 };
  equal(Object.values(f.shift(moments, 24, 2, 3)), Array.from(f.call('shift', [72, 32, 0, 24, 2, 3])));
  equal(Object.values(f.principal(moments)), Array.from(f.call('principal', [72, 32, 0])));
  equal(Object.values(f.angleEqual(50, 5)), Array.from(f.call('angle_equal', [50, 5])));
}
assert.throws(() => m.f64.rectangle(0, 6),
  (e) => e instanceof SectionsError && e.status === 1 && e.input === 'width');
checks++;
const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]);
console.log(`wasm replay: ${n} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);

// Given independent references, when each formed constructor runs, then it agrees within 128 eps.
for (const [file, fillet] of [['fillets', true], ['tapered', false]]) {
  const text = await readFile(new URL(`../../tests/data/${file}.tsv`, import.meta.url), 'utf8');
  let rows = 0;
  for (const line of text.split('\n').filter((s) => s && !s.startsWith('#'))) {
    const [kind, shape, id, ...rest] = line.split(/\s+/);
    const values = rest.map(Number);
    const p = values.slice(0, 5);
    const name = fillet ? `${shape}Filleted` : shape === 'i' ? 'iShapeSymmetricTapered' : 'channelTapered';
    const args = shape === 'angle' ? [p[1], p[0], p[2], p[4]] : p;
    const s = m[kind][name](...args);
    const got = [s.area, s.cx, s.cy, s.ixx, s.iyy, s.ixy];
    if (kind === 'f64' && id === '1') {
      const doc = await readFile(new URL('../../docs/wasm.md', import.meta.url), 'utf8');
      const body = doc.split(`### ${name}\n`)[1]?.split('\n### ')[0];
      assert.ok(body?.includes(`area = ${s.area.toFixed(6)}`), `${name} documented output`);
    }
    values.slice(5).forEach((want, i) => {
      const scale = i === 5 ? s.polar : Math.abs(want);
      assert.ok(Math.abs(got[i] - want) <= 128 * (kind === 'f32' ? 2 ** -23 : 2 ** -52) * scale,
        `${file} ${kind} ${shape} ${id} ${i}`);
    });
    rows++;
  }
  assert.equal(rows, fillet ? 42 : 28);
}
for (const kind of ['f32', 'f64']) {
  for (const name of ['channelFilleted', 'teeFilleted', 'iShapeSymmetricTapered', 'channelTapered']) {
    assert.throws(() => m[kind][name](10, 6, 1, 0.5, -1), SectionsError);
  }
  assert.throws(() => m[kind].angleFilleted(6, 10, 0.5, -1), SectionsError);
}
console.log('wasm formed references: 70 rows, both precisions, five invalid constructors');
