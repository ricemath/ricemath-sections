// The npm package @ricemath/sections: build, npm pack, offline install, load() with and without bytes.
// Run: node --test wasm/tests/package.mjs (needs cargo, the wasm32-unknown-unknown target and npm).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const tmp = mkdtempSync(join(tmpdir(), 'ricemath-npm-'));
const env = { ...process.env, npm_config_cache: join(tmp, 'cache'), npm_config_update_notifier: 'false' };
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, env, encoding: 'utf8', maxBuffer: 1 << 26 });
const expectedFiles = ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'package.json',
  'sections.d.ts', 'sections.js', 'sections.wasm'];
let packed;
let row;

before(() => {
  run('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline', '--quiet'], root);
  for (const f of ['sections.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(pkgDir, f)), `build-npm.sh did not copy ${f}`);
  }
  [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], pkgDir));
  // First f64 row with status 0 of the recorded fixture results.
  const tsv = run('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-sections-wasm',
    '--example', 'fixture_results'], root);
  row = tsv.split('\n').map((l) => l.split('\t')).find((f) => f[0] === 'R' && f[1] === 'f64' && f[5] === '0');
  assert.ok(row, 'no f64 fixture row with status 0');
});
after(() => rmSync(tmp, { recursive: true, force: true }));

test('npm package contains the root license texts', () => {
  const archive = join(tmp, packed.filename);
  const listing = run('tar', ['-xOzf', archive, 'package/NOTICE'], pkgDir);
  assert.equal(listing, readFileSync(join(root, 'NOTICE'), 'utf8'));
  for (const f of ['LICENSE-MIT', 'LICENSE-APACHE']) {
    assert.equal(run('tar', ['-xOzf', archive, `package/${f}`], pkgDir),
      readFileSync(join(root, f), 'utf8'));
  }
});

test('package.json: public, versioned like the crate, files list', () => {
  const pkg = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
  assert.equal(Object.hasOwn(pkg, 'private'), false);
  const crate = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m);
  assert.equal(pkg.version, crate[1]);
  assert.equal(pkg.name, '@ricemath/sections');
  assert.deepEqual([...pkg.files].sort(), expectedFiles.filter((f) => f !== 'package.json'));
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
});

test('tarball lists the .wasm file and nothing outside "files"', () => {
  assert.deepEqual(packed.files.map((f) => f.path).sort(), expectedFiles);
});

test('package.json repository, homepage, bugs and version match the root Cargo.toml', () => {
  const pkg = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = cargo.match(/^repository\s*=\s*"([^"]+)"/m);
  assert.ok(repo, 'Cargo.toml has no repository field');
  const crateVersion = cargo.match(/^version\s*=\s*"([^"]+)"/m);
  assert.equal(pkg.repository?.url, `git+${repo[1]}.git`, 'field "repository.url" must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'field "repository.directory" must be "wasm/js"');
  assert.ok(pkg.homepage?.startsWith(repo[1]), 'field "homepage" must start with the Cargo.toml repository');
  assert.ok(pkg.bugs?.url?.startsWith(repo[1]), 'field "bugs.url" must start with the Cargo.toml repository');
  assert.equal(pkg.version, crateVersion[1], 'field "version" must equal the Cargo.toml version');
});

test('no file of the packed tarball names ricemath-sections-rust', () => {
  const offenders = packed.files.map((f) => f.path).filter((p) => {
    const text = readFileSync(join(pkgDir, p), 'utf8').includes('ricemath-sections-rust');
    return text;
  });
  assert.deepEqual(offenders, [], 'no tarball file may contain the text "ricemath-sections-rust"');
});

test('installed package: load() with no argument and load(bytes) give the recorded result bits', () => {
  const app = join(tmp, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"name":"probe","private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, packed.filename)], app);
  const [, , item, , args, , results] = row;
  writeFileSync(join(app, 'probe.mjs'), `
import { readFile } from 'node:fs/promises';
import { load } from '@ricemath/sections';
const bits = (values) => Array.from(values, (v) => {
  const d = new DataView(new ArrayBuffer(8)); d.setFloat64(0, v);
  return d.getBigUint64(0).toString(16).padStart(16, '0');
}).join(',') || '-';
const decode = (t) => t === '-' ? [] : t.split(',').map((h) => {
  const d = new DataView(new ArrayBuffer(8)); d.setBigUint64(0, BigInt('0x' + h)); return d.getFloat64(0);
});
const [item, args, wasm] = process.argv.slice(2);
const noArg = await load();
const withBytes = await load(await readFile(wasm));
console.log(JSON.stringify([bits(noArg.f64.call(item, decode(args))), bits(withBytes.f64.call(item, decode(args)))]));
`);
  const [noArg, withBytes] = JSON.parse(run(process.execPath, ['probe.mjs', item, args, join(app, 'node_modules', '@ricemath', 'sections', 'sections.wasm')], app));
  assert.equal(noArg, results, `load() ${item}`);
  assert.equal(withBytes, results, `load(bytes) ${item}`);
});
